use super::*;
use trame_systems_ir_provisional::machine::Effect;
fn u(n: u64) -> Data {
    Data::integer("u64", n).unwrap()
}
fn s(n: i64) -> Data {
    Data::integer("i64", n).unwrap()
}
fn b(n: u8) -> Data {
    Data::integer("u8", n).unwrap()
}
fn checked(n: Option<u64>) -> Vec<Data> {
    vec![u(n.unwrap_or(0)), Data::Bool(n.is_some())]
}
fn check(source: &[u8], entry: &str, args: Vec<Data>, expected: Vec<Data>) {
    let machine =
        execute(source, entry, args.clone()).unwrap_or_else(|e| panic!("{entry}({args:?}): {e}"));
    assert_eq!(
        machine.result(0),
        Some(expected.as_slice()),
        "{entry}({args:?})"
    );
}
fn values() -> Vec<u64> {
    let mut xs = vec![
        0,
        1,
        2,
        3,
        7,
        8,
        9,
        15,
        16,
        17,
        63,
        64,
        65,
        255,
        256,
        257,
        u32::MAX as u64,
        1 << 32,
        (1 << 32) + 1,
        (1 << 63) - 1,
        1 << 63,
        (1 << 63) + 1,
        u64::MAX - 1,
        u64::MAX,
        0x0123_4567_89ab_cdef,
        0xaaaa_aaaa_aaaa_aaaa,
    ];
    let mut state = 0x1987_1234_5678_abcd_u64;
    for _ in 0..12 {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        xs.push(state);
    }
    xs
}
#[test]
fn syntax_types_and_known_registry() {
    for source in [SCALAR, BITS] {
        Module::decode(source)
            .unwrap()
            .validate(&contracts())
            .unwrap();
    }
    assert!(Module::decode(b"!1 ()").is_err());
    assert!(execute(SCALAR, "checked_add", vec![b(1), b(2)]).is_err());
    let mut wrong = contracts();
    wrong.get_mut("checked_add_contract").unwrap().outputs = vec![Type::Bool];
    assert!(Module::decode(SCALAR).unwrap().validate(&wrong).is_err());
}
#[test]
fn arithmetic_pairs() {
    let xs = values();
    for &a in &xs {
        for &c in &xs {
            let args = || vec![u(a), u(c)];
            check(SCALAR, "checked_add", args(), checked(a.checked_add(c)));
            check(SCALAR, "checked_sub", args(), checked(a.checked_sub(c)));
            check(SCALAR, "checked_mul", args(), checked(a.checked_mul(c)));
            check(
                SCALAR,
                "saturating_add",
                args(),
                vec![u(a.saturating_add(c))],
            );
            check(
                SCALAR,
                "saturating_sub",
                args(),
                vec![u(a.saturating_sub(c))],
            );
            check(
                SCALAR,
                "saturating_mul",
                args(),
                vec![u(a.saturating_mul(c))],
            );
            check(SCALAR, "min", args(), vec![u(a.min(c))]);
            check(SCALAR, "max", args(), vec![u(a.max(c))]);
            check(SCALAR, "abs_diff", args(), vec![u(a.abs_diff(c))]);
            check(
                SCALAR,
                "midpoint",
                args(),
                vec![u(((u128::from(a) + u128::from(c)) / 2) as u64)],
            );
            let (q, r, ok) = match a.checked_div(c) {
                Some(q) => (q, a % c, true),
                None => (0, 0, false),
            };
            check(SCALAR, "div_rem", args(), vec![u(q), u(r), Data::Bool(ok)]);
            check(
                SCALAR,
                "ceil_div",
                args(),
                checked((c != 0).then(|| a.div_ceil(c))),
            );
            let round = if c == 0 {
                None
            } else {
                Some(((u128::from(a) + u128::from(c / 2)) / u128::from(c)) as u64)
            };
            check(SCALAR, "round_div", args(), checked(round));
            check(
                SCALAR,
                "align_down",
                args(),
                checked((c != 0).then(|| a / c * c)),
            );
            let up = if c == 0 {
                None
            } else {
                u64::try_from(u128::from(a).div_ceil(u128::from(c)) * u128::from(c)).ok()
            };
            check(SCALAR, "align_up", args(), checked(up));
        }
    }
}
#[test]
fn clamps_signed_and_roots() {
    for x in values() {
        for (lo, hi) in [(0, 0), (0, 10), (5, 15), (10, 5), (u64::MAX, u64::MAX)] {
            check(
                SCALAR,
                "clamp",
                vec![u(x), u(lo), u(hi)],
                checked((lo <= hi).then(|| x.clamp(lo, hi))),
            );
        }
        check(SCALAR, "isqrt", vec![u(x)], vec![u(x.isqrt())]);
    }
    for root in [0_u64, 1, 2, 3, 65535, 65536, 1 << 31, u32::MAX as u64] {
        let square = root * root;
        for x in [square.saturating_sub(1), square, square.saturating_add(1)] {
            check(SCALAR, "isqrt", vec![u(x)], vec![u(x.isqrt())]);
        }
    }
    let signed = [i64::MIN, i64::MIN + 1, -100, -1, 0, 1, 100, i64::MAX];
    for a in signed {
        check(SCALAR, "magnitude", vec![s(a)], vec![u(a.unsigned_abs())]);
        check(SCALAR, "signum", vec![s(a)], vec![s(a.signum())]);
        for c in signed {
            check(SCALAR, "signed_min", vec![s(a), s(c)], vec![s(a.min(c))]);
            check(SCALAR, "signed_max", vec![s(a), s(c)], vec![s(a.max(c))]);
        }
    }
}
fn reference_gcd(mut a: u64, mut c: u64) -> u64 {
    // Stein's method is deliberately distinct from source Euclidean division.
    if a == 0 {
        return c;
    }
    if c == 0 {
        return a;
    }
    let shift = (a | c).trailing_zeros();
    a >>= a.trailing_zeros();
    loop {
        c >>= c.trailing_zeros();
        if a > c {
            std::mem::swap(&mut a, &mut c);
        }
        c -= a;
        if c == 0 {
            return a << shift;
        }
    }
}
#[test]
fn gcd_lcm_and_power() {
    let xs = values();
    for &a in &xs {
        for &c in &xs {
            let g = reference_gcd(a, c);
            check(SCALAR, "gcd", vec![u(a), u(c)], vec![u(g)]);
            let lcm = if g == 0 {
                Some(0)
            } else {
                u64::try_from(u128::from(a) * u128::from(c) / u128::from(g)).ok()
            };
            check(SCALAR, "lcm", vec![u(a), u(c)], checked(lcm));
        }
        for exp in [0, 1, 2, 3, 4, 7, 31, 32, 41, 63, 64, 65, 127, 255] {
            check(
                SCALAR,
                "checked_pow",
                vec![u(a), u(exp)],
                checked(a.checked_pow(exp as u32)),
            );
        }
    }
    for (a, exp, result) in [(0, u64::MAX, 0), (1, u64::MAX, 1)] {
        check(
            SCALAR,
            "checked_pow",
            vec![u(a), u(exp)],
            checked(Some(result)),
        );
    }
}
#[test]
fn bit_operations() {
    for x in values() {
        for (name, expected) in [
            ("popcount", x.count_ones()),
            ("leading_zeros", x.leading_zeros()),
            ("trailing_zeros", x.trailing_zeros()),
            ("bit_width", 64 - x.leading_zeros()),
        ] {
            check(BITS, name, vec![u(x)], vec![b(expected as u8)]);
        }
        check(
            BITS,
            "first_set",
            vec![u(x)],
            vec![
                b(if x == 0 { 0 } else { x.trailing_zeros() as u8 }),
                Data::Bool(x != 0),
            ],
        );
        check(
            BITS,
            "last_set",
            vec![u(x)],
            vec![
                b(if x == 0 {
                    0
                } else {
                    (63 - x.leading_zeros()) as u8
                }),
                Data::Bool(x != 0),
            ],
        );
        check(
            BITS,
            "is_power_of_two",
            vec![u(x)],
            vec![Data::Bool(x.is_power_of_two())],
        );
        check(BITS, "reverse_bits", vec![u(x)], vec![u(x.reverse_bits())]);
        check(BITS, "swap_bytes", vec![u(x)], vec![u(x.swap_bytes())]);
        for n in [0, 1, 7, 8, 31, 32, 63, 64, 65, 127, 128, 255] {
            check(
                BITS,
                "rotate_left",
                vec![u(x), b(n)],
                vec![u(x.rotate_left(n.into()))],
            );
            check(
                BITS,
                "rotate_right",
                vec![u(x), b(n)],
                vec![u(x.rotate_right(n.into()))],
            );
        }
    }
    for n in 0..=255_u8 {
        let expected = match n {
            0..=63 => Some((1_u64 << n) - 1),
            64 => Some(u64::MAX),
            _ => None,
        };
        check(BITS, "low_mask", vec![b(n)], checked(expected));
    }
}
#[test]
fn field_boundaries() {
    for x in [0, 1, u64::MAX, 0x0123_4567_89ab_cdef] {
        for offset in [0_u8, 1, 7, 8, 31, 32, 63, 64, 65, 255] {
            for width in [0_u8, 1, 7, 8, 31, 32, 63, 64, 65, 255] {
                let valid = u16::from(offset) + u16::from(width) <= 64;
                let mask = if valid { (1_u128 << width) - 1 } else { 0 };
                let field = valid.then(|| ((u128::from(x) >> offset) & mask) as u64);
                check(
                    BITS,
                    "extract",
                    vec![u(x), b(offset), b(width)],
                    checked(field),
                );
                for value in [0, 1, 255, u64::MAX] {
                    let inserted = if valid && u128::from(value) <= mask {
                        Some(
                            ((u128::from(x) & !(mask << offset)) | (u128::from(value) << offset))
                                as u64,
                        )
                    } else {
                        None
                    };
                    check(
                        BITS,
                        "insert",
                        vec![u(x), u(value), b(offset), b(width)],
                        checked(inserted),
                    );
                }
            }
        }
    }
}
#[test]
fn branch_witnesses() {
    // A witness is a concrete branch event from actual source execution.
    // This bounded inventory supplies no exhaustive feasible-path proof.
    for (source, entry, cases) in [
        (
            SCALAR,
            "checked_add",
            vec![vec![u(0), u(0)], vec![u(u64::MAX), u(1)]],
        ),
        (
            SCALAR,
            "checked_sub",
            vec![vec![u(1), u(0)], vec![u(0), u(1)]],
        ),
        (
            SCALAR,
            "checked_mul",
            vec![vec![u(0), u(u64::MAX)], vec![u(u64::MAX), u(2)]],
        ),
        (SCALAR, "div_rem", vec![vec![u(3), u(2)], vec![u(3), u(0)]]),
        (
            BITS,
            "rotate_left",
            vec![vec![u(3), b(0)], vec![u(3), b(1)]],
        ),
        (
            BITS,
            "extract",
            vec![vec![u(3), b(0), b(1)], vec![u(3), b(64), b(1)]],
        ),
    ] {
        let mut outcomes = [false; 2];
        for args in cases {
            for event in execute(source, entry, args).unwrap().trace() {
                if event.function == entry
                    && let Effect::Branch(outcome) = event.effect
                {
                    outcomes[usize::from(outcome)] = true;
                }
            }
        }
        assert_eq!(outcomes, [true, true], "{entry}");
    }
}
#[test]
fn signed_checked_and_interpolation() {
    let xs = [
        i64::MIN,
        i64::MIN + 1,
        -(1 << 32),
        -100,
        -2,
        -1,
        0,
        1,
        2,
        100,
        1 << 32,
        i64::MAX - 1,
        i64::MAX,
    ];
    for a in xs {
        for c in xs {
            for (name, value) in [
                ("checked_signed_add", a.checked_add(c)),
                ("checked_signed_sub", a.checked_sub(c)),
                ("checked_signed_mul", a.checked_mul(c)),
            ] {
                check(
                    SCALAR,
                    name,
                    vec![s(a), s(c)],
                    vec![s(value.unwrap_or(0)), Data::Bool(value.is_some())],
                );
            }
            let quotient = a.checked_div(c);
            let remainder = a.checked_rem(c);
            check(
                SCALAR,
                "signed_div_rem",
                vec![s(a), s(c)],
                vec![
                    s(quotient.unwrap_or(0)),
                    s(remainder.unwrap_or(0)),
                    Data::Bool(quotient.is_some()),
                ],
            );
        }
    }
    for a in [0, 1, 100, 1 << 63, u64::MAX] {
        for c in [0, 1, 100, 1 << 63, u64::MAX] {
            for d in [0, 1, 2, 3, 10, u64::MAX] {
                for t in [0, 1, d / 2, d, d.saturating_add(1)] {
                    // Independent signed delta formulation with truncation adjusted to floor.
                    let value = if d == 0 || t > d {
                        None
                    } else {
                        let delta = i128::from(c) - i128::from(a);
                        // Products can exceed i128, so use magnitude u128 then exact floor.
                        let magnitude = delta.unsigned_abs() * u128::from(t);
                        Some(if delta < 0 {
                            (u128::from(a) - magnitude.div_ceil(u128::from(d))) as u64
                        } else {
                            (u128::from(a) + magnitude / u128::from(d)) as u64
                        })
                    };
                    check(SCALAR, "lerp", vec![u(a), u(c), u(t), u(d)], checked(value));
                }
            }
        }
    }
}
#[test]
fn factorial_log_and_power_boundaries() {
    let mut factorial = Some(1_u64);
    for n in 0..=25 {
        if n > 0 {
            factorial = factorial.and_then(|v| v.checked_mul(n));
        }
        check(SCALAR, "factorial", vec![u(n)], checked(factorial));
    }
    check(SCALAR, "factorial", vec![u(u64::MAX)], checked(None));
    for x in values() {
        check(
            BITS,
            "next_power_of_two",
            vec![u(x)],
            checked(x.checked_next_power_of_two()),
        );
        let floor = if x == 0 { 0 } else { 1 << x.ilog2() };
        check(BITS, "floor_power_of_two", vec![u(x)], vec![u(floor)]);
        for base in [0, 1, 2, 3, 10, 16, 255, u64::MAX] {
            let log = x.checked_ilog(base);
            check(
                SCALAR,
                "floor_log",
                vec![u(x), u(base)],
                vec![b(log.unwrap_or(0) as u8), Data::Bool(log.is_some())],
            );
        }
    }
}
#[test]
fn every_source_conditional_has_two_concrete_witnesses() {
    use std::collections::BTreeSet;
    use trame_systems_ir_provisional::ir::{Decl, Term};
    let mut expected = BTreeSet::new();
    for source in [SCALAR, BITS] {
        for declaration in Module::decode(source).unwrap().decls {
            if let Decl::Function(function) = declaration {
                for block in function.blocks {
                    if matches!(block.term, Term::If(..)) {
                        for outcome in [false, true] {
                            expected.insert((function.name.clone(), block.site.clone(), outcome));
                        }
                    }
                }
            }
        }
    }
    let mut observed = BTreeSet::new();
    let mut witness = |source: &[u8], entry: &str, args: Vec<Data>| {
        for event in execute(source, entry, args).unwrap().trace() {
            if let Effect::Branch(outcome) = event.effect {
                observed.insert((event.function.clone(), event.site.clone(), outcome));
            }
        }
    };
    for entry in [
        "checked_add",
        "checked_sub",
        "checked_mul",
        "div_rem",
        "ceil_div",
        "round_div",
        "align_down",
        "align_up",
        "lcm",
    ] {
        for (a, c) in [(0, 0), (1, 0), (0, 1), (3, 2), (4, 2), (u64::MAX, 2)] {
            witness(SCALAR, entry, vec![u(a), u(c)]);
        }
    }
    for (a, c) in [(0, 0), (0, 1), (21, 14)] {
        witness(SCALAR, "gcd", vec![u(a), u(c)]);
    }
    for (a, e) in [
        (0, 0),
        (0, 1),
        (2, 1),
        (2, 2),
        (2, 3),
        (2, 64),
        (3, 41),
        (u64::MAX, 3),
    ] {
        witness(SCALAR, "checked_pow", vec![u(a), u(e)]);
    }
    for x in [0, 1, 2, u64::MAX] {
        witness(SCALAR, "isqrt", vec![u(x)]);
    }
    for (lo, hi) in [(0, 0), (0, 2), (2, 0)] {
        witness(SCALAR, "clamp", vec![u(1), u(lo), u(hi)]);
    }
    for x in [-1, 0, 1] {
        witness(SCALAR, "magnitude", vec![s(x)]);
    }
    for entry in [
        "checked_signed_add",
        "checked_signed_sub",
        "checked_signed_mul",
        "signed_div_rem",
    ] {
        for (a, c) in [(0, 0), (1, 1), (i64::MAX, 2), (i64::MIN, -1), (i64::MIN, 1)] {
            witness(SCALAR, entry, vec![s(a), s(c)]);
        }
    }
    for (t, d) in [(0, 0), (0, 1), (1, 0), (2, 1)] {
        witness(SCALAR, "lerp", vec![u(0), u(1), u(t), u(d)]);
    }
    for n in [0, 1, 20, 21] {
        witness(SCALAR, "factorial", vec![u(n)]);
    }
    for (x, base) in [(0, 2), (1, 1), (1, 2), (16, 2)] {
        witness(SCALAR, "floor_log", vec![u(x), u(base)]);
    }
    for entry in [
        "popcount",
        "trailing_zeros",
        "leading_zeros",
        "bit_width",
        "first_set",
        "last_set",
        "is_power_of_two",
        "reverse_bits",
        "swap_bytes",
        "next_power_of_two",
        "floor_power_of_two",
    ] {
        for x in [0, 1, 2, u64::MAX] {
            witness(BITS, entry, vec![u(x)]);
        }
    }
    for entry in ["rotate_left", "rotate_right"] {
        for n in [0, 1, 64, 255] {
            witness(BITS, entry, vec![u(1), b(n)]);
        }
    }
    for n in [0, 64, 65] {
        witness(BITS, "low_mask", vec![b(n)]);
    }
    for (offset, width) in [(0, 1), (0, 0), (64, 0), (64, 1)] {
        witness(BITS, "extract", vec![u(1), b(offset), b(width)]);
        for value in [0, 1, u64::MAX] {
            witness(BITS, "insert", vec![u(1), u(value), b(offset), b(width)]);
        }
    }
    let missing = expected.difference(&observed).collect::<Vec<_>>();
    assert!(
        missing.is_empty(),
        "missing conditional outcomes: {missing:?}"
    );
    assert_eq!(observed.len(), expected.len());
    println!(
        "{} concrete source conditional outcomes witnessed",
        observed.len()
    );
}
