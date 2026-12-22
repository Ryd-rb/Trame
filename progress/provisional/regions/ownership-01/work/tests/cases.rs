use std::collections::BTreeSet;
use trame_regions_provisional::*;

fn split_goal() -> SeparationGoal {
    SeparationGoal {
        subject: b"exact-fixture-stage-v1".to_vec(),
        allocation: 0,
        left: [Affine::constant(0), Affine::K],
        right: [Affine::K, Affine::constant(2048)],
        domain: (0, 2048),
    }
}
fn proof(goal: &SeparationGoal) -> SeparationProof {
    SeparationProof {
        goal: goal.clone(),
        weights: [0, 1, 1, 0],
    }
}
fn buffer() -> (Ledger, Pointer) {
    let mut l = Ledger::default();
    let p = l
        .allocate(0, 2048, 8, 4096, Some("pool".into()), Some(0xa5))
        .unwrap();
    (l, p)
}
fn range(a: u64, b: u64) -> Range {
    Range::new(a, b).unwrap()
}

#[test]
fn a15_checked_proof_rescues_unknown_borrower_independent_of_producer() {
    let goal = split_goal();
    assert!(matches!(
        check_separation(&goal, None),
        ProofStatus::Open(_)
    ));
    let external = proof(&goal);
    let automated = proof(&goal);
    assert_eq!(
        check_separation(&goal, Some(&external)),
        ProofStatus::Closed
    );
    assert_eq!(
        check_separation(&goal, Some(&external)),
        check_separation(&goal, Some(&automated))
    );
    for k in [0, 2048] {
        let endpoint = SeparationGoal {
            domain: (k, k),
            ..goal.clone()
        };
        assert_eq!(
            check_separation(&endpoint, Some(&proof(&endpoint))),
            ProofStatus::Closed
        );
    }
}
#[test]
fn a16_stale_proof_and_overlap_witness() {
    let old = SeparationGoal {
        left: [Affine::constant(0), Affine::constant(1024)],
        right: [Affine::constant(1024), Affine::constant(2048)],
        domain: (1024, 1024),
        ..split_goal()
    };
    let changed = SeparationGoal {
        left: [Affine::constant(0), Affine::constant(1025)],
        ..old.clone()
    };
    assert_eq!(
        check_separation(&changed, Some(&proof(&old))),
        ProofStatus::Invalid("stale goal binding")
    );
    assert!(overlap_witness(&changed, 1024, 1024));
    assert!(matches!(
        check_separation(&changed, Some(&proof(&changed))),
        ProofStatus::Invalid(_)
    ));
}
#[test]
fn a17_bare_success_has_no_evidence_port() {
    let goal = split_goal();
    for k in [0, 2048] {
        assert!(!overlap_witness(&goal, k, 1024));
    }
    assert!(matches!(
        check_separation(&goal, None),
        ProofStatus::Open(_)
    ));
}
#[test]
fn a18_lifetime_and_access_remain_open() {
    let goal = split_goal();
    let report = assess_snapshot(&goal, Some(&proof(&goal)), None);
    assert!(!report.complete());
    assert_eq!(report.obligations()[0], &ProofStatus::Closed);
    assert!(matches!(report.obligations()[1], ProofStatus::Open(_)));
    let (l, p) = buffer();
    assert_eq!(p.allocation, goal.allocation);
    assert!(assess_snapshot(&goal, Some(&proof(&goal)), Some((&l, 0))).complete());
}
#[test]
fn proof_mutations_and_invalid_ranges_do_not_close() {
    let goal = split_goal();
    for weights in [[0, 0, 0, 0], [0, 1, 0, 0], [0, 0, 1, 0], [1, 1, 1, 1]] {
        let bad = SeparationProof {
            goal: goal.clone(),
            weights,
        };
        assert!(matches!(
            check_separation(&goal, Some(&bad)),
            ProofStatus::Invalid(_)
        ));
    }
    let stale = SeparationGoal {
        subject: b"changed-contract".to_vec(),
        ..goal.clone()
    };
    assert!(matches!(
        check_separation(&stale, Some(&proof(&goal))),
        ProofStatus::Invalid(_)
    ));
    let reversed = SeparationGoal {
        domain: (2048, 0),
        ..goal.clone()
    };
    assert!(matches!(
        check_separation(&reversed, Some(&proof(&reversed))),
        ProofStatus::Invalid(_)
    ));
    let bad = SeparationGoal {
        left: [Affine::constant(-1), Affine::K],
        ..goal
    };
    assert!(matches!(
        check_separation(&bad, Some(&proof(&bad))),
        ProofStatus::Invalid(_)
    ));
}
#[test]
fn a19_all_65536_original_inputs_at_five_explicit_fixture_stages() {
    let stages = vec![
        SplitProgram {
            input_mask: u16::MAX,
            failure_stores: vec![]
        };
        5
    ];
    assert_eq!(verify_split_stages(&stages), Ok(vec![[63487, 2049]; 5]));
    assert!(verify_split_stages(&[]).is_err());
}
#[test]
fn a20_original_input_before_narrowing() {
    let broken = SplitProgram {
        input_mask: 4095,
        failure_stores: vec![],
    };
    assert!(!broken.execute(4097).invalid);
    let err = verify_split_stages(&[broken]).unwrap_err();
    assert_eq!(err.input, 4096);
    assert!(err.reason.contains("original input"));
}
#[test]
fn a21_restore_does_not_erase_store_effect() {
    let p = SplitProgram {
        input_mask: u16::MAX,
        failure_stores: vec![(0, 0), (0, 0xa5)],
    };
    assert_eq!(p.execute(2049).stores.len(), 2);
    assert_eq!(
        verify_split_stages(&[p]).unwrap_err().reason,
        "forbidden store, even if restored"
    );
}
#[test]
fn a24_subrange_recovery_cannot_free_whole_allocation() {
    let (mut l, p) = buffer();
    let first = l
        .publish(0, 1, p.allocation, range(0, 1024), Share::ONE)
        .unwrap();
    let second = l
        .publish(0, 2, p.allocation, range(1024, 2048), Share::ONE)
        .unwrap();
    l.receive(1, first).unwrap();
    l.receive(2, second).unwrap();
    let back = l
        .publish(1, 0, p.allocation, range(0, 1024), Share::ONE)
        .unwrap();
    l.receive(0, back).unwrap();
    assert_eq!(
        l.free(0, p, "pool"),
        Err(Error::Violation("whole allocation recovery required"))
    );
    l.store(2, Pointer { offset: 1024, ..p }, 1, &[9]).unwrap();
    l.check_conservation().unwrap();
}
#[test]
fn a25_no_memory_service_and_a26_hidden_error_allocator() {
    let mut functions = vec![
        Function {
            name: "entry".into(),
            body: vec![Operation::Branch(
                vec![Operation::Local],
                vec![Operation::Call("error".into())],
            )],
        },
        Function {
            name: "error".into(),
            body: vec![Operation::Local],
        },
    ];
    assert_eq!(
        dependency_closure(&functions, &["entry".into()], &BTreeSet::new()),
        Ok(BTreeSet::new())
    );
    functions[1]
        .body
        .push(Operation::Service("allocator".into()));
    assert_eq!(
        dependency_closure(&functions, &["entry".into()], &BTreeSet::new()),
        Err(Error::Violation(
            "unavailable memory service on linked path"
        ))
    );
    let services = BTreeSet::from(["allocator".into()]);
    assert_eq!(
        dependency_closure(&functions, &["entry".into()], &services),
        Ok(services)
    );
}
#[test]
fn dependency_cycles_startup_and_malformed_dead_helpers() {
    let functions = vec![
        Function {
            name: "a".into(),
            body: vec![Operation::Call("b".into())],
        },
        Function {
            name: "b".into(),
            body: vec![Operation::Call("a".into())],
        },
        Function {
            name: "startup".into(),
            body: vec![Operation::Service("runtime".into())],
        },
    ];
    assert!(dependency_closure(&functions, &["a".into()], &BTreeSet::new()).is_ok());
    assert!(
        dependency_closure(
            &functions,
            &["a".into(), "startup".into()],
            &BTreeSet::new()
        )
        .is_err()
    );
    let mut bad = functions.clone();
    bad.push(Function {
        name: "dead".into(),
        body: vec![Operation::Call("missing".into())],
    });
    assert!(dependency_closure(&bad, &["a".into()], &BTreeSet::new()).is_err());
    bad = functions.clone();
    bad.push(functions[0].clone());
    assert!(dependency_closure(&bad, &["a".into()], &BTreeSet::new()).is_err());
    assert!(dependency_closure(&functions, &[], &BTreeSet::new()).is_err());
}
#[test]
fn a76_put_inclusive_guard_is_rejected_at_2048_no_write_on_correct_path() {
    let (mut l, p) = buffer();
    assert_eq!(
        execute_put(&mut l, 0, p, 2048, 17, false).unwrap(),
        vec![
            PutEvent::Decision {
                tick: 2,
                taken: false
            },
            PutEvent::Exit { tick: 3, status: 1 }
        ]
    );
    assert_eq!(
        execute_put(&mut l, 0, p, 2048, 17, true),
        Err(Error::Violation("out of bounds"))
    );
    assert_eq!(l.load(0, p, 1, 1).unwrap(), vec![0xa5]);
}
#[test]
fn put_normative_boundaries_wide_inputs_and_all_bytes() {
    let (mut l, p) = buffer();
    for i in [0, 7, 2047] {
        for x in 0..=u8::MAX {
            assert_eq!(
                execute_put(&mut l, 0, p, i, x, false).unwrap(),
                vec![
                    PutEvent::Decision {
                        tick: 2,
                        taken: true
                    },
                    PutEvent::Store {
                        tick: 5,
                        offset: i,
                        value: x
                    },
                    PutEvent::Exit { tick: 6, status: 0 }
                ]
            );
            assert_eq!(
                l.load(0, Pointer { offset: i, ..p }, 1, 1).unwrap(),
                vec![x]
            );
        }
    }
    for i in [2048, 2049, 4097, 9007199254740993, u64::MAX] {
        assert_eq!(
            execute_put(&mut l, 0, p, i, 18, false).unwrap().last(),
            Some(&PutEvent::Exit { tick: 3, status: 1 })
        );
    }
}
#[test]
fn dyad_canonical_scaling_and_resource_limits() {
    let half = Share::new(1, 1).unwrap();
    assert_eq!(half.add_exact(half), Ok(Share::ONE));
    assert_eq!(Share::ONE.subtract(half), Ok(half));
    assert!(Share::ZERO.subtract(half).is_err());
    assert!(Share::ONE.add_exact(half).is_err());
    for (n, e) in [(0, 1), (2, 2), (3, 1)] {
        assert!(Share::new(n, e).is_err());
    }
    assert!(matches!(Share::new(1, 64), Err(Error::Unsupported(_))));
    let tiny = Share::new(1, 63).unwrap();
    assert_eq!(
        Share::ONE.subtract(tiny).unwrap().add_exact(tiny),
        Ok(Share::ONE)
    );
}
#[test]
fn fractional_reads_need_initialization_and_writes_need_full_share() {
    let (mut l, p) = buffer();
    let t = l
        .publish(
            0,
            1,
            p.allocation,
            range(0, 1024),
            Share::new(1, 1).unwrap(),
        )
        .unwrap();
    l.receive(1, t).unwrap();
    assert_eq!(l.load(0, p, 1, 1).unwrap(), vec![0xa5]);
    assert_eq!(l.load(1, p, 1, 1).unwrap(), vec![0xa5]);
    assert!(l.store(0, p, 1, &[0]).is_err());
    assert!(l.store(1, p, 1, &[0]).is_err());
    l.check_conservation().unwrap();
}
#[test]
fn initialization_alignment_one_past_and_nonwrapping_ranges() {
    let mut l = Ledger::default();
    let p = l.allocate(0, 8, 8, 4096, None, None).unwrap();
    assert_eq!(
        l.load(0, p, 1, 1),
        Err(Error::Violation("uninitialized read"))
    );
    l.store(0, p, 1, &[4]).unwrap();
    assert_eq!(l.load(0, p, 1, 1).unwrap(), vec![4]);
    assert_eq!(
        l.load(0, p, 1, 2),
        Err(Error::Violation("uninitialized read"))
    );
    assert!(l.store(0, Pointer { offset: 1, ..p }, 2, &[0, 0]).is_err());
    let past = l.offset(p, 8).unwrap();
    assert!(l.store(0, past, 1, &[0]).is_err());
    assert!(l.offset(p, -1).is_err());
    assert!(l.offset(p, i128::MAX).is_err());
    assert!(
        l.offset(
            Pointer {
                offset: u64::MAX,
                ..p
            },
            -1
        )
        .is_err()
    );
    assert!(
        l.load(
            0,
            Pointer {
                offset: u64::MAX,
                ..p
            },
            1,
            2
        )
        .is_err()
    );
    assert!(l.allocate(0, 8, 8, u64::MAX - 7, None, None).is_err());
    assert!(matches!(
        l.allocate(0, 65537, 1, 0, None, None),
        Err(Error::Unsupported(_))
    ));
}
#[test]
fn publication_early_receiver_write_sender_alias_and_stale_generation() {
    let (mut l, p) = buffer();
    l.store(0, p, 1, &[1]).unwrap();
    let t = l
        .publish(0, 1, p.allocation, range(0, 1024), Share::ONE)
        .unwrap();
    assert!(l.store(0, p, 1, &[2]).is_err());
    assert!(l.store(1, p, 1, &[2]).is_err());
    assert!(l.receive(2, t).is_err());
    l.receive(1, t).unwrap();
    l.store(1, p, 1, &[3]).unwrap();
    assert!(l.receive(1, t).is_err());
    // Sender is still active and owns the disjoint suffix.
    l.store(0, Pointer { offset: 1024, ..p }, 1, &[4]).unwrap();
    let back = l
        .publish(1, 0, p.allocation, range(0, 1024), Share::ONE)
        .unwrap();
    l.receive(0, back).unwrap();
    l.store(0, p, 1, &[5]).unwrap();
    l.check_conservation().unwrap();
}
#[test]
fn failed_range_transfer_is_transactional_and_never_duplicates_rights() {
    let (mut l, p) = buffer();
    let t = l
        .publish(0, 1, p.allocation, range(0, 1024), Share::ONE)
        .unwrap();
    l.receive(1, t).unwrap();
    assert!(
        l.publish(0, 2, p.allocation, range(1000, 1050), Share::ONE)
            .is_err()
    );
    l.store(0, Pointer { offset: 1024, ..p }, 1, &[1]).unwrap();
    l.check_conservation().unwrap();
    assert!(
        l.publish(1, 2, p.allocation, range(0, 1025), Share::ONE)
            .is_err()
    );
    l.store(1, p, 1, &[2]).unwrap();
}
#[test]
fn disposal_and_reused_physical_address_do_not_revive_stale_pointers() {
    let (mut l, p) = buffer();
    assert!(l.free(1, p, "pool").is_err());
    assert!(l.free(0, p, "other").is_err());
    assert!(l.free(0, Pointer { offset: 1, ..p }, "pool").is_err());
    l.free(0, p, "pool").unwrap();
    let fresh = l
        .allocate(0, 2048, 8, 4096, Some("pool".into()), Some(0xa5))
        .unwrap();
    assert_ne!(fresh.allocation, p.allocation);
    assert!(l.store(0, p, 1, &[1]).is_err());
    l.store(0, fresh, 1, &[2]).unwrap();
    assert!(l.free(0, p, "pool").is_err());
    l.check_conservation().unwrap();
}
#[test]
fn stale_disjointness_does_not_authorize_retired_lifetime() {
    let goal = split_goal();
    let (mut l, p) = buffer();
    l.free(0, p, "pool").unwrap();
    let report = assess_snapshot(&goal, Some(&proof(&goal)), Some((&l, 0)));
    assert!(!report.complete());
    assert!(matches!(report.obligations()[1], ProofStatus::Invalid(_)));
}

#[test]
fn decimal_shares_reject_transport_ambiguity_without_rounding() {
    assert_eq!(Share::from_decimal("1", "1"), Share::new(1, 1));
    for (n, e) in [
        ("01", "1"),
        ("1", "01"),
        ("-1", "0"),
        ("1e0", "0"),
        (" 1", "0"),
        ("1", "+0"),
        ("", "0"),
        ("١", "0"),
    ] {
        assert!(matches!(Share::from_decimal(n, e), Err(Error::Invalid(_))));
    }
    assert!(matches!(
        Share::from_decimal("1", "64"),
        Err(Error::Unsupported(_))
    ));
    assert!(matches!(
        Share::from_decimal("18446744073709551616", "65"),
        Err(Error::Unsupported(_))
    ));
}
#[test]
fn typed_access_derives_alignment_and_checks_boolean_encoding() {
    let (mut l, p) = buffer();
    l.store_typed(0, p, ScalarType::Integer(32), &[1, 0, 0, 0])
        .unwrap();
    assert_eq!(
        l.load_typed(0, p, ScalarType::Integer(32)).unwrap(),
        vec![1, 0, 0, 0]
    );
    assert!(
        l.store_typed(
            0,
            Pointer { offset: 1, ..p },
            ScalarType::Integer(32),
            &[0; 4]
        )
        .is_err()
    );
    assert!(l.store_typed(0, p, ScalarType::Bool, &[2]).is_err());
    l.store(0, p, 1, &[2]).unwrap();
    assert_eq!(
        l.load_typed(0, p, ScalarType::Bool),
        Err(Error::Violation("invalid Boolean encoding"))
    );
    assert!(l.load_typed(0, p, ScalarType::Integer(7)).is_err());
    assert!(l.store_typed(0, p, ScalarType::Bool, &[]).is_err());
}
#[test]
fn snapshot_liveness_is_bound_to_allocation_identity_and_size() {
    let goal = split_goal();
    let mut l = Ledger::default();
    l.allocate(0, 1, 1, 0, None, Some(0)).unwrap();
    assert!(!assess_snapshot(&goal, Some(&proof(&goal)), Some((&l, 0))).complete());
    let (l, _) = buffer();
    let missing = SeparationGoal {
        allocation: 999,
        ..goal
    };
    assert!(!assess_snapshot(&missing, Some(&proof(&missing)), Some((&l, 0))).complete());
}
