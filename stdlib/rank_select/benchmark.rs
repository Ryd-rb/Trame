use crate::measure::{Case, Input, Outcome, Side, batch};
use std::hint::black_box;
use trame_native_bootstrap::{Machine, Region, rank_select};

const DENSE: u8 = 0;
const SPARSE: u8 = 1;
const RUNS: u8 = 2;
const BUILD: u8 = 0;
const RANDOM: u8 = 1;
const SEQUENTIAL: u8 = 2;
const LOW: u8 = 3;
const HIGH: u8 = 4;
const FLAT: u8 = 5;
const NAIVE: u8 = 6;

fn queries(n: usize) -> usize {
    n.clamp(8, 512) + 4
}

pub fn cases() -> Vec<Case> {
    macro_rules! row {
        ($dist:ident,$op:ident,$label:literal,$work:literal) => {
            Case {
                structure: "rank_select",
                rust: $label,
                workload: $work,
                sizes: if $op == NAIVE {
                    [511, 8191]
                } else {
                    [8191, 524301]
                },
                ops: if $op == BUILD { |_| 1 } else { queries },
                run: run::<$dist, $op>,
            }
        };
    }
    vec![
        row!(
            DENSE,
            BUILD,
            "packed dense build",
            "dense build and consume directory"
        ),
        row!(
            DENSE,
            RANDOM,
            "packed dense random",
            "dense random rank0 and rank1"
        ),
        row!(
            DENSE,
            SEQUENTIAL,
            "packed dense sequential",
            "dense sequential rank0 and rank1"
        ),
        row!(
            DENSE,
            LOW,
            "packed dense low",
            "dense low select0 and select1"
        ),
        row!(
            DENSE,
            HIGH,
            "packed dense high",
            "dense high select0 and select1"
        ),
        row!(
            SPARSE,
            BUILD,
            "packed sparse build",
            "sparse build and consume directory"
        ),
        row!(
            SPARSE,
            RANDOM,
            "packed sparse random",
            "sparse random rank0 and rank1"
        ),
        row!(
            SPARSE,
            SEQUENTIAL,
            "packed sparse sequential",
            "sparse sequential rank0 and rank1"
        ),
        row!(
            SPARSE,
            LOW,
            "packed sparse low",
            "sparse low select0 and select1"
        ),
        row!(
            SPARSE,
            HIGH,
            "packed sparse high",
            "sparse high select0 and select1"
        ),
        row!(
            RUNS,
            BUILD,
            "packed runs build",
            "runs build and consume directory"
        ),
        row!(
            RUNS,
            RANDOM,
            "packed runs random",
            "runs random rank0 and rank1"
        ),
        row!(
            RUNS,
            SEQUENTIAL,
            "packed runs sequential",
            "runs sequential rank0 and rank1"
        ),
        row!(RUNS, LOW, "packed runs low", "runs low select0 and select1"),
        row!(
            RUNS,
            HIGH,
            "packed runs high",
            "runs high select0 and select1"
        ),
        row!(
            DENSE,
            FLAT,
            "extra flat prefix",
            "dense random rank0 and rank1"
        ),
        row!(
            DENSE,
            NAIVE,
            "extra naive bit scan",
            "dense random rank0 and rank1"
        ),
    ]
}

fn data<const DIST: u8>(input: &Input) -> Vec<u64> {
    let mut p: Vec<_> = input.values[..input.n.div_ceil(64)]
        .iter()
        .enumerate()
        .map(|(i, &r)| match DIST {
            DENSE => r,
            SPARSE => 1u64 << (r % 64),
            RUNS => {
                if i / 16 % 2 == 0 {
                    0
                } else {
                    u64::MAX
                }
            }
            _ => unreachable!(),
        })
        .collect();
    if let Some(first) = p.first_mut() {
        *first = (*first | 1) & !2;
    }
    if !input.n.is_multiple_of(64) {
        *p.last_mut().unwrap() |= u64::MAX << (input.n % 64);
    }
    p
}

fn valid(n: usize, i: usize) -> u64 {
    u64::MAX >> (64 - (n - i * 64).min(64))
}

// Independent Rust control. The caller preallocates q. Store the boundary
// before adding each word after the first, repeating the total for padding.
fn directory(p: &[u64], n: usize, q: &mut [u64]) -> u64 {
    let mut count = 0;
    for (s, group) in p.chunks(8).enumerate() {
        let base = count;
        q[2 * s] = base;
        let mut fields = 0;
        for j in 0..8 {
            if j > 0 {
                fields |= (count - base) << (9 * (j - 1));
            }
            if let Some(&v) = group.get(j) {
                count += u64::from((v & valid(n, 8 * s + j)).count_ones());
            }
        }
        q[2 * s + 1] = fields;
    }
    *q.last_mut().unwrap() = count;
    count
}

fn chosen(ones: bool, len: usize, count: u64) -> u64 {
    if ones { count } else { len as u64 - count }
}

struct Control<'a> {
    p: &'a [u64],
    q: &'a [u64],
    n: usize,
    flat: Vec<u64>,
}

impl Control<'_> {
    fn rank<const OP: u8>(&self, ones: bool, pos: usize) -> (u16, u64) {
        if pos > self.n {
            return (1, 0);
        }
        let word = pos / 64;
        let r = pos % 64;
        let mut count = match OP {
            NAIVE => {
                let sum = (0..pos).map(|j| (self.p[j / 64] >> (j % 64)) & 1).sum();
                return (0, chosen(ones, pos, sum));
            }
            FLAT => self.flat[word],
            _ => {
                let i = 2 * (pos / 512);
                let j = word % 8;
                self.q[i]
                    + if j == 0 {
                        0
                    } else {
                        (self.q[i + 1] >> (9 * (j - 1))) & 511
                    }
            }
        };
        if r != 0 {
            count += u64::from((self.p[word] & ((1u64 << r) - 1)).count_ones());
        }
        (0, chosen(ones, pos, count))
    }

    fn select(&self, ones: bool, mut k: u64) -> (u16, u64) {
        if k >= chosen(ones, self.n, *self.q.last().unwrap()) {
            return (1, 0);
        }
        let (mut lo, mut hi) = (0, self.q.len() / 2);
        while hi - lo > 1 {
            let mid = lo + (hi - lo) / 2;
            if chosen(ones, mid * 512, self.q[mid * 2]) <= k {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        k -= chosen(ones, lo * 512, self.q[lo * 2]);
        for i in lo * 8..(lo * 8 + 8).min(self.p.len()) {
            let x = self.p[i];
            let mut word = (if ones { x } else { !x }) & valid(self.n, i);
            let weight = u64::from(word.count_ones());
            if k < weight {
                for _ in 0..k {
                    word &= word - 1;
                }
                return (0, i as u64 * 64 + u64::from(word.trailing_zeros()));
            }
            k -= weight;
        }
        unreachable!("valid total must name a word")
    }
}

// Both sides receive the same sequence, including both endpoint probes
// and one missing ordinal (or invalid rank position) for each symbol.
fn schedule<const OP: u8>(input: &Input, total: u64) -> Vec<(bool, u64)> {
    let n = input.n;
    let mut out = Vec::with_capacity(queries(n));
    for i in 0..queries(n) - 4 {
        let ones = i % 2 == 0;
        let count = chosen(ones, n, total);
        let x = match OP {
            LOW | HIGH => {
                let offset = (i as u64 / 2) % count.clamp(1, 256);
                if OP == LOW || count == 0 {
                    offset
                } else {
                    count - 1 - offset
                }
            }
            SEQUENTIAL => (i % n) as u64,
            _ => input.indices[i % n] as u64,
        };
        out.push((ones, x));
    }
    for ones in [false, true] {
        if matches!(OP, LOW | HIGH) {
            let limit = chosen(ones, n, total);
            out.push((ones, limit.saturating_sub(1)));
            out.push((ones, limit));
        } else {
            out.push((ones, n as u64));
            out.push((ones, n as u64 + 1));
        }
    }
    out
}

fn run<const DIST: u8, const OP: u8>(
    input: &Input,
    side: Side,
    reps: usize,
    trace: bool,
) -> Outcome {
    let n = input.n;
    let p = data::<DIST>(input);
    let mut q = vec![0; 2 * n.div_ceil(512) + 1];
    let cap = q.len() as u64;
    let total = if OP == BUILD {
        0
    } else {
        directory(&p, n, &mut q)
    };
    let ops = if OP == BUILD {
        vec![]
    } else {
        schedule::<OP>(input, total)
    };
    if side == Side::Trame {
        let bytes: Vec<_> = p.iter().flat_map(|x| x.to_le_bytes()).collect();
        let mut index: Vec<_> = q.iter().flat_map(|x| x.to_le_bytes()).collect();
        let end = index.len();
        let grant = if OP == BUILD {
            Region::owned(&mut index, 8)
                .unwrap()
                .restrict(0..0, 0..end)
                .unwrap()
        } else {
            Region::input(&index, 8).unwrap()
        };
        let mut regions = [Region::input(&bytes, 8).unwrap(), grant];
        let mut m = Machine::<false>::new(&mut regions, u64::MAX).unwrap();
        let (a, b) = (m.base(0).unwrap(), m.base(1).unwrap());
        let mut out = batch(reps, trace, |sink| {
            if OP == BUILD {
                let (rc, value) = rank_select::v_build(&mut m, a, b, n as u64, cap).unwrap();
                sink.take(rc.into());
                sink.take(value);
                for &chunk in m.bytes(1).unwrap().as_chunks::<8>().0 {
                    sink.take(u64::from_le_bytes(chunk));
                }
            } else {
                for &(ones, x) in &ops {
                    let (rc, value) = match (matches!(OP, LOW | HIGH), ones) {
                        (false, false) => rank_select::v_rank0(&mut m, a, b, n as u64, cap, x),
                        (false, true) => rank_select::v_rank1(&mut m, a, b, n as u64, cap, x),
                        (true, false) => rank_select::v_select0(&mut m, a, b, n as u64, cap, x),
                        (true, true) => rank_select::v_select1(&mut m, a, b, n as u64, cap, x),
                    }
                    .unwrap();
                    sink.take(rc.into());
                    sink.take(value);
                }
            }
        });
        out.ticks = m.ticks();
        out
    } else if OP == BUILD {
        batch(reps, trace, |sink| {
            let value = directory(black_box(&p), n, black_box(&mut q));
            sink.take(0);
            sink.take(value);
            for &word in &q {
                sink.take(word);
            }
        })
    } else {
        let mut flat = vec![];
        if OP == FLAT {
            flat.push(0);
            for (i, &word) in p.iter().enumerate() {
                flat.push(*flat.last().unwrap() + u64::from((word & valid(n, i)).count_ones()));
            }
        }
        let control = Control {
            p: &p,
            q: &q,
            n,
            flat,
        };
        batch(reps, trace, |sink| {
            for &(ones, x) in &ops {
                let (rc, value) = if matches!(OP, LOW | HIGH) {
                    control.select(ones, x)
                } else {
                    control.rank::<OP>(ones, x as usize)
                };
                sink.take(rc.into());
                sink.take(value);
            }
        })
    }
}
