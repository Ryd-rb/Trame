//! Compact proposal boundary: submitted source is an exact artifact.
use trame_jobs::{Artifact, Binding, Budget, Job, Role};
use trame_synthesis::proposal::parse_completion;
use trame_wire::compact::{self, Value, value};

fn job() -> Job {
    let reference = |name| Artifact::from_bytes(name, b"synthetic").unwrap();
    Job {
        format: "trame.job/1".into(),
        run: "synthetic".into(),
        job: "builder-1".into(),
        role: Role::Builder,
        attempt: 1,
        profile: "um16".into(),
        policy: reference("policy"),
        inputs: Role::Builder
            .inputs()
            .iter()
            .map(|name| Binding {
                port: (*name).into(),
                value: reference(name),
            })
            .collect(),
        limit: Budget::default(),
    }
}
fn answer(program: Value) -> Value {
    value!({"format":"trame.builder-answer/1","state":"proposed","program":program,
        "derivations":[],"tests":[],"diagnostics":[]})
}
#[test]
fn escaped_source_preserves_line_endings_spacing_and_optional_terminator() {
    for source in [
        "!u1\nret 0 15 15",
        "!u1\r\n\tret 0\t15 15 \r\n",
        "!u1\nret 0 15 15\n",
    ] {
        let raw = compact::to_vec(&answer(value!(source))).unwrap();
        let reply = parse_completion(&job(), &raw).unwrap();
        assert_eq!(reply.artifacts[0].bytes, source.as_bytes());
        assert_eq!(reply.artifacts[1].bytes, b"!1 []");
        assert_eq!(reply.artifacts[2].bytes, b"!1 []");
    }
}
#[test]
fn program_must_be_valid_source_text_and_answer_shape_is_closed() {
    for program in [
        value!({"format":"um.program/1","profile":"UM16","code":[["ret",0,15,15]]}),
        value!("!1 (format um.program/1 profile UM16 code [[ret 0 15 15]])"),
        value!("{\"format\":\"um.program/1\",\"profile\":\"UM16\",\"code\":[[\"ret\",0,15,15]]}"),
        value!("!u1\nret 0 15 15\n\n"),
        value!("!u1\nret 0 16 15"),
        value!("!u1\nconst 1 1"),
        value!("!u1\nbr0 0 0\nret 0 15 15"),
        value!("!u1\nret 0 15 15\nconst 16 1"),
    ] {
        assert!(parse_completion(&job(), &compact::to_vec(&answer(program)).unwrap()).is_err());
    }
    let valid = answer(value!("!u1\nret 0 15 15"));
    for field in [
        "format",
        "state",
        "program",
        "derivations",
        "tests",
        "diagnostics",
    ] {
        let mut missing = valid.clone();
        missing.as_object_mut().unwrap().remove(field);
        assert!(
            parse_completion(&job(), &compact::to_vec(&missing).unwrap()).is_err(),
            "{field}"
        );
    }
    let mut extra = valid;
    extra["waive"] = value!(true);
    assert!(parse_completion(&job(), &compact::to_vec(&extra).unwrap()).is_err());
    assert!(
        parse_completion(
            &job(),
            b"!1 (format trame.builder-answer/1 format trame.builder-answer/1)"
        )
        .is_err()
    );
    assert!(parse_completion(&job(), b"{\"format\":\"trame.builder-answer/1\"}").is_err());
}

#[test]
fn substituted_semantics_are_refused_before_any_worker_call() {
    struct Never;
    impl trame_jobs::ModelAdapter for Never {
        fn generate(
            &mut self,
            _: &trame_jobs::Parsed<Job>,
            _: &trame_jobs::SealedContext,
        ) -> trame_jobs::Result<trame_jobs::Proposal> {
            panic!("substituted semantics reached worker");
        }
    }
    use trame_jobs::ModelAdapter;
    use trame_platform::{Broker, Mode, Role as StoreRole};
    for semantics in [
        b"substitute".as_slice(),
        include_bytes!("../../../design/spec/02-um16.md").as_slice(),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let broker = Broker::create(dir.path().join("test.db"), [31; 32]).unwrap();
        let run = broker
            .reserve("synthetic", "private", Mode::Ordinary, 1)
            .unwrap();
        let mut j = job();
        let mut refs = vec![];
        for binding in &mut j.inputs {
            let bytes = if binding.port == "semantics" {
                semantics
            } else {
                b"synthetic"
            };
            let role = if binding.port == "contract" {
                StoreRole::Alignment
            } else {
                StoreRole::Coordinator
            };
            let reference = run
                .workspace(role, &[], &[&binding.port])
                .unwrap()
                .put_once(&binding.port, bytes)
                .unwrap();
            binding.value = Artifact::from_bytes(&binding.port, bytes).unwrap();
            refs.push(reference);
        }
        let ctx = trame_jobs::SealedContext::new(&j, run.snapshot(&refs).unwrap(), &[]).unwrap();
        let parsed =
            trame_jobs::parse_job(&trame_jobs::frame(&compact::to_vec(&j).unwrap()).unwrap())
                .unwrap();
        assert!(trame_synthesis::proposal::prompt(&j, &ctx).is_err());
        let mut adapter = trame_synthesis::PromptBuilder::new(Never, 1);
        assert!(adapter.generate(&parsed, &ctx).is_err());
        assert_eq!(
            adapter.observations()[0].outcome.as_ref().unwrap_err().code,
            "proposal.semantics"
        );
    }
}
