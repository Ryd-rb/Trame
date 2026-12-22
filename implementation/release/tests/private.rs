//! Development-only temporary vault with intentionally public fake signers.
//! This test never receives operational trust roots or a real publishing grant.
#[path = "../../alignment/tests/support/mod.rs"]
#[allow(dead_code)]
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
        assert!(matches!(
            job.record().role,
            Role::Builder | Role::Author | Role::Critic
        ));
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
            input_tokens: 4096,
            output_tokens: 2048,
            wall_ms: 60000,
            memory_mi_b: 256,
            ..Budget::default()
        },
        total: Budget {
            input_tokens: 16384,
            output_tokens: 8192,
            wall_ms: 240000,
            memory_mi_b: 1024,
            ..Budget::default()
        },
        max_attempts: 4,
        translation_rounds: 2,
        candidate_proposals: 2,
    };
    (tools, jobs)
}

fn readings(f: &Fixture, jobs: &Policy) {
    use trame_release::formalize::{Formalization, Reading};
    use trame_wire::compact::{to_vec, value};
    let session = Formalization {
        broker: &f.broker,
        run: &f.run,
        frozen: &f.frozen,
        authority: &f.authority,
        policy: jobs,
        record_fields: &[],
    };
    assert!(session.check_charges().is_err());
    for (actor, role, outputs) in [
        (
            Reading::Author(&f.report.author_model),
            Role::Author,
            value!(["k", 0, "k"]),
        ),
        (
            Reading::Critic(&f.report.critic_model),
            Role::Critic,
            value!([["add", "k", 0], 0, "k"]),
        ),
    ] {
        let answer = to_vec(&f.answer(role, outputs, 16)).unwrap();
        let state = session
            .dispatch(actor, &mut Synthetic, |prompt| {
                assert!(!prompt.is_empty());
                Ok(answer.clone())
            })
            .unwrap();
        assert_eq!(state, jobs::State::Proposed);
        assert_eq!(session.check_charges().is_ok(), role == Role::Critic);
        assert!(
            session
                .dispatch(actor, &mut Synthetic, |_| panic!("duplicate dispatch"))
                .is_err()
        );
    }
}
// The only trial controls in this file are fabricated inside the test vault.
// The scorer fixture has no access to any evaluator-owned answer data.
fn as_trial(f: &mut Fixture) {
    use ring::signature::{Ed25519KeyPair, KeyPair};
    use trame_intake::{Authority, Change, document};
    let human = Ed25519KeyPair::from_seed_unchecked(&[12; 32]).unwrap();
    let service = Authority::new(
        "synthetic-human",
        human.public_key().as_ref().try_into().unwrap(),
        f.broker.resume("registry").unwrap(),
    )
    .unwrap();
    let run = f
        .broker
        .reserve("trial-run", "trial-output", trame_platform::Mode::Trial, 1)
        .unwrap();
    let offered = service
        .propose(
            &run,
            &document("synthetic-control", None, TEXT).unwrap(),
            Change::Root,
        )
        .unwrap();
    let signature = human.sign(&offered.message().unwrap());
    f.frozen = service.accept(offered, signature.as_ref()).unwrap();
    for (name, data) in [
        ("policy", POLICY),
        ("semantics", SEMANTICS),
        ("constraints", b"!1 []"),
        ("regressions", b"!1 []"),
    ] {
        put(&run, name, data);
    }
    f.run = run;
}

fn trial_control(f: &Fixture, p: &trame_release::Proposal, agree: bool) {
    use trame_approval::{Control, Trial};
    let private = tempfile::tempdir().unwrap();
    let receipt = private.path().join("evaluator.trc");
    let result = trame_release::score(
        &f.run,
        p,
        |caps| {
            for port in [
                "source",
                "author-reply",
                "job.policy",
                "trial",
                "contract",
                "alignment",
            ] {
                assert!(caps.get(port).is_err());
            }
            assert_eq!(caps.references().count(), 11);
            assert_eq!(caps.get("binary").unwrap(), p.private_binary());
            assert_eq!(caps.get("objective").unwrap(), f.frozen.raw());
            p.request().verify(caps.get("request").unwrap()).unwrap();
            p.verdict().verify(caps.get("verdict").unwrap()).unwrap();
            for name in ["source", "preopt", "postopt", "target", "binary"] {
                assert!(!caps.get(&format!("{name}-stream")).unwrap().is_empty());
            }
            let control = |status: &str| Control {
                commitment: anchor("control", status.as_bytes()).sha256,
                disposition: status.into(),
                synthesized: false,
                published: false,
            };
            Ok(Trial {
                format: "trame.trial/1".into(),
                run: p.run().into(),
                request: p.request().clone(),
                verdict: p.verdict().clone(),
                subject: p.subject().clone(),
                isolated: true,
                inputs: 65536,
                agreed: agree,
                score_commitment: anchor("score", b"synthetic development only").sha256,
                ambiguity: control("ask_human"),
                contradiction: control("stop"),
            })
        },
        |raw| {
            use std::io::Write;
            let mut file = std::fs::File::create_new(&receipt)?;
            file.write_all(raw)?;
            file.sync_all()?;
            Ok(())
        },
    );
    assert_eq!(result.is_ok(), agree);
    if !agree {
        assert!(matches!(
            result,
            Err(trame_release::Error::Invalid("private trial rejected"))
        ));
    }
    let saved: Trial = trame_package::closed(&std::fs::read(&receipt).unwrap()).unwrap();
    assert_eq!(saved.agreed, agree);
    assert_eq!(saved.request, *p.request());
    assert!(
        trame_release::score(
            &f.run,
            p,
            |_| panic!("scorer called twice"),
            |_| panic!("overwriting score")
        )
        .is_err()
    );
    assert!(f.broker.installed(f.run.destination()).unwrap().is_none());
    if !agree {
        assert!(f.run.binding("trial").is_err());
        assert!(
            f.run
                .workspace(trame_platform::Role::Coordinator, &[], &["job.new"])
                .and_then(|w| w.put_once("job.new", b"!1 +"))
                .is_err()
        );
    }
}

#[test]
fn disagreed_trial_closes_without_repair() {
    exercise(Case::Trial(false))
}
#[test]
fn agreed_trial_still_needs_all_authorities() {
    exercise(Case::Trial(true))
}

#[test]
fn private_closure_requires_external_publication_authority() {
    exercise(Case::Private)
}

#[test]
fn malformed_last_candidate_preserves_open_goal_and_budget_on_restart() {
    exercise(Case::Exhausted)
}
enum Case {
    Private,
    Trial(bool),
    Exhausted,
}
fn exercise(case: Case) {
    let trial = if let Case::Trial(agree) = case {
        Some(agree)
    } else {
        None
    };
    let mut f = Fixture::new(TEXT);
    if trial.is_some() {
        as_trial(&mut f);
    }
    let checker = tools::inventory();
    static ADV: std::sync::OnceLock<(PathBuf, String)> = std::sync::OnceLock::new();
    let adversary = tools::installed("adversary", "adversary/checker", "job.adversary", &ADV);
    let (tools, mut jobs) = install(&f);
    if matches!(case, Case::Exhausted) {
        jobs.max_attempts = 3;
        jobs.candidate_proposals = 1;
    }
    if matches!(case, Case::Private) {
        // A physically present, formally agreed transcript cannot replace
        // two supervised reservations, even in a development vault.
        let free = Fixture::new(TEXT);
        free.ordinary();
        free.decide().unwrap();
        let check = trame_release::formalize::Formalization {
            run: &free.run,
            frozen: &free.frozen,
            authority: &free.authority,
            broker: &free.broker,
            policy: &jobs,
            record_fields: &[],
        };
        assert!(check.check_charges().is_err());
    }
    readings(&f, &jobs);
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
        out: f.run.destination().into(),
    };
    let request = || Request {
        objective: Input {
            path: std::path::Path::new("objective.trc"),
            data: f.frozen.raw(),
        },
        source: None,
        destination: std::path::Path::new(f.run.destination()),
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
    assert!(f.run.binding("attempt.jobs.2").is_ok());
    assert!(f.run.binding("attempt.jobs.3").is_err());
    if matches!(case, Case::Exhausted) {
        struct BreakLast(bool);
        impl Supervisor for BreakLast {
            fn run(
                &mut self,
                policy: &Policy,
                job: &Parsed<Job>,
                ctx: &SealedContext,
                worker: &mut dyn ModelAdapter,
            ) -> jobs::Result<Receipt> {
                assert_eq!(job.record().role, Role::Builder);
                assert!(!self.0, "duplicate provider call");
                self.0 = true;
                let mut receipt = Synthetic.run(policy, job, ctx, worker)?;
                receipt
                    .proposal
                    .as_mut()
                    .unwrap()
                    .reply_frame
                    .pop()
                    .unwrap();
                Ok(receipt)
            }
        }
        let mut supervisor = BreakLast(false);
        let before = agreement.contract().raw_bytes().to_vec();
        let err = request().propose(&invocation, &f.broker, &mut supervisor, None);
        let Err(trame_release::Error::Unresolved(detail)) = err else {
            panic!("no unresolved diagnosis")
        };
        assert!(supervisor.0);
        assert!(detail.contains("prove all UM16 results, effects and coverage"));
        let read = |run: &trame_platform::Run, slot: &str| {
            run.read_verified(&run.binding(slot).unwrap()).unwrap()
        };
        let charge = read(&f.run, "attempt.jobs.3");
        let attempted = read(&f.run, "attempt.builder.1");
        let raw = read(&f.run, "job.result.3");
        let goal = read(&f.run, "job.unresolved");
        let record: trame_wire::compact::Value = trame_wire::compact::from_slice(&goal).unwrap();
        assert_eq!(record["goal"].as_str(), Some(detail));
        assert_eq!(record["status"].as_str(), Some("unresolved"));
        assert_eq!(
            record["contract"],
            trame_wire::compact::to_value(anchor("contract", &before)).unwrap()
        );
        let broker =
            trame_platform::Broker::open(f.dir.path().join("service.db"), [67; 32]).unwrap();
        let run = broker.resume(f.run.id()).unwrap();
        let mut retry = request();
        retry.context.run = &run;
        assert!(
            matches!(retry.propose(&invocation,&broker,&mut supervisor,None),Err(trame_release::Error::Unresolved(x)) if x == detail)
        );
        let mut raised = jobs.clone();
        raised.max_attempts = 4;
        raised.candidate_proposals = 2;
        assert!(Search::open(&run, &agreement, raised, Plan::autonomous(false)).is_err());
        assert_eq!(read(&run, "contract"), before);
        for (slot, expected) in [
            ("attempt.jobs.3", charge),
            ("attempt.builder.1", attempted),
            ("job.result.3", raw),
            ("job.unresolved", goal),
        ] {
            assert_eq!(read(&run, slot), expected);
        }
        for slot in [
            "attempt.jobs.4",
            "job.builder.selection",
            "source",
            "stop",
            "binary",
            "manifest",
        ] {
            assert!(
                matches!(run.binding(slot), Err(trame_platform::Error::Missing)),
                "{slot}"
            )
        }
        assert!(broker.installed(run.destination()).unwrap().is_none());
        return;
    }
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
    if let Some(agree) = trial {
        assert_eq!(p.mode(), trame_package::Mode::Trial);
        trial_control(&f, &p, agree);
        assert!(
            request()
                .propose(&invocation, &f.broker, &mut Synthetic, None)
                .is_err()
        );
        if !agree {
            assert!(seal(p, &f.run, &engines).is_err());
            assert!(trame_release::resume_trial(request().context).is_err());
            return;
        }
    } else {
        assert_eq!(p.mode(), trame_package::Mode::Ordinary);
        assert!(
            trame_release::score(
                &f.run,
                &p,
                |_| panic!("ordinary scorer call"),
                |_| panic!("ordinary score")
            )
            .is_err()
        );
    }
    let checked = seal(p, &f.run, &engines).unwrap();
    let closure = checked.closure();
    if trial.is_some() {
        let recovered = trame_release::resume_trial(request().context).unwrap();
        assert_eq!(recovered.closure().raw(), closure.raw());
    }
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
    // A changed private object cannot re-enter admission under a valid
    // old manifest, even after checking the original for all inputs.
    let mut altered: std::collections::BTreeMap<_, _> = closure
        .values()
        .map(|(hash, raw)| (hash.to_owned(), raw.to_vec()))
        .collect();
    altered.get_mut(&closure.manifest().subject.sha256).unwrap()[5] ^= 1;
    assert!(
        trame_package::Closure::check(
            closure.raw().to_vec(),
            altered,
            &trame_release::schema::Um16
        )
        .is_err()
    );
    let example = f
        .broker
        .reserve("example", "example", trame_platform::Mode::Example, 1)
        .unwrap();
    assert!(example.publisher().is_err());
    assert!(prepare(&example, &checked, &auth).is_err());
    assert!(f.broker.installed("example").unwrap().is_none());
    assert!(f.broker.installed(f.run.destination()).unwrap().is_none());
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
    let mut conflicting = ticket.clone();
    conflicting.manifest = trame_platform::Artifact::of("manifest", b"different manifest").unwrap();
    assert!(commit(&f.run, &conflicting, &auth, &engines).is_err());
    let installed = f.broker.installed(f.run.destination()).unwrap().unwrap();
    assert_eq!(installed.ticket, ticket);
    let copy = inspect(&installed, &auth, &engines).unwrap();
    assert_eq!(copy.raw(), closure.raw());
    if trial.is_some() {
        assert_eq!(
            copy.get("trial").unwrap(),
            f.run
                .read_verified(&f.run.binding("trial").unwrap())
                .unwrap()
        );
        f.run.cancel().unwrap();
        assert!(f.broker.installed(f.run.destination()).unwrap().is_none());
        return;
    }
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
    let mut wrong_key = roots.intake_key;
    wrong_key[0] ^= 1;
    let empty_registry = registry.snapshot(&[]).unwrap();
    let stale_meaning = trame_alignment::Authority::new(
        "reviewer",
        roots.intake_key,
        anchor("policy", POLICY),
        anchor("semantics", SEMANTICS),
        support::installed(),
    )
    .unwrap();
    for substituted in [
        trame_release::ReviewRoots {
            intake_key: wrong_key,
            ..roots
        },
        trame_release::ReviewRoots {
            registry: &empty_registry,
            ..roots
        },
        trame_release::ReviewRoots {
            meaning: &stale_meaning,
            ..roots
        },
    ] {
        let changed = Engines {
            roots: &substituted,
            ..engines
        };
        assert!(auth.replay(&offline, &changed).is_err());
    }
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
