//! This small source is compiled through the same lowering as the linked app.
//! Its oracle uses the individual UM-S instruction costs and literal inputs.
use trame_native::Fault;
include!(concat!(env!("OUT_DIR"), "/scalar-test.rs"));

const INPUTS: [i32; 7] = [i32::MIN, i32::MIN + 1, -1, 0, 1, 17, i32::MAX];

fn pair(x: i32) -> i32 {
    let v = x.wrapping_sub(1);
    v.rotate_left(5) ^ v
}

#[test]
fn nested_calls_charge_every_return_even_after_inlining() {
    // bias = 3, rotate = 4, pair = (1+3)+(1+4)+(1+3)+2 = 15.
    // duo = 34. many costs 72, across the fusion bound.
    for x in INPUTS {
        for fuel in (0..=74).chain([u64::MAX]) {
            for (ticks, value, run) in [
                (15, pair(x), flat::v_pair as fn(&mut u64, i32) -> _),
                (34, 0, flat::v_duo),
                (72, 0, flat::v_many),
            ] {
                let mut left = fuel;
                let result = run(&mut left, x);
                let expected = if fuel < ticks {
                    Err(Fault::Limit)
                } else {
                    Ok((value,))
                };
                assert_eq!((result, left), (expected, fuel.saturating_sub(ticks)));
            }
        }
    }
}

#[test]
fn first_fault_and_last_completed_store_survive_grouping() {
    for x in INPUTS {
        for index in [i32::MIN, -1, 0, 1, 2, i32::MAX] {
            for divisor in [-1, 0, 1, 5] {
                for fuel in (0..=23).chain([u64::MAX]) {
                    let mut left = fuel;
                    let mut dst = [41i32.to_le_bytes()];
                    let actual = flat::v_write_then_divide(&mut left, &mut dst, x, index, divisor);
                    let value = pair(x);
                    // The call consumes 16. The four store instructions are
                    // widening, scaling, pointer offset and access.
                    let (steps, outcome) = match index {
                        1 => (19, Err(Fault::Access)),
                        0 => match value.checked_div(divisor) {
                            Some(n) => (22, Ok((n,))),
                            None => (20, Err(Fault::Integer)),
                        },
                        _ => (18, Err(Fault::Position)),
                    };
                    let expected = if fuel < steps || (fuel == steps && outcome.is_err()) {
                        Err(Fault::Limit)
                    } else {
                        outcome
                    };
                    assert_eq!((actual, left), (expected, fuel.saturating_sub(steps)));
                    let stored = if index == 0 && fuel >= 20 { value } else { 41 };
                    assert_eq!(dst, [stored.to_le_bytes()]);
                }
            }
        }
    }
}

#[test]
fn checked_arithmetic_and_shifts_keep_their_fault_points() {
    for budget in 0..=9 {
        let mut left = budget;
        let error = if budget == 0 {
            Fault::Limit
        } else {
            Fault::Integer
        };
        assert_eq!(flat::v_overflow(&mut left), Err(error));
        assert_eq!(left, budget);
        let mut left = budget;
        // A call to bias costs four and the call into increment one.
        let error = if budget <= 5 {
            Fault::Limit
        } else {
            Fault::Integer
        };
        assert_eq!(flat::v_checked(&mut left, i32::MIN), Err(error));
        assert_eq!(left, budget.saturating_sub(5));
        for n in [-1, 0, 31, 32, 255, 256] {
            let mut left = budget;
            let (steps, outcome) = match n {
                0..=31 => (3, Ok((1i32.wrapping_shl(n as u32),))),
                32..=255 => (1, Err(Fault::Shift)),
                _ => (0, Err(Fault::Integer)),
            };
            let expected = if budget < steps || (budget == steps && outcome.is_err()) {
                Err(Fault::Limit)
            } else {
                outcome
            };
            assert_eq!(flat::v_shift(&mut left, 1, n), expected);
            assert_eq!(left, budget.saturating_sub(steps));
        }
    }
}

#[test]
fn periodic_calls_keep_low_bits_and_use_an_exact_fallback() {
    for base in [0, -16, 0x1234_5670, i32::MIN, i32::MAX - 7] {
        for low in 0..8 {
            let input = base + low;
            let classify = |x: i32| match x & 7 {
                0..=1 => -3,
                2..=4 => 11,
                _ => 0,
            };
            let key = classify(input.wrapping_add(5));
            let wide = match input.wrapping_add(5) & 7 {
                0..=1 => i32::MIN,
                2..=4 => i32::MAX,
                _ => 0,
            };
            for fuel in 0..=11 {
                for (ticks, value, run) in [
                    (8, key, flat::v_key as fn(&mut u64, i32) -> _),
                    (7, wide, flat::v_wide),
                    (9, input ^ key, flat::v_escape),
                    (8, classify(input >> 3), flat::v_upper),
                ] {
                    let mut left = fuel;
                    let actual = run(&mut left, input);
                    let expected = if fuel < ticks {
                        Err(Fault::Limit)
                    } else {
                        Ok((value,))
                    };
                    assert_eq!((actual, left), (expected, fuel.saturating_sub(ticks)));
                }
            }
        }
    }
}

#[test]
fn joined_bit_masks_and_an_overwide_arm() {
    for x in INPUTS {
        for n in (-64..128).chain(INPUTS) {
            let shift = n & if x < 0 { 31 } else { 63 };
            let expected = x
                .checked_shr(shift as u32)
                .map(|v| (v,))
                .ok_or(Fault::Shift);
            assert_eq!(flat::v_stray(&mut 100, x, n), expected);
            let pos = (n & 7) | ((n >> 10) & 24);
            assert_eq!(flat::v_bit(&mut 7, n), Ok((1 << pos,)));
            assert_eq!(flat::v_bit(&mut 6, n), Err(Fault::Limit));
        }
    }
}

// Separately execute the checked expansion, one logical instruction at a
// time. No scalar cost summary or direct emitter is used by this machine.
#[test]
fn short_budgets_replay_against_the_ums_machine() {
    replay("write_then_divide", flat::v_write_then_divide, 23);
    replay("packed", flat::v_packed, 37);
}

type Entry = fn(&mut u64, &mut [[u8; 4]], i32, i32, i32) -> Result<(i32,), Fault>;

fn replay(entry: &str, run: Entry, limit: u64) {
    use std::collections::BTreeMap;
    use trame_systems_ir_provisional::{Module, machine::*};
    let expanded = trame_kernel::expand(include_bytes!("../../kernel/tests/scalar.trame")).unwrap();
    let mut module = Module::decode(expanded.source.as_bytes()).unwrap();
    module.entry = entry.into();
    let word = |x: i32| Data::integer("i32", x).unwrap();
    let ptr = Data::Ptr(Pointer {
        allocation: 1,
        offset: 0,
    });
    let range = Range {
        allocation: 1,
        start: 0,
        end: 4,
    };
    let grants = Effects {
        reads: vec![range.clone()],
        writes: vec![range],
    };
    for x in [i32::MIN, 0, 17, i32::MAX] {
        for (index, divisor) in [(-1, 0), (1, 0), (0, 0), (0, -1), (0, 5), (0, 2)] {
            for fuel in 0..=limit {
                let mut dst = [41i32.to_le_bytes()];
                let regions =
                    BTreeMap::from([(1, Allocation::owned(dst[0].to_vec(), true, 4, 0).unwrap())]);
                let args = vec![ptr.clone(), word(x), word(index), word(divisor)];
                let mut m = Machine::new(
                    module.clone(),
                    &expanded.contracts,
                    args,
                    regions,
                    grants.clone(),
                )
                .unwrap();
                let mut left = fuel;
                let direct = run(&mut left, &mut dst, x, index, divisor);
                match m.run_isolated(fuel) {
                    Ok(()) => assert_eq!(m.result(0).unwrap(), [word(direct.unwrap().0)]),
                    Err(e) => {
                        let fault = match e.0.as_str() {
                            "unresolved.step-budget" => Fault::Limit,
                            "memory.position" => Fault::Position,
                            "memory.bounds" => Fault::Access,
                            "integer.range" | "arithmetic.zero-divisor" => Fault::Integer,
                            other => panic!("unexpected UM-S error {other}"),
                        };
                        assert_eq!(direct, Err(fault));
                    }
                }
                assert_eq!(m.tick(), fuel - left);
                assert_eq!(m.allocation(1).unwrap().bytes(), dst[0]);
            }
        }
    }
}
