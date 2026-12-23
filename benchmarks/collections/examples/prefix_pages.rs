//! Additional probes for checked byte and B+ page scans. Keep these out
//! of the historical 512-row and 32-row schedules.
#![forbid(unsafe_code)]
#[path = "../src/measure.rs"]
mod measure;
#[path = "../src/probe.rs"]
mod probe;
#[path = "../src/runner.rs"]
mod runner;
use measure::{Case, Input, Outcome, Side, batch};
use std::hint::black_box;
use trame_native_bootstrap::{Machine, Region, bplus, encoder};

fn main() {
    runner::run(cases)
}

fn cases() -> Vec<Case> {
    let mut list = Vec::new();
    for sizes in [[8, 128], [4096, 65536]] {
        let skip = |rust, workload, run| Case {
            structure: "encoder",
            rust,
            workload,
            sizes,
            ops: |_| 1,
            run,
        };
        list.extend([
            skip(
                "slice position / full",
                "full horizontal run",
                horizontal::<0, false>,
            ),
            skip(
                "packed 8 / full",
                "full horizontal run",
                horizontal::<0, true>,
            ),
            skip(
                "slice position / late",
                "late delimiter",
                horizontal::<1, false>,
            ),
            skip("packed 8 / late", "late delimiter", horizontal::<1, true>),
            skip(
                "slice position / immediate",
                "immediate delimiter",
                horizontal::<2, false>,
            ),
        ]);
    }
    for sizes in [[6, 8], [12, 15]] {
        list.push(Case {
            structure: "bplus",
            rust: "slice partition_point",
            workload: "mixed page bounds",
            sizes,
            ops: |_| 128,
            run: page,
        });
    }
    list
}

fn horizontal<const MODE: u8, const PACKED: bool>(
    input: &Input,
    side: Side,
    rounds: usize,
    verify: bool,
) -> Outcome {
    let n = input.n;
    let mut bytes: Vec<_> = (0..n)
        .map(|i| if i % 2 == 0 { b' ' } else { b'\t' })
        .collect();
    if MODE == 1 {
        bytes[n - 3] = b'!';
    }
    if MODE == 2 {
        bytes[0] = b'!';
    }
    match side {
        Side::Trame => {
            let mut r = [Region::input(&bytes, 1).unwrap()];
            let mut vm = Machine::<false>::new(&mut r, u64::MAX).unwrap();
            let p = vm.base(0).unwrap();
            let mut result = batch(rounds, verify, |sink| {
                let (v,) =
                    encoder::v_skip_horizontal(&mut vm, black_box(p), black_box(n as u64), 0)
                        .unwrap();
                sink.take(v);
            });
            result.ticks = vm.ticks();
            result
        }
        Side::Rust => batch(rounds, verify, |sink| {
            let data = black_box(bytes.as_slice());
            let mut start = 0;
            if PACKED {
                for block in data.as_chunks::<8>().0 {
                    let mut ok = true;
                    for &b in block {
                        ok &= matches!(b, b' ' | b'\t');
                    }
                    if !ok {
                        break;
                    }
                    start += 8;
                }
            }
            let pos = data[start..]
                .iter()
                .position(|&b| !matches!(b, b' ' | b'\t'));
            sink.take(pos.map_or(data.len(), |i| start + i) as u64);
        }),
    }
}

fn page(input: &Input, side: Side, rounds: usize, verify: bool) -> Outcome {
    let n = input.n;
    const KEY_OFFSET: usize = 8;
    let mut data = [0u64; 68];
    let keys = &mut data[KEY_OFFSET..KEY_OFFSET + n];
    for (i, key) in keys.iter_mut().enumerate() {
        *key = (i as u64 / 2) * 3;
    }
    let queries: Vec<_> = (0..128)
        .map(|i| {
            let k = input.values[input.indices[i % n]]
                ^ input.keys[i % n].wrapping_add((i as u64).wrapping_mul(0x9e3779b97f4a7c15));
            (k % (2 * n) as u64, ((k >> 32) & 1))
        })
        .collect();
    match side {
        Side::Trame => {
            let bytes = data.map(u64::to_le_bytes);
            let mut r = [Region::input(bytes.as_flattened(), 8).unwrap()];
            let mut vm = Machine::<false>::new(&mut r, u64::MAX).unwrap();
            let p = vm.base(0).unwrap();
            let mut result = batch(rounds, verify, |sink| {
                for &(query, mode) in &queries {
                    let (v,) = bplus::v_bound(
                        &mut vm,
                        black_box(p),
                        1,
                        black_box(query),
                        n as u64,
                        black_box(mode),
                    )
                    .unwrap();
                    sink.take(v);
                }
            });
            result.ticks = vm.ticks();
            result
        }
        Side::Rust => batch(rounds, verify, |sink| {
            for &(query, mode) in &queries {
                let key = black_box(query);
                let upper = black_box(mode) == 1;
                let v = black_box(&*keys).partition_point(|&x| x < key || (upper && x == key));
                sink.take(v as u64);
            }
        }),
    }
}
