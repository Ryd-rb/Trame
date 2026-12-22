//! Development-only temporary vault with intentionally public fake signers.
//! This test never receives operational trust roots or a real publishing grant.
#[path = "../../alignment/tests/support/mod.rs"]
mod support;
mod tools;
use std::path::PathBuf;
use support::*;
use trame_challenge_port::challenge;
use trame_jobs::{
    self as jobs, Budget, Job, ModelAdapter, Parsed, Policy, Receipt, Role, SealedContext,
    Supervisor,
};
use trame_release::{Build, Engines, plan_bytes, seal};
use trame_synthesis::search::{Plan, Search};
use trame_wire::Tools;

struct Synthetic;
impl Supervisor for Synthetic {
    fn run(
        &mut self,
        policy: &Policy,
        job: &Parsed<Job>,
        ctx: &SealedContext,
        worker: &mut dyn ModelAdapter,
    ) -> jobs::Result<Receipt> {
        assert_eq!(job.record().role, Role::Builder);
        let proposal = worker.generate(job, ctx)?;
        Ok(Receipt {
            model: policy.model.clone(),
            adapter: policy.adapter.clone(),
            complete: true,
            request_closed: true,
            reply_eof: true,
            exit_success: true,
            verification_reserved: true,
            proposal: Some(proposal),
            usage: Budget::default(),
        })
    }
}
fn helper(name: &str) -> Vec<u8> {
    let here = std::env::current_exe().unwrap();
    let target: PathBuf = here
        .ancestors()
        .nth(3)
        .unwrap()
        .join(format!("{name}-target"));
    std::fs::read(
        target
            .join("debug")
            .join(format!("trame-{name}{}", std::env::consts::EXE_SUFFIX)),
    )
    .unwrap()
}
fn install(f: &Fixture) -> (Tools, Policy) {
    for (name, data) in [
        ("model", b"development model".to_vec()),
        ("generator", b"development adapter".to_vec()),
        ("compiler", b"development compiler".to_vec()),
        ("runner", b"development runner".to_vec()),
        ("environment", b"development vault".to_vec()),
        ("test-plan", plan_bytes().unwrap()),
        ("checker", helper("inventory")),
        ("job.adversary", helper("adversary")),
    ] {
        put(&f.run, name, &data);
    }
    let pin = |n: &str| anchor(n, &f.run.read_verified(&f.run.binding(n).unwrap()).unwrap());
    let tools = Tools {
        compiler: pin("compiler"),
        generator: pin("generator"),
        runner: pin("runner"),
        checker: pin("checker"),
        environment: pin("environment"),
        policy: pin("policy"),
    };
    let jobs = Policy {
        run: f.run.id().into(),
        profile: "um16".into(),
        policy: pin("policy"),
        model: pin("model"),
        adapter: pin("generator"),
        verification: pin("test-plan"),
        per_job: Budget {
            wall_ms: 60000,
            memory_mi_b: 256,
            ..Budget::default()
        },
        total: Budget {
            wall_ms: 120000,
            memory_mi_b: 512,
            ..Budget::default()
        },
        max_attempts: 2,
        translation_rounds: 2,
        candidate_proposals: 2,
    };
    (tools, jobs)
}
#[test]
fn private_closure_requires_external_publication_authority() {
    let f = Fixture::new(TEXT);
    let checker = tools::inventory();
    static ADV: std::sync::OnceLock<(PathBuf, String)> = std::sync::OnceLock::new();
    let adversary = tools::installed("adversary", "adversary/checker", "job.adversary", &ADV);
    let (tools, jobs) = install(&f);
    f.ordinary();
    let agreement = f.decide().unwrap();
    use ring::signature::{Ed25519KeyPair, KeyPair};
    let intake = Ed25519KeyPair::from_seed_unchecked(&[12; 32]).unwrap();
    let registry = f.broker.resume("registry").unwrap();
    let id = anchor("id", f.frozen.current().id.as_bytes()).sha256;
    let snapshot = registry
        .snapshot(&[registry.binding(&format!("objective.{id}")).unwrap()])
        .unwrap();
    let roots = trame_release::ReviewRoots {
        intake_actor: "synthetic-human",
        intake_key: intake.public_key().as_ref().try_into().unwrap(),
        registry: &snapshot,
        meaning: &f.authority,
    };
    let engines = Engines {
        roots: &roots,
        inventory: &checker,
        adversary: &adversary,
        scratch: f.dir.path(),
        tools: &tools,
        jobs: &jobs,
    };
    use trame_package::invocation::Selection;
    use trame_release::commands::{Input, Request};
    let invocation = Invocation::Build {
        objective: "objective.trc".into(),
        source: None,
        selection: Selection::Um16,
        out: "candidate".into(),
    };
    let request = || Request {
        objective: Input {
            path: std::path::Path::new("objective.trc"),
            data: f.frozen.raw(),
        },
        source: None,
        destination: std::path::Path::new("candidate"),
        context: Build {
            run: &f.run,
            agreement: &agreement,
            frozen: &f.frozen,
            engines: &engines,
        },
        plan: Plan::autonomous(false),
    };
    let mut other = invocation.clone();
    if let Invocation::Build { source, .. } = &mut other {
        *source = Some("unapproved.trame".into())
    }
    assert!(
        request()
            .propose(&other, &f.broker, &mut Synthetic, None)
            .is_err()
    );
    assert!(f.run.binding("attempt.jobs.1").is_err());
    let p = request()
        .propose(&invocation, &f.broker, &mut Synthetic, None)
        .unwrap();
    let (selected, _) = Search::open(&f.run, &agreement, jobs.clone(), Plan::autonomous(false))
        .unwrap()
        .replay()
        .unwrap();
    let proof = challenge(&adversary, &agreement, &selected).unwrap();
    assert_eq!(p.private_binary(), selected.binary());
    assert_eq!(p.run(), f.run.id());
    assert_eq!(p.mode(), trame_package::Mode::Ordinary);
    let checked = seal(p, None, f.run.destination(), f.run.epoch(), &engines).unwrap();
    let closure = checked.closure();
    assert_eq!(closure.get("challenger-reply").unwrap(), proof.raw());
    assert_eq!(closure.get("binary").unwrap(), selected.binary());
    assert_eq!(closure.get("model").unwrap(), trame_encode::MODEL_BYTES);
    for stage in ["source", "preopt", "postopt", "target", "binary"] {
        assert_eq!(
            closure.get(&format!("{stage}-stream")).unwrap(),
            selected.stream()
        );
    }
    assert!(f.broker.installed(f.run.destination()).unwrap().is_none());
    use trame_approval::Domain;
    use trame_release::publication::{Gate, commit, inspect, prepare};
    let (authorities, log) = approvals(checked.subject());
    let head = &checked.subject().head;
    let auth = Gate {
        authorities: &authorities,
        scope: Domain::Development,
        current: Some(head),
        approvals: Some(&log),
    };
    let missing = Gate {
        approvals: None,
        ..auth
    };
    assert!(prepare(&f.run, &checked, &missing).is_err());
    let mut stale = head.clone();
    stale.epoch += 1;
    let changed = Gate {
        current: Some(&stale),
        ..auth
    };
    assert!(prepare(&f.run, &checked, &changed).is_err());
    let operational = Gate {
        scope: Domain::Operational,
        ..auth
    };
    assert!(prepare(&f.run, &checked, &operational).is_err());
    assert!(f.run.binding("manifest").is_err());
    let ticket = prepare(&f.run, &checked, &auth).unwrap();
    let resumed = f.run.publisher().unwrap().prepared().unwrap();
    assert_eq!(resumed, ticket);
    assert!(f.broker.installed(f.run.destination()).unwrap().is_none());
    assert!(commit(&f.run, &ticket, &missing, &engines).is_err());
    assert!(commit(&f.run, &ticket, &changed, &engines).is_err());
    assert!(f.broker.installed(f.run.destination()).unwrap().is_none());
    let mut other = ticket.clone();
    other.seal[0] ^= 1;
    assert!(commit(&f.run, &other, &auth, &engines).is_err());
    assert_eq!(
        commit(&f.run, &resumed, &auth, &engines).unwrap(),
        *closure.reference()
    );
    assert_eq!(
        commit(&f.run, &ticket, &auth, &engines).unwrap(),
        *closure.reference()
    );
    assert!(commit(&f.run, &ticket, &missing, &engines).is_err());
    let installed = f.broker.installed(f.run.destination()).unwrap().unwrap();
    let copy = inspect(&installed, &auth, &engines).unwrap();
    assert_eq!(copy.raw(), closure.raw());
    let dir = f.dir.path().join("export");
    copy.stage_private(&dir).unwrap();
    let offline =
        trame_package::Closure::from_directory(&dir, &trame_release::schema::Um16).unwrap();
    assert!(copy.stage_private(&dir).is_err());
    assert!(missing.run(&offline, &engines, 7).is_err());
    let mut other_tools = tools.clone();
    other_tools.compiler = anchor("compiler", b"replacement");
    let other_engines = Engines {
        tools: &other_tools,
        ..engines
    };
    assert!(auth.replay(&offline, &other_engines).is_err());
    let path = dir.join("objects").join(&checked.subject().subject.sha256);
    let mut broken = selected.binary().to_vec();
    broken[5] ^= 1;
    std::fs::write(&path, broken).unwrap();
    assert!(trame_package::Closure::from_directory(&dir, &trame_release::schema::Um16).is_err());
    use trame_package::{
        invocation::Invocation,
        result::{Command as Kind, Outcome, Value},
    };
    use trame_release::commands::Reader;
    let reader = Reader {
        label: &dir,
        package: &offline,
        engines: &engines,
        gate: &auth,
    };
    let op = Invocation::Replay {
        package: dir.clone(),
    };
    let result = reader.execute(&op).unwrap();
    assert_eq!(
        result.value(),
        Some(&Value::Artifact(checked.subject().verdict.clone()))
    );
    let (rc, raw) = trame_release::client::serve(
        vec!["run".into(), dir.clone().into_os_string(), "65535".into()],
        b"!1 (format trame.invoke/1 nonce run-2)",
        |op| reader.execute(op),
    )
    .unwrap();
    assert_eq!(rc, 0);
    let response = trame_wire::parse_attachment(&raw).unwrap();
    assert_eq!(response["nonce"].as_str(), Some("run-2"));
    let result = Outcome::parse(
        Kind::Run,
        &trame_wire::compact::to_vec(&response["outcome"]).unwrap(),
    )
    .unwrap();
    let Some(Value::Observation(actual)) = result.value() else {
        panic!("missing observation")
    };
    assert_eq!(actual.result, [65535, 0, 65535]);
    assert!(actual.ticks > 0 && actual.ticks <= 16);
    let (explained, report) = reader
        .explain(&Invocation::Explain {
            run: f.run.id().into(),
        })
        .unwrap();
    assert_eq!(
        explained.value(),
        Some(&Value::Artifact(anchor("report", &report)))
    );
    assert!(
        reader
            .explain(&Invocation::Explain {
                run: "unrelated".into()
            })
            .is_err()
    );
    assert!(
        f.broker
            .reserve(
                "replacement",
                f.run.destination(),
                trame_platform::Mode::Ordinary,
                1
            )
            .is_err()
    );
    f.run.cancel().unwrap();
    assert!(f.broker.installed(f.run.destination()).unwrap().is_none());
    assert!(commit(&f.run, &ticket, &auth, &engines).is_err());
}

fn approvals(subject: &trame_approval::Subject) -> (trame_approval::Installed, Vec<u8>) {
    use ring::signature::{Ed25519KeyPair, KeyPair};
    use trame_approval::{
        Approvals, Configuration, Domain, Installed, Principal, Role as R, Signature,
    };
    use trame_wire::compact::to_vec;
    let roles = [
        R::Intake,
        R::Meaning,
        R::Challenger,
        R::Checker,
        R::Replay,
        R::Publisher,
        R::Scorer,
    ];
    let actor = |i: usize| format!("synthetic-review-{i}");
    let key = |i: usize| Ed25519KeyPair::from_seed_unchecked(&[i as u8 + 70; 32]).unwrap();
    let config = Configuration {
        format: "trame.authorities/1".into(),
        domain: Domain::Development,
        workers: vec!["author".into(), "critic".into(), "builder".into()],
        principals: roles
            .iter()
            .enumerate()
            .map(|(i, &role)| Principal {
                actor: actor(i),
                role,
                public: key(i).public_key().as_ref().try_into().unwrap(),
            })
            .collect(),
    };
    let raw = to_vec(&config).unwrap();
    let authorities =
        Installed::new(Domain::Development, &anchor("authorities", &raw), &raw).unwrap();
    let signatures = roles
        .into_iter()
        .enumerate()
        .filter(|&(_, r)| r != R::Scorer || subject.head.mode == trame_package::Mode::Trial)
        .map(|(i, role)| Signature {
            actor: actor(i),
            role,
            signature: key(i)
                .sign(&authorities.message(role, subject).unwrap())
                .as_ref()
                .to_vec(),
        })
        .collect();
    let log = Approvals {
        format: "trame.approvals/1".into(),
        subject: subject.clone(),
        signatures,
    };
    (authorities, to_vec(&log).unwrap())
}
