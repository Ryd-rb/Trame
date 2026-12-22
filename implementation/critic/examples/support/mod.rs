use trame_jobs::{Artifact, Binding, Budget, Job, Parsed, Role, SealedContext};
use trame_platform::{Broker, Mode, Role as StoreRole, Run};
use trame_wire::compact::{self, value};

pub struct Development {
    pub job: Parsed<Job>,
    pub context: SealedContext,
    pub run: Run,
    _directory: tempfile::TempDir,
}
pub fn development(text: &str) -> Development {
    history(&[text], false)
}
pub fn history(texts: &[&str], question: bool) -> Development {
    let directory = tempfile::tempdir().unwrap();
    let broker = Broker::create(directory.path().join("development.sqlite"), [71; 32]).unwrap();
    let run = broker
        .reserve(
            "critic-development",
            "development",
            if question {
                Mode::Ordinary
            } else {
                Mode::Example
            },
            1,
        )
        .unwrap();
    let writer = if question {
        StoreRole::Intake
    } else {
        StoreRole::Example
    };
    let mut refs = vec![];
    for (i, text) in texts.iter().enumerate() {
        let name = if i + 1 == texts.len() {
            "objective".into()
        } else {
            format!("objective.{i}")
        };
        let raw=compact::to_vec(&value!({"format":"um.objective/1","id":format!("development-{i}"),"parent":if i==0{None}else{Some(format!("development-{}",i-1))},"origin":"example","text":text})).unwrap();
        run.workspace(writer, &[], &[&name])
            .unwrap()
            .put_once(&name, &raw)
            .unwrap();
        refs.push(Artifact::from_bytes(&name, &raw).unwrap());
    }
    let raw = compact::to_vec(&refs).unwrap();
    run.workspace(writer, &[], &["history"])
        .unwrap()
        .put_once("history", &raw)
        .unwrap();
    let semantics = include_bytes!("../../../../design/spec/02-um16.md");
    run.workspace(StoreRole::Coordinator, &[], &["semantics"])
        .unwrap()
        .put_once("semantics", semantics)
        .unwrap();
    let mut inputs = vec![];
    for port in ["objective", "history", "semantics"] {
        let r = run.binding(port).unwrap();
        inputs.push(Binding {
            port: port.into(),
            value: Artifact {
                name: r.name,
                bytes: r.bytes,
                sha256: r.sha256,
            },
        });
    }
    // Transport-only fixture. This does not claim signed intake authentication.
    let mut questions = vec![];
    if question {
        assert!(texts.len() > 1);
        let raw = b"!1 (question 'Which field? Retain the earlier 16-tick bound.')";
        run.workspace(StoreRole::Intake, &[], &["clarification.1"])
            .unwrap()
            .put_once("clarification.1", raw)
            .unwrap();
        questions.push(Artifact::from_bytes("clarification.1", raw).unwrap());
    }
    let job = Job {
        format: "trame.job/1".into(),
        run: "critic-development".into(),
        job: "critic-development-attempt".into(),
        role: Role::Critic,
        attempt: 1,
        profile: "um16".into(),
        policy: Artifact::from_bytes("policy", b"development-only").unwrap(),
        inputs,
        limit: Budget {
            input_tokens: 100000,
            output_tokens: 10000,
            tool_calls: 0,
            wall_ms: 10000,
            memory_mi_b: 256,
        },
    };
    let job = trame_jobs::parse_job(&trame_jobs::frame(&compact::to_vec(&job).unwrap()).unwrap())
        .unwrap();
    let store_refs = ["objective", "history", "semantics"]
        .iter()
        .map(|n| run.binding(n).unwrap())
        .chain(
            refs.iter()
                .filter(|r| r.name != "objective")
                .chain(&questions)
                .map(|r| trame_platform::Artifact {
                    name: r.name.clone(),
                    bytes: r.bytes,
                    sha256: r.sha256.clone(),
                }),
        )
        .collect::<Vec<_>>();
    let context =
        SealedContext::new(job.record(), run.snapshot(&store_refs).unwrap(), &questions).unwrap();
    Development {
        job,
        context,
        run,
        _directory: directory,
    }
}
pub fn profile() -> trame_critic::ModelProfile {
    trame_critic::ModelProfile {
        model: "externally-supplied-development-completion".into(),
        family: "record-actual-lineage-externally".into(),
        sampling: "external settings must be retained by supervisor".into(),
        prompt_revision: "critic-prompt-compact-1".into(),
    }
}
