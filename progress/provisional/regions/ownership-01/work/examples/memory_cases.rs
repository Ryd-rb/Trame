use trame_regions_provisional::*;

fn main() -> Result<()> {
    let goal = SeparationGoal {
        subject: b"public split development fixture".to_vec(),
        allocation: 0,
        left: [Affine::constant(0), Affine::K],
        right: [Affine::K, Affine::constant(2048)],
        domain: (0, 2048),
    };
    let proof = SeparationProof {
        goal: goal.clone(),
        weights: [0, 1, 1, 0],
    };
    assert_eq!(check_separation(&goal, Some(&proof)), ProofStatus::Closed);
    assert!(!assess_snapshot(&goal, Some(&proof), None).complete());
    let mut ledger = Ledger::default();
    let pointer = ledger.allocate(0, 2048, 8, 4096, None, Some(0xa5))?;
    assert!(assess_snapshot(&goal, Some(&proof), Some((&ledger, 0))).complete());
    let transfer = ledger.publish(0, 1, pointer.allocation, Range::new(0, 1024)?, Share::ONE)?;
    ledger.receive(1, transfer)?;
    ledger.store_typed(1, pointer, ScalarType::Integer(8), &[7])?;
    assert!(
        ledger
            .store_typed(0, pointer, ScalarType::Integer(8), &[8])
            .is_err()
    );
    ledger.check_conservation()?;
    let stages = vec![
        SplitProgram {
            input_mask: u16::MAX,
            failure_stores: vec![]
        };
        5
    ];
    let coverage = verify_split_stages(&stages).expect("exact finite fixture replay");
    println!(
        "Checked separation; missing lifetime stays open; ordered early transfer; five fixture stages: {coverage:?}"
    );
    println!(
        "Development evidence only; symbolic/UM-S integration and independent review remain open."
    );
    Ok(())
}
