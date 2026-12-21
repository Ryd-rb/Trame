//! Synthetic supervisor observations exercise accounting, not OS supervision.
use serde_json::json;
use trame_jobs::*;
use trame_platform::{Broker, Mode, Role as StoreRole};
use trame_synthesis::PromptBuilder;
fn art(name: &str, bytes: &[u8]) -> Artifact {
    Artifact::from_bytes(name, bytes).unwrap()
}
struct Provider {
    call: usize,
    malformed_first: bool,
}
impl ModelAdapter for Provider {
    fn generate(&mut self, job: &Parsed<Job>, _: &SealedContext) -> Result<Proposal> {
        self.call += 1;
        if self.malformed_first && self.call == 1 {
            return Ok(Proposal {
                reply_frame: vec![0, 0, 0, 0],
                artifacts: vec![],
            });
        }
        let program = serde_json::to_vec(
            &json!({"format":"um.program/1","profile":"UM16","code":[["ret",0,15,15]]}),
        )
        .unwrap();
        let artifacts = vec![
            Output {
                port: "program".into(),
                bytes: program,
            },
            Output {
                port: "derivations".into(),
                bytes: b"[]".to_vec(),
            },
            Output {
                port: "tests".into(),
                bytes: b"[]".to_vec(),
            },
        ];
        let j = job.record();
        let outputs = artifacts
            .iter()
            .map(|o| Binding {
                port: o.port.clone(),
                value: art(output_name(Role::Builder, &o.port).unwrap(), &o.bytes),
            })
            .collect();
        let reply = Reply {
            format: "trame.reply/1".into(),
            run: j.run.clone(),
            job: j.job.clone(),
            attempt: j.attempt,
            state: State::Proposed,
            outputs,
            diagnostics: vec![],
        };
        Ok(Proposal {
            reply_frame: frame(&serde_json::to_vec(&reply).unwrap())?,
            artifacts,
        })
    }
}
struct SyntheticSupervisor;
impl Supervisor for SyntheticSupervisor {
    fn run(
        &mut self,
        policy: &Policy,
        job: &Parsed<Job>,
        context: &SealedContext,
        adapter: &mut dyn ModelAdapter,
    ) -> Result<Receipt> {
        Ok(Receipt {
            model: policy.model.clone(),
            adapter: policy.adapter.clone(),
            usage: Budget::default(),
            complete: true,
            request_closed: true,
            reply_eof: true,
            exit_success: true,
            verification_reserved: true,
            proposal: Some(adapter.generate(job, context)?),
        })
    }
}
#[test]
fn real_jobs_charge_malformed_then_verified_alternative_and_survive_restart() {
    let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../..")
        .canonicalize()
        .unwrap();
    let path = repo
        .join(".trame-build/direct-01/adapter-tests")
        .join(format!(
            "{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
    std::fs::create_dir_all(&path).unwrap();
    let broker = Broker::create(path.join("test.db"), [41; 32]).unwrap();
    let run = broker
        .reserve("synthetic", "private", Mode::Ordinary, 1)
        .unwrap();
    let put = |role, name, bytes: &[u8]| {
        let stored = run
            .workspace(role, &[], &[name])
            .unwrap()
            .put_once(name, bytes)
            .unwrap();
        Artifact {
            name: stored.name,
            bytes: stored.bytes,
            sha256: stored.sha256,
        }
    };
    let policy_ref = put(StoreRole::Coordinator, "policy", b"synthetic finite policy");
    let raw=serde_json::to_vec(&json!({"format":"um.contract/1","profile":"UM16","revision":1,"objective":"synthetic","input":"u16","outputs":["k",0,0],"maxTicks":64,"effects":[]})).unwrap();
    let refs = [
        put(StoreRole::Alignment, "contract", &raw),
        put(
            StoreRole::Coordinator,
            "semantics",
            include_bytes!("../../../../../../design/spec/02-um16.md"),
        ),
        put(StoreRole::Coordinator, "constraints", b"[]"),
        put(StoreRole::Coordinator, "regressions", b"[]"),
    ];
    let per_job = Budget {
        wall_ms: 30000,
        memory_mi_b: 64,
        ..Budget::default()
    };
    let policy = Policy {
        run: "synthetic".into(),
        profile: "um16".into(),
        policy: policy_ref.clone(),
        model: art("model", b"synthetic"),
        adapter: art("generator", b"provider-neutral"),
        verification: art("test-plan", b"exhaustive"),
        per_job,
        total: Budget {
            wall_ms: 60000,
            memory_mi_b: 128,
            ..Budget::default()
        },
        max_attempts: 2,
        translation_rounds: 2,
        candidate_proposals: 2,
    };
    let mut adapter = PromptBuilder::new(
        Provider {
            call: 0,
            malformed_first: true,
        },
        2,
    );
    for attempt in 1..=3 {
        // Reopening reconstructs durable allocations; local adapter counters do not authorize a retry.
        let coordinator = Coordinator::open(run.clone(), policy.clone()).unwrap();
        let name = format!("builder-{attempt}");
        let job = Job {
            format: "trame.job/1".into(),
            run: "synthetic".into(),
            job: name.clone(),
            role: Role::Builder,
            attempt,
            profile: "um16".into(),
            policy: policy_ref.clone(),
            inputs: Role::Builder
                .inputs()
                .iter()
                .zip(&refs)
                .map(|(port, value)| Binding {
                    port: (*port).into(),
                    value: value.clone(),
                })
                .collect(),
            limit: per_job,
        };
        let framed = frame(&serde_json::to_vec(&job).unwrap()).unwrap();
        let parsed = parse_job(&framed).unwrap();
        let store_refs = refs
            .iter()
            .map(|a| trame_platform::Artifact {
                name: a.name.clone(),
                bytes: a.bytes,
                sha256: a.sha256.clone(),
            })
            .collect::<Vec<_>>();
        let context = SealedContext::new(&job, run.snapshot(&store_refs).unwrap(), &[]).unwrap();
        let output = broker.reserve(&name, &name, Mode::Ordinary, 1).unwrap();
        let answer = coordinator.dispatch(
            &parsed,
            &context,
            &output,
            &mut SyntheticSupervisor,
            &mut adapter,
        );
        if attempt == 1 {
            assert!(answer.is_err());
            assert!(adapter.observations()[0].outcome.is_err());
        } else if attempt == 2 {
            assert!(answer.is_ok());
            assert!(adapter.observations()[1].outcome.is_ok());
        } else {
            assert!(matches!(answer, Err(Error::Budget)));
            assert_eq!(adapter.observations().len(), 2);
        }
    }
    assert!(run.binding("attempt.jobs.1").is_ok());
    assert!(run.binding("attempt.jobs.2").is_ok());
}
