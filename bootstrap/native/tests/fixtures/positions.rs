fn execute<const TRACE: bool>(
    len: usize,
    which: u64,
    shift: u64,
    denominator: u64,
    budget: u64,
) -> (Result<(u64,), Fault>, u64, [u8; 16]) {
    let mut bytes = [0xff; 16];
    let mut regions = [Region::owned(&mut bytes[..len], 8).unwrap()];
    let mut m = Machine::<TRACE>::new(&mut regions, budget).unwrap();
    let p = m.base(0).unwrap();
    let answer = positions::v_probe(&mut m, p, which, shift, denominator);
    (answer, m.ticks(), bytes)
}

#[test]
fn joined_pointers_and_faults_after_stores_preserve_the_completed_prefix() {
    for (len, which, shift, denominator, answer) in [
        (16, 0, 4, 2, Ok((2,))),
        (16, 1, 4, 2, Ok((10,))),
        (16, 2, 4, 2, Err(Fault::Access)),
        (8, 1, 4, 2, Err(Fault::Position)),
        (16, 1, 64, 0, Err(Fault::Shift)),
        (16, 1, 256, 1, Err(Fault::Integer)),
        (16, 1, 1, 0, Err(Fault::Integer)),
    ] {
        let expected = execute::<true>(len, which, shift, denominator, u64::MAX);
        assert_eq!(expected.0, answer);
        if which == 1 && len == 16 {
            assert_eq!(expected.2[..8], 77u64.to_le_bytes());
            assert_eq!(expected.2[8..], 8u64.to_le_bytes());
        }
        for budget in 0..=expected.1 + 1 {
            assert_eq!(
                execute::<true>(len, which, shift, denominator, budget),
                execute::<false>(len, which, shift, denominator, budget)
            );
        }
    }
}
