#![forbid(unsafe_code)]
use trame_native_bootstrap::{Fault, Machine, Observed, Region, Site, encoder, vector};

#[test]
fn rejected_grants_preserve_marks_and_storage() {
    for (len, count, alignment) in [(0, 0, 8), (9, 1, 8), (9, 3, 8), (9, 2, 3), (9, 2, 0)] {
        let mut bytes = [0x5a; 9];
        let mut marks = [0xff; 3];
        assert!(matches!(
            Region::uninitialized_packed(&mut bytes[..len], &mut marks[..count], alignment),
            Err(Fault::Storage)
        ));
        assert_eq!(marks, [0xff; 3]);
        assert_eq!(bytes, [0x5a; 9]);
    }
}

#[test]
fn fault_order_and_denied_stores_preserve_the_completed_prefix() {
    for (offset, prime, store, fault) in [
        (11, false, false, Fault::Access),
        (1, false, false, Fault::Alignment),
        (0, false, false, Fault::Uninitialized),
        (0, true, false, Fault::Access),
        (8, true, true, Fault::Access),
        (8, true, false, Fault::Uninitialized),
    ] {
        let mut bytes = [0x5a; 17];
        let mut marks = [0xff; 3];
        let mut r = [Region::uninitialized_packed(&mut bytes, &mut marks, 8)
            .unwrap()
            .restrict(8..16, 0..8)
            .unwrap()];
        let mut m = Machine::<true>::new(&mut r, 100).unwrap();
        let base = m.base(0).unwrap();
        if prime {
            vector::v_write(&mut m, base, 0, 3).unwrap();
        }
        let at = m.off(base, offset).unwrap();
        let before = m.ticks();
        let actual = if store {
            vector::v_write(&mut m, at, 0, 4)
        } else {
            vector::v_read(&mut m, at, 0).map(|_| ())
        };
        assert_eq!(actual, Err(fault));
        assert_eq!(m.ticks() - before, 5);
        assert_eq!(m.failed_site().unwrap().site, "s1");
        assert_eq!(
            bytes[..8],
            if prime { 3u64.to_le_bytes() } else { [0x5a; 8] }
        );
        assert_eq!(bytes[8..], [0x5a; 9]);
        assert_eq!(marks, [if prime { 0xff } else { 0 }, 0, 0]);
    }
}

type Run = (Result<(u64,), Fault>, u64, [u8; 35], [bool; 35]);

fn run<const TRACE: bool>(packed: bool, hole: bool, limit: u64) -> Run {
    let mut bytes = [0xa5; 35];
    let mut flags = [true; 35];
    let mut marks = [0xff; 5];
    let mut regions = [if packed {
        Region::uninitialized_packed(&mut bytes, &mut marks, 8)
    } else {
        Region::uninitialized(&mut bytes, &mut flags, 8)
    }
    .unwrap()];
    let mut m = Machine::<TRACE>::new(&mut regions, limit).unwrap();
    let p = m.base(0).unwrap();
    let result = (|| {
        for i in 0..3 {
            if !hole || i != 1 {
                vector::v_write(&mut m, p, i, 10 + i)?;
            }
        }
        vector::v_insert(&mut m, p, 4, 3, 0, 7)?;
        vector::v_read(&mut m, p, 3)
    })();
    let ticks = m.ticks();
    if packed {
        assert_eq!(marks[4], 0);
        flags = std::array::from_fn(|i| marks[i / 8] & (1 << (i % 8)) != 0);
    }
    (result, ticks, bytes, flags)
}

#[test]
fn word_and_shift_shortcuts_respect_tracking_at_every_budget() {
    for hole in [false, true] {
        let (result, steps, ..) = run::<true>(false, hole, 1000);
        assert_eq!(
            result,
            if hole {
                Err(Fault::Uninitialized)
            } else {
                Ok((12,))
            }
        );
        for limit in 0..=steps + 1 {
            let expected = run::<true>(false, hole, limit);
            assert_eq!(run::<false>(true, hole, limit), expected, "budget {limit}");
            assert_eq!(run::<true>(true, hole, limit), expected, "budget {limit}");
        }
    }
}

#[test]
fn exact_host_scratch_and_region_size() {
    #[cfg(target_pointer_width = "64")]
    assert!(std::mem::size_of::<Region<'_>>() <= 80);
    assert_eq!(Region::packed_mark_bytes(264), 33);
    assert_eq!(Region::packed_mark_bytes(usize::MAX), usize::MAX / 8 + 1);
    for len in 0..=33 {
        let expected = (len + 7) >> 3;
        assert_eq!(Region::packed_mark_bytes(len), expected);
        for mark_len in 0..=6 {
            for alignment in [0, 1, 3, 8, 1 << (usize::BITS - 1)] {
                let mut bytes = vec![0x55; len];
                let mut marks = vec![0xaa; mark_len];
                let result = Region::uninitialized_packed(&mut bytes, &mut marks, alignment);
                let valid = len != 0 && mark_len == expected && alignment.is_power_of_two();
                assert_eq!(result.err(), (!valid).then_some(Fault::Storage));
                assert_eq!(marks, vec![if valid { 0 } else { 0xaa }; mark_len]);
                assert_eq!(bytes, vec![0x55; len]);
            }
        }
    }
}

type Compile = (Result<(u8, u64), Fault>, u64, Vec<Site>, [u8; 21], [u8; 3]);

fn compile<const TRACE: bool>(packed: bool, limit: u64) -> Compile {
    let src = b"!u1\nconst 0 65535\nmov 1 0\nret 0 1 2\n";
    let mut dst = [0x55; 21];
    let mut marks = [true; 21];
    let mut bits = [0xff; 3];
    let region = if packed {
        Region::uninitialized_packed(&mut dst, &mut bits, 8)
    } else {
        Region::uninitialized(&mut dst, &mut marks, 8)
    }
    .unwrap()
    .restrict(8..21, 0..21)
    .unwrap();
    let mut regions = [Region::input(src, 1).unwrap(), region];
    let mut m = Machine::<TRACE>::new(&mut regions, limit).unwrap();
    let (a, b) = (m.base(0).unwrap(), m.base(1).unwrap());
    let outcome = encoder::v_compile(&mut m, a, src.len() as u64, b, 21);
    if outcome == Ok((0, 20)) {
        assert_eq!(m.checked_bytes(b, 1), Err(Fault::Access));
        let code = m.off(b, 8).unwrap();
        assert_eq!(
            m.checked_bytes(code, 12).unwrap(),
            &m.bytes(1).unwrap()[8..20]
        );
        assert_eq!(m.checked_bytes(code, 13), Err(Fault::Uninitialized));
    }
    let (ticks, trace) = (m.ticks(), m.trace().to_vec());
    if !packed {
        bits.fill(0);
        for (i, flag) in marks.into_iter().enumerate() {
            bits[i / 8] |= u8::from(flag) << (i % 8);
        }
    }
    (outcome, ticks, trace, dst, bits)
}

#[test]
fn compiler_tracks_partial_writes_at_every_store_boundary() {
    let (result, end, trace, _, marks) = compile::<true>(true, u64::MAX);
    assert_eq!(result, Ok((0, 20)));
    assert_eq!(marks, [0xff, 0xff, 0x0f]);
    let mut limits = vec![0, end - 1, end];
    for (i, site) in trace.iter().enumerate() {
        if matches!(site.observed, Observed::Store(..)) {
            limits.extend([i as u64, i as u64 + 1]);
        }
    }
    for limit in limits {
        let mut reference = compile::<true>(false, limit);
        assert_eq!(compile::<true>(true, limit), reference);
        reference.2.clear();
        assert_eq!(compile::<false>(true, limit), reference);
    }
}

#[test]
fn word_and_move_specializations_cannot_skip_packed_checks() {
    let mut bytes = [0x5a; 32];
    let mut marks = [0xff; 4];
    let mut regions = [Region::uninitialized_packed(&mut bytes, &mut marks, 8).unwrap()];
    let mut m = Machine::<false>::new(&mut regions, u64::MAX).unwrap();
    let p = m.base(0).unwrap();
    assert_eq!(vector::v_read(&mut m, p, 0), Err(Fault::Uninitialized));
    vector::v_write(&mut m, p, 0, 123).unwrap();
    assert_eq!(vector::v_read(&mut m, p, 0), Ok((123,)));
    // Neither find nor the insert's backward copy may read the second word.
    assert_eq!(
        vector::v_find(&mut m, p, 4, 2, 0),
        Err(Fault::Uninitialized)
    );
    assert_eq!(
        vector::v_insert(&mut m, p, 4, 2, 0, 5),
        Err(Fault::Uninitialized)
    );
    assert_eq!(marks, [0xff, 0, 0, 0]);
    assert_eq!(&bytes[8..], &[0x5a; 24]);
}

fn inspect<const TRACE: bool>(packed: bool) {
    let mut bytes = [0x55; 37];
    let mut bits = [0; 5];
    let mut marks = [false; 37];
    let tracked = if packed {
        Region::uninitialized_packed(&mut bytes, &mut bits, 8)
    } else {
        Region::uninitialized(&mut bytes, &mut marks, 8)
    }
    .unwrap()
    .restrict(3..36, 0..37)
    .unwrap();
    let mut regions = [tracked, Region::input(b"ok", 1).unwrap()];
    let stale = Machine::<TRACE>::new(&mut regions, 0)
        .unwrap()
        .base(0)
        .unwrap();
    let mut m = Machine::<TRACE>::new(&mut regions, 1000).unwrap();
    let p = m.base(0).unwrap();
    for i in [0, 1, 3] {
        vector::v_write(&mut m, p, i, 123 + i).unwrap();
    }
    let before = (m.ticks(), m.trace().to_vec());
    assert_eq!(m.checked_bytes(stale, 0), Err(Fault::Identity));
    assert_eq!(
        m.checked_bytes(m.off(p, 3).unwrap(), usize::MAX),
        Err(Fault::Position)
    );
    let input = m.base(1).unwrap();
    assert_eq!(m.checked_bytes(input, 2).unwrap(), b"ok");
    assert!(
        m.checked_bytes(m.off(input, 2).unwrap(), 0)
            .unwrap()
            .is_empty()
    );
    for start in 0..=37 {
        let at = m.off(p, start as i128).unwrap();
        for end in start..=38 {
            let expected = if start < 3 || end > 36 {
                Err(Fault::Access)
            } else if (start..end).any(|i| (16..24).contains(&i) || i >= 32) {
                Err(Fault::Uninitialized)
            } else {
                Ok(&m.bytes(0).unwrap()[start..end])
            };
            assert_eq!(m.checked_bytes(at, end - start), expected, "{start}..{end}");
        }
    }
    assert_eq!(m.ticks(), before.0);
    assert_eq!(m.trace(), before.1);
}

#[test]
fn host_inspection_preserves_permissions_initialization_ticks_and_trace() {
    for packed in [false, true] {
        inspect::<true>(packed);
        inspect::<false>(packed);
    }
}
