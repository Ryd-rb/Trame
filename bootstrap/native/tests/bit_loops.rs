#![forbid(unsafe_code)]
use trame_native_bootstrap::{Fault, Machine, bits};
use trame_systems_ir_provisional::Module;

#[path = "../lower.rs"]
mod lower;

#[derive(Clone, Copy, Debug)]
enum Op {
    Count,
    Width,
    Trailing,
    Reverse,
    Swap,
}
const OPS: [Op; 5] = [Op::Count, Op::Width, Op::Trailing, Op::Reverse, Op::Swap];

fn expected(op: Op, x: u64) -> (u64, u64) {
    match op {
        Op::Count => {
            let n = u64::from(x.count_ones());
            (n, 4 + 6 * n)
        }
        Op::Width => {
            let n = u64::from(64 - x.leading_zeros());
            (n, 4 + 5 * n)
        }
        Op::Trailing if x == 0 => (64, 3),
        Op::Trailing => {
            let n = u64::from(x.trailing_zeros());
            (n, 6 + 6 * n)
        }
        Op::Reverse => (x.reverse_bits(), 516),
        Op::Swap => (x.swap_bytes(), 68),
    }
}

fn run<const TRACE: bool>(op: Op, x: u64, limit: u64) -> (Result<u64, Fault>, u64) {
    let mut m = Machine::<TRACE>::new(&mut [], limit).unwrap();
    let result = match op {
        Op::Count => bits::v_popcount(&mut m, x).map(|(n,)| u64::from(n)),
        Op::Width => bits::v_bit_width(&mut m, x).map(|(n,)| u64::from(n)),
        Op::Trailing => bits::v_trailing_zeros(&mut m, x).map(|(n,)| u64::from(n)),
        Op::Reverse => bits::v_reverse_bits(&mut m, x).map(|(n,)| n),
        Op::Swap => bits::v_swap_bytes(&mut m, x).map(|(n,)| n),
    };
    if TRACE {
        assert_eq!(m.trace().len() as u64, m.ticks());
        assert_eq!(m.failed_site(), None);
    }
    (result, m.ticks())
}

#[test]
fn exact_cost_and_result_across_word_boundaries() {
    for x in (0..=u64::from(u16::MAX)).chain((0..64).flat_map(|i| [1u64 << i, u64::MAX << i])) {
        for op in OPS {
            let (answer, cost) = expected(op, x);
            assert_eq!(run::<false>(op, x, cost), (Ok(answer), cost));
        }
    }
}

#[test]
fn every_budget_cutoff_matches_the_unfolded_trace() {
    for x in [0, 1, 2, 1 << 63, 0x1234_5678_9abc_def0, u64::MAX] {
        for op in OPS {
            let (answer, cost) = expected(op, x);
            for limit in 0..=cost + 1 {
                let want = if limit < cost {
                    (Err(Fault::Limit), limit)
                } else {
                    (Ok(answer), cost)
                };
                assert_eq!(run::<true>(op, x, limit), want, "{op:?} {x} {limit}");
                assert_eq!(run::<false>(op, x, limit), want, "{op:?} {x} {limit}");
            }
        }
    }
}

#[test]
fn only_complete_recurrences_are_folded_and_replay_stays_scalar() {
    let source = std::str::from_utf8(trame_numbers_checks::BITS).unwrap();
    let folds = |text: &str, replay: bool| {
        let module = Module::decode(text.as_bytes()).unwrap();
        let mut code = String::new();
        let contracts = trame_numbers_checks::contracts();
        if replay {
            lower::checked_module::<false>(&mut code, "test", &module, &contracts);
        } else {
            lower::module(&mut code, "test", &module, &contracts);
        }
        code.matches("let rounds=").count()
    };
    assert_eq!(folds(source, false), 5);
    assert_eq!(folds(source, true), 0);
    assert_eq!(folds(&source.replace("loop", "cycle"), false), 5);
    for (from, to) in [
        ("[and] [x d]", "[or] [x d]"),
        ("[again go [loop [v c]]]", "[again go [loop [x c]]]"),
        ("[eq] [b [u64 '1']]", "[eq] [b [u64 '0']]"),
        ("[lsr] [x [u8 '1']]", "[lsr] [x [u8 '0']]"),
        ("[add] [n [u8 '1']]", "[addw] [n [u8 '1']]"),
        ("[next [x r n]]", "[next [r x n]]"),
        ("[loop [y v c]]", "[loop [v y c]]"),
        ("[or] [s b]", "[xor] [s b]"),
        ("[eq] [n [u8 '8']]", "[eq] [n [u8 '7']]"),
        ("[and] [x [u64 '255']]", "[and] [x [u64 '127']]"),
    ] {
        let changed = source.replacen(from, to, 1);
        assert_ne!(source, changed);
        assert_eq!(folds(&changed, false), 4, "{to}");
    }
}
