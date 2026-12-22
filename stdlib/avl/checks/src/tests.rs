use super::*;
use std::collections::BTreeSet;
use trame_systems_ir_provisional::{
    ir::{Decl, Term},
    machine::Effect,
};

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
fn words(m: &Machine) -> Vec<u64> {
    let b = m.allocation(1).unwrap().bytes();
    b[8..b.len() - 8]
        .as_chunks::<8>()
        .0
        .iter()
        .map(|w| u64::from_le_bytes(*w))
        .collect()
}
#[derive(Default)]
struct Checks {
    edges: BTreeSet<(String, String, bool)>,
}
impl Checks {
    fn record(&mut self, m: &Machine) {
        for e in m.trace() {
            if let Effect::Branch(b) = e.effect {
                self.edges.insert((e.function.clone(), e.site.clone(), b));
            }
        }
    }
    fn run(&mut self, f: &str, nums: &[u64], buf: &[u64]) -> Machine {
        let mut args = vec![pointer(1)];
        args.extend(nums.iter().copied().map(uint));
        let m = execute(
            "avl",
            f,
            args,
            &[buf.to_vec()],
            true,
            f == "put" || f == "remove",
        )
        .unwrap();
        self.record(&m);
        m
    }
}
fn invariant(b: &[u64], n: u64, root: u64, model: &BTreeMap<u64, u64>) {
    fn walk(
        b: &[u64],
        id: u64,
        parent: u64,
        bounds: (Option<u64>, Option<u64>),
        seen: &mut BTreeSet<u64>,
        model: &BTreeMap<u64, u64>,
    ) -> (u64, u64) {
        if id == 0 {
            return (0, 0);
        }
        assert!(id as usize <= model.len());
        assert!(seen.insert(id), "cycle or duplicate link");
        let row = &b[7 * (id - 1) as usize..7 * id as usize];
        let k = row[0];
        assert!(bounds.0.is_none_or(|v| v < k));
        assert!(bounds.1.is_none_or(|v| k < v));
        assert_eq!(model.get(&k), Some(&row[1]));
        assert_eq!(row[4], parent);
        let (lh, ls) = walk(b, row[2], id, (bounds.0, Some(k)), seen, model);
        let (rh, rs) = walk(b, row[3], id, (Some(k), bounds.1), seen, model);
        assert!(lh.abs_diff(rh) <= 1, "unbalanced key {k}: {lh} {rh}");
        assert_eq!(row[5], 1 + lh.max(rh));
        assert_eq!(row[6], 1 + ls + rs);
        (row[5], row[6])
    }
    assert_eq!(n as usize, model.len());
    assert_eq!(root == 0, n == 0);
    let mut seen = BTreeSet::new();
    walk(b, root, 0, (None, None), &mut seen, model);
    assert_eq!(seen.len(), model.len());
}
fn rng(state: &mut u64) -> u64 {
    *state = state
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    *state
}
struct Tree {
    b: Vec<u64>,
    n: u64,
    root: u64,
    model: BTreeMap<u64, u64>,
}
impl Tree {
    fn new(c: usize) -> Self {
        Self {
            b: vec![0xcafe; 7 * c],
            n: 0,
            root: 0,
            model: BTreeMap::new(),
        }
    }
    fn mutate(&mut self, checks: &mut Checks, f: &str, key: u64, value: u64) {
        let c = (self.b.len() / 7) as u64;
        let old = self.model.get(&key).copied();
        let expected = if f == "remove" {
            if old.is_some() { 0 } else { 1 }
        } else if old.is_some() || self.n < c {
            0
        } else {
            2
        };
        let mut nums = vec![c, self.n, self.root, key];
        if f == "put" {
            nums.push(value);
        }
        let m = checks.run(f, &nums, &self.b);
        let result = out(&m);
        assert_eq!(result[0], expected, "{f} key={key}");
        assert_eq!(result[3], if expected == 0 { old.unwrap_or(0) } else { 0 });
        if expected == 0 {
            if f == "remove" {
                self.model.remove(&key);
            } else {
                self.model.insert(key, value);
            }
        } else {
            assert_eq!(words(&m), self.b);
        }
        self.n = result[1];
        self.root = result[2];
        self.b = words(&m);
        invariant(&self.b, self.n, self.root, &self.model);
    }
    fn query(&self, checks: &mut Checks, key: u64) {
        let nums = [(self.b.len() / 7) as u64, self.n, self.root, key];
        let exact = self
            .model
            .get_key_value(&key)
            .map(|(k, v)| vec![0, *k, *v])
            .unwrap_or(vec![1, 0, 0]);
        let lower = self
            .model
            .range(key..)
            .next()
            .map(|(k, v)| vec![0, *k, *v])
            .unwrap_or(vec![1, 0, 0]);
        let rank = vec![0, self.model.range(..key).count() as u64];
        for (f, want) in [("get", exact), ("lower_bound", lower), ("rank", rank)] {
            let m = checks.run(f, &nums, &self.b);
            assert_eq!(out(&m), want, "{f} key={key}");
            assert_eq!(words(&m), self.b);
        }
        for index in [0, self.n / 2, self.n, self.n.saturating_sub(1)] {
            let want = self
                .model
                .iter()
                .nth(index as usize)
                .map(|(k, v)| vec![0, *k, *v])
                .unwrap_or(vec![1, 0, 0]);
            let m = checks.run("select", &[nums[0], self.n, self.root, index], &self.b);
            assert_eq!(out(&m), want);
            assert_eq!(words(&m), self.b);
        }
    }
}
#[test]
fn differential_rotations_deletion_reuse_and_branch_inventory() {
    Module::decode(source("avl"))
        .unwrap()
        .validate(&contracts("avl"))
        .unwrap();
    let mut checks = Checks::default();
    // All four insertion rotation patterns plus their mirrored removals.
    for keys in [[3, 2, 1], [1, 2, 3], [3, 1, 2], [1, 3, 2]] {
        for order in [[0, 1, 2], [2, 1, 0], [1, 0, 2]] {
            let mut t = Tree::new(3);
            for k in keys {
                t.mutate(&mut checks, "put", k, k * 17);
            }
            for i in order {
                t.mutate(&mut checks, "remove", keys[i], 0);
            }
        }
    }
    for mode in 0..4 {
        let mut t = Tree::new(24);
        let mut seed = 94;
        t.query(&mut checks, 0);
        for step in 0..160 {
            let key = if step < 24 {
                match mode {
                    0 => step,
                    1 => 23 - step,
                    2 => (step * 13) % 24,
                    _ => rng(&mut seed) % 32,
                }
            } else {
                rng(&mut seed) % 32
            };
            let value = if step % 5 == 0 {
                u64::MAX
            } else {
                rng(&mut seed)
            };
            t.mutate(
                &mut checks,
                if step >= 24 && step % 3 == 0 {
                    "remove"
                } else {
                    "put"
                },
                key,
                value,
            );
            for q in [0, key, 16, 31, u64::MAX] {
                t.query(&mut checks, q);
            }
        }
        for key in t.model.keys().copied().collect::<Vec<_>>() {
            t.mutate(&mut checks, "remove", key, 0);
        }
        assert_eq!((t.n, t.root), (0, 0));
        for key in [u64::MAX, 0, 7] {
            t.mutate(&mut checks, "put", key, 0);
            t.query(&mut checks, key);
        }
    }
    let mut t = Tree::new(1);
    for _ in 0..8 {
        t.mutate(&mut checks, "put", u64::MAX, 0);
        t.mutate(&mut checks, "put", u64::MAX, u64::MAX);
        t.mutate(&mut checks, "put", 0, 9);
        t.query(&mut checks, u64::MAX);
        t.mutate(&mut checks, "remove", u64::MAX, 0);
        t.mutate(&mut checks, "remove", u64::MAX, 0);
    }
    for (c, n, r) in [(0, 1, 0), (1, 0, 1), (1, 1, 0), (1, 1, 2), (u64::MAX, 0, 0)] {
        for f in ["put", "remove", "get", "lower_bound", "rank", "select"] {
            let mut nums = vec![c, n, r, 0];
            if f == "put" {
                nums.push(0);
            }
            let m = checks.run(f, &nums, &[0xface; 7]);
            assert_eq!(out(&m)[0], 3);
            assert_eq!(words(&m), [0xface; 7]);
            assert!(
                !m.trace()
                    .iter()
                    .any(|e| matches!(e.effect, Effect::Load(..) | Effect::Store(..)))
            );
        }
    }
    let mut t = Tree::new(0);
    t.mutate(&mut checks, "put", 0, 0);
    t.mutate(&mut checks, "remove", 0, 0);
    t.query(&mut checks, 0);
    let module = Module::decode(source("avl")).unwrap();
    let mut missing = Vec::new();
    for d in module.decls {
        if let Decl::Function(f) = d {
            for b in f.blocks {
                if matches!(b.term, Term::If(..)) {
                    for outcome in [false, true] {
                        if !checks
                            .edges
                            .contains(&(f.name.clone(), b.site.clone(), outcome))
                        {
                            missing.push((f.name.clone(), b.site.clone(), outcome));
                        }
                    }
                }
            }
        }
    }
    assert!(missing.is_empty(), "uncovered branch outcomes: {missing:?}");
    println!("{} branch outcomes covered", checks.edges.len());
}

#[test]
fn memory_faults_and_minimal_rights() {
    let args = vec![pointer(1), uint(1), uint(0), uint(0), uint(7), uint(9)];
    assert!(execute("avl", "put", args.clone(), &[vec![0; 7]], true, false).is_err());
    assert!(execute("avl", "put", args.clone(), &[vec![]], true, true).is_err());
    let mut unaligned = args.clone();
    unaligned[0] = Data::Ptr(Pointer {
        allocation: 1,
        offset: 9,
    });
    assert!(execute("avl", "put", unaligned, &[vec![0; 8]], true, true).is_err());
    // First insertion initializes only its own record, without needing read grants.
    let m = execute("avl", "put", args, &[vec![0; 7]], false, true).unwrap();
    let b = words(&m);
    let args = vec![pointer(1), uint(1), uint(1), uint(1), uint(7)];
    assert!(
        execute(
            "avl",
            "get",
            args.clone(),
            std::slice::from_ref(&b),
            false,
            false
        )
        .is_err()
    );
    assert_eq!(
        out(&execute("avl", "get", args, &[b], true, false).unwrap()),
        [0, 7, 9]
    );
    // Uninitialized unused records are legal; queries cannot read them.
    let mut module = Module::decode(source("avl")).unwrap();
    let range = Range {
        allocation: 1,
        start: 8,
        end: 120,
    };
    let mut m = Machine::new(
        module.clone(),
        &contracts("avl"),
        vec![pointer(1), uint(2), uint(0), uint(0), uint(4), uint(5)],
        BTreeMap::from([(1, Allocation::owned(vec![0xa5; 128], false, 8, 0).unwrap())]),
        Effects {
            reads: vec![],
            writes: vec![range.clone()],
        },
    )
    .unwrap();
    m.run_isolated(200_000).unwrap();
    module.entry = "get".into();
    let mut q = Machine::new(
        module,
        &contracts("avl"),
        vec![pointer(1), uint(2), uint(1), uint(1), uint(4)],
        BTreeMap::from([(1, m.allocation(1).unwrap().clone())]),
        Effects {
            reads: vec![range],
            writes: vec![],
        },
    )
    .unwrap();
    q.run_isolated(200_000).unwrap();
    assert_eq!(out(&q), [0, 4, 5]);
}
