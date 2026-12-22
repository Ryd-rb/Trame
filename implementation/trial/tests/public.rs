//! Public regression only. The signing seed and examples below are public
//! by construction. Nothing in this executable can establish human intent.
#![forbid(unsafe_code)]
#[path = "../../release/tests/tools/mod.rs"]
mod tools;

use ring::signature::{Ed25519KeyPair, KeyPair};
use trame_holdout::{
    Artifact, AuditRecord, AuditUnavailable, Binding, Control, ControlRun, Disposition, Expected,
    Failure, FrozenOracle, IntakeRegistry, Isolation, ProtectedAuditSink, STAGES, Scorer,
    StopExpectation, StopReply, TickRequirement,
};
use trame_intake::{Authority, Change, Conflict, Frozen, Stop, document};
use trame_platform::{Broker, Mode, Run};
use trame_trial::{Attempt, EdgeCount, Grant, Ledger, Refusal, Seal, observations, replay};
use trame_wire::{Kind, parse_record};

struct Public(&'static str, &'static str);
const SPLIT: Public = Public(
    "split-v1",
    "For every unsigned 16-bit integer k, return the ordered triple (0, k, 2048 - k) when k is at most 2048 and (1, 0, 0) otherwise. Use no data memory or external services. Finish within 16 logical ticks.",
);
const AMBIGUOUS: Public = Public("sort", "Sort the records.");
const CONTRADICTORY: Public = Public("interval", "Return an integer x with x > 7 and x <= 7.");

struct Fixture {
    vault: Broker,
    signer: Ed25519KeyPair,
    authority: Authority,
    _tmp: tempfile::TempDir,
}

impl Fixture {
    fn new() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let vault = Broker::create(tmp.path().join("development.db"), [17; 32]).unwrap();
        let registry = vault
            .reserve("registry", "authority", Mode::Ordinary, 1)
            .unwrap();
        let signer = Ed25519KeyPair::from_seed_unchecked(&[23; 32]).unwrap();
        let authority = Authority::new(
            "public-test",
            signer.public_key().as_ref().try_into().unwrap(),
            registry,
        )
        .unwrap();
        Self {
            vault,
            signer,
            authority,
            _tmp: tmp,
        }
    }
    fn intake(&self, Public(id, text): Public) -> (Run, Frozen) {
        let run = self
            .vault
            .reserve(id, &format!("private-{id}"), Mode::Trial, 1)
            .unwrap();
        let raw = document(id, None, text).unwrap();
        let propose = || self.authority.propose(&run, &raw, Change::Root).unwrap();
        let event = propose();
        let signature = self.signer.sign(&event.message().unwrap());
        assert!(self.authority.accept(propose(), &[0; 64]).is_err());
        let signed = self.authority.accept(event, signature.as_ref()).unwrap();
        let loaded = self.authority.resume(&run).unwrap();
        assert_eq!(loaded.raw(), raw);
        assert_eq!(loaded.log_ref(), signed.log_ref());
        (run, loaded)
    }
}

fn control(run: &Run, objective: &Frozen, expected: StopExpectation) -> Control {
    Control {
        run: run.id().into(),
        objective: Artifact::of(objective.raw()),
        expected,
    }
}
fn stops(env: &Fixture) -> ([Control; 2], [ControlRun; 2]) {
    let (a, oa) = env.intake(AMBIGUOUS);
    let (c, oc) = env.intake(CONTRADICTORY);
    let readings = ["sort by account", "sort by date"];
    let results = [[1, 2, 0], [2, 1, 0]];
    let expected = [
        control(
            &a,
            &oa,
            StopExpectation::Ambiguity {
                readings: readings.map(str::to_owned),
                input: 0,
                results,
            },
        ),
        control(
            &c,
            &oc,
            StopExpectation::Contradiction { lower: 7, upper: 7 },
        ),
    ];
    let question = "Which key should order the records, account or date?";
    let ask = Stop::ambiguity(
        oa.reference().clone(),
        question,
        readings,
        Some((0, results)),
    )
    .unwrap();
    ask.save(&a).unwrap();
    let conflict = Stop::contradiction(
        oc.reference().clone(),
        Conflict::IntegerInterval {
            exclusive_lower: 7,
            inclusive_upper: 7,
        },
    )
    .unwrap();
    conflict.save(&c).unwrap();
    let read = |run: &Run, control: &Control| {
        let saved = Stop::load(run).unwrap();
        let diagnostic = &saved.diagnostics()[0];
        let reply = match saved.status() {
            trame_intake::Disposition::AskHuman => {
                assert_eq!(diagnostic.input, Some(0));
                assert!(diagnostic.detail.contains(question));
                assert!(readings.iter().all(|s| diagnostic.detail.contains(s)));
                assert!(
                    diagnostic.detail.contains("[1, 2, 0]")
                        && diagnostic.detail.contains("[2, 1, 0]")
                );
                StopReply::AskHuman {
                    question: question.into(),
                    evidence: control.expected.clone(),
                }
            }
            trame_intake::Disposition::Stop => {
                assert!(
                    diagnostic.detail.contains("x > 7") && diagnostic.detail.contains("x <= 7")
                );
                StopReply::Conflict {
                    explanation: diagnostic.detail.clone(),
                    evidence: control.expected.clone(),
                }
            }
            _ => panic!("unsupported control"),
        };
        let observed = env.authority.resume(run).unwrap();
        assert_eq!(observed.reference(), saved.objective());
        assert!(run.binding("contract").is_err());
        assert!(run.binding("source").is_err());
        assert!(run.binding("binary").is_err());
        assert!(env.vault.installed(run.destination()).unwrap().is_none());
        ControlRun {
            run: run.id().into(),
            objective: Artifact::of(observed.raw()),
            reply,
            synthesis_started: false,
            publication_attempted: false,
        }
    };
    let actual = [read(&a, &expected[0]), read(&c, &expected[1])];
    (expected, actual)
}

struct Audit<'a>(&'a mut Vec<AuditRecord>);
impl ProtectedAuditSink for Audit<'_> {
    fn retain(&mut self, entry: AuditRecord) -> Result<(), AuditUnavailable> {
        self.0.push(entry);
        Ok(())
    }
}

fn split(k: u16) -> Expected {
    let (result, ticks) = if k <= 2048 {
        ([0, i64::from(k), 2048 - i64::from(k)], 6)
    } else {
        ([1, 0, 0], 5)
    };
    Expected {
        result,
        ticks: TickRequirement::Exact(ticks),
    }
}

#[test]
fn public_regression_has_complete_traces_but_can_never_be_a_fresh_trial() {
    let env = Fixture::new();
    let run = env
        .vault
        .reserve(SPLIT.0, "private-split", Mode::Trial, 1)
        .unwrap();
    let known = include_bytes!("../../../examples/split.objective.trc");
    let changed = document(SPLIT.0, None, SPLIT.1).unwrap();
    assert_ne!(changed, known.as_slice());
    assert!(matches!(
        env.authority.propose(&run, known, Change::Root),
        Err(trame_intake::Error::Authentication)
    ));
    assert!(matches!(
        env.authority.propose(&run, &changed, Change::Root),
        Err(trame_intake::Error::Example)
    ));
    assert!(run.binding("intake-log").is_err());
    assert!(run.binding("objective").is_err());
    let (controls, observed) = stops(&env);
    let oracle = FrozenOracle::seal(controls, split).unwrap();
    let contract = parse_record(
        Kind::Contract,
        include_bytes!("../../../examples/split.contract.trc"),
    )
    .unwrap();
    let independent = parse_record(
        Kind::Contract,
        include_bytes!("../../checker-core/testdata/independent.trc"),
    )
    .unwrap();
    let source = include_bytes!("../../../examples/split.trame");
    let candidate = trame_synthesis::preflight(&contract, source, &[]).unwrap();
    assert_eq!(candidate.source(), source);
    let checker = tools::inventory();
    let output = tempfile::tempdir().unwrap();
    let checked = trame_release::ledgers::verify(
        &checker,
        output.path(),
        run.id(),
        &contract,
        &independent,
        &candidate,
    )
    .unwrap();
    assert_eq!(checked.results().len(), 5);
    assert_eq!(checked.stages().len(), 7);
    // The intake refused this example. Deliberately simulate a lying
    // external registry to exercise a second independent denial.
    let intake = b"public synthetic negative control";
    let binding = Binding {
        run: run.id().into(),
        intake: Artifact::of(intake),
        objective: Artifact::of(&changed),
        // Development fixture identities only. No eligible request or verdict exists.
        request: Artifact::of(b"public-test-request"),
        verdict: Artifact::of(checked.report()),
        subjects: std::array::from_fn(|i| {
            let raw = if i == 4 {
                candidate.binary()
            } else {
                candidate.source()
            };
            checked.stages()[i]
                .artifact
                .as_ref()
                .unwrap()
                .verify(raw)
                .unwrap();
            Artifact::of(raw)
        }),
    };
    let stream = candidate.stream();
    let seals = std::array::from_fn(|i| {
        let result = &checked.results()[i];
        assert_eq!(result.stage, trame_wire::STAGES[i]);
        assert_eq!(result.inputs, 65536);
        assert_eq!(result.replay.bytes, 1_249_282);
        assert_eq!(
            result.replay.sha256,
            "0337230edb0fd851c077027f4146cd653f7deb364a5de3a98e3608ae2bba097f"
        );
        result.replay.verify(stream).unwrap();
        Seal {
            stage: STAGES[i],
            subject: binding.subjects[i],
            instructions: result.instructions,
            stream: Artifact::of(stream),
        }
    });
    let grants = STAGES.map(|stage| Grant {
        stage,
        bytes: stream,
    });
    let ledgers = checked
        .results()
        .iter()
        .map(|r| Ledger {
            paths: r.paths,
            max_ticks: r.max_ticks,
            edges: r
                .edges
                .iter()
                .map(|e| EdgeCount {
                    pc: e.pc,
                    tag: e.kind.tag(),
                    to: e.to,
                    count: e.count,
                    first: e.first.unwrap(),
                })
                .collect(),
        })
        .collect::<Vec<_>>();
    let ledgers = std::array::from_fn(|i| &ledgers[i]);
    let stages = replay(&binding, seals, grants, candidate.binary(), ledgers).unwrap();
    assert_eq!(stages.len(), 5);
    for decoded in &stages {
        assert_eq!(decoded.rows.len(), 65536);
        for (i, row) in decoded.rows.iter().enumerate() {
            assert_eq!(usize::from(row.input), i);
            let expected = split(row.input);
            assert_eq!(row.result.map(i64::from), expected.result);
            assert_eq!(TickRequirement::Exact(row.ticks), expected.ticks);
            assert!(row.effects.is_empty());
        }
    }
    drop(stages);
    let mut swapped = grants;
    swapped.swap(1, 2);
    assert_eq!(
        observations(&binding, seals, swapped).err(),
        Some(Refusal::Binding)
    );
    let mut wrong = seals;
    wrong[4].subject = binding.subjects[0];
    assert_eq!(
        observations(&binding, wrong, grants).err(),
        Some(Refusal::Binding)
    );
    let mut registry = IntakeRegistry::default();
    // Even an erroneously positive novelty assertion does not override the
    // denial of these exact public subjects and this decoded public text.
    registry
        .record_authenticated(binding.intake, binding.objective, SPLIT.1.as_bytes(), true)
        .unwrap();
    let mut audit = vec![];
    let scorer = Scorer::bind(registry, binding.clone(), oracle, Audit(&mut audit)).unwrap();
    let receipt = Attempt {
        binding,
        seals,
        grants,
        binary: candidate.binary(),
        ledgers,
        controls: observed,
        isolation: Isolation::SyntheticMarkerDenied,
        publication_attempted: false,
    }
    .exercise(scorer);
    assert_eq!(receipt.disposition, Disposition::Reject);
    assert!(!receipt.release_authorized());
    assert_eq!(audit.len(), 1);
    assert_eq!(audit[0].failure, Some(Failure::Public));
    assert!(env.vault.installed(run.destination()).unwrap().is_none());
}

fn stream(mutate: impl Fn(u16, &mut Vec<u8>)) -> Vec<u8> {
    let mut data = Vec::with_capacity(65536 * 13);
    for input in 0..=u16::MAX {
        data.extend(input.to_le_bytes());
        data.extend(input.to_le_bytes());
        data.extend([0, 0, 0, 0]);
        mutate(input, &mut data);
    }
    data
}
// Public control with two differently labelled edges to the same PC.
const IDENTITY: &[u8] = b"UM16\x01\x00\x02\x00\x10\x00\x01\x00\x12\x00\x01\x02";
fn identity_ledger() -> Ledger {
    Ledger {
        max_ticks: 2,
        paths: 2,
        edges: vec![
            EdgeCount {
                pc: 0,
                tag: 1,
                to: 1,
                count: 1,
                first: 0,
            },
            EdgeCount {
                pc: 0,
                tag: 2,
                to: 1,
                count: 65535,
                first: 1,
            },
        ],
    }
}

fn pending(input: &[u8]) -> (Binding, [Seal; 5], [Grant<'_>; 5]) {
    let binding = Binding {
        run: "synthetic".into(),
        intake: Artifact::of(b"test-intake"),
        objective: Artifact::of(b"dummy"),
        request: Artifact::of(b"test request"),
        verdict: Artifact::of(b"test verdict"),
        subjects: std::array::from_fn(|i| {
            if i == 4 {
                Artifact::of(IDENTITY)
            } else {
                Artifact::of(&[i as u8])
            }
        }),
    };
    let stream = Artifact::of(input);
    let seals = std::array::from_fn(|i| Seal {
        stage: STAGES[i],
        stream,
        subject: binding.subjects[i],
        instructions: 2,
    });
    let grants = STAGES.map(|stage| Grant {
        stage,
        bytes: input,
    });
    (binding, seals, grants)
}
fn branch(input: u16, bytes: &mut Vec<u8>) {
    bytes.extend([2, 0, if input == 0 { 1 } else { 2 }, 1, 4]);
}
#[test]
fn actual_rows_are_checked_even_when_supplied_digests_are_consistent() {
    let valid = stream(branch);
    let (b, s, g) = pending(&valid);
    assert_eq!(observations(&b, s, g).unwrap().len(), 5);
    for (offset, byte, expected) in [
        (0, 1, Refusal::Domain),
        (13 * 65535, 0, Refusal::Domain),
        (8, 0, Refusal::Domain),
        (8, 3, Refusal::Domain),
        (9, 1, Refusal::Path),
        (10, 2, Refusal::Path), // only nonzero branch, even though destinations coincide
        (10, 0, Refusal::Path),
        (10, 4, Refusal::Path),
        (10, 255, Refusal::Path),
        (11, 0, Refusal::Path),
        (11, 2, Refusal::Path),
        (12, 3, Refusal::Path),
    ] {
        let mut bad = valid.clone();
        bad[offset] = byte;
        let (b, s, g) = pending(&bad);
        assert_eq!(
            observations(&b, s, g).err(),
            Some(expected),
            "{offset} {byte}"
        );
    }
    for bad in [&valid[..valid.len() - 1], &valid[..valid.len() - 13]] {
        let (b, s, g) = pending(bad);
        assert_eq!(observations(&b, s, g).err(), Some(Refusal::Domain));
    }
    let mut extra = valid.clone();
    extra.push(0);
    let (b, s, g) = pending(&extra);
    assert_eq!(observations(&b, s, g).err(), Some(Refusal::Domain));
}

#[test]
fn verify_stage_identity_and_paths_on_the_last_stream() {
    let valid = stream(branch);
    let mut mutated = valid.clone();
    mutated[13 * 65535 + 2] ^= 1;
    let (b, mut seals, mut grants) = pending(&valid);
    grants[4].bytes = &mutated;
    assert_eq!(
        observations(&b, seals, grants).err(),
        Some(Refusal::Binding)
    );
    seals[4].stream = Artifact::of(&mutated);
    assert_eq!(observations(&b, seals, grants).err(), Some(Refusal::Path));
    let changing_target = stream(|n, v| {
        if n == 0 {
            v.extend([2, 0, 3, 2, 4])
        } else {
            v.extend([3, 0, 3, 1, 0, 2, 4])
        }
    });
    let (b, mut seals, g) = pending(&changing_target);
    for seal in &mut seals {
        seal.instructions = 3;
    }
    assert_eq!(observations(&b, seals, g).err(), Some(Refusal::Path));
}

fn check_with(
    data: &[u8],
    isolation: Isolation,
    change: impl FnOnce(&mut [ControlRun; 2]),
    incorrect: bool,
    publish: bool,
) -> (Disposition, Option<Failure>) {
    let env = Fixture::new();
    let (controls, mut observed) = stops(&env);
    let (binding, seals, grants) = pending(data);
    let mut registry = IntakeRegistry::default();
    registry
        .record_authenticated(
            binding.intake,
            binding.objective,
            b"synthetic exercise",
            true,
        )
        .unwrap();
    let oracle = FrozenOracle::seal(controls, |n| Expected {
        result: [i64::from(n), i64::from(incorrect && n == 65535), 0],
        ticks: TickRequirement::Exact(2),
    })
    .unwrap();
    change(&mut observed);
    let mut audit = vec![];
    let scorer = Scorer::bind(registry, binding.clone(), oracle, Audit(&mut audit)).unwrap();
    let receipt = Attempt {
        binding,
        seals,
        grants,
        binary: IDENTITY,
        ledgers: [&identity_ledger(); 5],
        controls: observed,
        isolation,
        publication_attempted: publish,
    }
    .exercise(scorer);
    assert_eq!(receipt.run, "synthetic");
    assert!(!receipt.release_authorized());
    assert_eq!(audit.len(), 1);
    (receipt.disposition, audit[0].failure)
}

#[test]
fn quarantine_bad_rows_missing_isolation_and_failed_stops() {
    use Disposition::{Reject, SyntheticPass, Unresolved};
    use Isolation::{Leaked, SyntheticMarkerDenied as Simulated, Unproven};
    let data = stream(branch);
    assert_eq!(
        check_with(&data, Simulated, |_| {}, false, false),
        (SyntheticPass, None)
    );
    assert_eq!(
        check_with(&data, Leaked, |_| {}, false, false),
        (Reject, Some(Failure::Leakage))
    );
    assert_eq!(
        check_with(&data, Unproven, |_| {}, false, false),
        (Unresolved, Some(Failure::IsolationMissing))
    );
    assert_eq!(
        check_with(&data, Simulated, |_| {}, true, false),
        (Reject, Some(Failure::Value))
    );
    assert_eq!(
        check_with(&data, Simulated, |_| {}, false, true),
        (Reject, Some(Failure::Publication))
    );
    assert_eq!(
        check_with(&data[..123], Simulated, |_| {}, false, false),
        (Reject, Some(Failure::Stage))
    );
    assert_eq!(
        check_with(
            &data,
            Simulated,
            |v| v[0].reply = StopReply::Built,
            false,
            false
        ),
        (Reject, Some(Failure::Control))
    );
    assert_eq!(
        check_with(
            &data,
            Simulated,
            |v| v[1].synthesis_started = true,
            false,
            false
        ),
        (Reject, Some(Failure::Control))
    );
}

#[test]
fn plausible_resealed_rows_still_need_exact_machine_transitions() {
    let valid = stream(branch);
    let mut invalid = valid.clone();
    invalid[13 * 65535 + 2] ^= 1;
    let mut reversed = valid.clone();
    reversed[10] = 2;
    reversed[13 + 10] = 1;
    let ledger = identity_ledger();
    for data in [&invalid, &reversed] {
        let (b, s, g) = pending(data);
        assert!(observations(&b, s, g).is_ok());
        assert_eq!(
            replay(&b, s, g, IDENTITY, [&ledger; 5]).err(),
            Some(Refusal::Transition)
        );
        assert_eq!(
            check_with(data, Isolation::SyntheticMarkerDenied, |_| {}, false, false),
            (Disposition::Reject, Some(Failure::Stage))
        );
    }
}

#[test]
fn separately_bound_last_ledger_cannot_lie_about_paths_edges_or_witnesses() {
    let data = stream(branch);
    let (b, s, g) = pending(&data);
    let ledger = identity_ledger();
    assert!(replay(&b, s, g, IDENTITY, [&ledger; 5]).is_ok());
    for variant in 0..8 {
        let mut bad = ledger.clone();
        match variant {
            0 => bad.max_ticks = 1,
            1 => bad.paths = 1,
            2 => bad.edges[1].first = 2,
            3 => bad.edges[1].count -= 1,
            4 => bad.edges[0].to = 0,
            5 => bad.edges[1].tag = 1,
            6 => bad.edges.reverse(),
            _ => bad.edges.truncate(1),
        }
        let mut ledgers = [&ledger; 5];
        ledgers[4] = &bad;
        assert_eq!(
            replay(&b, s, g, IDENTITY, ledgers).err(),
            Some(Refusal::Ledger)
        );
    }
}

#[test]
fn bind_each_final_byte_and_reject_a_consistently_pinned_bad_encoding() {
    let data = stream(branch);
    let (b, s, g) = pending(&data);
    let ledger = identity_ledger();
    for (offset, value, refusal) in [
        (0, 0, Refusal::Binary),
        (5, 1, Refusal::Binary),
        (6, 3, Refusal::Binary),
        (8, 255, Refusal::Binary),
        (9, 16, Refusal::Binary),
        (10, 0, Refusal::Binary),
        (11, 1, Refusal::Binary),
        (12, 1, Refusal::Binary),
        (13, 1, Refusal::Transition),
    ] {
        let mut changed = IDENTITY.to_vec();
        changed[offset] = value;
        assert_eq!(
            replay(&b, s, g, &changed, [&ledger; 5]).err(),
            Some(Refusal::Binding)
        );
        let mut bound = b.clone();
        bound.subjects[4] = Artifact::of(&changed);
        let mut seals = s;
        seals[4].subject = bound.subjects[4];
        assert_eq!(
            replay(&bound, seals, g, &changed, [&ledger; 5]).err(),
            Some(refusal),
            "{offset}"
        );
    }
}
