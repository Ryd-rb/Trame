#![forbid(unsafe_code)]
use trame_native_bootstrap::{Fault, Machine, Region, bitset, dense_graph, sparse_min};

fn shape<const TRACE: bool>(n: u64, c: u64, limit: u64) -> (Result<(u16, u64, u64), Fault>, u64) {
    let mut m = Machine::<TRACE>::new(&mut [], limit).unwrap();
    let result = sparse_min::v_shape(&mut m, c, n);
    (result, m.ticks())
}

fn query<const TRACE: bool>(
    n: u64,
    width: u64,
    limit: u64,
) -> (Result<(u16, u64, u64), Fault>, u64) {
    let p = [0u8; 65 * 8];
    let t = [0u8; 65 * 8 * 7];
    let mut regions = [Region::input(&p, 8).unwrap(), Region::input(&t, 8).unwrap()];
    let mut m = Machine::<TRACE>::new(&mut regions, limit).unwrap();
    let (a, b) = (m.base(0).unwrap(), m.base(1).unwrap());
    // Each admitted query reads only two valid zero-index entries from
    // a synthetic table. It tests control flow rather than table construction.
    let result = sparse_min::v_query(&mut m, a, b, 65 * 7, n, 0, width);
    (result, m.ticks())
}

fn count<const TRACE: bool>(x: u64, limit: u64, graph: bool) -> (Result<(u16, u64), Fault>, u64) {
    let mut b = [0u8; 8 * 64];
    b[..8].copy_from_slice(&x.to_le_bytes());
    let mut regions = [Region::input(&b, 8).unwrap()];
    let mut m = Machine::<TRACE>::new(&mut regions, limit).unwrap();
    let p = m.base(0).unwrap();
    let result = if graph {
        dense_graph::v_edge_count(&mut m, p, 64)
    } else {
        bitset::v_count(&mut m, p, 1)
    };
    (result, m.ticks())
}

#[test]
fn lengths_and_spans_cross_every_fuel_boundary() {
    for n in [
        0,
        1,
        2,
        3,
        7,
        8,
        15,
        16,
        31,
        32,
        63,
        64,
        65,
        (1 << 55) - 1,
        1 << 55,
        u64::MAX,
    ] {
        for c in [0, 1, 455, (1 << 61) - 1, u64::MAX] {
            for limit in 0..=302 {
                assert_eq!(shape::<true>(n, c, limit), shape::<false>(n, c, limit));
            }
        }
        for limit in 0..=185 {
            assert_eq!(query::<true>(65, n, limit), query::<false>(65, n, limit));
        }
    }
}

#[test]
fn set_bit_counters_preserve_both_branch_polarities() {
    for bits in [0, 1, 2, 3, 0x5555_5555_5555_5555, 1 << 63, u64::MAX] {
        for graph in [false, true] {
            let (answer, ticks) = count::<true>(bits, u64::MAX, graph);
            assert_eq!(answer, Ok((0, bits.count_ones() as u64)));
            for limit in 0..=ticks + 1 {
                assert_eq!(
                    count::<true>(bits, limit, graph),
                    count::<false>(bits, limit, graph)
                );
            }
        }
    }
}
