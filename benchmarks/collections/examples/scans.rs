//! Dedicated paired probes for first-match and weighted minimum scans.
//! Use the common runner without changing the historical workload schedule.
#![forbid(unsafe_code)]
#[path = "../src/measure.rs"]
mod measure;
#[path = "../src/probe.rs"]
mod probe;
#[path = "../src/runner.rs"]
mod runner;
use measure::{Case, Input, Outcome, Side, batch};
use std::hint::black_box;
use trame_native_bootstrap::{Machine, Region, vector, weighted_csr};

fn main() {
    runner::run(cases)
}

fn queries(n: usize) -> usize {
    // Keys and permutations contain only n entries on small training inputs.
    if n <= 512 { n.min(32) } else { 4 }
}
fn cases() -> Vec<Case> {
    let mut list = Vec::new();
    for sizes in [[32, 512], [4096, 32768]] {
        let find = |rust, workload, run| Case {
            structure: "vector",
            rust,
            workload,
            sizes,
            ops: queries,
            run,
        };
        let choose = |rust, workload, run| Case {
            structure: "weighted_csr",
            rust,
            workload,
            sizes,
            ops: queries,
            run,
        };
        list.extend([
            find(
                "slice position / hits",
                "shuffled resident hits",
                search::<0>,
            ),
            find("slice position / absent", "nonresident keys", search::<1>),
            find(
                "slice position / ties",
                "duplicate keys and misses",
                search::<2>,
            ),
            find(
                "slice position / edges",
                "first and last element",
                search::<3>,
            ),
            choose(
                "linear minimum / empty",
                "no eligible vertex",
                frontier::<0>,
            ),
            choose(
                "linear minimum / sparse",
                "one in sixteen eligible",
                frontier::<1>,
            ),
            choose("linear minimum / dense", "all eligible", frontier::<2>),
            choose(
                "linear minimum / ties",
                "equal distances with half eligible",
                frontier::<3>,
            ),
        ]);
    }
    list
}

fn search<const MODE: u8>(input: &Input, side: Side, rounds: usize, verify: bool) -> Outcome {
    let n = input.n;
    let mut values = input.keys.clone();
    if MODE == 2 {
        for v in &mut values {
            *v &= 15
        }
    }
    let keys: Vec<u64> = (0..queries(n))
        .map(|k| match MODE {
            0 => values[input.indices[k]],
            // Odd multiplication permutes u64. The input generator uses
            // indices below n, so these keys are guaranteed absent.
            1 => ((n + k) as u64).wrapping_mul(0xd1342543de82ef95),
            2 => input.values[k] & 31,
            _ => values[(k & 1) * (n - 1)],
        })
        .collect();
    let mut ticks = 0;
    let mut result = match side {
        Side::Trame => {
            let bytes = values.iter().map(|x| x.to_le_bytes()).collect::<Vec<_>>();
            let mut r = [Region::input(bytes.as_flattened(), 8).unwrap()];
            let mut m = Machine::<false>::new(&mut r, u64::MAX).unwrap();
            let p = m.base(0).unwrap();
            let out = batch(rounds, verify, |sink| {
                for &x in &keys {
                    let (status, len, i) =
                        vector::v_find(&mut m, black_box(p), n as u64, n as u64, black_box(x))
                            .unwrap();
                    sink.take(status.into());
                    sink.take(len);
                    sink.take(i);
                }
            });
            ticks = m.ticks();
            out
        }
        Side::Rust => batch(rounds, verify, |sink| {
            for &x in &keys {
                let v = black_box(values.as_slice());
                let x = black_box(x);
                let found = v.iter().position(|&y| y == x);
                sink.take(found.is_none().into());
                sink.take(v.len() as u64);
                sink.take(found.unwrap_or(v.len()) as u64);
            }
        }),
    };
    result.ticks = ticks;
    result
}

fn frontier<const MODE: u8>(input: &Input, side: Side, rounds: usize, verify: bool) -> Outcome {
    let n = input.n;
    let flags: Vec<u64> = input
        .indices
        .iter()
        .map(|i| match MODE {
            0 => 2,
            1 => u64::from(i % 16 == 0),
            2 => 1,
            _ => (i % 2) as u64,
        })
        .collect();
    let dist = if MODE == 3 {
        vec![u64::MAX; n]
    } else {
        input.values.clone()
    };
    let mut ticks = 0;
    let mut result = match side {
        Side::Trame => {
            let d = dist.iter().map(|x| x.to_le_bytes()).collect::<Vec<_>>();
            let s = flags.iter().map(|x| x.to_le_bytes()).collect::<Vec<_>>();
            let mut r = [
                Region::input(d.as_flattened(), 8).unwrap(),
                Region::input(s.as_flattened(), 8).unwrap(),
            ];
            let mut m = Machine::<false>::new(&mut r, u64::MAX).unwrap();
            let (d, s) = (m.base(0).unwrap(), m.base(1).unwrap());
            let out = batch(rounds, verify, |sink| {
                for _ in 0..queries(n) {
                    let (found, best, cost) =
                        weighted_csr::v_choose(&mut m, black_box(d), black_box(s), n as u64)
                            .unwrap();
                    sink.take(found.into());
                    sink.take(best);
                    sink.take(cost);
                }
            });
            ticks = m.ticks();
            out
        }
        Side::Rust => batch(rounds, verify, |sink| {
            for _ in 0..queries(n) {
                let d = black_box(dist.as_slice());
                let s = black_box(flags.as_slice());
                let (mut found, mut best, mut cost) = (false, 0, 0);
                // Read eligibility first. Inactive vertices never require
                // distance, including when many consecutive flags are cold.
                for i in 0..d.len().min(s.len()) {
                    if s[i] != 1 {
                        continue;
                    }
                    let value = d[i];
                    if !found || value < cost {
                        found = true;
                        best = i as u64;
                        cost = value;
                    }
                }
                sink.take(found.into());
                sink.take(best);
                sink.take(cost);
            }
        }),
    };
    result.ticks = ticks;
    result
}
