use crate::measure::{Case, Input, Outcome, Side, batch};
use trame_native_bootstrap::{Machine, Region, csr, dense_graph, union_find};

pub fn cases() -> Vec<Case> {
    vec![
        Case {
            structure: "csr",
            rust: "validated CSR slices",
            workload: "one full validated BFS with 3 edges per vertex",
            sizes: [32, 512],
            ops: |_| 1,
            run: bfs,
        },
        Case {
            structure: "dense_graph",
            rust: "u64 bit rows",
            workload: "one full reset, edge build, transitive closure and count",
            sizes: [16, 64],
            ops: |_| 1,
            run: dense,
        },
        Case {
            structure: "union_find",
            rust: "weighted disjoint-set forest",
            workload: "reset, shuffled union, find and size",
            sizes: [32, 512],
            ops: |n| 1 + 3 * n,
            run: disjoint,
        },
    ]
}
fn to_bytes(words: &[u64]) -> Vec<u8> {
    words.iter().flat_map(|x| x.to_le_bytes()).collect()
}
fn words(b: &[u8]) -> impl Iterator<Item = u64> + '_ {
    let (data, tail) = b.as_chunks::<8>();
    assert!(tail.is_empty());
    data.iter().copied().map(u64::from_le_bytes)
}
fn bfs(i: &Input, side: Side, reps: usize, trace: bool) -> Outcome {
    let n = i.n;
    let c = n as u64;
    let offsets: Vec<u64> = (0..=c).map(|k| k * 3).collect();
    let mut edges = Vec::with_capacity(n * 3);
    for (v, &w) in i.indices.iter().enumerate() {
        edges.extend([(v as u64 + 1) % c, w as u64, i.values[v] % c]);
    }
    if side == Side::Trame {
        let (o, e) = (to_bytes(&offsets), to_bytes(&edges));
        let (mut d, mut q) = (vec![0; 8 * n], vec![0; 8 * n]);
        let mut r = [
            Region::input(&o, 8).unwrap(),
            Region::input(&e, 8).unwrap(),
            Region::owned(&mut d, 8).unwrap(),
            Region::owned(&mut q, 8).unwrap(),
        ];
        let mut m = Machine::<false>::new(&mut r, u64::MAX).unwrap();
        let [o, e, d, q] = [0, 1, 2, 3].map(|j| m.base(j).unwrap());
        let mut out = batch(reps, trace, |sink| {
            let (s, seen) = csr::v_bfs(&mut m, o, e, c, c * 3, 0, d, q, c).unwrap();
            assert_eq!(s, 0);
            sink.take(seen);
            for v in words(m.bytes(2).unwrap()) {
                sink.take(v)
            }
            for v in words(m.bytes(3).unwrap()).take(seen as usize) {
                sink.take(v)
            }
        });
        out.ticks = m.ticks();
        out
    } else {
        let mut dist = vec![0u64; n];
        let mut queue = vec![0u64; n];
        batch(reps, trace, |sink| {
            assert_eq!(offsets[0], 0);
            assert_eq!(offsets[n], edges.len() as u64);
            assert!(
                offsets
                    .windows(2)
                    .all(|p| p[0] <= p[1] && p[1] <= edges.len() as u64)
            );
            assert!(edges.iter().all(|v| *v < c));
            dist.fill(u64::MAX);
            dist[0] = 0;
            queue[0] = 0;
            let (mut pos, mut len) = (0, 1);
            while pos < len {
                let u = queue[pos] as usize;
                pos += 1;
                for &v in &edges[offsets[u] as usize..offsets[u + 1] as usize] {
                    if dist[v as usize] == u64::MAX {
                        dist[v as usize] = dist[u] + 1;
                        queue[len] = v;
                        len += 1;
                    }
                }
            }
            sink.take(len as u64);
            for &v in &dist {
                sink.take(v)
            }
            for &v in &queue[..len] {
                sink.take(v)
            }
        })
    }
}
fn dense(i: &Input, side: Side, reps: usize, trace: bool) -> Outcome {
    let n = i.n;
    assert!((1..=64).contains(&n));
    let c = n as u64;
    let edges: Vec<_> = i
        .indices
        .iter()
        .enumerate()
        .flat_map(|(v, &w)| [(v, w), (v, i.values[v] as usize % n)])
        .collect();
    if side == Side::Trame {
        let mut b = vec![0; 8 * n];
        let mut r = [Region::owned(&mut b, 8).unwrap()];
        let mut m = Machine::<false>::new(&mut r, u64::MAX).unwrap();
        let p = m.base(0).unwrap();
        let mut out = batch(reps, trace, |sink| {
            assert_eq!(dense_graph::v_init(&mut m, p, c).unwrap(), (0,));
            for &(a, b) in &edges {
                let (s, old) =
                    dense_graph::v_assign(&mut m, p, c, a as u64, b as u64, true).unwrap();
                assert_eq!(s, 0);
                sink.take(old);
            }
            assert_eq!(dense_graph::v_closure(&mut m, p, c).unwrap(), (0,));
            let (s, count) = dense_graph::v_edge_count(&mut m, p, c).unwrap();
            assert_eq!(s, 0);
            sink.take(count);
            for row in words(m.bytes(0).unwrap()) {
                sink.take(row)
            }
        });
        out.ticks = m.ticks();
        out
    } else {
        let mut rows = vec![0u64; n];
        batch(reps, trace, |sink| {
            rows.fill(0);
            for &(u, v) in &edges {
                let mask = 1u64 << v;
                sink.take((rows[u] & mask != 0).into());
                rows[u] |= mask;
            }
            for k in 0..n {
                let pivot = rows[k];
                for row in &mut rows {
                    if *row & (1u64 << k) != 0 {
                        *row |= pivot
                    }
                }
            }
            sink.take(rows.iter().map(|r| u64::from(r.count_ones())).sum());
            for &row in &rows {
                sink.take(row)
            }
        })
    }
}
fn root(parent: &mut [usize], x: usize) -> usize {
    let mut at = x;
    while parent[at] != at {
        at = parent[at]
    }
    let mut j = x;
    while j != at {
        let next = parent[j];
        parent[j] = at;
        j = next
    }
    at
}
fn disjoint(i: &Input, side: Side, reps: usize, trace: bool) -> Outcome {
    let n = i.n;
    let c = n as u64;
    if side == Side::Trame {
        let (mut parents, mut sizes) = (vec![0; n * 8], vec![0; n * 8]);
        let mut r = [
            Region::owned(&mut parents, 8).unwrap(),
            Region::owned(&mut sizes, 8).unwrap(),
        ];
        let mut m = Machine::<false>::new(&mut r, u64::MAX).unwrap();
        let (p, q) = (m.base(0).unwrap(), m.base(1).unwrap());
        let mut out = batch(reps, trace, |sink| {
            assert_eq!(union_find::v_init(&mut m, p, q, c).unwrap(), (0,));
            for (u, &v) in i.indices.iter().enumerate() {
                let (s, r, changed) =
                    union_find::v_union(&mut m, p, q, c, u as u64, v as u64).unwrap();
                assert_eq!(s, 0);
                sink.take(r);
                sink.take(changed)
            }
            for &v in &i.indices {
                let (s, r) = union_find::v_find(&mut m, p, q, c, v as u64).unwrap();
                assert_eq!(s, 0);
                sink.take(r);
                let (s, count) = union_find::v_component_size(&mut m, p, q, c, v as u64).unwrap();
                assert_eq!(s, 0);
                sink.take(count);
            }
        });
        out.ticks = m.ticks();
        out
    } else {
        let mut parents = vec![0; n];
        let mut sizes = vec![1usize; n];
        batch(reps, trace, |sink| {
            for (k, v) in parents.iter_mut().enumerate() {
                *v = k
            }
            sizes.fill(1);
            for (u, &v) in i.indices.iter().enumerate() {
                let (mut r, mut t) = (root(&mut parents, u), root(&mut parents, v));
                if sizes[r] < sizes[t] {
                    std::mem::swap(&mut r, &mut t)
                }
                if r != t {
                    parents[t] = r;
                    sizes[r] += sizes[t]
                }
                sink.take(r as u64);
                sink.take((r != t).into());
            }
            for &v in &i.indices {
                sink.take(root(&mut parents, v) as u64);
                sink.take(sizes[root(&mut parents, v)] as u64);
            }
        })
    }
}
