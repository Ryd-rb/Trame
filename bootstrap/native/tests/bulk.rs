#![forbid(unsafe_code)]
use trame_native_bootstrap::{Fault, Machine, Region, bitset};

#[path = "../lower.rs"]
mod lower;

#[derive(Clone, Copy, Debug)]
enum Op {
    Clear,
    Count,
    Union,
    Intersection,
    Difference,
    Symmetric,
}
#[derive(Clone, Copy, Debug)]
enum Case {
    Full,
    Offset,
    MissingLastRead,
    MissingLastWrite,
    PartialWord,
    Marked,
    MarkedInput,
    ReadOnly,
    Same,
    ShiftedAlias,
    WeakAlignment,
    Misaligned,
    Foreign,
    ForeignInput,
}

#[derive(Debug, PartialEq, Eq)]
struct Outcome {
    result: Result<(u16, u64), Fault>,
    ticks: u64,
    dst: [u8; 32],
    src: [u8; 32],
    marks: [bool; 32],
}

fn run<const TRACE: bool>(op: Op, case: Case, n: u64, limit: u64) -> Outcome {
    let mut dst = [0; 32];
    let mut src = [0; 32];
    for (i, x) in [u64::MAX, 0, 0x810b_d7cc_7676_feb9, 0x5555]
        .into_iter()
        .enumerate()
    {
        dst[i * 8..][..8].copy_from_slice(&x.to_le_bytes());
        src[i * 8..][..8].copy_from_slice(&(x ^ 0x117d_5d36_eeee_1122).to_le_bytes());
    }
    let mut marks = [true; 32];
    let mut other_marks = [true; 32];
    let mut input = [Region::input(&[0; 8], 8).unwrap()];
    let foreign = Machine::<false>::new(&mut input, 0)
        .unwrap()
        .base(0)
        .unwrap();
    let a = match case {
        Case::Marked => Region::uninitialized(&mut dst, &mut marks, 8),
        Case::ReadOnly => Region::input(&dst, 8),
        Case::WeakAlignment => Region::owned(&mut dst, 4),
        Case::Offset => Region::owned(&mut dst, 8).unwrap().restrict(8..32, 8..32),
        Case::MissingLastWrite => Region::owned(&mut dst, 8).unwrap().restrict(0..32, 0..23),
        Case::PartialWord => Region::owned(&mut dst[..23], 8),
        _ => Region::owned(&mut dst, 8),
    }
    .unwrap();
    let b = match case {
        Case::MarkedInput => Region::uninitialized(&mut src, &mut other_marks, 8),
        Case::MissingLastRead => Region::input(&src, 8).unwrap().restrict(0..23, 0..0),
        _ => Region::input(&src, 8),
    }
    .unwrap();
    let mut regions = [a, b];
    let mut vm = Machine::<TRACE>::new(&mut regions, limit).unwrap();
    let base = vm.base(0).unwrap();
    let p = match case {
        Case::Offset | Case::ShiftedAlias => vm.off(base, 8).unwrap(),
        Case::Misaligned => vm.off(base, 1).unwrap(),
        Case::Foreign => foreign,
        _ => base,
    };
    let q = match case {
        Case::Same | Case::ShiftedAlias => base,
        Case::ForeignInput => foreign,
        _ => vm.base(1).unwrap(),
    };
    let result = match op {
        Op::Clear => bitset::v_clear(&mut vm, p, n),
        Op::Count => bitset::v_count(&mut vm, p, n),
        Op::Union => bitset::v_union(&mut vm, p, q, n),
        Op::Intersection => bitset::v_intersection(&mut vm, p, q, n),
        Op::Difference => bitset::v_difference(&mut vm, p, q, n),
        Op::Symmetric => bitset::v_symmetric_difference(&mut vm, p, q, n),
    };
    let ticks = vm.ticks();
    assert!(ticks <= limit);
    assert_eq!(vm.trace().len(), if TRACE { ticks as usize } else { 0 });
    Outcome {
        result,
        ticks,
        dst,
        src,
        marks,
    }
}

#[test]
fn initialized_prefix_resumes_at_the_first_unreadable_word() {
    fn attempt<const TRACE: bool>(limit: u64, count: bool, initialized: u64) -> Outcome {
        let mut dst = [1; 32];
        let mut src = [2; 32];
        let mut packed = [0; 4];
        let mut marks = [false; 32];
        let mut regions = [
            Region::uninitialized_packed(&mut dst, &mut packed, 8).unwrap(),
            Region::uninitialized(&mut src, &mut marks, 8).unwrap(),
        ];
        let mut vm = Machine::<TRACE>::new(&mut regions, limit).unwrap();
        let (p, q) = (vm.base(0).unwrap(), vm.base(1).unwrap());
        let result = bitset::v_clear(&mut vm, p, 4).and_then(|_| {
            bitset::v_clear(&mut vm, q, initialized)?;
            if count {
                bitset::v_count(&mut vm, q, 4)
            } else {
                bitset::v_difference(&mut vm, p, q, 4)
            }
        });
        let ticks = vm.ticks();
        Outcome {
            result,
            ticks,
            dst,
            src,
            marks,
        }
    }
    for count in [false, true] {
        for initialized in [1, 3, 4] {
            for limit in (0..=300).chain([550, 900, u64::MAX]) {
                assert_eq!(
                    attempt::<false>(limit, count, initialized),
                    attempt::<true>(limit, count, initialized)
                );
            }
        }
    }
}

#[test]
fn large_populations_and_partially_paid_chunks_match_the_guest() {
    let data: Vec<u8> = (0..256_u64)
        .flat_map(|i| i.wrapping_mul(0x9e3779b97f4a7c15).to_le_bytes())
        .collect();
    fn run_count<const TRACE: bool>(
        bytes: &[u8],
        n: u64,
        budget: u64,
    ) -> (Result<(u16, u64), Fault>, u64) {
        let mut regions = [Region::input(bytes, 8).unwrap()];
        let mut vm = Machine::<TRACE>::new(&mut regions, budget).unwrap();
        let p = vm.base(0).unwrap();
        let result = bitset::v_count(&mut vm, p, n);
        (result, vm.ticks())
    }
    for n in [63, 64, 65, 95, 96, 97, 128, 255, 256] {
        let bits: u64 = data[..8 * n as usize]
            .iter()
            .map(|b| u64::from(b.count_ones()))
            .sum();
        let ticks = 9 + 15 * n + 6 * bits;
        for limit in [
            6 + 399 * 64 - 1,
            6 + 399 * 64,
            6 + 399 * 65,
            ticks - 1,
            ticks,
            u64::MAX,
        ] {
            let actual = run_count::<false>(&data, n, limit);
            assert_eq!(actual, run_count::<true>(&data, n, limit));
            if limit >= ticks {
                assert_eq!(actual, (Ok((0, bits)), ticks));
            } else {
                assert_eq!(actual, (Err(Fault::Limit), limit));
            }
        }
    }
}

#[test]
fn prefixes_match_scalar_at_every_completion_and_fault() {
    use Case::*;
    use Op::*;
    for op in [Clear, Count, Union, Intersection, Difference, Symmetric] {
        for case in [
            Full,
            Offset,
            MissingLastRead,
            MissingLastWrite,
            PartialWord,
            Marked,
            MarkedInput,
            ReadOnly,
            Same,
            ShiftedAlias,
            WeakAlignment,
            Misaligned,
            Foreign,
            ForeignInput,
        ] {
            let actual = run::<true>(op, case, 3, u64::MAX);
            if matches!(case, Full) {
                assert!(actual.result.is_ok());
            }
            for limit in 0..=actual.ticks + 1 {
                assert_eq!(
                    run::<false>(op, case, 3, limit),
                    run::<true>(op, case, 3, limit),
                    "{op:?} {case:?} limit {limit}"
                );
            }
            for n in [0, 1, 2, 3, (1 << 58) - 1, u64::MAX] {
                assert_eq!(
                    run::<false>(op, case, n, u64::MAX),
                    run::<true>(op, case, n, u64::MAX),
                    "{op:?} {case:?} n {n}"
                );
            }
        }
    }
}

#[test]
fn exact_debits_cover_the_final_header_and_return() {
    use Op::*;
    let set = 64 + 0x810b_d7cc_7676_feb9u64.count_ones() as u64;
    for (op, cost) in [
        (Clear, 36),
        (Count, 45 + 6 * set),
        (Union, 96),
        (Intersection, 96),
        (Difference, 99),
        (Symmetric, 96),
    ] {
        let success = run::<false>(op, Case::Full, 3, u64::MAX);
        assert_eq!(success.ticks, 9 + cost);
        assert_eq!(run::<false>(op, Case::Full, 3, success.ticks), success);
        assert_eq!(
            run::<false>(op, Case::Full, 3, success.ticks - 1).result,
            Err(Fault::Limit)
        );
        if matches!(op, Count) {
            assert_eq!(success.result, Ok((0, set)));
        }
    }
}

#[test]
fn summaries_are_structural_and_fail_closed_when_dataflow_changes() {
    use trame_systems_ir_provisional::Module;
    let source = std::str::from_utf8(trame_collections_checks::source("bitset")).unwrap();
    let emit = |text: &str| {
        let m = Module::decode(text.as_bytes()).unwrap();
        let mut code = String::new();
        lower::module(
            &mut code,
            "bitset",
            &m,
            &trame_collections_checks::contracts("bitset"),
        );
        code.matches("ctx.bulk_").count()
    };
    assert_eq!(emit(source), 6);
    assert_eq!(
        emit(
            &source
                .replace("word", "renamed")
                .replace("fn read ", "fn fetch ")
                .replace("call read]", "call fetch]")
                .replace("total", "tally")
        ),
        6
    );
    for (original, mutated, expected) in [
        ("[mul] [i [u64 '8']]", "[mulw] [i [u64 '8']]", 0),
        ("[add] [i [u64 '1']]", "[addw] [i [u64 '1']]", 0),
        ("[call write] [p i [u64 '0']]", "[call write] [p i i]", 5),
        ("[and] [x prev]", "[or] [x prev]", 5),
        ("[next [p c i total]]", "[next [p c i x]]", 5),
        ("[call write] [p i z]", "[call write] [q i z]", 2),
        ("[eq] [x z]", "[eq] [y z]", 2),
        (
            "[select] [same [u64 '0'] [u64 '1']]",
            "[select] [same [u64 '1'] [u64 '0']]",
            2,
        ),
        ("[loop [p q c j t]]", "[loop [p q c j total]]", 2),
        ("[loop [p q c j t]]", "[loop [p q t j c]]", 2),
    ] {
        assert_eq!(
            emit(&source.replace(original, mutated)),
            expected,
            "{mutated}"
        );
    }
}
