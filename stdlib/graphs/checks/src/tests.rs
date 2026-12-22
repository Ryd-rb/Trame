use super::*;
use std::collections::VecDeque;
use trame_systems_ir_provisional::machine::Effect;

fn out(m: &Machine) -> Vec<u64> {
    m.result(0)
        .unwrap()
        .iter()
        .map(|x| match x {
            Data::Int(_, n) => n.to_string().parse().unwrap(),
            _ => panic!("integer result"),
        })
        .collect()
}
fn words(m: &Machine, id: u64) -> Vec<u64> {
    let b = m.allocation(id).unwrap().bytes();
    b[8..b.len() - 8]
        .as_chunks::<8>()
        .0
        .iter()
        .map(|w| u64::from_le_bytes(*w))
        .collect()
}
fn rng(s: &mut u64) -> u64 {
    *s = s
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    *s
}
fn dense(f: &str, b: &[u64], nums: &[u64], value: Option<bool>) -> Machine {
    let mut args = vec![pointer(1)];
    args.extend(nums.iter().copied().map(uint));
    if let Some(v) = value {
        args.push(Data::Bool(v));
    }
    execute("dense_graph", f, args, &[b.to_vec()], true, true).unwrap()
}
fn uf(f: &str, p: &[u64], s: &[u64], nums: &[u64]) -> Machine {
    let mut args = vec![pointer(1), pointer(2)];
    args.extend(nums.iter().copied().map(uint));
    execute("union_find", f, args, &[p.to_vec(), s.to_vec()], true, true).unwrap()
}
#[test]
fn source_and_contracts_validate() {
    for name in ["csr", "dense_graph", "union_find"] {
        Module::decode(source(name))
            .unwrap()
            .validate(&contracts(name))
            .unwrap();
    }
}
#[test]
fn dense_mutations_and_reachability_against_boolean_model() {
    for n in [0, 1, 2, 7, 17, 64] {
        let init = dense("init", &vec![u64::MAX; n], &[n as u64], None);
        assert_eq!(out(&init), [0]);
        let mut b = words(&init, 1);
        let mut model = vec![vec![false; n]; n];
        let mut seed = 12;
        for i in 0..n * 3 {
            let a = ((rng(&mut seed) >> 17) as usize) % n;
            let v = ((rng(&mut seed) >> 17) as usize) % n;
            let set = i % 3 != 0;
            let m = dense("assign", &b, &[n as u64, a as u64, v as u64], Some(set));
            assert_eq!(out(&m), [0, u64::from(model[a][v])]);
            model[a][v] = set;
            b = words(&m, 1);
            assert_eq!(
                out(&dense("has", &b, &[n as u64, a as u64, v as u64], None)),
                [0, u64::from(set)]
            );
        }
        let count = model.iter().flatten().filter(|x| **x).count() as u64;
        assert_eq!(out(&dense("edge_count", &b, &[n as u64], None)), [0, count]);
        // Independent queue traversal, counting paths of positive length only.
        let mut expected = vec![0; n];
        for (start, row) in expected.iter_mut().enumerate() {
            let mut queue = VecDeque::new();
            let mut seen = vec![false; n];
            for (v, edge) in model[start].iter().enumerate() {
                if *edge {
                    seen[v] = true;
                    queue.push_back(v);
                }
            }
            while let Some(u) = queue.pop_front() {
                for (v, edge) in model[u].iter().enumerate() {
                    if *edge && !seen[v] {
                        seen[v] = true;
                        queue.push_back(v);
                    }
                }
            }
            for (v, yes) in seen.into_iter().enumerate() {
                if yes {
                    *row |= 1u64 << v;
                }
            }
        }
        let m = dense("closure", &b, &[n as u64], None);
        assert_eq!(out(&m), [0]);
        assert_eq!(words(&m, 1), expected);
        assert_eq!(
            words(&dense("closure", &expected, &[n as u64], None), 1),
            expected
        );
    }
}
#[test]
fn dense_errors_preserve_storage_and_unused_bits() {
    for f in ["init", "closure", "edge_count"] {
        let m = dense(f, &[], &[65], None);
        assert_eq!(out(&m)[0], 3);
    }
    for f in ["has", "assign"] {
        let m = dense(f, &[0xface], &[1, 0, 1], (f == "assign").then_some(true));
        assert_eq!(out(&m), [1, 0]);
        assert_eq!(words(&m, 1), [0xface]);
    }
    assert_eq!(out(&dense("edge_count", &[u64::MAX], &[1], None)), [0, 1]);
}
#[test]
fn dense_explicit_cycles_chains_isolation_and_high_bit() {
    // 0->1->2->0 plus an isolated vertex. Positive paths close all cycle diagonals.
    let m = dense("closure", &[2, 4, 1, 0], &[4], None);
    assert_eq!(words(&m, 1), [7, 7, 7, 0]);
    // Acyclic chain does not gain diagonal bits.
    let m = dense("closure", &[2, 4, 0, 0], &[4], None);
    assert_eq!(words(&m, 1), [6, 4, 0, 0]);
    let mut b = vec![0; 64];
    b[0] = 1 << 63;
    b[63] = 1;
    let m = dense("closure", &b, &[64], None);
    let actual = words(&m, 1);
    assert_eq!(actual[0], (1 << 63) | 1);
    assert_eq!(actual[63], (1 << 63) | 1);
    assert!(actual[1..63].iter().all(|v| *v == 0));
}
#[test]
fn union_find_mixed_model_ties_sizes_and_compression() {
    for n in [0, 1, 2, 9, 24] {
        let m = uf("init", &vec![99; n], &vec![99; n], &[n as u64]);
        assert_eq!(out(&m), [0]);
        let mut p = words(&m, 1);
        let mut sizes = words(&m, 2);
        let mut labels: Vec<usize> = (0..n).collect();
        let mut seed = 56;
        for step in 0..n * 8 {
            let a = ((rng(&mut seed) >> 17) as usize) % n;
            let b = ((rng(&mut seed) >> 17) as usize) % n;
            let root = |mut x: usize, p: &[u64]| {
                while p[x] as usize != x {
                    x = p[x] as usize;
                }
                x
            };
            let ra = root(a, &p);
            let rb = root(b, &p);
            let same = labels[a] == labels[b];
            let expected_root = if sizes[ra] < sizes[rb] { rb } else { ra };
            let m = match step % 4 {
                0 => {
                    let old = labels[b];
                    let new = labels[a];
                    for l in &mut labels {
                        if *l == old {
                            *l = new;
                        }
                    }
                    let m = uf("union", &p, &sizes, &[n as u64, a as u64, b as u64]);
                    assert_eq!(out(&m), [0, expected_root as u64, u64::from(!same)]);
                    m
                }
                1 => {
                    let m = uf("same", &p, &sizes, &[n as u64, a as u64, b as u64]);
                    assert_eq!(out(&m), [0, u64::from(same)]);
                    m
                }
                2 => {
                    let m = uf("find", &p, &sizes, &[n as u64, a as u64]);
                    assert_eq!(out(&m), [0, ra as u64]);
                    m
                }
                _ => {
                    let count = labels.iter().filter(|l| **l == labels[a]).count();
                    let m = uf("component_size", &p, &sizes, &[n as u64, a as u64]);
                    assert_eq!(out(&m), [0, count as u64]);
                    m
                }
            };
            p = words(&m, 1);
            sizes = words(&m, 2);
            for x in 0..n {
                let r = root(x, &p);
                assert_eq!(
                    sizes[r] as usize,
                    labels.iter().filter(|l| **l == labels[x]).count()
                );
            }
        }
    }
    let m = uf("find", &[1, 2, 3, 3], &[1, 1, 1, 4], &[4, 0]);
    assert_eq!(out(&m), [0, 3]);
    assert_eq!(words(&m, 1), [3, 3, 3, 3]);
}
#[test]
fn union_find_malformed_chains_and_failures_are_atomic() {
    for (p, s) in [
        (vec![1, 0], vec![1, 1]),
        (vec![2, 1], vec![1, 1]),
        (vec![0, 1], vec![0, 1]),
        (vec![0, 1], vec![3, 1]),
    ] {
        for f in ["find", "same", "union", "component_size"] {
            let nums = if matches!(f, "same" | "union") {
                vec![2, 0, 1]
            } else {
                vec![2, 0]
            };
            let m = uf(f, &p, &s, &nums);
            assert_eq!(out(&m)[0], 3, "{f}");
            assert_eq!(words(&m, 1), p);
            assert_eq!(words(&m, 2), s);
        }
    }
    let m = uf("union", &[0, 1], &[2, 2], &[2, 0, 1]);
    assert_eq!(out(&m), [3, 0, 0]);
    assert_eq!(words(&m, 1), [0, 1]);
    let m = uf("union", &[0, 1], &[1, 1], &[2, 0, 2]);
    assert_eq!(out(&m), [1, 0, 0]);
    assert_eq!(words(&m, 1), [0, 1]);
    let m = uf("find", &[], &[], &[u64::MAX, 0]);
    assert_eq!(out(&m), [3, 0]);
    let m = uf("find", &[], &[], &[0, 0]);
    assert_eq!(out(&m), [1, 0]);
    // The first valid path is not compressed if the second path is corrupt.
    for f in ["same", "union"] {
        let m = uf(f, &[1, 1, 3, 2], &[1, 2, 1, 1], &[4, 0, 2]);
        assert_eq!(out(&m)[0], 3);
        assert_eq!(words(&m, 1), [1, 1, 3, 2]);
        assert!(
            m.trace()
                .iter()
                .all(|e| !matches!(e.effect, Effect::Store(..)))
        );
    }
}
fn csr(f: &str, o: &[u64], e: &[u64], n: u64, m: u64, extra: &[u64], capacity: usize) -> Machine {
    let mut args = vec![pointer(1), pointer(2), uint(n), uint(m)];
    args.extend(extra.iter().copied().map(uint));
    let mut buffers = vec![o.to_vec(), e.to_vec()];
    if f == "bfs" {
        args.extend([pointer(3), pointer(4), uint(capacity as u64)]);
        buffers.extend([vec![123; capacity], vec![456; capacity]]);
    }
    execute("csr", f, args, &buffers, true, true).unwrap()
}
#[test]
fn csr_distances_and_neighbors_against_adjacency_queue_model() {
    for n in [0, 1, 2, 7, 19] {
        let mut model = vec![vec![]; n];
        let mut seed = 99;
        let mut offsets = vec![0];
        let mut edges = vec![];
        for row in &mut model {
            for _ in 0..n / 2 + 1 {
                row.push(((rng(&mut seed) >> 17) as usize) % n);
            }
            edges.extend(row.iter().map(|v| *v as u64));
            offsets.push(edges.len() as u64);
        }
        assert_eq!(
            out(&csr(
                "validate",
                &offsets,
                &edges,
                n as u64,
                edges.len() as u64,
                &[],
                0
            )),
            [0]
        );
        for start in 0..n {
            assert_eq!(
                out(&csr(
                    "neighbors",
                    &offsets,
                    &edges,
                    n as u64,
                    edges.len() as u64,
                    &[start as u64],
                    0
                )),
                [0, offsets[start], offsets[start + 1]]
            );
            let mut d = vec![u64::MAX; n];
            let mut q = VecDeque::from([start]);
            d[start] = 0;
            while let Some(u) = q.pop_front() {
                for v in &model[u] {
                    if d[*v] == u64::MAX {
                        d[*v] = d[u] + 1;
                        q.push_back(*v);
                    }
                }
            }
            let m = csr(
                "bfs",
                &offsets,
                &edges,
                n as u64,
                edges.len() as u64,
                &[start as u64],
                n + 2,
            );
            assert_eq!(
                out(&m),
                [0, d.iter().filter(|v| **v != u64::MAX).count() as u64]
            );
            assert_eq!(&words(&m, 3)[..n], d);
            assert_eq!(&words(&m, 3)[n..], &[123, 123]);
            assert_eq!(&words(&m, 4)[n..], &[456, 456]);
        }
    }
    // Disconnected vertices, cycle, self edge and duplicated edge.
    let m = csr("bfs", &[0, 3, 4, 4, 4], &[0, 1, 1, 0], 4, 4, &[0], 4);
    assert_eq!(words(&m, 3), [0, 1, u64::MAX, u64::MAX]);
}
#[test]
fn csr_malformed_offsets_edges_capacity_and_vertex_preserve_outputs() {
    for (o, e, n, m) in [
        (vec![1], vec![], 0, 0),
        (vec![0, 2, 1], vec![0, 0], 2, 2),
        (vec![0, 3], vec![0], 1, 1),
        (vec![0, 0], vec![0], 1, 1),
        (vec![0, 1], vec![1], 1, 1),
    ] {
        let x = csr("bfs", &o, &e, n, m, &[0], 3);
        assert_eq!(out(&x), [3, 0]);
        assert_eq!(words(&x, 3), [123; 3]);
        assert_eq!(words(&x, 4), [456; 3]);
    }
    let x = csr("bfs", &[], &[], 2, 0, &[0], 1);
    assert_eq!(out(&x), [3, 0]);
    let x = csr("validate", &[], &[], u64::MAX, 0, &[], 0);
    assert_eq!(out(&x), [3]);
    let x = csr("neighbors", &[0, 0], &[], 1, 0, &[1], 0);
    assert_eq!(out(&x), [1, 0, 0]);
    let x = csr("bfs", &[0], &[], 0, 0, &[0], 0);
    assert_eq!(out(&x), [1, 0]);
}
#[test]
fn read_only_refusals_and_initialization_use_exact_permissions() {
    // Scalar failures require neither read nor write effects, even with no buffer words.
    for (name, f, args) in [
        ("dense_graph", "closure", vec![pointer(1), uint(65)]),
        (
            "union_find",
            "init",
            vec![pointer(1), pointer(2), uint(u64::MAX)],
        ),
        (
            "csr",
            "validate",
            vec![pointer(1), pointer(2), uint(u64::MAX), uint(0)],
        ),
    ] {
        let m = execute(name, f, args, &[vec![], vec![]], false, false).unwrap();
        assert_eq!(out(&m)[0], 3);
        assert!(
            m.trace()
                .iter()
                .all(|e| !matches!(e.effect, Effect::Store(..) | Effect::Load(..)))
        );
    }
    // Malformed CSR can be rejected without any write permission.
    let m = execute(
        "csr",
        "bfs",
        vec![
            pointer(1),
            pointer(2),
            uint(1),
            uint(0),
            uint(0),
            pointer(3),
            pointer(4),
            uint(1),
        ],
        &[vec![0, 1], vec![], vec![5], vec![6]],
        true,
        false,
    )
    .unwrap();
    assert_eq!(out(&m), [3, 0]);
    // A valid query that performs compression actually requires the parent write grant.
    let err = execute(
        "union_find",
        "find",
        vec![pointer(1), pointer(2), uint(2), uint(0)],
        &[vec![1, 1], vec![1, 2]],
        true,
        false,
    )
    .err()
    .unwrap();
    assert_eq!(err.0, "contract.effect");
    // Initialization works with uninitialized memory and write-only effects.
    for (name, count) in [("dense_graph", 1), ("union_find", 2)] {
        let mut module = Module::decode(source(name)).unwrap();
        module.entry = "init".into();
        let mut allocations = BTreeMap::new();
        let mut ranges = vec![];
        let mut args = vec![];
        for id in 1..=count {
            allocations.insert(id, Allocation::owned(vec![0xa5; 32], false, 8, 0).unwrap());
            ranges.push(Range {
                allocation: id,
                start: 8,
                end: 24,
            });
            args.push(pointer(id));
        }
        args.push(uint(2));
        let mut m = Machine::new(
            module,
            &contracts(name),
            args,
            allocations,
            Effects {
                reads: vec![],
                writes: ranges,
            },
        )
        .unwrap();
        m.run_isolated(1000).unwrap();
        assert_eq!(out(&m), [0]);
        assert!(
            m.trace()
                .iter()
                .all(|e| !matches!(e.effect, Effect::Load(..)))
        );
        assert_eq!(
            words(&m, 1),
            if name == "dense_graph" {
                vec![0, 0]
            } else {
                vec![0, 1]
            }
        );
    }
    // Lying about initialized CSR offsets is rejected by the machine itself.
    let module = Module::decode(source("csr")).unwrap();
    let allocations = BTreeMap::from([
        (1, Allocation::owned(vec![0; 16], false, 8, 0).unwrap()),
        (2, Allocation::owned(vec![0; 16], true, 8, 0).unwrap()),
    ]);
    let mut m = Machine::new(
        module,
        &contracts("csr"),
        vec![pointer(1), pointer(2), uint(0), uint(0)],
        allocations,
        Effects {
            reads: vec![Range {
                allocation: 1,
                start: 8,
                end: 16,
            }],
            writes: vec![],
        },
    )
    .unwrap();
    assert_eq!(m.run_isolated(1000).unwrap_err().0, "memory.uninitialized");
}
