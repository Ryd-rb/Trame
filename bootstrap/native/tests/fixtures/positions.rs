#[test]
fn fixed_point_transfers_all_locals_and_bit_folds_keep_the_actual_return() {
    fn run<const TRACE: bool>(
        data: &[u8],
        start: u64,
        left: u64,
        fold: bool,
        limit: u64,
    ) -> (Result<(u64,), Fault>, u64) {
        let mut regions = [Region::input(data, 8).unwrap()];
        let mut m = Machine::<TRACE>::new(&mut regions, limit).unwrap();
        let p = m.base(0).unwrap();
        let result = if fold {
            positions::v_fold(&mut m, p, start, left, 0)
        } else {
            positions::v_chase(&mut m, p, 4, start, left)
        };
        (result, m.ticks())
    }

    for words in [
        [1, 2, 3, 3],
        [1, 0, 2, 3],
        [1, 4, 0, 3],
        [u64::MAX, 0, 3, 2],
    ] {
        let data = words
            .into_iter()
            .flat_map(u64::to_le_bytes)
            .collect::<Vec<_>>();
        for bytes in [8, 31, 32] {
            let input = &data[..bytes];
            for (start, left, fold) in [
                (0, 4, false),
                (1, 3, false),
                (0, 0, false),
                (0, 2, false),
                (3, 4, false),
                (5, 2, false),
                (0, 1, true),
                (3, u64::MAX, true),
                (4, 7, true),
                (5, 7, true),
            ] {
                let expected = |limit| run::<true>(input, start, left, fold, limit);
                let end = expected(1024);
                if fold && start <= bytes as u64 / 8 {
                    assert_eq!(end.0, Ok((777,)));
                }
                for limit in (0..=end.1 + 1).chain([u64::MAX]) {
                    assert_eq!(
                        run::<false>(input, start, left, fold, limit),
                        expected(limit)
                    );
                }
            }
        }
    }
}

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

#[test]
fn fused_helper_keeps_arithmetic_fault_sites_and_the_store_that_preceded_it() {
    fn read<const TRACE: bool>(
        x: u64,
        shift: u64,
        d: u64,
        limit: u64,
    ) -> (Result<(u64,), Fault>, u64, [u8; 16]) {
        let mut bytes = [0; 16];
        let mut regions = [Region::owned(&mut bytes, 8).unwrap()];
        let mut m = Machine::<TRACE>::new(&mut regions, limit).unwrap();
        let p = m.base(0).unwrap();
        let answer = positions::v_indirect(&mut m, p, x, shift, d);
        (answer, m.ticks(), bytes)
    }
    for (x, shift, d, answer, completed) in [
        (0, 0, 1, Ok((91,)), 12),
        (4, 1, 2, Ok((0,)), 12),
        (1, 256, 0, Err(Fault::Integer), 3),
        (1, 64, 0, Err(Fault::Shift), 4),
        (1, 0, 0, Err(Fault::Integer), 5),
        (u64::MAX, 0, 1, Err(Fault::Integer), 6),
        (3, 0, 1, Err(Fault::Position), 8),
        (2, 0, 1, Err(Fault::Access), 10),
    ] {
        let expected = read::<true>(x, shift, d, u64::MAX);
        assert_eq!((expected.0, expected.1), (answer, completed));
        assert_eq!(expected.2[..8], 91u64.to_le_bytes());
        for limit in 0..=completed + 1 {
            assert_eq!(
                read::<true>(x, shift, d, limit),
                read::<false>(x, shift, d, limit)
            );
        }
    }
}

#[test]
fn unequal_incoming_costs_and_two_arms_to_one_target() {
    fn run<const TRACE: bool>(
        x: u64,
        a: u64,
        b: u64,
        limit: u64,
    ) -> (Result<(u64,), Fault>, u64, u64) {
        let mut bytes = [0; 8];
        let mut regions = [Region::owned(&mut bytes, 8).unwrap()];
        let mut m = Machine::<TRACE>::new(&mut regions, limit).unwrap();
        let p = m.base(0).unwrap();
        let answer = positions::v_paths(&mut m, p, x, a, b);
        (answer, m.ticks(), u64::from_le_bytes(bytes))
    }

    for (x, extra) in [(0, 2), (1, 0)] {
        for (a, b, answer, cost, stored) in [
            (2, 9, Ok((4,)), 13, 4),
            (9, 2, Ok((2,)), 13, 2),
            (0, 1, Err(Fault::Integer), 6, 17),
            (1, u64::MAX, Err(Fault::Integer), 7, 17),
        ] {
            assert_eq!(
                run::<true>(x, a, b, u64::MAX),
                (answer, cost + extra, stored)
            );
            for limit in (0..=cost + extra + 1).chain([u64::MAX]) {
                assert_eq!(run::<false>(x, a, b, limit), run::<true>(x, a, b, limit));
            }
        }
    }
}

#[test]
fn nested_loops_with_unequal_entry_costs_and_two_outer_backedges() {
    fn run<const TRACE: bool>(
        rounds: u64,
        width: u64,
        stop: u64,
        limit: u64,
    ) -> (Result<(u64,), Fault>, u64, u64) {
        let mut bytes = [0; 8];
        let mut regions = [Region::owned(&mut bytes, 8).unwrap()];
        let mut m = Machine::<TRACE>::new(&mut regions, limit).unwrap();
        let p = m.base(0).unwrap();
        let answer = positions::v_nested(&mut m, p, rounds, width, stop);
        (answer, m.ticks(), u64::from_le_bytes(bytes))
    }

    for rounds in 0..=4 {
        for width in 0..=4 {
            for stop in 0..=5 {
                let per_round = if (1..=width).contains(&stop) {
                    width - stop + 1
                } else {
                    width
                };
                let total = rounds * per_round;
                let (answer, cost, last) = run::<true>(rounds, width, stop, u64::MAX);
                assert_eq!((answer, last), (Ok((total,)), total));
                for limit in (0..=cost + 1).chain([u64::MAX]) {
                    assert_eq!(
                        run::<false>(rounds, width, stop, limit),
                        run::<true>(rounds, width, stop, limit)
                    );
                }
            }
        }
    }
}

#[test]
fn shifted_offsets_survive_backedges_and_repeated_calls() {
    fn walk<const TRACE: bool>(count: u64, limit: u64) -> (Result<(u64,), Fault>, u64, [u8; 40]) {
        let mut bytes = [0; 40];
        let mut regions = [Region::owned(&mut bytes, 8).unwrap()];
        let mut m = Machine::<TRACE>::new(&mut regions, limit).unwrap();
        let p = m.base(0).unwrap();
        let answer = positions::v_walk(&mut m, p, count);
        (answer, m.ticks(), bytes)
    }
    for count in (0..=5).chain([u64::MAX]) {
        let expected = walk::<true>(count, u64::MAX);
        assert_eq!(
            expected.0,
            if count < 5 {
                Ok((count * 8,))
            } else {
                Err(Fault::Access)
            }
        );
        for i in 1..=count.min(4) as usize {
            assert_eq!(expected.2[i * 8..i * 8 + 8], ((i * 8) as u64).to_le_bytes());
        }
        for limit in 0..=expected.1 + 1 {
            assert_eq!(walk::<false>(count, limit), walk::<true>(count, limit));
        }
    }
}
