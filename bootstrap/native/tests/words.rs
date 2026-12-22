#![forbid(unsafe_code)]
use trame_native_bootstrap::{Fault, Machine, Region, bitset, hash_map, vector};

#[derive(Debug, Clone, Copy)]
enum Grant {
    Full,
    Input,
    Short,
    NoWrite,
    NoRead,
    Weak,
    Marks,
    Foreign,
}
type ResultRecord = (Result<u64, Fault>, u64, [u8; 23], [bool; 23]);
fn access<const TRACE: bool>(
    mode: Grant,
    offset: i128,
    index: u64,
    write: bool,
    limit: u64,
) -> ResultRecord {
    let mut bytes = [0x3c; 23];
    let mut marks = [true; 23];
    let unrelated = [0u8; 16];
    let mut other = [Region::input(&unrelated, 8).unwrap()];
    let other = Machine::<false>::new(&mut other, 1).unwrap();
    let mut regions = [match mode {
        Grant::Input => Region::input(&bytes, 8),
        Grant::Short => Region::owned(&mut bytes[..16], 8),
        Grant::Weak => Region::owned(&mut bytes, 4),
        Grant::NoWrite => Region::owned(&mut bytes, 8).unwrap().restrict(0..23, 0..8),
        Grant::NoRead => Region::owned(&mut bytes, 8).unwrap().restrict(8..23, 0..23),
        Grant::Marks => Region::uninitialized(&mut bytes, &mut marks, 8),
        _ => Region::owned(&mut bytes, 8),
    }
    .unwrap()];
    let mut m = Machine::<TRACE>::new(&mut regions, limit).unwrap();
    let p = if matches!(mode, Grant::Foreign) {
        other.base(0).unwrap()
    } else {
        m.off(m.base(0).unwrap(), offset).unwrap()
    };
    let result = if write {
        vector::v_write(&mut m, p, index, 0x0102_0304_0506_0708).map(|()| 0)
    } else {
        vector::v_read(&mut m, p, index).map(|(x,)| x)
    };
    (result, m.ticks(), bytes, marks)
}

#[test]
fn single_word_probes_match_exact_failure_order() {
    for mode in [
        Grant::Full,
        Grant::Short,
        Grant::Input,
        Grant::Weak,
        Grant::NoRead,
        Grant::NoWrite,
        Grant::Marks,
        Grant::Foreign,
    ] {
        for offset in [0, 1, 8, 16] {
            for index in [0, 1, 2, 3, (1 << 61) - 1, 1 << 61, u64::MAX] {
                for write in [false, true] {
                    for limit in (0..=8).chain([u64::MAX]) {
                        assert_eq!(
                            access::<false>(mode, offset, index, write, limit),
                            access::<true>(mode, offset, index, write, limit),
                            "{mode:?} offset {offset} index {index} write {write} limit {limit}"
                        );
                    }
                }
            }
        }
    }
    assert_eq!(
        access::<false>(Grant::Full, 0, 1, true, 6).0,
        Err(Fault::Limit)
    );
    assert_ne!(access::<false>(Grant::Full, 0, 1, true, 6).2, [0x3c; 23]);
    assert_eq!(
        access::<false>(Grant::Full, 0, u64::MAX, false, 7).0,
        Err(Fault::Integer)
    );
    assert_eq!(
        access::<false>(Grant::Full, 0, 2, false, 7).0,
        Err(Fault::Access)
    );
    assert_eq!(
        access::<false>(Grant::Full, 0, 3, false, 7).0,
        Err(Fault::Position)
    );
}

fn program<const TRACE: bool>(
    limit: u64,
    c: u64,
    bit: u64,
) -> (Result<(u16, u64), Fault>, u64, [u8; 16]) {
    let mut bytes = [0x5a; 16];
    let mut r = [Region::owned(&mut bytes, 8).unwrap()];
    let mut m = Machine::<TRACE>::new(&mut r, limit).unwrap();
    let p = m.base(0).unwrap();
    let answer = (|| {
        let (i,) = hash_map::v_bucket(&mut m, bit, c)?;
        bitset::v_assign(&mut m, p, 2, i, true)?;
        bitset::v_toggle(&mut m, p, 2, bit)
    })();
    (answer, m.ticks(), bytes)
}

#[test]
fn pure_groups_stop_before_the_first_fallible_action() {
    for c in [0, 1, 9, 128, 255, u64::MAX] {
        for bit in [0, 1, 63, 64, 127, 128, u64::MAX] {
            for limit in (0..=100).chain([u64::MAX]) {
                assert_eq!(
                    program::<false>(limit, c, bit),
                    program::<true>(limit, c, bit)
                );
            }
        }
    }
    assert_eq!(program::<false>(5, 0, 0).0, Err(Fault::Limit));
    assert_eq!(program::<false>(6, 0, 0).0, Err(Fault::Integer));
}

#[test]
fn variable_unsigned_remainders_match_division_and_keep_zero_faults() {
    for bit in 0..64 {
        let power = 1u64 << bit;
        for divisor in [power - 1, power, power + 1, u64::MAX] {
            for key in [0, 1, power, power ^ 0xabc0_0000_0000_d357, u64::MAX] {
                let mixed = (key ^ (key >> 32)).wrapping_mul(11400714819323198485);
                let folded = mixed ^ (mixed >> 32);
                for limit in 0..=8 {
                    let mut fast = Machine::<false>::new(&mut [], limit).unwrap();
                    let mut slow = Machine::<true>::new(&mut [], limit).unwrap();
                    let a = hash_map::v_bucket(&mut fast, key, divisor);
                    let b = hash_map::v_bucket(&mut slow, key, divisor);
                    assert_eq!((a, fast.ticks()), (b, slow.ticks()));
                    if limit >= 7 {
                        assert_eq!(
                            a,
                            folded
                                .checked_rem(divisor)
                                .map(|x| (x,))
                                .ok_or(Fault::Integer)
                        );
                    }
                }
            }
        }
    }
}

type Walk = (Result<(u16, u64, u64), Fault>, u64);

fn walk<const TRACE: bool>(operation: u8, variant: u8, limit: u64) -> Walk {
    use trame_native_bootstrap::{union_find, weighted_csr};
    let records = if operation == 0 {
        match variant {
            1 => [2, 0, 0, 2, 0, 0, 2, 0, 0, 2, 0, 0],
            2 => [1, 9, 10, 1, 1, 44, 1, 7, 82, 1, 12, 23],
            3 => [99; 12],
            _ => [1, 9, 10, 2, 0, 0, 0, 0, 0, 1, 7, 82],
        }
    } else if variant == 1 {
        [1, 2, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0]
    } else {
        [1u64, 2, 3, 3, 9, 11, 13, 16, 19, 21, 24, 27]
    };
    let bytes = records.map(u64::to_le_bytes);
    let states = [1u64, 0, 1, 1].map(u64::to_le_bytes);
    let len = if variant == 4 {
        13
    } else {
        bytes.as_flattened().len()
    };
    let storage = Region::input(&bytes.as_flattened()[..len], 8).unwrap();
    let mut regions = [
        if variant == 5 {
            storage.restrict(0..8, 0..0).unwrap()
        } else {
            storage
        },
        Region::input(states.as_flattened(), 8).unwrap(),
    ];
    let mut unrelated = [Region::input(&[1; 32], 8).unwrap()];
    let other = Machine::<false>::new(&mut unrelated, 8).unwrap();
    let mut m = Machine::<TRACE>::new(&mut regions, limit).unwrap();
    let p = m.base(0).unwrap();
    let p = match variant {
        6 => other.base(0).unwrap(),
        7 => m.off(p, 1).unwrap(),
        8 => m.off(p, 8).unwrap(),
        _ => p,
    };
    let q = if variant == 9 { p } else { m.base(1).unwrap() };
    let result = match operation {
        0 => hash_map::v_probe(&mut m, p, 4, 1),
        1 => union_find::v_root(&mut m, p, q, 4, 0),
        2 => weighted_csr::v_choose(&mut m, p, q, 4).map(|(a, b, c)| (u16::from(a), b, c)),
        3 => vector::v_find(&mut m, p, 12, 12, 21),
        _ => vector::v_lower_bound(&mut m, p, 12, 12, 20),
    };
    (result, m.ticks())
}

#[test]
fn read_only_loops_retry_from_the_original_budget_and_capabilities() {
    for op in 0..5 {
        for variant in 0..10 {
            let (_, steps) = walk::<true>(op, variant, 1000);
            assert!(steps < 1000);
            for limit in (0..=steps + 1).chain([u64::MAX]) {
                assert_eq!(
                    walk::<false>(op, variant, limit),
                    walk::<true>(op, variant, limit),
                    "operation {op} variant {variant} limit {limit}"
                );
            }
        }
    }
}

type Update = (Result<(u16, u64, u64), Fault>, u64, Vec<u8>, Vec<bool>);
fn update<const TRACE: bool>(which: u8, variant: u8, limit: u64) -> Update {
    use trame_native_bootstrap::chain_map;
    let chained = which >= 2;
    let mut bytes = vec![0u8; if chained { 136 } else { 96 }];
    {
        let mut r = [Region::owned(&mut bytes, 8).unwrap()];
        let mut m = Machine::<false>::new(&mut r, 20000).unwrap();
        let p = m.base(0).unwrap();
        if chained {
            chain_map::v_clear(&mut m, p, 4).unwrap();
        } else {
            hash_map::v_clear(&mut m, p, 4).unwrap();
        }
        for k in 0..if variant == 3 { 4 } else { 2 } {
            let insert = if chained {
                chain_map::v_put(&mut m, p, 4, k, k + 11)
            } else {
                hash_map::v_put(&mut m, p, 4, k, k + 11)
            };
            assert_eq!(insert.unwrap(), (0, 1, 0));
        }
    }
    let limit_bytes = if variant == 4 {
        16
    } else if variant == 5 {
        bytes.len() - 3
    } else {
        bytes.len()
    };
    let mut marks = vec![true; bytes.len()];
    let other = [0u8; 8];
    let mut foreign = [Region::input(&other, 8).unwrap()];
    let vm = Machine::<false>::new(&mut foreign, 1).unwrap();
    let mut r = [match variant {
        6 => Region::input(&bytes, 8),
        7 => Region::owned(&mut bytes, 4),
        8 => Region::owned(&mut bytes, 8)
            .unwrap()
            .restrict(0..limit_bytes, 0..8),
        9 => Region::owned(&mut bytes, 8)
            .unwrap()
            .restrict(8..limit_bytes, 0..limit_bytes),
        10 => Region::uninitialized(&mut bytes, &mut marks, 8),
        _ => Region::owned(&mut bytes[..limit_bytes], 8),
    }
    .unwrap()];
    let mut m = Machine::<TRACE>::new(&mut r, limit).unwrap();
    let p = match variant {
        11 => vm.base(0).unwrap(),
        12 => m.off(m.base(0).unwrap(), 1).unwrap(),
        13 => m.off(m.base(0).unwrap(), 8).unwrap(),
        _ => m.base(0).unwrap(),
    };
    let k = if matches!(variant, 1 | 6 | 8 | 9 | 13) {
        1
    } else {
        4
    };
    let c = match variant {
        14 => 0,
        15 => u64::MAX,
        _ => 4,
    };
    let r = match which {
        0 => hash_map::v_put(&mut m, p, c, k, 33),
        1 => hash_map::v_remove(&mut m, p, c, k).map(|(s, v)| (s, 0, v)),
        2 => chain_map::v_put(&mut m, p, c, k, 33),
        _ => chain_map::v_remove(&mut m, p, c, k).map(|(s, v)| (s, 0, v)),
    };
    (r, m.ticks(), bytes, marks)
}

#[test]
fn terminal_writes_preserve_every_partial_failure_and_store() {
    for which in 0..4 {
        for variant in 0..16 {
            let ticks = update::<true>(which, variant, 4096).1;
            assert!(ticks < 4096);
            for limit in (0..=ticks + 1).chain([u64::MAX]) {
                assert_eq!(
                    update::<false>(which, variant, limit),
                    update::<true>(which, variant, limit),
                    "operation {which}, variant {variant}, budget {limit}"
                );
            }
        }
    }
}

#[test]
fn failed_access_and_fuel_exhaustion_share_the_same_logical_prefix() {
    for limit in [5, 6] {
        let (r, ticks, _, _) = access::<false>(Grant::NoRead, 1, 0, false, limit);
        assert_eq!(ticks, 5);
        assert_eq!(
            r,
            Err(if limit == 5 {
                Fault::Limit
            } else {
                Fault::Alignment
            })
        );
    }
}

#[test]
fn the_clock_excludes_a_failed_instruction_but_keeps_its_site() {
    use trame_native_bootstrap::Observed;
    for (mode, off, index, fault, done, where_) in [
        (Grant::Full, 0, u64::MAX, Fault::Integer, 1, ("slot", "s0")),
        (Grant::Full, 0, 3, Fault::Position, 3, ("slot", "s2")),
        (Grant::Short, 9, 0, Fault::Access, 5, ("read", "s1")),
        (Grant::NoRead, 1, 0, Fault::Alignment, 5, ("read", "s1")),
        (Grant::NoRead, 0, 0, Fault::Access, 5, ("read", "s1")),
        (Grant::Marks, 0, 0, Fault::Uninitialized, 5, ("read", "s1")),
        (Grant::Weak, 0, 0, Fault::Alignment, 5, ("read", "s1")),
        (Grant::Foreign, 0, 0, Fault::Identity, 3, ("slot", "s2")),
    ] {
        let mut bytes = [0u8; 23];
        let mut marks = [true; 23];
        let mut alt = [Region::input(&[0u8; 23], 8).unwrap()];
        let other = Machine::<true>::new(&mut alt, 20).unwrap();
        let mut regions = [match mode {
            Grant::Short => Region::input(&bytes[..16], 8),
            Grant::Weak => Region::input(&bytes, 4),
            Grant::NoRead => Region::input(&bytes, 8).unwrap().restrict(8..23, 0..0),
            Grant::Marks => Region::uninitialized(&mut bytes, &mut marks, 8)
                .unwrap()
                .restrict(8..23, 0..23),
            _ => Region::input(&bytes, 8),
        }
        .unwrap()];
        let mut m = Machine::<true>::new(&mut regions, 20).unwrap();
        let base = if matches!(mode, Grant::Foreign) {
            other.base(0).unwrap()
        } else {
            m.off(m.base(0).unwrap(), off).unwrap()
        };
        assert_eq!(vector::v_read(&mut m, base, index), Err(fault), "{mode:?}");
        assert_eq!(m.ticks(), done);
        assert_eq!(m.trace().len() as u64, done);
        let s = m.failed_site().unwrap();
        assert_eq!(
            (s.function, s.site, s.observed),
            (where_.0, where_.1, Observed::Step)
        );
        let actual = access::<false>(mode, off, index, false, 20);
        assert_eq!((actual.0, actual.1), (Err(fault), done));
    }
    for limit in 0..=7 {
        let mut regions = [Region::input(&[0u8; 8], 8).unwrap()];
        let mut m = Machine::<true>::new(&mut regions, limit).unwrap();
        let p = m.base(0).unwrap();
        let r = vector::v_read(&mut m, p, 0);
        assert_eq!(
            r,
            if limit == 7 {
                Ok((0,))
            } else {
                Err(Fault::Limit)
            }
        );
        assert_eq!(m.ticks(), limit);
        assert_eq!(m.trace().len() as u64, limit);
        assert!(m.failed_site().is_none());
    }
    for limit in [5, 6] {
        assert_eq!(program::<false>(limit, 0, 0).1, 5);
    }
}

type ClosureResult = (Result<(u16,), Fault>, u64, [u8; 32], [bool; 32]);
fn closure<const TRACE: bool>(
    mode: Grant,
    offset: i128,
    pattern: u16,
    n: u64,
    limit: u64,
) -> ClosureResult {
    let mut bytes = [0u8; 32];
    for (i, w) in bytes.as_chunks_mut::<8>().0.iter_mut().enumerate() {
        w.copy_from_slice(&(u64::from((pattern >> (4 * i)) & 15)).to_le_bytes());
    }
    let mut marks = [true; 32];
    let other = [0u8; 8];
    let mut foreign = [Region::input(&other, 8).unwrap()];
    let other = Machine::<false>::new(&mut foreign, 1).unwrap();
    let mut r = [match mode {
        Grant::Input => Region::input(&bytes, 8),
        Grant::Short => Region::owned(&mut bytes[..31], 8),
        Grant::Weak => Region::owned(&mut bytes, 4),
        Grant::NoWrite => Region::owned(&mut bytes, 8).unwrap().restrict(0..32, 0..16),
        Grant::NoRead => Region::owned(&mut bytes, 8).unwrap().restrict(0..24, 0..32),
        Grant::Marks => Region::uninitialized(&mut bytes, &mut marks, 8),
        _ => Region::owned(&mut bytes, 8),
    }
    .unwrap()];
    let mut m = Machine::<TRACE>::new(&mut r, limit).unwrap();
    let p = if matches!(mode, Grant::Foreign) {
        other.base(0).unwrap()
    } else {
        m.off(m.base(0).unwrap(), offset).unwrap()
    };
    let result = trame_native_bootstrap::dense_graph::v_closure(&mut m, p, n);
    (result, m.ticks(), bytes, marks)
}

#[test]
fn conditional_or_matches_every_four_vertex_graph() {
    for pattern in 0..=u16::MAX {
        let (r, ticks, bytes, _) = closure::<false>(Grant::Full, 0, pattern, 4, u64::MAX);
        assert_eq!(r, Ok((0,)));
        // Count charged stores separately, including writes that preserve bits.
        let mut rows = std::array::from_fn::<_, 4, _>(|i| (pattern >> (4 * i)) & 15);
        let mut stores = 0;
        for k in 0..4 {
            let mask = rows[k];
            for v in &mut rows {
                if *v & (1 << k) != 0 {
                    *v |= mask;
                    stores += 1;
                }
            }
        }
        for (i, w) in bytes.as_chunks::<8>().0.iter().enumerate() {
            assert_eq!(*w, u64::from(rows[i]).to_le_bytes(), "{pattern:x} {i}");
        }
        // shape and entry, final outer guard and return, plus per-pivot
        // outer guard, read, shift, inner exit and advance.
        assert_eq!(ticks, 7 + 4 * (17 + 4 * 14) + 10 * stores, "{pattern:x}");
    }
}

#[test]
fn conditional_or_preserves_faults_and_exact_fuel_prefixes() {
    for mode in [
        Grant::Full,
        Grant::Short,
        Grant::Input,
        Grant::Weak,
        Grant::NoRead,
        Grant::NoWrite,
        Grant::Marks,
        Grant::Foreign,
    ] {
        for (offset, pattern, n) in [
            (0, 0x8421, 4),
            (0, 0x1248, 4),
            (0, 0xffff, 4),
            (0, 0, 4),
            (8, 0x7370, 3),
            (1, 0x7777, 3),
            (0, 0, 0),
            (0, 1, 65),
        ] {
            let ticks = closure::<true>(mode, offset, pattern, n, 1000).1;
            assert!(ticks < 1000);
            for limit in (0..=ticks + 1).chain([u64::MAX]) {
                assert_eq!(
                    closure::<false>(mode, offset, pattern, n, limit),
                    closure::<true>(mode, offset, pattern, n, limit),
                    "{mode:?} offset {offset}, {pattern:x}, n={n}, limit {limit}"
                );
            }
        }
    }
}

#[test]
fn successive_calls_charge_once_including_an_incomplete_store() {
    fn check<const TRACE: bool>(limit: u64) {
        let mut bytes = [0u8; 8];
        let mut regions = [Region::owned(&mut bytes, 8).unwrap()];
        let mut m = Machine::<TRACE>::new(&mut regions, limit).unwrap();
        let p = m.base(0).unwrap();
        for index in 1..=4 {
            let start = 7 * (index - 1);
            let result = vector::v_write(&mut m, p, 0, index);
            assert_eq!(m.ticks(), limit.min(start + 7));
            assert_eq!(
                result,
                if limit < start + 7 {
                    Err(Fault::Limit)
                } else {
                    Ok(())
                }
            );
            if result.is_err() {
                let x = if limit == start + 6 { index } else { index - 1 };
                assert_eq!(m.bytes(0).unwrap(), &x.to_le_bytes());
                assert_eq!(vector::v_read(&mut m, p, 0), Err(Fault::Limit));
                assert_eq!(m.ticks(), limit);
                break;
            }
        }
        if TRACE {
            assert_eq!(m.trace().len() as u64, m.ticks());
        }
    }
    for limit in (0..=29).chain([u64::MAX - 1, u64::MAX]) {
        check::<true>(limit);
        check::<false>(limit);
    }
}

#[test]
fn failed_access_releases_pending_tick_and_keeps_the_prefix() {
    fn check<const TRACE: bool>(limit: u64) {
        let mut bytes = [0u8; 8];
        let mut regions = [Region::owned(&mut bytes, 8).unwrap()];
        let mut m = Machine::<TRACE>::new(&mut regions, limit).unwrap();
        let p = m.base(0).unwrap();
        let bad = vector::v_read(&mut m, p, 1);
        assert_eq!(
            bad,
            Err(if limit <= 5 {
                Fault::Limit
            } else {
                Fault::Access
            })
        );
        assert_eq!(m.ticks(), limit.min(5));
        assert_eq!(m.failed_site().is_some(), TRACE && limit > 5);
        let write = vector::v_write(&mut m, p, 0, 0xA7);
        assert_eq!(
            write,
            if limit < 12 {
                Err(Fault::Limit)
            } else {
                Ok(())
            }
        );
        assert_eq!(m.ticks(), limit.min(12));
        assert_eq!(m.bytes(0).unwrap()[0], if limit >= 11 { 0xA7 } else { 0 });
        assert!(m.failed_site().is_none());
        assert_eq!(m.trace().len() as u64, if TRACE { m.ticks() } else { 0 });
    }
    for limit in (0..=14).chain([u64::MAX - 1, u64::MAX]) {
        check::<true>(limit);
        check::<false>(limit);
    }
}

// Read-only loop cost is determined by the first hit or the number of
// candidates. Check small finite domains in addition to every fuel cutoff.
#[test]
fn first_match_and_frontier_costs() {
    use trame_native_bootstrap::weighted_csr;

    type Timed<T> = (Result<T, Fault>, u64);
    fn find<const T: bool>(
        data: &[u8],
        cap: u64,
        n: u64,
        x: u64,
        limit: u64,
    ) -> Timed<(u16, u64, u64)> {
        let mut r = [Region::input(data, 8).unwrap()];
        let mut m = Machine::<T>::new(&mut r, limit).unwrap();
        let p = m.base(0).unwrap();
        let answer = vector::v_find(&mut m, p, cap, n, x);
        (answer, m.ticks())
    }
    fn choose<const T: bool>(
        dist: &[u8],
        state: &[u8],
        n: u64,
        limit: u64,
        alias: bool,
    ) -> Timed<(bool, u64, u64)> {
        let mut r = [
            Region::input(dist, 8).unwrap(),
            Region::input(state, 8).unwrap(),
        ];
        let mut m = Machine::<T>::new(&mut r, limit).unwrap();
        let d = m.base(0).unwrap();
        let s = m.base(if alias { 0 } else { 1 }).unwrap();
        let answer = weighted_csr::v_choose(&mut m, d, s, n);
        (answer, m.ticks())
    }
    let costs = [u64::MAX, 0, 1, 1, 0, 0, u64::MAX, 7];
    let d = costs.map(u64::to_le_bytes);
    for mask in 0u16..=255 {
        let state = std::array::from_fn::<_, 8, _>(|i| u64::from((mask >> i) & 1));
        let bytes = state.map(u64::to_le_bytes);
        for n in 0..=8 {
            let first = state[..n].iter().position(|&x| x == 1);
            let stop = first.unwrap_or(n) as u64;
            let position = find::<false>(bytes.as_flattened(), 8, n as u64, 1, u64::MAX);
            assert_eq!(
                position,
                (
                    Ok((u16::from(first.is_none()), n as u64, stop)),
                    if first.is_some() {
                        20 + 14 * stop
                    } else {
                        10 + 14 * stop
                    }
                )
            );
            assert_eq!(
                position,
                find::<true>(bytes.as_flattened(), 8, n as u64, 1, u64::MAX)
            );
            let active = (0..n).filter(|&i| state[i] == 1);
            let best = active.clone().min_by_key(|&i| costs[i]);
            let selected = choose::<false>(
                d.as_flattened(),
                bytes.as_flattened(),
                n as u64,
                u64::MAX,
                false,
            );
            assert_eq!(
                selected,
                (
                    Ok(best.map_or((false, 0, 0), |i| (true, i as u64, costs[i]))),
                    4 + 13 * n as u64 + 12 * active.count() as u64
                )
            );
            assert_eq!(
                selected,
                choose::<true>(
                    d.as_flattened(),
                    bytes.as_flattened(),
                    n as u64,
                    u64::MAX,
                    false
                )
            );
        }
    }
    let data = d.as_flattened();
    let flags = [3u64, 1, 1, 1, 1, 1, 1, 1].map(u64::to_le_bytes);
    let s = flags.as_flattened();
    for limit in (0..=206).chain([u64::MAX]) {
        for (len, cap, n, x) in [
            (64, 8, 8, 1),
            (64, 8, 8, 7),
            (64, 8, 8, 2),
            (63, 8, 8, 2),
            (1, 8, 8, 0),
            (64, 7, 8, 0),
            (64, u64::MAX, 8, 0),
            (64, 8, 0, 0),
        ] {
            assert_eq!(
                find::<false>(&data[..len], cap, n, x, limit),
                find::<true>(&data[..len], cap, n, x, limit)
            );
        }
        for (a, b, n, alias) in [
            (64, 64, 8, false),
            (64, 64, 8, true),
            (64, 64, 0, false),
            (63, 64, 8, false),
            (64, 63, 8, false),
            (1, 64, 8, false),
            (64, 64, u64::MAX, false),
        ] {
            assert_eq!(
                choose::<false>(&data[..a], &s[..b], n, limit, alias),
                choose::<true>(&data[..a], &s[..b], n, limit, alias)
            );
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct Sift {
    // None selects sift_up. A length selects sift_down.
    down: Option<u64>,
    cursor: u64,
    value: u64,
    data: [u64; 9],
}
#[derive(Debug, PartialEq, Eq)]
struct SiftReceipt {
    status: Result<(), Fault>,
    ticks: u64,
    bytes: [u8; 83],
    flags: [bool; 83],
    packed: [u8; 11],
}

fn sift_trial<const TRACE: bool>(
    case: Sift,
    mode: u8,
    limit: u64,
) -> (SiftReceipt, Vec<trame_native_bootstrap::Site>) {
    use trame_native_bootstrap::heap;
    let mut bytes = [0xa5; 83];
    let mut flags = [true; 83];
    let mut packed = [0xaa; 11];
    let offset = match mode {
        1 | 5 => 8,
        2 => 1,
        _ => 0,
    };
    for (dst, v) in bytes[offset..]
        .as_chunks_mut::<8>()
        .0
        .iter_mut()
        .zip(case.data)
    {
        dst.copy_from_slice(&v.to_le_bytes());
    }
    let reg = match mode {
        2 => Region::owned(&mut bytes, 8),
        3 => Region::owned(&mut bytes, 4),
        4 => Region::input(&bytes, 8),
        5 => Region::owned(&mut bytes, 8).unwrap().restrict(8..81, 8..80),
        6 => Region::owned(&mut bytes, 8).unwrap().restrict(0..23, 0..83),
        7 => Region::owned(&mut bytes, 8).unwrap().restrict(0..83, 0..12),
        8 => Region::uninitialized(&mut bytes, &mut flags, 8),
        9 => Region::uninitialized_packed(&mut bytes, &mut packed, 8),
        10 => Region::owned(&mut bytes[..23], 8),
        11 => Region::owned(&mut bytes, 8).unwrap().restrict(8..83, 0..83),
        12 => Region::owned(&mut bytes, 8).unwrap().restrict(0..83, 8..83),
        _ => Region::owned(&mut bytes, 8),
    }
    .unwrap();
    let mut regions = [reg];
    let mut vm = Machine::<TRACE>::new(&mut regions, limit).unwrap();
    let p = if mode == 13 {
        let mut other = [Region::input(&[0; 8], 8).unwrap()];
        Machine::<false>::new(&mut other, 1)
            .unwrap()
            .base(0)
            .unwrap()
    } else {
        vm.off(vm.base(0).unwrap(), offset as i128).unwrap()
    };
    let status = match case.down {
        None => heap::v_sift_up(&mut vm, p, case.cursor, case.value),
        Some(n) => heap::v_sift_down(&mut vm, p, n, case.cursor, case.value),
    };
    let ticks = vm.ticks();
    let trace = vm.trace().to_vec();
    if TRACE {
        assert_eq!(trace.len() as u64, ticks);
        assert_eq!(
            vm.failed_site().is_some(),
            matches!(status,Err(e) if e!=Fault::Limit)
        );
    } else {
        assert!(trace.is_empty());
        assert_eq!(vm.failed_site(), None);
    }
    (
        SiftReceipt {
            status,
            ticks,
            bytes,
            flags,
            packed,
        },
        trace,
    )
}

#[test]
fn sift_prefixes_honor_every_fuel_cut_grant_and_first_fault() {
    let asc = [19, 18, 17, 16, 15, 14, 13, 12, 11];
    let desc = [0, 5, 5, 6, 6, 9, 10, 7, 8];
    let mut cases = Vec::new();
    for cursor in [0, 1, 2, 7, 8, 10, u64::MAX] {
        for value in [0, 18, u64::MAX] {
            cases.push(Sift {
                down: None,
                cursor,
                value,
                data: asc,
            });
        }
    }
    for (n, cursor, value) in [
        (0, 0, 9),
        (1, 0, 0),
        (2, 0, 7),
        (3, 0, 5),
        (3, 0, 6),
        (4, 1, 9),
        (8, 0, u64::MAX),
        (9, 0, 0),
        (9, 2, 10),
        (9, 8, u64::MAX),
        (9, 9, 9),
        (11, 4, 0),
        (u64::MAX, 0, 99),
        (u64::MAX, u64::MAX, 1),
    ] {
        cases.push(Sift {
            down: Some(n),
            cursor,
            value,
            data: desc,
        });
    }
    cases.push(Sift {
        down: Some(9),
        cursor: 0,
        value: u64::MAX,
        data: [5, 9, 2, 8, 7, 5, 3, 7, 6],
    });
    for case in cases {
        for mode in 0..=13 {
            let (full, all) = sift_trial::<true>(case, mode, u64::MAX);
            for limit in (0..=full.ticks + 1).chain([u64::MAX]) {
                let (want, trace) = sift_trial::<true>(case, mode, limit);
                assert_eq!(trace, &all[..want.ticks as usize]);
                let got = sift_trial::<false>(case, mode, limit).0;
                assert_eq!(got, want, "{case:?}, mode {mode}, limit {limit}");
            }
        }
    }
}

#[test]
fn strict_heap_ties_keep_the_left_child_and_complete_the_last_store() {
    let asc = Sift {
        down: None,
        cursor: 7,
        value: 0,
        data: [19, 18, 17, 16, 15, 14, 13, 12, 11],
    };
    let desc = Sift {
        down: Some(8),
        cursor: 0,
        value: 10,
        data: [0, 5, 5, 6, 6, 9, 10, 7, 8],
    };
    let up = sift_trial::<false>(asc, 0, u64::MAX).0;
    let down = sift_trial::<false>(desc, 0, u64::MAX).0;
    let words = |r: &SiftReceipt| {
        r.bytes[..72]
            .as_chunks::<8>()
            .0
            .iter()
            .map(|w| u64::from_le_bytes(*w))
            .collect::<Vec<_>>()
    };
    assert_eq!(up.status, Ok(()));
    assert_eq!(down.status, Ok(()));
    assert_eq!(up.ticks, 3 * 23 + 11);
    assert_eq!(down.ticks, 2 * 38 + 26 + 13);
    assert_eq!(words(&up), [0, 19, 17, 18, 15, 14, 13, 16, 11]);
    assert_eq!(words(&down), [5, 6, 5, 7, 6, 9, 10, 10, 8]);
    for (case, complete) in [(asc, up), (desc, down)] {
        let interrupted = sift_trial::<false>(case, 0, complete.ticks - 1).0;
        assert_eq!(interrupted.status, Err(Fault::Limit));
        assert_eq!(interrupted.bytes, complete.bytes);
    }
}
