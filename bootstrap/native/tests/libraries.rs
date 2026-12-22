use trame_native_bootstrap::{Machine, Observed, Ptr, Region};
use trame_systems_ir_provisional::{
    Module,
    ir::Contracts,
    machine::{Allocation, Data, Effect, Effects, Pointer, Range},
};

#[derive(Clone, Copy)]
enum Arg {
    P(usize),
    U(u64),
    B(bool),
}
use Arg::*;
struct Guest {
    module: Module,
    contracts: Contracts,
    storage: Vec<Vec<u8>>,
}
impl Guest {
    fn new(src: &[u8], contracts: Contracts, sizes: &[usize]) -> Self {
        let module = Module::decode(src).unwrap();
        module.validate(&contracts).unwrap();
        Self {
            module,
            contracts,
            storage: sizes.iter().map(|n| vec![0; 8 * (*n).max(1)]).collect(),
        }
    }
    fn call(
        &mut self,
        entry: &str,
        args: &[Arg],
        op: impl FnOnce(&mut Machine<'_, '_, true>, &[Ptr]) -> Vec<u64>,
    ) {
        let inputs = args
            .iter()
            .map(|a| match *a {
                P(i) => Data::Ptr(Pointer {
                    allocation: i as u64 + 1,
                    offset: 0,
                }),
                U(v) => Data::integer("u64", v).unwrap(),
                B(v) => Data::Bool(v),
            })
            .collect();
        let alloc = self
            .storage
            .iter()
            .enumerate()
            .map(|(i, b)| {
                (
                    i as u64 + 1,
                    Allocation::owned(b.clone(), true, 8, 0).unwrap(),
                )
            })
            .collect();
        let ranges: Vec<_> = self
            .storage
            .iter()
            .enumerate()
            .map(|(i, b)| Range {
                allocation: i as u64 + 1,
                start: 0,
                end: b.len() as u64,
            })
            .collect();
        let mut module = self.module.clone();
        module.entry = entry.to_owned();
        let mut oracle = trame_systems_ir_provisional::machine::Machine::new(
            module,
            &self.contracts,
            inputs,
            alloc,
            Effects {
                reads: ranges.clone(),
                writes: ranges,
            },
        )
        .unwrap();
        oracle.run_isolated(150_000).unwrap();
        let mut r: Vec<_> = self
            .storage
            .iter_mut()
            .map(|b| Region::owned(b, 8).unwrap())
            .collect();
        let count = r.len();
        let mut guest = Machine::<true>::new(&mut r, 150_000).unwrap();
        let p: Vec<_> = (0..count).map(|i| guest.base(i).unwrap()).collect();
        let result = op(&mut guest, &p);
        assert_eq!(
            result,
            oracle
                .result(0)
                .unwrap()
                .iter()
                .map(|v| match v {
                    Data::Int(_, n) => u64::try_from(n).unwrap(),
                    Data::Bool(b) => u64::from(*b),
                    _ => panic!(),
                })
                .collect::<Vec<_>>(),
            "{entry} results"
        );
        assert_eq!(guest.ticks(), oracle.tick(), "{entry} ticks");
        assert_eq!(guest.trace().len(), oracle.trace().len());
        for (i, (a, b)) in guest.trace().iter().zip(oracle.trace()).enumerate() {
            assert_eq!(
                (a.function, a.site),
                (b.function.as_str(), b.site.as_str()),
                "{entry} #{i}"
            );
            let mem = |v: &[u8]| {
                let mut out = [0; 16];
                out[..v.len()].copy_from_slice(v);
                u128::from_le_bytes(out)
            };
            let event = match &b.effect {
                Effect::Load(p, v) => {
                    Observed::Load(p.allocation as usize - 1, p.offset, v.len(), mem(v))
                }
                Effect::Store(p, v) => {
                    Observed::Store(p.allocation as usize - 1, p.offset, v.len(), mem(v))
                }
                Effect::Branch(b) => Observed::Branch(*b),
                Effect::None | Effect::Call(_) | Effect::Return(_) | Effect::Exit(_) => {
                    Observed::Step
                }
                _ => panic!(),
            };
            assert_eq!(a.observed, event, "{entry} #{i}");
        }
        for i in 0..count {
            assert_eq!(
                guest.bytes(i).unwrap(),
                oracle.allocation(i as u64 + 1).unwrap().bytes(),
                "{entry} allocation {i}"
            );
        }
    }
}

#[test]
fn collision_path_reuse_and_update() {
    use trame_native_bootstrap::{chain_map, hash_map};
    for (name, chain) in [("hash_map", false), ("chain_map", true)] {
        let mut g = Guest::new(
            trame_hash_checks::source(name),
            trame_hash_checks::contracts(name),
            &[13],
        );
        macro_rules! invoke{
            ($name:ident,$vm:expr,$p:expr $(,$arg:expr)*)=>{
                if chain {chain_map::$name($vm,$p[0],3 $(,$arg)*)}else{hash_map::$name($vm,$p[0],3 $(,$arg)*)}.unwrap()
            }
        }
        g.call("clear", &[P(0), U(3)], |m, p| {
            vec![invoke!(v_clear, m, p).0 as u64]
        });
        for k in [0, u64::MAX, 37, 42, u64::MAX] {
            g.call("put", &[P(0), U(3), U(k), U(!k)], |m, p| {
                let (s, i, v) = invoke!(v_put, m, p, k, !k);
                vec![s.into(), i, v]
            });
            g.call("get", &[P(0), U(3), U(k)], |m, p| {
                let (s, v) = invoke!(v_get, m, p, k);
                vec![s.into(), v]
            });
        }
        for k in [0, 0, 37, u64::MAX] {
            g.call("remove", &[P(0), U(3), U(k)], |m, p| {
                let (s, v) = invoke!(v_remove, m, p, k);
                vec![s.into(), v]
            });
        }
        g.call("put", &[P(0), U(3), U(5), U(20)], |m, p| {
            let (s, i, v) = invoke!(v_put, m, p, 5, 20);
            vec![s.into(), i, v]
        });
    }
}

fn pair((s, x): (u16, u64)) -> Vec<u64> {
    vec![s.into(), x]
}

#[test]
fn trees_match_source_on_updates_and_ranges() {
    use trame_native_bootstrap::{fenwick as ft, segment_tree as st, treap};
    use trame_trees_checks::{contracts, source};
    let mut f = Guest::new(source("fenwick"), contracts("fenwick"), &[5]);
    let mut s = Guest::new(source("segment_tree"), contracts("segment_tree"), &[10]);
    f.call("clear", &[P(0), U(5)], |m, p| {
        pair(ft::v_clear(m, p[0], 5).unwrap())
    });
    s.call("clear", &[P(0), U(5)], |m, p| {
        pair(st::v_clear(m, p[0], 5).unwrap())
    });
    for (j, v) in [(0, u64::MAX), (3, 2), (4, 7), (5, 90)] {
        let args = [P(0), U(5), U(j), U(v)];
        f.call("add", &args, |m, p| {
            pair(ft::v_add(m, p[0], 5, j, v).unwrap())
        });
        s.call("set", &args, |m, p| {
            pair(st::v_set(m, p[0], 5, j, v).unwrap())
        });
    }
    for (a, b) in [(0, 5), (2, 5), (0, 0), (5, 6)] {
        let args = [P(0), U(5), U(a), U(b)];
        f.call("range", &args, |m, p| {
            pair(ft::v_range(m, p[0], 5, a, b).unwrap())
        });
        f.call("prefix", &[P(0), U(5), U(b)], |m, p| {
            pair(ft::v_prefix(m, p[0], 5, b).unwrap())
        });
        s.call("range", &args, |m, p| {
            pair(st::v_range(m, p[0], 5, a, b).unwrap())
        });
    }
    let mut t = Guest::new(source("treap"), contracts("treap"), &[6 * 4]);
    let (mut n, mut r) = (0, 0);
    for (k, v, q) in [
        (8, 0, 9),
        (6, 2, 7),
        (7, 3, 4),
        (10, 9, 1),
        (10, 2, 5),
        (1, 5, 1),
    ] {
        t.call(
            "put",
            &[P(0), U(4), U(n), U(r), U(k), U(v), U(q)],
            |m, p| {
                let (s, len, root, old) = treap::v_put(m, p[0], 4, n, r, k, v, q).unwrap();
                n = len;
                r = root;
                vec![s.into(), n, r, old]
            },
        );
    }
    for k in [6, 7, 9, 10, 8] {
        let args = [P(0), U(4), U(n), U(r), U(k)];
        t.call("get", &args, |m, p| {
            let (s, key, v) = treap::v_get(m, p[0], 4, n, r, k).unwrap();
            vec![s.into(), key, v]
        });
        t.call("lower_bound", &args, |m, p| {
            let (s, key, v) = treap::v_lower_bound(m, p[0], 4, n, r, k).unwrap();
            vec![s.into(), key, v]
        });
        t.call("remove", &args, |m, p| {
            let (s, len, root, old) = treap::v_remove(m, p[0], 4, n, r, k).unwrap();
            r = root;
            n = len;
            vec![s.into(), n, r, old]
        });
    }
    assert_eq!((n, r), (0, 0));
}
#[test]
fn sparse_dense_and_union_find_match_source() {
    use trame_graphs_checks::{contracts, source};
    use trame_native_bootstrap::{csr, dense_graph as dg, union_find as uf};
    let mut g = Guest::new(source("csr"), contracts("csr"), &[5, 4, 4, 4]);
    let bytes = |xs: &[u64]| xs.iter().flat_map(|x| x.to_le_bytes()).collect();
    g.storage[0] = bytes(&[0, 2, 3, 4, 4]);
    g.storage[1] = bytes(&[0, 1, 2, 0]);
    g.call("validate", &[P(0), P(1), U(4), U(4)], |m, p| {
        vec![csr::v_validate(m, p[0], p[1], 4, 4).unwrap().0.into()]
    });
    g.call("neighbors", &[P(0), P(1), U(4), U(4), U(2)], |m, p| {
        let (s, a, b) = csr::v_neighbors(m, p[0], p[1], 4, 4, 2).unwrap();
        vec![s.into(), a, b]
    });
    for start in [0, 3, 4] {
        g.call(
            "bfs",
            &[P(0), P(1), U(4), U(4), U(start), P(2), P(3), U(4)],
            |m, p| pair(csr::v_bfs(m, p[0], p[1], 4, 4, start, p[2], p[3], 4).unwrap()),
        );
    }
    let mut d = Guest::new(source("dense_graph"), contracts("dense_graph"), &[4]);
    d.call("init", &[P(0), U(4)], |m, p| {
        vec![dg::v_init(m, p[0], 4).unwrap().0.into()]
    });
    for (a, b) in [(0, 1), (1, 2), (2, 0), (3, 3)] {
        d.call("assign", &[P(0), U(4), U(a), U(b), B(true)], |m, p| {
            pair(dg::v_assign(m, p[0], 4, a, b, true).unwrap())
        });
    }
    d.call("closure", &[P(0), U(4)], |m, p| {
        vec![dg::v_closure(m, p[0], 4).unwrap().0.into()]
    });
    d.call("has", &[P(0), U(4), U(0), U(2)], |m, p| {
        pair(dg::v_has(m, p[0], 4, 0, 2).unwrap())
    });
    d.call("edge_count", &[P(0), U(4)], |m, p| {
        pair(dg::v_edge_count(m, p[0], 4).unwrap())
    });
    let mut u = Guest::new(source("union_find"), contracts("union_find"), &[5, 5]);
    u.call("init", &[P(0), P(1), U(5)], |m, p| {
        vec![uf::v_init(m, p[0], p[1], 5).unwrap().0.into()]
    });
    for (a, b) in [(0, 1), (2, 3), (3, 1), (0, 3)] {
        let args = [P(0), P(1), U(5), U(a), U(b)];
        u.call("union", &args, |m, p| {
            let (s, v, x) = uf::v_union(m, p[0], p[1], 5, a, b).unwrap();
            vec![s.into(), v, x]
        });
        u.call("same", &args, |m, p| {
            pair(uf::v_same(m, p[0], p[1], 5, a, b).unwrap())
        });
    }
    u.call("find", &[P(0), P(1), U(5), U(0)], |m, p| {
        pair(uf::v_find(m, p[0], p[1], 5, 0).unwrap())
    });
    u.call("component_size", &[P(0), P(1), U(5), U(1)], |m, p| {
        pair(uf::v_component_size(m, p[0], p[1], 5, 1).unwrap())
    });
}
#[test]
fn numeric_boundaries_match_source() {
    use trame_native_bootstrap::{bits, numbers};
    use trame_numbers_checks::{BITS, SCALAR, contracts};
    let mut a = Guest::new(SCALAR, contracts(), &[]);
    let mut b = Guest::new(BITS, contracts(), &[]);
    for x in [0, 1, 9, 13, 1 << 63, u64::MAX] {
        a.call("isqrt", &[U(x)], |m, _| {
            vec![numbers::v_isqrt(m, x).unwrap().0]
        });
        a.call("checked_add", &[U(x), U(1)], |m, _| {
            let (n, ok) = numbers::v_checked_add(m, x, 1).unwrap();
            vec![n, ok.into()]
        });
        b.call("popcount", &[U(x)], |m, _| {
            vec![bits::v_popcount(m, x).unwrap().0.into()]
        });
        b.call("reverse_bits", &[U(x)], |m, _| {
            vec![bits::v_reverse_bits(m, x).unwrap().0]
        });
    }
}

fn word_buffer(words: &[u64]) -> Vec<u8> {
    words.iter().flat_map(|x| x.to_le_bytes()).collect()
}
fn three((s, a, b): (u16, u64, u64)) -> Vec<u64> {
    vec![s.into(), a, b]
}

#[test]
fn prefix_tree_and_argmin_match_source() {
    use trame_indexes_checks::{contracts, source};
    use trame_native_bootstrap::{radix_prefix as rp, sparse_min as sm};
    let mut r = Guest::new(source("radix_prefix"), contracts("radix_prefix"), &[4 * 33]);
    r.call("init", &[P(0), U(33)], |m, p| {
        pair(rp::v_init(m, p[0], 33).unwrap())
    });
    for (n, x, k, v) in [
        (1, 0, 0, 33),
        (1, 0xdeadbeef, 8, 7),
        (9, 0xdeadbeef, 32, 55),
        (33, 0xdeadbeef, 32, 0),
        (33, 0, 32, 77),
    ] {
        r.call("put", &[P(0), U(33), U(n), U(x), U(k), U(v)], |m, p| {
            three(rp::v_put(m, p[0], 33, n, x, k, v).unwrap())
        });
    }
    for (x, k) in [
        (0xdeadbeef, 32),
        (0xdeadcafe, 8),
        (0, 32),
        (0, 33),
        (1 << 32, 0),
    ] {
        r.call("get", &[P(0), U(33), U(33), U(x), U(k)], |m, p| {
            three(rp::v_get(m, p[0], 33, 33, x, k).unwrap())
        });
        r.call("longest", &[P(0), U(33), U(33), U(x)], |m, p| {
            three(rp::v_longest(m, p[0], 33, 33, x).unwrap())
        });
    }
    let mut g = Guest::new(source("sparse_min"), contracts("sparse_min"), &[7, 21]);
    g.storage[0] = word_buffer(&[8, 1, 1, 4, 0, u64::MAX, 0]);
    for c in [20, 21] {
        g.call("build", &[P(0), P(1), U(c), U(7)], |m, p| {
            pair(sm::v_build(m, p[0], p[1], c, 7).unwrap())
        });
    }
    for (a, b) in [(0, 1), (0, 3), (1, 7), (2, 5), (5, 5), (5, 8)] {
        g.call("query", &[P(0), P(1), U(21), U(7), U(a), U(b)], |m, p| {
            three(sm::v_query(m, p[0], p[1], 21, 7, a, b).unwrap())
        });
    }
}

#[test]
fn weighted_csr_and_topological_order_match_source() {
    use trame_native_bootstrap::weighted_csr as w;
    use trame_paths_checks::{contracts, source};
    let mut g = Guest::new(
        source("weighted_csr"),
        contracts("weighted_csr"),
        &[5, 4, 4, 4, 4, 4],
    );
    g.storage[0] = word_buffer(&[0, 2, 3, 4, 4]);
    for (edges, costs) in [
        ([1, 2, 2, 3], [2, 5, 0, 9]),
        ([1, 2, 1, 0], [1, 1, 1, 1]),
        ([1, 1, 2, 3], [u64::MAX, u64::MAX, 1, 0]),
        ([1, 4, 2, 3], [0; 4]),
    ] {
        g.storage[1] = word_buffer(&edges);
        g.storage[2] = word_buffer(&costs);
        g.call("validate", &[P(0), P(1), U(4), U(4)], |m, p| {
            vec![w::v_validate(m, p[0], p[1], 4, 4).unwrap().0.into()]
        });
        for (start, c) in [(0, 4), (1, 4), (4, 4), (0, 3)] {
            g.call(
                "dijkstra",
                &[
                    P(0),
                    P(1),
                    P(2),
                    U(4),
                    U(4),
                    U(start),
                    P(3),
                    P(4),
                    P(5),
                    U(c),
                ],
                |m, p| {
                    pair(
                        w::v_dijkstra(m, p[0], p[1], p[2], 4, 4, start, p[3], p[4], p[5], c)
                            .unwrap(),
                    )
                },
            );
        }
        g.call(
            "topo",
            &[P(0), P(1), U(4), U(4), P(3), P(4), U(4)],
            |m, p| three(w::v_topo(m, p[0], p[1], 4, 4, p[3], p[4], 4).unwrap()),
        );
    }
}

#[test]
fn avl_rotations_removals_and_order_statistics_match_source() {
    use trame_avl_checks::{contracts, source};
    use trame_native_bootstrap::avl;
    let mut g = Guest::new(source("avl"), contracts("avl"), &[7 * 8]);
    let (mut count, mut root) = (0, 0);
    for k in [3, 1, 2, 6, 5, 4, 0, u64::MAX, 9, 3] {
        let v = k ^ 0xabc;
        g.call(
            "put",
            &[P(0), U(8), U(count), U(root), U(k), U(v)],
            |m, p| {
                let (s, n, r, old) = avl::v_put(m, p[0], 8, count, root, k, v).unwrap();
                (count, root) = (n, r);
                vec![s.into(), n, r, old]
            },
        );
    }
    for k in [0, 2, 4, 7, 9, u64::MAX] {
        let args = [P(0), U(8), U(count), U(root), U(k)];
        g.call("get", &args, |m, p| {
            three(avl::v_get(m, p[0], 8, count, root, k).unwrap())
        });
        g.call("lower_bound", &args, |m, p| {
            three(avl::v_lower_bound(m, p[0], 8, count, root, k).unwrap())
        });
        g.call("rank", &args, |m, p| {
            pair(avl::v_rank(m, p[0], 8, count, root, k).unwrap())
        });
        g.call("select", &args, |m, p| {
            three(avl::v_select(m, p[0], 8, count, root, k).unwrap())
        });
    }
    for k in [7, 2, 0, u64::MAX, 3, 4, 5, 6, 1] {
        g.call("remove", &[P(0), U(8), U(count), U(root), U(k)], |m, p| {
            let (s, n, r, old) = avl::v_remove(m, p[0], 8, count, root, k).unwrap();
            (count, root) = (n, r);
            vec![s.into(), n, r, old]
        });
    }
    assert_eq!((count, root), (0, 0));
}
