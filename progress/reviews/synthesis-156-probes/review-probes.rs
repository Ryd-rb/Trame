//! Synthetic service identities and receipts. These tests use no live provider,
//! trial store, training examples, public answer files or publishing key.
#[path = "../../alignment/tests/support/mod.rs"]
mod support;
use support::*;
use trame_alignment::Agreement;
use trame_intake::Stop;
use trame_jobs::{
    self as jobs, Budget, Job, ModelAdapter, Parsed, Policy, Receipt, Role, SealedContext,
    Supervisor,
};
use trame_platform::Broker;
use trame_synthesis::proposal::{Method, Provider};
use trame_synthesis::search::{Error, Outcome, Plan, Search, Step};
use trame_wire::compact::{self, Value, value};

#[derive(Default)]
struct Synthetic {
    calls: usize,
    no_reserve: bool,
}
impl Supervisor for Synthetic {
    fn run(
        &mut self,
        policy: &Policy,
        job: &Parsed<Job>,
        ctx: &SealedContext,
        worker: &mut dyn ModelAdapter,
    ) -> jobs::Result<Receipt> {
        self.calls += 1;
        assert_eq!(job.record().role, Role::Builder);
        for blocked in [
            "objective",
            "history",
            "independent",
            "answers",
            "approval",
            "challenge-results",
            "score",
            "alignment",
        ] {
            assert!(ctx.input(blocked).is_none());
        }
        let proposal = worker.generate(job, ctx)?;
        Ok(Receipt {
            model: policy.model.clone(),
            adapter: policy.adapter.clone(),
            complete: true,
            request_closed: true,
            reply_eof: true,
            exit_success: true,
            verification_reserved: !self.no_reserve,
            proposal: Some(proposal),
            usage: Budget::default(),
        })
    }
}
fn policy(f: &Fixture, count: u32) -> Policy {
    for (name, data) in [
        ("model", "synthetic"),
        ("generator", "compiler and synthetic provider"),
        (
            "test-plan",
            "all inputs, stages, edges and approved verification",
        ),
    ] {
        put(&f.run, name, data.as_bytes());
    }
    let reference = |n: &str| anchor(n, &f.run.read_verified(&f.run.binding(n).unwrap()).unwrap());
    Policy {
        run: f.run.id().into(),
        profile: "um16".into(),
        policy: reference("policy"),
        model: reference("model"),
        adapter: reference("generator"),
        verification: reference("test-plan"),
        per_job: Budget {
            input_tokens: 12000,
            output_tokens: 2400,
            tool_calls: 0,
            wall_ms: 60000,
            memory_mi_b: 256,
        },
        total: Budget {
            input_tokens: 12000 * count,
            output_tokens: 2400 * count,
            tool_calls: 0,
            wall_ms: 60000 * count,
            memory_mi_b: 256 * count,
        },
        max_attempts: count,
        translation_rounds: 2,
        candidate_proposals: count,
    }
}
fn ordinary(count: u32) -> (Fixture, Agreement, Policy) {
    let f = Fixture::new(TEXT);
    f.ordinary();
    let agreement = f.decide().unwrap();
    let policy = policy(&f, count);
    (f, agreement, policy)
}
fn wide(count: u32) -> (Fixture, Agreement, Policy) {
    let f = Fixture::new(
        "For each u16 k, if k + 1 is less than 2 return (91,0,0), otherwise return (17,0,0) within 16 logical ticks.",
    );
    let p = value!(["lt", ["add", "k", 1], 2]);
    let outputs = value!([["if", p, 91, 17], ["if", p, 0, 0], ["if", p, 0, 0]]);
    let second = value!([["if", ["eq", "k", 0], 91, 17], 0, 0]);
    f.responses(
        f.answer(Role::Author, outputs, 16),
        f.answer(Role::Critic, second, 16),
    );
    let a = f.decide().unwrap();
    let p = policy(&f, count);
    (f, a, p)
}
fn private<'a>(s: Step<'a>) -> Box<trame_synthesis::search::Ready<'a>> {
    match s {
        Step::Ready(r) => r,
        Step::Failed(a) => panic!("unexpected failure {a:?}"),
    }
}
fn failed(s: Step<'_>) -> Box<trame_synthesis::search::Attempt> {
    match s {
        Step::Failed(a) => a,
        _ => panic!("unexpected proposal"),
    }
}
fn raw(f: &Fixture, name: &str) -> Vec<u8> {
    f.run.read_verified(&f.run.binding(name).unwrap()).unwrap()
}

#[test]
fn signed_agreement_drives_exact_selection_and_restart_replay() {
    let (f, agreement, p) = ordinary(3);
    let search = Search::open(&f.run, &agreement, p.clone(), Plan::autonomous(false)).unwrap();
    let mut supervisor = Synthetic::default();
    let ready = private(search.step(&f.broker, &mut supervisor, None, None).unwrap());
    assert_eq!(ready.attempt().method, Method::Direct);
    assert_eq!(ready.candidate().coverage().inputs, 65536);
    assert!(f.run.binding("source").is_err());
    let selected = ready.select().unwrap();
    assert_eq!(raw(&f, "source"), selected.source());
    assert_eq!(raw(&f, "contract"), agreement.contract().raw_bytes());
    assert!(f.run.binding("verdict").is_err());
    assert!(f.run.binding("binary").is_err());
    let broker = Broker::open(f.dir.path().join("service.db"), [67; 32]).unwrap();
    let run = broker.resume("test-run").unwrap();
    let resumed = Search::open(&run, &agreement, p, Plan::autonomous(false)).unwrap();
    let (replayed, attempt) = resumed.replay().unwrap();
    assert_eq!(attempt.attempt, 1);
    assert_eq!(replayed.stream(), selected.stream());
    assert_eq!(replayed.binary(), selected.binary());
    assert!(resumed.step(&broker, &mut supervisor, None, None).is_err());
    assert_eq!(supervisor.calls, 1);
    Stop::unresolved(f.frozen.reference().clone(), "Review discrepancy.")
        .unwrap()
        .save(&run)
        .unwrap();
    assert!(resumed.replay().is_err());
}

#[test]
fn a71_new_charged_proposal_replays_ordinary_counterexample_and_entire_domain() {
    let (f, agreement, p) = wide(2);
    let search = Search::open(&f.run, &agreement, p, Plan::autonomous(false)).unwrap();
    let mut supervisor = Synthetic::default();
    let first = failed(search.step(&f.broker, &mut supervisor, None, None).unwrap());
    assert_eq!(first.outcome, Outcome::Retry);
    assert_eq!(first.method, Method::Direct);
    assert_eq!(first.input, Some(65535));
    assert_eq!(first.expected, Some([17, 0, 0]));
    assert_eq!(first.observed, Some([91, 0, 0]));
    assert!(f.run.binding("source").is_err());
    let second = private(search.step(&f.broker, &mut supervisor, None, None).unwrap());
    assert_eq!(second.attempt().method, Method::Partition);
    assert_eq!(second.attempt().contract, first.contract);
    assert_ne!(second.attempt().job, first.job);
    assert_ne!(second.attempt().source, first.source);
    let selected = second.select().unwrap();
    let vm = trame_vm::Program::from_image(selected.binary()).unwrap();
    assert_eq!(vm.run(65535).result, [17, 0, 0]);
    assert_eq!(vm.run(0).result, [91, 0, 0]);
    assert_eq!(selected.coverage().inputs, 65536);
    assert_eq!(search.replay().unwrap().1.method, Method::Partition);
    assert!(f.run.binding("attempt.jobs.2").is_ok());
    assert_eq!(supervisor.calls, 2);
}
struct SyntheticProvider {
    answer: Vec<u8>,
    calls: u32,
}
impl Provider for SyntheticProvider {
    fn complete(&mut self, prompt: &[u8]) -> jobs::Result<Vec<u8>> {
        let v: Value = compact::from_slice(prompt).unwrap();
        assert_eq!(v["format"], "trame.builder-prompt/1");
        assert_eq!(v["job"]["role"], "builder");
        let names = v["documents"]
            .as_array()
            .unwrap()
            .iter()
            .map(|d| d["port"].as_str().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(names, Role::Builder.inputs());
        assert_eq!(v["job"]["inputs"].as_array().unwrap().len(), 4);
        self.calls += 1;
        Ok(self.answer.clone())
    }
}
fn provider(answer: Value) -> SyntheticProvider {
    SyntheticProvider {
        answer: compact::to_vec(&answer).unwrap(),
        calls: 0,
    }
}
fn prompt_plan() -> Plan {
    Plan {
        allow_partition: false,
        ..Plan::autonomous(true)
    }
}
fn proposed() -> Value {
    value!({"format":"trame.builder-answer/1","state":"proposed","program":"!u1\r\n  br0 0 3\r\nconst 1 17\r\nret 1 15 15\r\nconst 1 91\r\nret 1 15 15\r\n",
        "derivations":[],"tests":[{"input":0,"expected":[91,0,0]}],"diagnostics":[]})
}
fn malformed_last_proposal_stays_charged(answer: Vec<u8>) {
    let (f, a, p) = wide(2);
    let search = Search::open(&f.run, &a, p.clone(), prompt_plan()).unwrap();
    let mut supervisor = Synthetic::default();
    let mut model = SyntheticProvider { answer, calls: 0 };
    let first = failed(search.step(&f.broker, &mut supervisor, None, None).unwrap());
    let bad = failed(
        search
            .step(&f.broker, &mut supervisor, Some(&mut model), None)
            .unwrap(),
    );
    assert_eq!(bad.method, Method::Prompt);
    assert_eq!(bad.contract, first.contract);
    assert_eq!(raw(&f, "job.builder.2.completion"), model.answer);
    assert!(bad.source.is_none());
    assert!(f.run.binding("job.result.2").is_ok());
    let broker = Broker::open(f.dir.path().join("service.db"), [67; 32]).unwrap();
    let run = broker.resume("test-run").unwrap();
    let resumed = Search::open(&run, &a, p.clone(), prompt_plan()).unwrap();
    assert!(matches!(
        resumed.step(&broker, &mut supervisor, Some(&mut model), None),
        Err(Error::Exhausted)
    ));
    assert_eq!(model.calls, 1);
    assert_eq!(supervisor.calls, 2);
    assert!(run.binding("attempt.jobs.3").is_err());
    assert!(run.binding("source").is_err());
    assert_eq!(raw(&f, "contract"), a.contract().raw_bytes());
    let mut relaxed = p.clone();
    relaxed.candidate_proposals += 1;
    assert!(Search::open(&run, &a, relaxed, prompt_plan()).is_err());
    assert!(Search::open(&run, &a, p, Plan::autonomous(true)).is_err());
}
#[test]
fn prompt_answer_is_replayed_without_model_and_incorrect_tests_cannot_change_results() {
    let (f, a, p) = wide(4);
    let search = Search::open(&f.run, &a, p, prompt_plan()).unwrap();
    let mut supervisor = Synthetic::default();
    failed(search.step(&f.broker, &mut supervisor, None, None).unwrap());
    let mut lie = proposed();
    lie["tests"][0]["expected"] = value!([19, 0, 0]);
    let bad = failed(
        search
            .step(&f.broker, &mut supervisor, Some(&mut provider(lie)), None)
            .unwrap(),
    );
    assert_eq!(bad.diagnostics[0].code, "regression.contract");
    assert_eq!(bad.expected, Some([91, 0, 0]));
    let mut model = provider(proposed());
    let good = private(
        search
            .step(&f.broker, &mut supervisor, Some(&mut model), None)
            .unwrap(),
    );
    assert_eq!(good.attempt().method, Method::Prompt);
    assert_eq!(good.attempt().attempt, 3);
    assert_eq!(
        good.attempt().contract,
        a.contract().artifact("contract").unwrap()
    );
    assert_eq!(raw(&f, "job.builder.3.completion"), model.answer);
    let selected = good.select().unwrap();
    assert_eq!(
        selected.source(),
        proposed()["program"].as_str().unwrap().as_bytes()
    );
    assert_eq!(search.replay().unwrap().0.source(), selected.source());
    assert_eq!(model.calls, 1);
}

#[test]
fn multiple_worker_findings_block_later_generation_without_certifying_conflict() {
    let (f, a, p) = wide(5);
    let search = Search::open(&f.run, &a, p, prompt_plan()).unwrap();
    let mut supervisor = Synthetic::default();
    failed(search.step(&f.broker, &mut supervisor, None, None).unwrap());
    let finding =
        value!({"code":"issue","detail":"Review the instruction.","input":null,"witness":null});
    let mut model = provider(
        value!({"format":"trame.builder-answer/1","state":"conflict","program":null,"tests":null,
        "derivations":null,"diagnostics":[finding,finding]}),
    );
    let issue = failed(
        search
            .step(&f.broker, &mut supervisor, Some(&mut model), None)
            .unwrap(),
    );
    assert_eq!(issue.outcome, Outcome::Blocked);
    assert_eq!(issue.diagnostics.len(), 2);
    assert!(matches!(
        search.step(&f.broker, &mut supervisor, Some(&mut model), None),
        Err(Error::Blocked(_))
    ));
    assert_eq!(model.calls, 1);
    assert!(f.run.binding("stop").is_err());
    assert!(f.run.binding("source").is_err());
}
#[test]
fn fixed_source_is_exact_ordinary_only_and_never_implicitly_repaired() {
    let (f, a, p) = ordinary(3);
    let fixed = b"!u1\nret 0 15 15\n";
    let plan = Plan {
        fixed: Some(anchor("source", fixed)),
        allow_prompt: false,
        allow_partition: false,
        verification_reserved: true,
    };
    let search = Search::open(&f.run, &a, p, plan).unwrap();
    let mut supervisor = Synthetic::default();
    assert!(
        search
            .step(&f.broker, &mut supervisor, None, Some(b"edit"))
            .is_err()
    );
    assert_eq!(supervisor.calls, 0);
    let wrong = failed(
        search
            .step(&f.broker, &mut supervisor, None, Some(fixed))
            .unwrap(),
    );
    assert_eq!(wrong.method, Method::Fixed);
    assert_eq!(wrong.input, Some(1));
    assert!(matches!(
        search.step(&f.broker, &mut supervisor, None, Some(fixed)),
        Err(Error::Exhausted)
    ));
    assert!(f.run.binding("source").is_err());
}
#[test]
fn unreserved_verification_and_stale_agreement_cannot_promote() {
    let (f, a, p) = ordinary(4);
    let mut plan = Plan::autonomous(false);
    plan.verification_reserved = false;
    assert!(Search::open(&f.run, &a, p.clone(), plan).is_err());
    let search = Search::open(&f.run, &a, p, Plan::autonomous(false)).unwrap();
    let mut supervisor = Synthetic::default();
    let held = private(search.step(&f.broker, &mut supervisor, None, None).unwrap());
    let later = private(search.step(&f.broker, &mut supervisor, None, None).unwrap());
    assert!(held.select().is_err());
    Stop::unresolved(f.frozen.reference().clone(), "Pending dispute.")
        .unwrap()
        .save(&f.run)
        .unwrap();
    assert!(later.select().is_err());
    assert!(f.run.binding("source").is_err());
}
#[test]
fn incomplete_supervision_prevents_promotion_and_refund() {
    let (f, a, p) = ordinary(2);
    let search = Search::open(&f.run, &a, p, Plan::autonomous(false)).unwrap();
    let mut supervisor = Synthetic {
        no_reserve: true,
        ..Default::default()
    };
    let failed = failed(search.step(&f.broker, &mut supervisor, None, None).unwrap());
    assert_eq!(failed.outcome, Outcome::Blocked);
    assert!(search.step(&f.broker, &mut supervisor, None, None).is_err());
    assert_eq!(supervisor.calls, 1);
    assert!(f.run.binding("source").is_err());
}

#[test]
fn earlier_candidate_cannot_be_selected_during_subsequent_dispatch() {
    struct During<'a>(Option<Box<trame_synthesis::search::Ready<'a>>>);
    impl Supervisor for During<'_> {
        fn run(
            &mut self,
            policy: &Policy,
            job: &Parsed<Job>,
            ctx: &SealedContext,
            adapter: &mut dyn ModelAdapter,
        ) -> jobs::Result<Receipt> {
            assert!(self.0.take().unwrap().select().is_err());
            Synthetic::default().run(policy, job, ctx, adapter)
        }
    }
    let (f, a, p) = ordinary(2);
    let search = Search::open(&f.run, &a, p, Plan::autonomous(false)).unwrap();
    let first = private(
        search
            .step(&f.broker, &mut Synthetic::default(), None, None)
            .unwrap(),
    );
    let mut during = During(Some(first));
    let second = private(search.step(&f.broker, &mut during, None, None).unwrap());
    assert!(during.0.is_none());
    assert!(f.run.binding("source").is_err());
    second.select().unwrap();
    assert_eq!(search.replay().unwrap().1.attempt, 2);
}

#[test]
fn a70_malformed_last_proposal_is_still_charged_after_actual_vault_reopen() {
    malformed_last_proposal_stays_charged(b"!1 (duplicate + duplicate -)".to_vec());
    let mut invalid_source = proposed();
    invalid_source["program"] = value!("!u1\nret 0 16 15");
    malformed_last_proposal_stays_charged(compact::to_vec(&invalid_source).unwrap());
    invalid_source["program"] =
        value!({"format":"um.program/1","profile":"UM16","code":[["ret",0,15,15]]});
    malformed_last_proposal_stays_charged(compact::to_vec(&invalid_source).unwrap());
}

#[test]
fn review_interrupted_supervisor_charge_blocks_old_selection_and_restart() {
    struct Interrupted;
    impl Supervisor for Interrupted {
        fn run(&mut self, _: &Policy, _: &Parsed<Job>, _: &SealedContext, _: &mut dyn ModelAdapter) -> jobs::Result<Receipt> {
            Err(jobs::Error::Invalid("review interruption before worker invocation"))
        }
    }
    let (f, a, p) = ordinary(3);
    let s = Search::open(&f.run, &a, p.clone(), Plan::autonomous(false)).unwrap();
    let ready = private(s.step(&f.broker, &mut Synthetic::default(), None, None).unwrap());
    assert!(s.step(&f.broker, &mut Interrupted, None, None).is_err());
    assert!(f.run.binding("attempt.jobs.2").is_ok());
    assert!(f.run.binding("attempt.builder.2").is_err());
    assert!(ready.select().is_err());
    let broker = Broker::open(f.dir.path().join("service.db"), [67; 32]).unwrap();
    let run = broker.resume("test-run").unwrap();
    let resumed = Search::open(&run, &a, p, Plan::autonomous(false)).unwrap();
    assert!(matches!(resumed.step(&broker, &mut Synthetic::default(), None, None), Err(Error::Blocked("charged attempt lacks final assessment"))));
    assert!(run.binding("attempt.jobs.3").is_err());
    assert!(run.binding("source").is_err());
}

#[test]
fn review_malformed_nonfinal_restart_charges_fresh_exact_completion() {
    let (f, a, p) = wide(3);
    let s = Search::open(&f.run, &a, p.clone(), prompt_plan()).unwrap();
    let mut supervisor = Synthetic::default();
    failed(s.step(&f.broker, &mut supervisor, None, None).unwrap());
    let mut malformed = SyntheticProvider { answer: b"!1 (state proposed state failure)".to_vec(), calls: 0 };
    let bad = failed(s.step(&f.broker, &mut supervisor, Some(&mut malformed), None).unwrap());
    assert_eq!(bad.outcome, Outcome::Retry);
    let broker = Broker::open(f.dir.path().join("service.db"), [67; 32]).unwrap();
    let run = broker.resume("test-run").unwrap();
    let resumed = Search::open(&run, &a, p, prompt_plan()).unwrap();
    let mut model = provider(proposed());
    let fresh = private(resumed.step(&broker, &mut supervisor, Some(&mut model), None).unwrap());
    assert_eq!(fresh.attempt().attempt, 3);
    assert_eq!(fresh.attempt().contract, bad.contract);
    let candidate = fresh.select().unwrap();
    assert_eq!(candidate.source(), proposed()["program"].as_str().unwrap().as_bytes());
    assert_eq!(resumed.replay().unwrap().0.source(), candidate.source());
    assert_eq!(malformed.calls, 1);
    assert_eq!(model.calls, 1);
    assert!(run.binding("attempt.jobs.4").is_err());
}

#[test]
fn review_nonproposed_nulls_duplicate_decoded_keys_and_authority_fields_reject() {
    let (f, a, p) = wide(2);
    let _s = Search::open(&f.run, &a, p, prompt_plan()).unwrap();
    let finding = value!({"code":"question","detail":"Need clarification.","input":null,"witness":null});
    let answer = value!({"format":"trame.builder-answer/1","state":"question","program":null,"derivations":null,"tests":null,"diagnostics":[finding]});
    let request = raw(&f, "job.policy");
    assert!(request.starts_with(b"!1 "));
    let dummy = Job { format: "trame.job/1".into(), run: "probe".into(), job: "builder-1".into(), role: Role::Builder, attempt: 1, profile: "um16".into(), policy: anchor("policy", b"probe"), inputs: Role::Builder.inputs().iter().map(|n| jobs::Binding { port: (*n).into(), value: anchor(n, b"probe") }).collect(), limit: Budget::default() };
    let parse = |v: &Value| trame_synthesis::proposal::parse_completion(&dummy, &compact::to_vec(v).unwrap());
    assert!(parse(&answer).is_ok());
    for key in ["program", "derivations", "tests"] {
        let mut missing = answer.clone();
        missing.as_object_mut().unwrap().remove(key);
        assert!(parse(&missing).is_err(), "missing mandatory {key}");
    }
    for key in ["input", "witness"] {
        let mut missing = answer.clone();
        missing["diagnostics"][0].as_object_mut().unwrap().remove(key);
        assert!(parse(&missing).is_err(), "missing mandatory diagnostic {key}");
    }
    let mut forged = answer;
    forged["approval"] = value!(true);
    assert!(parse(&forged).is_err());
    let duplicate = br#"!1 (format trame.builder-answer/1 state proposed program '!u1\nret 0 15 15' 'progr\u{61}m' '!u1\nret 0 15 15' derivations [] tests [] diagnostics [])"#;
    assert!(trame_synthesis::proposal::parse_completion(&dummy, duplicate).is_err());
}
