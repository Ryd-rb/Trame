//! Separate installed checker process against freshly generated private programs.
#[path = "../../alignment/tests/support/mod.rs"]
mod support;
use std::{
    path::{Path, PathBuf},
    sync::OnceLock,
};
use support::*;
use trame_challenge_port::{challenge, replay, stage_expectation};
use trame_intake::Stop;
use trame_jobs::{
    self as jobs, Budget, Job, ModelAdapter, Parsed, Policy, Receipt, Role, SealedContext,
    Supervisor,
};
use trame_process::Installed;
use trame_synthesis::proposal::Method;
use trame_synthesis::search::{Plan, Search, Step};
use trame_wire::compact::value;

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
fn policy(f: &Fixture) -> Policy {
    for (name, data) in [
        ("model", "development model"),
        ("generator", "compiler"),
        ("test-plan", "all inputs at all stages"),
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
    }
}
fn adversary() -> Installed {
    static EXE: OnceLock<(PathBuf, String)> = OnceLock::new();
    let (path, pin) = EXE.get_or_init(|| {
        let here = std::env::current_exe().unwrap();
        let target = here.ancestors().nth(3).unwrap().join("adversary-target");
        let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("checker/Cargo.toml");
        let r = std::process::Command::new(env!("CARGO"))
            .args([
                "build",
                "--offline",
                "--locked",
                "--quiet",
                "--manifest-path",
            ])
            .arg(manifest)
            .arg("--target-dir")
            .arg(&target)
            .status()
            .unwrap();
        assert!(r.success());
        let path = target
            .join("debug")
            .join(format!("trame-adversary{}", std::env::consts::EXE_SUFFIX));
        let pin = anchor("challenger", &std::fs::read(&path).unwrap());
        (path, pin.sha256)
    });
    Installed::open(path, pin).unwrap()
}

#[test]
fn fresh_direct_bytes_require_both_evidence_and_current_agreement() {
    let f = Fixture::new(TEXT);
    f.ordinary();
    let agreement = f.decide().unwrap();
    let search = Search::open(&f.run, &agreement, policy(&f), Plan::autonomous(false)).unwrap();
    let Step::Ready(ready) = search.step(&f.broker, &mut Synthetic, None, None).unwrap() else {
        panic!()
    };
    assert!(f.dir.path().is_dir());
    let checker = adversary();
    let proof = challenge(&checker, &agreement, ready.candidate()).unwrap();
    assert!(f.run.binding("source").is_err());
    let selected = ready.select().unwrap();
    assert_eq!(proof.stages()[0].inputs, 65536);
    assert_eq!(proof.stages()[0].paths, 1);
    assert_eq!(proof.stages()[1].replay.name, "binary-stream");
    let (current, _) = search.replay().unwrap();
    replay(&checker, agreement.contract(), &current, proof.raw()).unwrap();
    let mut changed = selected.binary().to_vec();
    changed[0] ^= 1;
    assert!(
        proof
            .require_current(
                &checker,
                agreement.contract().raw_bytes(),
                selected.source(),
                &changed
            )
            .is_err()
    );
    let mut unearned = proof.raw().to_vec();
    unearned.push(b' ');
    assert!(replay(&checker, agreement.contract(), &current, &unearned).is_err());
    assert!(stage_expectation(&current, "circuit").is_err());
    Stop::unresolved(
        f.frozen.reference().clone(),
        "A later objection blocks this challenge.",
    )
    .unwrap()
    .save(&f.run)
    .unwrap();
    assert!(challenge(&checker, &agreement, &current).is_err());
}

#[test]
fn independently_replay_new_partition_after_wide_comparison_failure() {
    let f = Fixture::new(
        "For each unsigned k return (38,0,1) if k-7 is negative and (k,0,9) otherwise within 16 logical ticks.",
    );
    let p = value!(["lt", ["sub", "k", 7], 0]);
    f.responses(
        f.answer(
            Role::Author,
            value!([["if", p, 38, "k"], ["if", p, 0, 0], ["if", p, 1, 9]]),
            16,
        ),
        f.answer(
            Role::Critic,
            value!([
                ["if", ["lt", "k", 7], 38, "k"],
                0,
                ["if", ["lt", "k", 7], 1, 9]
            ]),
            16,
        ),
    );
    let a = f.decide().unwrap();
    let search = Search::open(&f.run, &a, policy(&f), Plan::autonomous(false)).unwrap();
    let Step::Failed(first) = search.step(&f.broker, &mut Synthetic, None, None).unwrap() else {
        panic!()
    };
    assert_eq!(first.input, Some(0));
    assert_eq!(first.expected, Some([38, 0, 1]));
    assert_eq!(first.observed, Some([0, 0, 9]));
    let Step::Ready(repaired) = search.step(&f.broker, &mut Synthetic, None, None).unwrap() else {
        panic!()
    };
    assert_eq!(repaired.attempt().method, Method::Partition);
    let checker = adversary();
    let c = challenge(&checker, &a, repaired.candidate()).unwrap();
    let chosen = repaired.select().unwrap();
    let (record, _) = search.replay().unwrap();
    let r = replay(&checker, a.contract(), &record, c.raw()).unwrap();
    assert_eq!(c.checker(), r.checker());
    for stage in c.stages() {
        assert_eq!(stage.paths, 2);
        let edges = &stage.edges;
        assert!(edges.iter().any(|e| e.count == 7 && e.first == Some(0)));
        assert!(edges.iter().any(|e| e.count == 65529 && e.first == Some(7)));
        stage.replay.verify(chosen.stream()).unwrap();
    }
    assert!(f.run.binding("verdict").is_err());
}
#[test]
fn exact_frozen_contract_precedes_any_challenge_or_replay() {
    let f = Fixture::new(TEXT);
    f.ordinary();
    let a = f.decide().unwrap();
    let mut value = trame_wire::parse_attachment(a.contract().raw_bytes()).unwrap();
    value["maxTicks"] = value!(17);
    let relaxed = trame_wire::parse_record(
        trame_wire::Kind::Contract,
        &trame_wire::compact::to_vec(&value).unwrap(),
    )
    .unwrap();
    let c = trame_synthesis::synthesize(&relaxed, &[]).unwrap();
    let checker = adversary();
    assert!(challenge(&checker, &a, &c).is_err());
    assert!(replay(&checker, a.contract(), &c, b"").is_err());
    assert!(f.run.binding("source").is_err());
}
