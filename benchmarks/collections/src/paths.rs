use crate::measure::{Case, Input, Outcome, Side, batch};
use trame_native_bootstrap::{Machine, Region, weighted_csr};

pub fn cases() -> Vec<Case> {
    vec![
        Case {
            structure: "weighted_csr",
            rust: "weighted CSR slices",
            workload: "one full validated Dijkstra traversal and predecessor output",
            sizes: [16, 256],
            ops: |_| 1,
            run: paths,
        },
        Case {
            structure: "weighted_csr",
            rust: "Kahn FIFO, DAG",
            workload: "ordered acyclic graph, counts and complete order",
            sizes: [16, 256],
            ops: |_| 1,
            run: topology::<false>,
        },
        Case {
            structure: "weighted_csr",
            rust: "Kahn FIFO, cycle",
            workload: "cycle, processed prefix and residual indegrees",
            sizes: [16, 256],
            ops: |_| 1,
            run: topology::<true>,
        },
    ]
}
fn paths(i: &Input, side: Side, reps: usize, trace: bool) -> Outcome {
    let n = i.n;
    let c = n as u64;
    let offsets: Vec<_> = (0..=c).map(|k| k * 3).collect();
    let mut edges = Vec::with_capacity(n * 3);
    let mut weights = Vec::with_capacity(n * 3);
    for (v, &w) in i.indices.iter().enumerate() {
        let live = c - c / 8;
        edges.extend([(v as u64 + 1) % live, w as u64 % live, i.values[v] % live]);
        weights.extend([7, i.values[v] % 31, i.keys[v] % 15]);
    }
    if side == Side::Trame {
        let bytes = |x: &[u64]| x.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<_>>();
        let (o, e, w) = (bytes(&offsets), bytes(&edges), bytes(&weights));
        let [mut dist, mut pred, mut state] = std::array::from_fn(|_| vec![0; 8 * n]);
        let mut r = [
            Region::input(&o, 8).unwrap(),
            Region::input(&e, 8).unwrap(),
            Region::input(&w, 8).unwrap(),
            Region::owned(&mut dist, 8).unwrap(),
            Region::owned(&mut pred, 8).unwrap(),
            Region::owned(&mut state, 8).unwrap(),
        ];
        let mut m = Machine::<false>::new(&mut r, u64::MAX).unwrap();
        let [o, e, w, d, p, s] = [0, 1, 2, 3, 4, 5].map(|idx| m.base(idx).unwrap());
        let mut out = batch(reps, trace, |sink| {
            let (status, count) =
                weighted_csr::v_dijkstra(&mut m, o, e, w, c, c * 3, 0, d, p, s, c).unwrap();
            assert_eq!(status, 0);
            sink.take(count);
            for j in 3..=5 {
                for word in m.bytes(j).unwrap().as_chunks::<8>().0 {
                    sink.take(u64::from_le_bytes(*word));
                }
            }
        });
        out.ticks = m.ticks();
        out
    } else {
        let mut d = vec![0u64; n];
        let mut p = vec![u64::MAX; n];
        let mut s = vec![0u64; n];
        batch(reps, trace, |sink| {
            assert_eq!((offsets[0], offsets[n]), (0, edges.len() as u64));
            assert!(
                offsets
                    .windows(2)
                    .all(|pair| pair[0] <= pair[1] && pair[1] <= edges.len() as u64)
            );
            assert!(edges.iter().all(|&v| v < c));
            d.fill(u64::MAX);
            p.fill(u64::MAX);
            s.fill(0);
            d[0] = 0;
            p[0] = 0;
            s[0] = 1;
            let mut count = 0;
            while let Some(u) = (0..n).filter(|&j| s[j] == 1).min_by_key(|&j| d[j]) {
                s[u] = 2;
                count += 1;
                for j in offsets[u] as usize..offsets[u + 1] as usize {
                    let v = edges[j] as usize;
                    if s[v] == 2 {
                        continue;
                    }
                    let next = d[u].checked_add(weights[j]).unwrap();
                    if s[v] == 0 || next < d[v] {
                        d[v] = next;
                        p[v] = u as u64;
                        s[v] = 1
                    }
                }
            }
            sink.take(count);
            for buf in [&d, &p, &s] {
                for &v in buf {
                    sink.take(v)
                }
            }
        })
    }
}

fn topology<const CYCLIC: bool>(i: &Input, side: Side, reps: usize, trace: bool) -> Outcome {
    let n = i.n;
    let c = n as u64;
    let mut offsets = vec![0];
    let mut edges = Vec::new();
    for j in 0..n {
        if j + 1 < n {
            edges.push(j as u64 + 1);
            edges.push(j as u64 + 1 + i.values[j] % (n - j - 1) as u64);
        } else if CYCLIC {
            edges.push(c / 2)
        }
        offsets.push(edges.len() as u64);
    }
    let count = edges.len() as u64;
    if side == Side::Trame {
        let bytes = |x: &[u64]| x.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<_>>();
        // Region identities require storage even for a graph with zero edges.
        // The guest receives the actual edge count and reads no padding.
        let (o, e) = (
            bytes(&offsets),
            bytes(if edges.is_empty() { &[0] } else { &edges }),
        );
        let [mut indeg, mut queue] = std::array::from_fn(|_| vec![0; 8 * n]);
        let mut r = [
            Region::input(&o, 8).unwrap(),
            Region::input(&e, 8).unwrap(),
            Region::owned(&mut indeg, 8).unwrap(),
            Region::owned(&mut queue, 8).unwrap(),
        ];
        let mut m = Machine::<false>::new(&mut r, u64::MAX).unwrap();
        let [o, e, d, q] = [0, 1, 2, 3].map(|idx| m.base(idx).unwrap());
        let mut out = batch(reps, trace, |sink| {
            let (st, processed, blocked) =
                weighted_csr::v_topo(&mut m, o, e, c, count, d, q, c).unwrap();
            assert_eq!(st, if CYCLIC { 2 } else { 0 });
            sink.take(st.into());
            sink.take(processed);
            sink.take(blocked);
            for (j, len) in [(2, n), (3, processed as usize)] {
                for word in &m.bytes(j).unwrap().as_chunks::<8>().0[..len] {
                    sink.take(u64::from_le_bytes(*word));
                }
            }
        });
        out.ticks = m.ticks();
        out
    } else {
        let mut indeg = vec![0u64; n];
        let mut queue = vec![0u64; n];
        batch(reps, trace, |sink| {
            assert_eq!((offsets[0], offsets[n]), (0, edges.len() as u64));
            assert!(
                offsets
                    .windows(2)
                    .all(|pair| pair[0] <= pair[1] && pair[1] <= edges.len() as u64)
            );
            assert!(edges.iter().all(|&v| v < c));
            indeg.fill(0);
            for &v in &edges {
                indeg[v as usize] += 1
            }
            let mut end = 0;
            for (v, &d) in indeg.iter().enumerate() {
                if d == 0 {
                    queue[end] = v as u64;
                    end += 1
                }
            }
            let mut next = 0;
            while next < end {
                let u = queue[next] as usize;
                next += 1;
                for &v in &edges[offsets[u] as usize..offsets[u + 1] as usize] {
                    let d = &mut indeg[v as usize];
                    *d -= 1;
                    if *d == 0 {
                        queue[end] = v;
                        end += 1
                    }
                }
            }
            let (st, blocked) = if end < n {
                (2, indeg.iter().position(|&x| x > 0).unwrap() as u64)
            } else {
                (0, 0)
            };
            assert_eq!(st, if CYCLIC { 2 } else { 0 });
            sink.take(st);
            sink.take(end as u64);
            sink.take(blocked);
            for &v in indeg.iter().chain(&queue[..end]) {
                sink.take(v)
            }
        })
    }
}
