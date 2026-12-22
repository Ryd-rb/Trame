use crate::measure::{Case, Input, Outcome, Side, Sink, batch};
use trame_native_bootstrap::{Machine, Region, radix_prefix, sparse_min};

pub fn cases() -> Vec<Case> {
    vec![
        Case {
            structure: "sparse_min",
            rust: "sparse table build",
            workload: "construct one complete rectangular argmin index",
            sizes: [32, 512],
            ops: |_| 1,
            run: sparse::<true>,
        },
        Case {
            structure: "sparse_min",
            rust: "resident argmin",
            workload: "half-open minimum and leftmost index over resident data",
            sizes: [32, 512],
            ops: |n| n,
            run: sparse::<false>,
        },
        Case {
            structure: "radix_prefix",
            rust: "trie insertion",
            workload: "initialize the root and insert or replace n prefixes",
            sizes: [32, 512],
            ops: |n| 1 + n,
            run: radix::<true>,
        },
        Case {
            structure: "radix_prefix",
            rust: "trie lookup",
            workload: "resident exact and longest-prefix queries",
            sizes: [32, 512],
            ops: |n| 2 * n,
            run: radix::<false>,
        },
    ]
}
fn sparse<const BUILD: bool>(i: &Input, side: Side, reps: usize, trace: bool) -> Outcome {
    let n = i.n;
    let levels = n.ilog2() as usize + 1;
    let cap = n * levels;
    let queries: Vec<_> = i
        .indices
        .iter()
        .enumerate()
        .map(|(a, &b)| (a.min(b), 1 + a.max(b)))
        .collect();
    if side == Side::Trame {
        let src: Vec<u8> = i.values.iter().flat_map(|x| x.to_le_bytes()).collect();
        let mut table = vec![0; cap * 8];
        let mut r = [
            Region::input(&src, 8).unwrap(),
            Region::owned(&mut table, 8).unwrap(),
        ];
        let mut m = Machine::<false>::new(&mut r, u64::MAX).unwrap();
        let [p, t] = [0, 1].map(|j| m.base(j).unwrap());
        if !BUILD {
            assert_eq!(
                sparse_min::v_build(&mut m, p, t, cap as u64, n as u64).unwrap(),
                (0, cap as u64)
            )
        }
        let start = m.ticks();
        let mut out = batch(reps, trace, |sink| {
            if BUILD {
                let (s, used) = sparse_min::v_build(&mut m, p, t, cap as u64, n as u64).unwrap();
                assert_eq!(s, 0);
                sink.take(used);
                for word in m.bytes(1).unwrap().as_chunks::<8>().0 {
                    sink.take(u64::from_le_bytes(*word))
                }
            } else {
                for &(a, b) in &queries {
                    let (s, v, j) =
                        sparse_min::v_query(&mut m, p, t, cap as u64, n as u64, a as u64, b as u64)
                            .unwrap();
                    assert_eq!(s, 0);
                    sink.take(v);
                    sink.take(j);
                }
            }
        });
        out.ticks = m.ticks() - start;
        out
    } else {
        let mut table = vec![0usize; cap];
        let choose = |a: usize, b: usize| if i.values[a] <= i.values[b] { a } else { b };
        let build = |table: &mut [usize]| {
            for (j, v) in table[..n].iter_mut().enumerate() {
                *v = j
            }
            for k in 1..levels {
                let span = 1usize << k;
                for start in 0..=n - span {
                    let index = (k - 1) * n + start;
                    table[k * n + start] = choose(table[index], table[index + span / 2]);
                }
            }
        };
        if !BUILD {
            build(&mut table)
        }
        batch(reps, trace, |sink| {
            if BUILD {
                build(&mut table);
                sink.take(cap as u64);
                for &j in &table {
                    sink.take(j as u64)
                }
            } else {
                for &(a, b) in &queries {
                    let k = (b - a).ilog2() as usize;
                    let j = choose(table[k * n + a], table[k * n + b - (1usize << k)]);
                    sink.take(i.values[j]);
                    sink.take(j as u64);
                }
            }
        })
    }
}
#[derive(Clone, Copy, Default)]
struct Prefix {
    child: [usize; 2],
    present: bool,
    value: u64,
}
fn radix<const BUILD: bool>(i: &Input, side: Side, reps: usize, trace: bool) -> Outcome {
    let entries: Vec<_> = i
        .keys
        .iter()
        .enumerate()
        .map(|(j, &k)| {
            let width = if j == 0 { 0 } else { (j % 25 + 8) as u64 };
            (k & u64::from(u32::MAX), width, i.values[j])
        })
        .collect();
    let searches: Vec<_> = entries
        .iter()
        .enumerate()
        .map(|(j, &(x, w, _))| {
            (
                if j % 2 == 0 {
                    x
                } else {
                    i.values[j] & u64::from(u32::MAX)
                },
                w,
            )
        })
        .collect();
    let cap = 1 + i.n * 32;
    if side == Side::Trame {
        let mut bytes = vec![0; cap * 32];
        let mut r = [Region::owned(&mut bytes, 8).unwrap()];
        let mut m = Machine::<false>::new(&mut r, u64::MAX).unwrap();
        let p = m.base(0).unwrap();
        let c = cap as u64;
        let build = |m: &mut Machine<'_, '_, false>, mut sink: Option<&mut Sink>| {
            let (s, mut count) = radix_prefix::v_init(m, p, c).unwrap();
            assert_eq!(s, 0);
            for &(x, w, v) in &entries {
                let (s, len, prev) = radix_prefix::v_put(m, p, c, count, x, w, v).unwrap();
                assert_eq!(s, 0);
                count = len;
                if let Some(h) = &mut sink {
                    h.take(prev)
                }
            }
            count
        };
        let count = if BUILD { 0 } else { build(&mut m, None) };
        let start = m.ticks();
        let mut out = batch(reps, trace, |sink| {
            if BUILD {
                let count = build(&mut m, Some(sink));
                sink.take(count);
                std::hint::black_box(m.bytes(0).unwrap());
            } else {
                for &(x, w) in &searches {
                    let (s, v, k) = radix_prefix::v_get(&mut m, p, c, count, x, w).unwrap();
                    sink.take(s.into());
                    sink.take(v);
                    sink.take(k);
                    let (s, v, k) = radix_prefix::v_longest(&mut m, p, c, count, x).unwrap();
                    assert_eq!(s, 0);
                    sink.take(v);
                    sink.take(k);
                }
            }
        });
        out.ticks = m.ticks() - start;
        out
    } else {
        let mut nodes = Vec::<Prefix>::with_capacity(cap);
        let build = |nodes: &mut Vec<Prefix>, mut sink: Option<&mut Sink>| {
            nodes.clear();
            nodes.push(Prefix::default());
            for &(x, w, v) in &entries {
                let mut at = 0;
                for depth in 0..w {
                    let dir = ((x >> (31 - depth)) & 1) as usize;
                    if nodes[at].child[dir] == 0 {
                        nodes[at].child[dir] = nodes.len();
                        nodes.push(Prefix::default());
                    }
                    at = nodes[at].child[dir];
                }
                if let Some(h) = &mut sink {
                    h.take(nodes[at].value)
                }
                nodes[at].present = true;
                nodes[at].value = v;
            }
        };
        if !BUILD {
            build(&mut nodes, None)
        }
        batch(reps, trace, |sink| {
            if BUILD {
                build(&mut nodes, Some(sink));
                sink.take(nodes.len() as u64);
                std::hint::black_box(&nodes);
            } else {
                for &(x, w) in &searches {
                    let mut at = 0;
                    let mut exact = None;
                    for depth in 0..=w {
                        if depth == w {
                            exact = nodes[at].present.then_some(nodes[at].value);
                            break;
                        }
                        at = nodes[at].child[((x >> (31 - depth)) & 1) as usize];
                        if at == 0 {
                            break;
                        }
                    }
                    sink.take(u64::from(exact.is_none()));
                    sink.take(exact.unwrap_or(0));
                    sink.take(if exact.is_some() { w } else { 0 });
                    let mut at = 0;
                    let mut best = None;
                    for depth in 0..=32 {
                        let node = nodes[at];
                        if node.present {
                            best = Some((node.value, depth))
                        }
                        if depth == 32 {
                            break;
                        }
                        at = node.child[((x >> (31 - depth)) & 1) as usize];
                        if at == 0 {
                            break;
                        }
                    }
                    let (v, w) = best.unwrap();
                    sink.take(v);
                    sink.take(w);
                }
            }
        })
    }
}
