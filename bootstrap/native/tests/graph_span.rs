#![forbid(unsafe_code)]
use trame_native_bootstrap::{Fault, Machine, Region, dense_graph, sparse_min};
use trame_systems_ir_provisional::Module;

#[path = "../lower.rs"]
mod lower;

#[derive(Clone, Copy, Debug)]
enum Grant {
    Full,
    ReadOnly,
    RestrictRead,
    RestrictWrite,
    Misaligned,
    Weak,
    Offset,
    Short,
    Stale,
    Packed,
}

type ResultRow = (Result<(u16,), Fault>, u64, Vec<u8>, Vec<u8>);

fn run<const TRACE: bool>(init: bool, mode: Grant, rows: &[u64], n: u64, limit: u64) -> ResultRow {
    let foreign = &mut [Region::input(&[0; 8], 8).unwrap()];
    let other = Machine::<false>::new(foreign, 0).unwrap();
    let mut data: Vec<u8> = rows.iter().flat_map(|x| x.to_le_bytes()).collect();
    if matches!(mode, Grant::Short) {
        data.truncate(8 * n as usize - 1);
    }
    let len = data.len();
    let mut marks = vec![0x55; len.div_ceil(8)];
    let region = match mode {
        Grant::ReadOnly => Region::input(&data, 8),
        Grant::Weak => Region::owned(&mut data, 4),
        Grant::Packed => Region::uninitialized_packed(&mut data, &mut marks, 8),
        Grant::RestrictRead => Region::owned(&mut data, 8).unwrap().restrict(0..8, 0..len),
        Grant::RestrictWrite => Region::owned(&mut data, 8).unwrap().restrict(0..len, 0..8),
        _ => Region::owned(&mut data, 8),
    }
    .unwrap();
    let mut regions = [region];
    let mut m = Machine::<TRACE>::new(&mut regions, limit).unwrap();
    let base = m.base(0).unwrap();
    let p = match mode {
        Grant::Stale => other.base(0).unwrap(),
        Grant::Misaligned => m.off(base, 1).unwrap(),
        Grant::Offset => m.off(base, 8).unwrap(),
        _ => base,
    };
    let answer = if init {
        dense_graph::v_init(&mut m, p, n)
    } else {
        dense_graph::v_closure(&mut m, p, n)
    };
    (answer, m.ticks(), data, marks)
}

#[test]
fn every_budget_preserves_the_original_fault_prefix() {
    for mode in [
        Grant::Full,
        Grant::ReadOnly,
        Grant::RestrictRead,
        Grant::RestrictWrite,
        Grant::Misaligned,
        Grant::Weak,
        Grant::Offset,
        Grant::Short,
        Grant::Stale,
        Grant::Packed,
    ] {
        for init in [true, false] {
            for rows in [[3, 5, 1, 0xa5], [0; 4], [u64::MAX; 4]] {
                let (_, ticks, ..) = run::<true>(init, mode, &rows, 3, 1000);
                for budget in 0..=ticks + 1 {
                    assert_eq!(
                        run::<false>(init, mode, &rows, 3, budget),
                        run::<true>(init, mode, &rows, 3, budget),
                        "{mode:?} init={init} limit={budget}"
                    );
                }
                assert_eq!(
                    run::<false>(init, mode, &rows, 3, u64::MAX),
                    run::<true>(init, mode, &rows, 3, u64::MAX)
                );
            }
        }
    }
}

#[test]
fn all_three_vertex_graphs_and_boundary_sizes() {
    for bits in 0..512u64 {
        let rows: Vec<_> = (0..3).map(|i| (bits >> (3 * i)) & 7).collect();
        let got = run::<false>(false, Grant::Full, &rows, 3, u64::MAX);
        assert_eq!(got, run::<true>(false, Grant::Full, &rows, 3, u64::MAX));
        // Independent bounded path expansion. Include the start vertex only
        // if a positive-length cycle reaches it.
        for (i, &direct) in rows.iter().enumerate() {
            let mut reached = direct;
            for _ in 1..3 {
                let before = reached;
                for (j, &next) in rows.iter().enumerate() {
                    if before & (1 << j) != 0 {
                        reached |= next;
                    }
                }
            }
            assert_eq!(got.2[8 * i..8 * i + 8], reached.to_le_bytes());
        }
    }
    let rows: Vec<_> = (0..64).map(|i| 1u64.rotate_left(i + 1)).collect();
    for n in [0, 1, 2, 63, 64, 65, u64::MAX] {
        assert_eq!(
            run::<false>(false, Grant::Full, &rows, n, u64::MAX),
            run::<true>(false, Grant::Full, &rows, n, u64::MAX)
        );
    }
}

#[test]
fn index_fill_including_short_tables_and_aliases() {
    let m = Module::decode(trame_indexes_checks::source("sparse_min")).unwrap();
    let mut code = String::new();
    lower::module(
        &mut code,
        "sparse_min",
        &m,
        &trame_indexes_checks::contracts("sparse_min"),
    );
    assert!(code.contains("ctx.fill_indices(v_t,v_i,v_n)"));
    fn build<const TRACE: bool>(
        len: usize,
        alias: bool,
        budget: u64,
    ) -> (Result<(u16, u64), Fault>, u64, Vec<u8>) {
        let mut table = vec![0x55; len];
        let mut regions = [
            Region::input(&[0; 32], 8).unwrap(),
            Region::owned(&mut table, 8).unwrap(),
        ];
        let mut m = Machine::<TRACE>::new(&mut regions, budget).unwrap();
        let input = m.base(usize::from(alias)).unwrap();
        let out = m.base(1).unwrap();
        let answer = sparse_min::v_build(&mut m, input, out, 12, 4);
        (answer, m.ticks(), table)
    }
    for len in [7, 31, 32, 96] {
        for alias in [false, true] {
            let reference = build::<true>(len, alias, u64::MAX);
            assert_eq!(build::<false>(len, alias, u64::MAX), reference);
            for limit in 0..=reference.1 + 1 {
                assert_eq!(
                    build::<false>(len, alias, limit),
                    build::<true>(len, alias, limit)
                );
            }
        }
    }
}

#[test]
fn type_correct_near_misses_cannot_authorize_bulk_writes() {
    let src = std::str::from_utf8(trame_graphs_checks::source("dense_graph")).unwrap();
    let emit = |text: &str| {
        let mut out = String::new();
        let module = Module::decode(text.as_bytes()).unwrap();
        lower::module(
            &mut out,
            "dense_graph",
            &module,
            &trame_graphs_checks::contracts("dense_graph"),
        );
        out
    };
    let code = emit(src);
    assert_eq!(code.matches("ctx.conditional_or(").count(), 1);
    assert_eq!(code.matches("ctx.bulk_fill(").count(), 1);
    for (from, to) in [
        ("[and] [old bit]", "[and] [old i]"),
        ("[eq] [b [u64 '0']]", "[eq] [b [u64 '1']]"),
        ("[or] [old row]", "[xor] [old row]"),
        ("[or] [old row]", "[or] [old i]"),
        (
            "[s14 if absent [inner [p n k row bit j]]",
            "[s14 if absent [inner [p n k bit row j]]",
        ),
        (
            "[s13 [[j u64]] [add] [i [u64 '1']]]",
            "[s13 [[j u64]] [add] [i [u64 '2']]]",
        ),
        ("[call write] [p i new]", "[call write] [p k new]"),
        (
            "[merge [p n k row bit i j old]]",
            "[merge [p n k row bit j i old]]",
        ),
        (
            "[s17 go [inner [p n k row bit j]]]",
            "[s17 go [inner [p n k bit row j]]]",
        ),
        ("[mul] [i [u64 '8']]", "[mulw] [i [u64 '8']]"),
    ] {
        assert_eq!(src.matches(from).count(), 1);
        assert!(
            !emit(&src.replace(from, to)).contains("ctx.conditional_or("),
            "{from}"
        );
    }
    assert!(
        !emit(&src.replace(
            "[call write] [p i [u64 '0']]",
            "[call write] [p n [u64 '0']]"
        ))
        .contains("ctx.bulk_fill(")
    );
    let renamed = src
        .replace("[fn read ", "[fn copied ")
        .replace("[call read]", "[call copied]");
    assert!(emit(&renamed).contains("ctx.conditional_or("));
}
