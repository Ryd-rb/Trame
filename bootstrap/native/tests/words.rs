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
