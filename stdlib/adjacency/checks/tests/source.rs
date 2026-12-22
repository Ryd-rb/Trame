#![forbid(unsafe_code)]
mod model;
use model::{Model, words};
use std::collections::{BTreeMap, BTreeSet};
use trame_adjacency_checks::{contracts, source};
use trame_systems_ir_provisional::{
    Module,
    ir::{Decl, Term},
    machine::{Allocation, Data, Effect, Effects, Machine, Pointer, Range},
};

const W: u64 = u64::MAX / 8;
const MODULE: &str = "adjacency";
type Branches = BTreeSet<(String, String, bool)>;

fn allocate(count: usize, initialized: bool) -> Allocation {
    Allocation::owned(vec![0xa5; 8 * (count + 2)], initialized, 8, 0).unwrap()
}

fn contents(a: &Allocation) -> Vec<u64> {
    let b = a.bytes();
    assert_eq!(&b[..8], &[0xa5; 8]);
    assert_eq!(&b[b.len() - 8..], &[0xa5; 8]);
    words(&b[8..b.len() - 8])
}

struct Run {
    mem: [Allocation; 3],
    branches: Branches,
}
impl Run {
    fn new(n: usize, c: usize) -> Self {
        Self {
            mem: [
                allocate(2 + n + 2 * c, false),
                allocate(n + 2, true),
                allocate(n + 2, true),
            ],
            branches: Branches::new(),
        }
    }
    fn raw(g: &[u64]) -> Self {
        let mut run = Self::new(4, 4);
        let mut bytes = vec![0xa5; 8];
        bytes.extend(g.iter().flat_map(|x| x.to_le_bytes()));
        bytes.extend([0xa5; 8]);
        run.mem[0] = Allocation::owned(bytes, true, 8, 0).unwrap();
        run
    }
    fn machine(&self, func: &str, nums: &[u64], offset: u64, deny: bool) -> Machine {
        let mut m = Module::decode(source(MODULE)).unwrap();
        m.entry = func.into();
        let p = |allocation| Data::Ptr(Pointer { allocation, offset });
        let mut args = vec![p(1)];
        for (i, &v) in nums.iter().enumerate() {
            if func == "bfs" && i == 3 {
                args.extend([p(2), p(3)])
            }
            args.push(Data::integer("u64", v).unwrap());
        }
        let mut memory = BTreeMap::new();
        let mut grants = Effects {
            reads: vec![],
            writes: vec![],
        };
        for (i, a) in self.mem.iter().enumerate() {
            let id = i as u64 + 1;
            memory.insert(id, a.clone());
            let range = Range {
                allocation: id,
                start: 8,
                end: a.bytes().len() as u64 - 8,
            };
            if !deny && ((i == 0 && func != "init") || (i > 0 && func == "bfs")) {
                grants.reads.push(range.clone());
            }
            if !deny
                && ((i == 0 && matches!(func, "init" | "add" | "remove"))
                    || (i > 0 && func == "bfs"))
            {
                grants.writes.push(range);
            }
        }
        Machine::new(m, &contracts(MODULE), args, memory, grants).unwrap()
    }
    fn call(&mut self, func: &str, nums: &[u64]) -> (u16, u64) {
        let mut m = self.machine(func, nums, 8, false);
        m.run_isolated(200_000).unwrap();
        let result = m
            .result(0)
            .unwrap()
            .iter()
            .map(|v| match v {
                Data::Int(_, x) => u64::try_from(x).unwrap(),
                _ => panic!(),
            })
            .collect::<Vec<_>>();
        let s = u16::try_from(result[0]).unwrap();
        assert_eq!(result.len(), if func == "init" { 1 } else { 2 });
        let value = result.get(1).copied().unwrap_or(0);
        let mut writes = 0;
        for e in m.trace() {
            match e.effect {
                Effect::Branch(b) => {
                    self.branches
                        .insert((e.function.clone(), e.site.clone(), b));
                }
                Effect::Store(..) => writes += 1,
                _ => {}
            }
        }
        if s != 0 {
            assert_eq!(value, 0)
        }
        if s != 0 || (func == "add" && value == 0) || matches!(func, "has" | "degree") {
            assert_eq!(writes, 0)
        }
        for (i, a) in self.mem.iter_mut().enumerate() {
            let after = m.allocation(i as u64 + 1).unwrap();
            if s != 0 || (i == 0 && func == "bfs") || (i > 0 && func != "bfs") {
                assert_eq!(a.bytes(), after.bytes());
            }
            contents(after);
            *a = after.clone();
        }
        (s, value)
    }
    fn update(&mut self, model: &mut Model, n: u64, c: u64, add: bool, u: u64, v: u64) {
        let old = contents(&self.mem[0]);
        let result = self.call(if add { "add" } else { "remove" }, &[n, c, u, v]);
        assert_eq!(result, model.update(add, u as usize, v as usize));
        let g = contents(&self.mem[0]);
        model.partition(&g);
        if result.1 == 0 {
            assert_eq!(g, old)
        } else if add {
            assert_eq!(g[2 + u as usize], old[0])
        }
    }
    fn bfs(&mut self, model: &Model, n: u64, c: u64, start: u64, cap: u64) {
        let old = (contents(&self.mem[1]), contents(&self.mem[2]));
        let result = self.call("bfs", &[n, c, start, cap]);
        model.traversal(
            start as usize,
            result,
            &contents(&self.mem[1]),
            &contents(&self.mem[2]),
            (&old.0, &old.1),
        );
    }
}

#[test]
fn contracts_partition_fault_priority_and_every_branch() {
    assert_eq!(source(MODULE), include_bytes!("../../adjacency.trame"));
    let module = Module::decode(source(MODULE)).unwrap();
    assert_eq!(module.entry, "init");
    assert_eq!(module.name, MODULE);
    module.validate(&contracts(MODULE)).unwrap();
    assert_eq!(module.decls.len(), contracts(MODULE).len());
    let mut r = Run::new(7, 7);
    let mut model = Model::new(7, 7);
    assert_eq!(r.call("init", &[7, 7]), (0, 0));
    let g = contents(&r.mem[0]);
    model.partition(&g);
    for id in 1..=7 {
        assert_eq!(g[7 + 2 * id], 0xa5a5a5a5a5a5a5a5)
    }
    // Rows 0 -> [2,1,0], 1 -> [3], 2 -> [3], 3 -> [0], 4 -> [5].
    for (u, v) in [
        (0, 0),
        (0, 1),
        (0, 2),
        (1, 3),
        (2, 3),
        (3, 0),
        (4, 5),
        (0, 1),
        (6, 3),
        (0, 7),
    ] {
        r.update(&mut model, 7, 7, true, u, v);
    }
    assert_eq!(r.call("has", &[7, 7, 0, 1]), (0, 1));
    assert_eq!(r.call("has", &[7, 7, 1, 0]), (0, 0));
    assert_eq!(r.call("has", &[7, 7, 7, 0]), (1, 0));
    assert_eq!(r.call("degree", &[7, 7, 0]), (0, 3));
    assert_eq!(r.call("degree", &[7, 7, 7]), (1, 0));
    r.bfs(&model, 7, 7, 0, 9);
    assert_eq!(&contents(&r.mem[2])[..4], &[0, 2, 1, 3]);
    r.bfs(&model, 7, 7, 6, 7);
    r.bfs(&model, 7, 7, 4, 9);
    assert_eq!(r.call("bfs", &[7, 7, 7, 6]), (2, 0));
    assert_eq!(r.call("bfs", &[7, 7, 0, 6]), (2, 0));
    assert_eq!(r.call("bfs", &[7, 7, 7, 7]), (1, 0));
    assert_eq!(r.call("bfs", &[7, 7, 0, W + 1]), (3, 0));
    for (add, v) in [
        (false, 1),
        (false, 1),
        (true, 1),
        (false, 0),
        (true, 0),
        (false, 0),
        (false, 7),
    ] {
        r.update(&mut model, 7, 7, add, 0, v);
        r.bfs(&model, 7, 7, 0, 7);
    }
    let mut edges = r.branches;
    for (graph, op, args, want) in [
        (vec![2, 0, 0, 0, 0], "add", vec![1, 1, 1, 1], 3),
        (vec![0, 0, 0, 0, 0], "remove", vec![1, 1, 0, 0], 3),
        (vec![1, 2, 0, 0, 0, 0, 0], "degree", vec![1, 2, 0], 3),
        (vec![0, 1, 2, 0, 0], "has", vec![1, 1, 0, 0], 3),
        (vec![0, 1, 1, 1, 0], "remove", vec![1, 1, 0, 0], 3),
        (vec![0, 1, 1, 0, 2], "add", vec![1, 1, 0, 0], 3),
        (vec![1, 0, 0, 9, 1], "add", vec![1, 1, 0, 0], 3),
        (vec![1, 0, 0, 9, 0, 9, 0], "add", vec![1, 2, 0, 0], 3),
        (vec![1, 0, 0, 9, 2], "add", vec![1, 1, 0, 0], 3),
        (vec![0, 1, 1, 0, 1], "bfs", vec![1, 1, 0, 1], 3),
        (vec![0, 1, 0, 0, 0], "bfs", vec![1, 1, 0, 1], 3),
        (vec![0, 1, 0, 1, 2, 0], "bfs", vec![2, 1, 0, 2], 3),
        (vec![0, 2, 0, 0, 0], "bfs", vec![1, 1, 1, 0], 3),
        (vec![0, 0], "bfs", vec![0, 0, 0, 0], 1),
        (vec![0, 0, 0], "add", vec![1, 0, 0, 0], 2),
    ] {
        let mut bad = Run::raw(&graph);
        assert_eq!(bad.call(op, &args), (want, 0));
        edges.extend(bad.branches);
    }
    let mut empty = Run::new(0, 0);
    assert_eq!(empty.call("init", &[0, 0]), (0, 0));
    assert_eq!(contents(&empty.mem[0]), [0, 0]);
    for args in [[W - 1, 0], [0, W / 2], [u64::MAX, u64::MAX], [W - 3, 1]] {
        assert_eq!(empty.call("init", &args), (3, 0));
        assert_eq!(empty.call("degree", &[args[0], args[1], 0]), (3, 0));
    }
    edges.extend(empty.branches);
    let mut declared = Branches::new();
    for d in module.decls {
        if let Decl::Function(f) = d {
            for b in f.blocks {
                if matches!(b.term, Term::If(..)) {
                    for choice in [true, false] {
                        declared.insert((f.name.clone(), b.site.clone(), choice));
                    }
                }
            }
        }
    }
    assert_eq!(declared, edges);
}

#[test]
fn faults_do_not_become_status_results() {
    let mut r = Run::new(1, 1);
    let err = |mut m: Machine, budget| m.run_isolated(budget).unwrap_err().0;
    assert_eq!(
        err(r.machine("has", &[1, 1, 0, 0], 8, false), 500),
        "memory.uninitialized"
    );
    assert_eq!(
        err(r.machine("init", &[1, 1], 8, true), 500),
        "contract.effect"
    );
    assert_eq!(
        err(r.machine("init", &[1, 1], 9, false), 500),
        "memory.alignment"
    );
    assert_eq!(
        err(r.machine("init", &[1, 1], 8, false), 1),
        "unresolved.step-budget"
    );
    r.call("init", &[1, 1]);
    assert_eq!(
        err(r.machine("degree", &[1, 1, 0], 8, true), 500),
        "contract.effect"
    );
    // Largest legal shapes reach the header check with no grant. One more word is rejected before that.
    for (n, c) in [(W - 2, 0), (1, (W - 3) / 2)] {
        assert_eq!(
            err(r.machine("degree", &[n, c, 0], 8, true), 500),
            "contract.effect"
        );
        r.machine("degree", &[n + 1, c, 0], 8, true)
            .run_isolated(500)
            .unwrap();
    }
    for (name, args) in [
        ("init", vec![u64::MAX, 0]),
        ("bfs", vec![1, 1, 0, u64::MAX]),
        ("has", vec![1, u64::MAX, 0, 0]),
    ] {
        let mut m = r.machine(name, &args, 8, true);
        m.run_isolated(500).unwrap();
        assert_eq!(m.result(0).unwrap()[0], Data::integer("u16", 3).unwrap());
    }
}

#[test]
fn all_two_vertex_graphs_and_starts() {
    for mask in 0..16 {
        let mut r = Run::new(2, 4);
        let mut model = Model::new(2, 4);
        r.call("init", &[2, 4]);
        model.partition(&contents(&r.mem[0]));
        for bit in 0..4 {
            if mask & (1 << bit) != 0 {
                r.update(&mut model, 2, 4, true, bit / 2, bit % 2);
            }
        }
        for start in 0..2 {
            r.bfs(&model, 2, 4, start, 4)
        }
    }
}
