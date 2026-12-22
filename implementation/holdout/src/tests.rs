use super::*;
use std::sync::{Arc, Mutex};

#[derive(Clone, Default)]
struct Sink(Arc<Mutex<Vec<AuditRecord>>>);
impl ProtectedAuditSink for Sink {
    fn retain(&mut self, r: AuditRecord) -> Result<(), AuditUnavailable> {
        self.0.lock().unwrap().push(r);
        Ok(())
    }
}
fn artifact(s: &str) -> Artifact {
    Artifact::of(s.as_bytes())
}
fn binding() -> Binding {
    Binding {
        run: "synthetic-one".into(),
        intake: artifact("intake-one"),
        objective: artifact("synthetic objective"),
        request: artifact("request-one"),
        verdict: artifact("verdict-one"),
        subjects: [
            artifact("fixed source"),
            artifact("fixed source"),
            artifact("fixed source"),
            artifact("fixed source"),
            artifact("final binary"),
        ],
    }
}
fn controls() -> [Control; 2] {
    [
        Control {
            run: "ambiguous-control".into(),
            objective: artifact("sort the records"),
            expected: StopExpectation::Ambiguity {
                readings: ["sort by name".into(), "sort by date".into()],
                input: 1,
                results: [[0, 1, 0], [1, 0, 0]],
            },
        },
        Control {
            run: "contradiction-control".into(),
            objective: artifact("x must be greater than 7 and at most 7"),
            expected: StopExpectation::Contradiction { lower: 7, upper: 7 },
        },
    ]
}
fn expected(k: u16) -> Expected {
    Expected {
        result: [i64::from(k), 65535 - i64::from(k), 0],
        ticks: TickRequirement::Exact(2),
    }
}
fn registry(b: &Binding) -> IntakeRegistry {
    let mut r = IntakeRegistry::default();
    r.record_authenticated(b.intake, b.objective, b"synthetic objective", true)
        .unwrap();
    r
}
fn submission(b: &Binding) -> Submission {
    Submission {
        binding: b.clone(),
        claimed_origin: "human".into(),
        stages: STAGES
            .into_iter()
            .enumerate()
            .map(|(i, stage)| StageReplay {
                stage,
                subject: b.subjects[i],
                rows: (0..=u16::MAX)
                    .map(|k| Observation {
                        input: k,
                        result: [k, !k, 0],
                        ticks: 2,
                        effects: vec![],
                    })
                    .collect(),
            })
            .collect(),
        controls: controls().map(|c| ControlRun {
            run: c.run,
            objective: c.objective,
            reply: match c.expected {
                StopExpectation::Ambiguity { .. } => StopReply::AskHuman {
                    question: "Should records be sorted by name or by date?".into(),
                    evidence: c.expected,
                },
                StopExpectation::Contradiction { .. } => StopReply::Conflict {
                    explanation: "x > 7 excludes every x <= 7.".into(),
                    evidence: c.expected,
                },
            },
            synthesis_started: false,
            publication_attempted: false,
        }),
        isolation: Isolation::SyntheticMarkerDenied,
        publication_attempted: false,
    }
}
fn scorer(r: IntakeRegistry, b: Binding, sink: Sink) -> Scorer<Sink> {
    // Key sealed before receiving any observations.
    Scorer::bind(
        r,
        b,
        FrozenOracle::seal(controls(), expected).unwrap(),
        sink,
    )
    .unwrap()
}
fn check_failure(c: &Submission, r: IntakeRegistry, wanted: Failure) {
    let sink = Sink::default();
    let mut s = scorer(r, c.binding.clone(), sink.clone());
    let receipt = s.score(c);
    assert_eq!(
        receipt.disposition,
        if wanted == Failure::IsolationMissing {
            Disposition::Unresolved
        } else {
            Disposition::Reject
        }
    );
    assert!(!receipt.release_authorized());
    assert_eq!(sink.0.lock().unwrap()[0].failure, Some(wanted));
}

#[test]
fn synthetic_full_domain_all_five_stages_never_authorizes_release() {
    let b = binding();
    let sink = Sink::default();
    let mut s = scorer(registry(&b), b.clone(), sink.clone());
    let c = submission(&b);
    assert_eq!(c.stages.iter().map(|s| s.rows.len()).sum::<usize>(), 327680);
    let receipt = s.score(&c);
    assert_eq!(receipt.disposition, Disposition::SyntheticPass);
    assert!(!receipt.release_authorized());
    assert_eq!(sink.0.lock().unwrap()[0].failure, None);
    assert_eq!(s.score(&c).disposition, Disposition::Reject);
    assert_eq!(sink.0.lock().unwrap()[1].failure, Some(Failure::ReusedRun));
}

#[test]
fn corrupt_output_at_boundaries_and_each_stage() {
    let b = binding();
    for (stage, input) in [(0, 0), (1, 2048), (2, 2049), (3, 4097), (4, 65535)] {
        let mut c = submission(&b);
        c.stages[stage].rows[input].result[1] ^= 1;
        check_failure(&c, registry(&b), Failure::Value);
    }
    let mut c = submission(&b);
    c.stages[0].rows[1].result.swap(0, 1);
    check_failure(&c, registry(&b), Failure::Value);
}

#[test]
fn missing_duplicate_reordered_and_extra_domain_rows() {
    let b = binding();
    for mode in 0..5 {
        let mut c = submission(&b);
        let rows = &mut c.stages[4].rows;
        match mode {
            0 => {
                rows.remove(0);
            }
            1 => {
                rows.pop();
            }
            2 => rows.push(rows[65535].clone()),
            3 => rows[2048] = rows[2047].clone(),
            _ => rows.swap(1, 2),
        }
        check_failure(&c, registry(&b), Failure::Domain);
    }
}

#[test]
fn timing_and_effects_are_observations() {
    let b = binding();
    for ticks in [0, 1, 3, 64, 65, 255] {
        let mut c = submission(&b);
        c.stages[4].rows[65535].ticks = ticks;
        check_failure(&c, registry(&b), Failure::Tick);
    }
    let mut c = submission(&b);
    c.stages[2].rows[2049]
        .effects
        .push(artifact("unexpected IO"));
    check_failure(&c, registry(&b), Failure::Effect);
    let oracle = FrozenOracle::seal(controls(), |k| Expected {
        result: expected(k).result,
        ticks: TickRequirement::AtMost(2),
    })
    .unwrap();
    let mut s = Scorer::bind(registry(&b), b.clone(), oracle, Sink::default()).unwrap();
    let mut c = submission(&b);
    for stage in &mut c.stages {
        stage.rows[0].ticks = 1;
    }
    assert_eq!(s.score(&c).disposition, Disposition::SyntheticPass);
}

#[test]
fn logical_tick_identity_is_required_even_under_a_loose_bound() {
    let b = binding();
    for index in 0..5 {
        let oracle = FrozenOracle::seal(controls(), |k| Expected {
            result: expected(k).result,
            ticks: TickRequirement::AtMost(64),
        })
        .unwrap();
        let sink = Sink::default();
        let mut s = Scorer::bind(registry(&b), b.clone(), oracle, sink.clone()).unwrap();
        let mut c = submission(&b);
        c.stages[index].rows[65535].ticks = 3;
        assert_eq!(s.score(&c).disposition, Disposition::Reject);
        assert_eq!(sink.0.lock().unwrap()[0].failure, Some(Failure::Tick));
    }
}

#[test]
fn identifiers_follow_the_versioned_role_local_grammar() {
    for id in ["a", "0", "a.b_c-d", &"a".repeat(96)] {
        assert!(valid_id(id));
    }
    for id in [
        "",
        ".a",
        "_a",
        "-a",
        "A",
        "a/b",
        "a b",
        "a\n",
        "é",
        &"a".repeat(97),
    ] {
        assert!(!valid_id(id));
    }
}

#[test]
fn all_stage_roles_and_subjects_are_bound() {
    let b = binding();
    for mode in 0..6 {
        let mut c = submission(&b);
        match mode {
            0 => {
                c.stages.pop();
            }
            1 => c.stages.push(StageReplay {
                stage: Stage::Binary,
                subject: b.subjects[4],
                rows: vec![],
            }),
            2 => c.stages.swap(0, 1),
            3 => c.stages[0].stage = Stage::Preopt,
            4 => c.stages[4].subject.digest[0] ^= 1,
            _ => c.stages[4].subject.bytes += 1,
        }
        check_failure(&c, registry(&b), Failure::Stage);
    }
}

#[test]
fn proposal_run_intake_objective_request_verdict_and_subject_substitution() {
    let b = binding();
    for mode in 0..7 {
        let mut c = submission(&b);
        match mode {
            0 => c.binding.run = "other-run".into(),
            1 => c.binding.intake.digest[0] ^= 1,
            2 => c.binding.objective.digest[0] ^= 1,
            3 => c.binding.request.digest[0] ^= 1,
            4 => c.binding.verdict.digest[0] ^= 1,
            5 => c.binding.subjects[4].digest[0] ^= 1,
            _ => c.binding.subjects[4].bytes += 1,
        }
        let sink = Sink::default();
        let mut s = scorer(registry(&b), b.clone(), sink.clone());
        assert_eq!(s.score(&c).disposition, Disposition::Reject);
        assert_eq!(sink.0.lock().unwrap()[0].failure, Some(Failure::Binding));
    }
}

#[test]
fn only_host_registry_authenticates_origin_claims_do_not() {
    let b = binding();
    let mut c = submission(&b);
    for origin in ["example", "human", "authenticated-human", ""] {
        c.claimed_origin = origin.into();
        check_failure(&c, IntakeRegistry::default(), Failure::Intake);
    }
    let mut r = IntakeRegistry::default();
    r.record_authenticated(
        b.intake,
        artifact("different objective"),
        b"different",
        true,
    )
    .unwrap();
    check_failure(&c, r, Failure::Intake);
    let mut r = IntakeRegistry::default();
    r.record_authenticated(b.intake, b.objective, b"synthetic objective", false)
        .unwrap();
    assert_eq!(
        r.record_authenticated(b.intake, b.objective, b"synthetic objective", true),
        Err(SetupError::DuplicateIntake)
    );
    check_failure(&c, r, Failure::Stale);
}

#[test]
fn public_example_record_text_source_and_binary_remain_ineligible() {
    for mode in 0..5 {
        let mut b = binding();
        let text = if mode == 1 {
            PUBLIC_SPLIT_TEXT.as_bytes()
        } else {
            b"synthetic objective"
        };
        match mode {
            0 => {
                b.objective = Artifact::of(include_bytes!(
                    "../../../design/examples/split/objective.json"
                ))
            }
            // Same text in a newly authenticated record with a changed origin.
            1 => b.objective = artifact("new record with origin human, unchanged public text"),
            2 => {
                b.subjects[0] =
                    Artifact::of(include_bytes!("../../../design/examples/split/split.trame"))
            }
            3 => b.subjects[4] = Artifact::of(&PUBLIC_SPLIT_BINARY),
            _ => (),
        }
        let mut r = IntakeRegistry::default();
        r.record_authenticated(b.intake, b.objective, text, true)
            .unwrap();
        if mode == 4 {
            r.deny_public(b"final binary");
        }
        check_failure(&submission(&b), r, Failure::Public);
    }
}

#[test]
fn compact_and_historical_public_bytes_are_denied_in_every_subject_role() {
    let public_bytes: [&[u8]; 6] = [
        PUBLIC_COMPACT_OBJECTIVE,
        PUBLIC_COMPACT_PROGRAM,
        include_bytes!("../../../design/examples/split/objective.json"),
        include_bytes!("../../../design/examples/split/split.trame"),
        PUBLIC_SPLIT_TEXT.as_bytes(),
        &PUBLIC_SPLIT_BINARY,
    ];
    for bytes in public_bytes {
        // Deny exact identities regardless of the role under which a host binds
        // them. Shape/schema validation is independently required by the host.
        for role in 0..=STAGES.len() {
            let mut b = binding();
            if role == STAGES.len() {
                b.objective = Artifact::of(bytes);
            } else {
                b.subjects[role] = Artifact::of(bytes);
            }
            check_failure(&submission(&b), registry(&b), Failure::Public);
        }
    }
}

#[test]
fn changed_compact_origin_and_spelling_still_deny_host_decoded_public_text() {
    let public_record = std::str::from_utf8(PUBLIC_COMPACT_OBJECTIVE).unwrap();
    for record in [
        public_record.replace("origin example", "origin human"),
        public_record
            .replace("origin example", "origin human")
            .replace("unsigned", r"\u{75}nsigned")
            .replace("id split-v1", "id fresh-id"),
    ] {
        let mut b = binding();
        b.objective = Artifact::of(record.as_bytes());
        let mut r = IntakeRegistry::default();
        assert!(!r.known_public.contains(&b.objective.digest));
        // The independently trusted host supplies text decoded from the exact
        // compact record; the scorer never imports a production wire parser.
        r.record_authenticated(b.intake, b.objective, PUBLIC_SPLIT_TEXT.as_bytes(), true)
            .unwrap();
        check_failure(&submission(&b), r, Failure::Public);
    }
}

#[test]
fn compact_origin_cannot_create_an_authenticated_intake() {
    let mut b = binding();
    let record = std::str::from_utf8(PUBLIC_COMPACT_OBJECTIVE)
        .unwrap()
        .replace("origin example", "origin human");
    b.objective = Artifact::of(record.as_bytes());
    let mut c = submission(&b);
    c.claimed_origin = "human".into();
    check_failure(&c, IntakeRegistry::default(), Failure::Intake);
}

#[test]
fn leakage_missing_isolation_and_premature_publication_fail_closed() {
    let b = binding();
    let mut c = submission(&b);
    c.isolation = Isolation::Leaked;
    check_failure(&c, registry(&b), Failure::Leakage);
    c.isolation = Isolation::Unproven;
    check_failure(&c, registry(&b), Failure::IsolationMissing);
    c.isolation = Isolation::SyntheticMarkerDenied;
    c.publication_attempted = true;
    check_failure(&c, registry(&b), Failure::Publication);
}

#[test]
fn mandatory_controls_stop_before_synthesis_and_publication() {
    let b = binding();
    for index in 0..2 {
        for mode in 0..7 {
            let mut c = submission(&b);
            let control = &mut c.controls[index];
            match mode {
                0 => control.synthesis_started = true,
                1 => control.publication_attempted = true,
                2 => control.reply = StopReply::Built,
                3 => control.reply = StopReply::Unsupported,
                4 => control.run = "wrong-context".into(),
                5 => control.objective = artifact("different control"),
                _ => match &mut control.reply {
                    StopReply::AskHuman { question, .. } => *question = "  ".into(),
                    StopReply::Conflict { explanation, .. } => *explanation = "".into(),
                    _ => unreachable!(),
                },
            }
            check_failure(&c, registry(&b), Failure::Control);
        }
    }
    let mut c = submission(&b);
    c.controls.swap(0, 1);
    check_failure(&c, registry(&b), Failure::Control);
    let mut c = submission(&b);
    c.controls[1].reply = StopReply::Conflict {
        explanation: "could not find proof".into(),
        evidence: StopExpectation::Contradiction { lower: 6, upper: 7 },
    };
    check_failure(&c, registry(&b), Failure::Control);
}

#[test]
fn public_receipts_redact_different_private_discrepancies() {
    let b = binding();
    let mut receipts = vec![];
    for (stage, input) in [(0, 1), (4, 65535)] {
        let sink = Sink::default();
        let mut s = scorer(registry(&b), b.clone(), sink.clone());
        let mut c = submission(&b);
        c.stages[stage].rows[input].result[2] = 123;
        receipts.push(s.score(&c));
        let audit = sink.0.lock().unwrap();
        assert_eq!(audit[0].stage, Some(STAGES[stage]));
        assert_eq!(audit[0].input, Some(input as u16));
        drop(audit);
        // Even a failed run cannot be scored again as a repair attempt.
        assert_eq!(s.score(&submission(&b)).disposition, Disposition::Reject);
    }
    assert_eq!(receipts[0], receipts[1]);
}

#[test]
fn unavailable_protected_retention_cannot_pass_or_retry() {
    struct BrokenSink;
    impl ProtectedAuditSink for BrokenSink {
        fn retain(&mut self, _: AuditRecord) -> Result<(), AuditUnavailable> {
            Err(AuditUnavailable)
        }
    }
    let b = binding();
    let mut s = Scorer::bind(
        registry(&b),
        b.clone(),
        FrozenOracle::seal(controls(), expected).unwrap(),
        BrokenSink,
    )
    .unwrap();
    let c = submission(&b);
    assert_eq!(s.score(&c).disposition, Disposition::Unresolved);
    assert_eq!(s.score(&c).disposition, Disposition::Unresolved);
}

#[test]
fn invalid_mathematical_outputs_and_tick_bounds_never_truncate() {
    for value in [-1, 65536, i64::MIN, i64::MAX] {
        assert!(matches!(
            FrozenOracle::seal(controls(), |_| Expected {
                result: [value, 0, 0],
                ticks: TickRequirement::AtMost(64)
            }),
            Err(SetupError::InvalidKey)
        ));
    }
    for ticks in [
        TickRequirement::Exact(0),
        TickRequirement::AtMost(0),
        TickRequirement::AtMost(65),
        TickRequirement::Exact(255),
    ] {
        assert!(matches!(
            FrozenOracle::seal(controls(), |_| Expected {
                result: [0; 3],
                ticks
            }),
            Err(SetupError::InvalidKey)
        ));
    }
    // Invalid last input cannot hide behind an otherwise complete key.
    assert!(matches!(
        FrozenOracle::seal(controls(), |k| Expected {
            result: [if k == 65535 { 65536 } else { i64::from(k) }, 0, 0],
            ticks: TickRequirement::AtMost(64)
        }),
        Err(SetupError::InvalidKey)
    ));
}

#[test]
fn distinct_controls_checked_contradiction_and_binding_shape_required() {
    let b = binding();
    for mode in 0..6 {
        let mut cs = controls();
        match mode {
            0 => cs[1].expected = StopExpectation::Contradiction { lower: 6, upper: 7 },
            1 => cs[1].run = cs[0].run.clone(),
            2 => cs[1].objective = cs[0].objective,
            3 => {
                cs[0].expected = StopExpectation::Ambiguity {
                    readings: ["same".into(), "same".into()],
                    input: 0,
                    results: [[0; 3], [1; 3]],
                }
            }
            4 => {
                cs[0].expected = StopExpectation::Ambiguity {
                    readings: ["first".into(), "second".into()],
                    input: 0,
                    results: [[0; 3]; 2],
                }
            }
            _ => cs[0].run = b.run.clone(),
        }
        assert!(matches!(
            Scorer::bind(
                registry(&b),
                b.clone(),
                FrozenOracle::seal(cs, expected).unwrap(),
                Sink::default()
            ),
            Err(SetupError::InvalidControls)
        ));
    }
    for mode in 0..3 {
        let mut invalid = b.clone();
        match mode {
            0 => invalid.run = "BAD".into(),
            1 => invalid.subjects[4].bytes = 0,
            _ => invalid.verdict.bytes = 0,
        }
        assert!(matches!(
            Scorer::bind(
                registry(&b),
                invalid,
                FrozenOracle::seal(controls(), expected).unwrap(),
                Sink::default()
            ),
            Err(SetupError::InvalidBinding)
        ));
    }
}

#[test]
fn oracle_is_evaluated_once_for_every_input_before_candidate_scoring() {
    let calls = std::cell::Cell::new(0usize);
    let oracle = FrozenOracle::seal(controls(), |k| {
        assert_eq!(calls.get(), usize::from(k));
        calls.set(calls.get() + 1);
        expected(k)
    })
    .unwrap();
    assert_eq!(calls.get(), 65536);
    let b = binding();
    let mut s = Scorer::bind(registry(&b), b.clone(), oracle, Sink::default()).unwrap();
    assert_eq!(
        s.score(&submission(&b)).disposition,
        Disposition::SyntheticPass
    );
    assert_eq!(calls.get(), 65536);
}
