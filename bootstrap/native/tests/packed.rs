#![forbid(unsafe_code)]
use trame_native_bootstrap::{Fault, Machine, Region, vector};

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
