#![forbid(unsafe_code)]
use std::collections::{BTreeMap, BTreeSet};
use trame_robin_map_checks::{contracts, source};
use trame_systems_ir_provisional::{
    Module,
    ir::{Contracts, Decl, Term},
    machine::{Allocation, Data, Effect, Effects, Machine, Pointer, Range},
};

const MAX: u64 = u64::MAX;
const LIMIT: u64 = MAX / 32;
const GUARD: [u8; 8] = [0xad; 8];
const FUEL: u64 = 20_000;

#[derive(Clone, Copy, Debug)]
enum Op {
    Clear,
    Put(u64, u64),
    Get(u64),
    Remove(u64),
}
use Op::*;

impl Op {
    fn call(self) -> (&'static str, Vec<u64>) {
        match self {
            Clear => ("clear", vec![]),
            Put(k, v) => ("put", vec![k, v]),
            Get(k) => ("get", vec![k]),
            Remove(k) => ("remove", vec![k]),
        }
    }

    fn model(self, map: &mut BTreeMap<u64, u64>, cap: usize) -> Vec<u64> {
        match self {
            Clear => {
                map.clear();
                vec![0]
            }
            Put(k, v) => {
                if let Some(old) = map.get_mut(&k) {
                    vec![0, 0, std::mem::replace(old, v)]
                } else if map.len() == cap {
                    vec![2, 0, 0]
                } else {
                    map.insert(k, v);
                    vec![0, 1, 0]
                }
            }
            Get(k) => map.get(&k).map_or(vec![1, 0], |&v| vec![0, v]),
            Remove(k) => map.remove(&k).map_or(vec![1, 0], |v| vec![0, v]),
        }
    }
}

struct Harness {
    module: Module,
    signatures: Contracts,
    edges: BTreeSet<(String, String, bool)>,
}
impl Harness {
    fn new() -> Self {
        let bytes = source("robin_map");
        assert_eq!(bytes, include_bytes!("../../robin_map.trame"));
        let module = Module::decode(bytes).unwrap();
        assert_eq!(module.name, "robin_map");
        assert_eq!(module.entry, "put");
        let signatures = contracts("robin_map");
        module.validate(&signatures).unwrap();
        assert_eq!(signatures.len(), module.decls.len());
        Self {
            module,
            signatures,
            edges: BTreeSet::new(),
        }
    }

    fn machine(
        &self,
        op: Op,
        cap: u64,
        storage: &Allocation,
        offset: u64,
        rights: (bool, bool),
    ) -> Machine {
        let mut m = self.module.clone();
        let (name, args) = op.call();
        m.entry = name.into();
        let range = Range {
            allocation: 9,
            start: 8,
            end: storage.bytes().len() as u64 - 8,
        };
        let grant = |allowed| if allowed { vec![range.clone()] } else { vec![] };
        let effects = Effects {
            reads: grant(rights.0),
            writes: grant(rights.1),
        };
        let mut values = vec![Data::Ptr(Pointer {
            allocation: 9,
            offset,
        })];
        values.extend(
            std::iter::once(cap)
                .chain(args)
                .map(|n| Data::integer("u64", n).unwrap()),
        );
        Machine::new(
            m,
            &self.signatures,
            values,
            BTreeMap::from([(9, storage.clone())]),
            effects,
        )
        .unwrap()
    }

    fn cover(&mut self, m: &Machine) {
        for e in m.trace() {
            if let Effect::Branch(b) = e.effect {
                self.edges.insert((e.function.clone(), e.site.clone(), b));
            }
        }
    }

    fn require_edges(&self) {
        let mut expected = BTreeSet::new();
        for decl in &self.module.decls {
            let Decl::Function(f) = decl else {
                panic!("closed functions only")
            };
            for b in &f.blocks {
                if matches!(b.term, Term::If(..)) {
                    for choice in [false, true] {
                        expected.insert((f.name.clone(), b.site.clone(), choice));
                    }
                }
            }
        }
        let missing: Vec<_> = expected.difference(&self.edges).collect();
        assert!(missing.is_empty(), "unvisited edges {missing:?}");
        assert_eq!(expected, self.edges);
    }
}

fn output(m: &Machine) -> Vec<u64> {
    m.result(0)
        .unwrap()
        .iter()
        .map(|x| match x {
            Data::Int(_, n) => u64::try_from(n).unwrap(),
            _ => panic!("unexpected output"),
        })
        .collect()
}

// Cloning an Allocation carries its actual per-byte initialization mask.
#[derive(Clone)]
struct State {
    cap: usize,
    storage: Allocation,
    map: BTreeMap<u64, u64>,
}
impl State {
    fn empty(h: &mut Harness, cap: usize) -> Self {
        let storage = Allocation::owned(vec![0xad; 16 + cap * 32], false, 8, 0).unwrap();
        let mut s = Self {
            cap,
            storage,
            map: BTreeMap::new(),
        };
        s.apply(h, Clear);
        s
    }
    fn slots(&self) -> impl Iterator<Item = &[u8; 32]> {
        let b = self.storage.bytes();
        assert_eq!(b[..8], GUARD);
        assert_eq!(b[b.len() - 8..], GUARD);
        let (slots, tail) = b[8..b.len() - 8].as_chunks::<32>();
        assert!(tail.is_empty());
        slots.iter()
    }
    fn check(&self) {
        let word = |bytes: &[u8]| u64::from_le_bytes(bytes.try_into().unwrap());
        let slots: Vec<_> = self
            .slots()
            .map(|b| match word(&b[..8]) {
                0 => None,
                1 => Some((word(&b[8..16]), word(&b[16..24]), word(&b[24..]))),
                _ => panic!("bad occupancy"),
            })
            .collect();
        let mut actual = BTreeMap::new();
        for (i, slot) in slots.iter().enumerate() {
            let Some((k, v, d)) = *slot else { continue };
            assert_eq!(actual.insert(k, v), None, "duplicate {k}");
            let home = (k % self.cap as u64) as usize;
            let distance = (i + self.cap - home) % self.cap;
            assert_eq!(d, distance as u64);
            // Every earlier slot on this key's path must let its search continue.
            for step in 0..distance {
                let (_, _, resident) = slots[(home + step) % self.cap].expect("hole in probe path");
                assert!(
                    resident >= step as u64,
                    "premature cutoff for {k} at {step}"
                );
            }
        }
        assert_eq!(slots.iter().flatten().count(), self.map.len());
        assert_eq!(actual, self.map);
    }
    fn apply(&mut self, h: &mut Harness, op: Op) {
        let rights = (!matches!(op, Clear), !matches!(op, Get(_)));
        let mut m = h.machine(op, self.cap as u64, &self.storage, 8, rights);
        m.run_isolated(FUEL).unwrap();
        h.cover(&m);
        let expected = op.model(&mut self.map, self.cap);
        assert_eq!(output(&m), expected, "{op:?} c={}", self.cap);
        let after = m.allocation(9).unwrap();
        if expected[0] != 0 || matches!(op, Get(_)) {
            assert_eq!(self.storage.bytes(), after.bytes());
            assert!(
                !m.trace()
                    .iter()
                    .any(|e| matches!(e.effect, Effect::Store(..)))
            );
        }
        if matches!(op, Clear) {
            let mut reference = self.storage.bytes().to_vec();
            for i in 0..self.cap {
                reference[8 + 32 * i..16 + 32 * i].fill(0);
            }
            assert_eq!(reference, after.bytes());
        }
        self.storage = after.clone();
        self.check();
    }
}

#[test]
fn exhaustive_prefixes() {
    fn walk(h: &mut Harness, s: &State, depth: usize) {
        if depth == 0 {
            return;
        }
        for op in [
            Put(0, 0),
            Put(0, MAX),
            Put(2, MAX),
            Put(2, 0),
            Remove(0),
            Remove(2),
            Get(0),
            Get(2),
        ] {
            let mut next = s.clone();
            next.apply(h, op);
            walk(h, &next, depth - 1);
        }
    }
    let mut h = Harness::new();
    for c in [0, 1, 2, 3, 7] {
        let start = State::empty(&mut h, c);
        walk(&mut h, &start, 3);
    }
}

#[test]
fn collisions_wrap_shift_and_branch_coverage() {
    let mut h = Harness::new();
    for c in [0, 1, 2, 3, 7] {
        let mut full = State::empty(&mut h, c);
        let mut keys = Vec::new();
        for i in 1..=c {
            let k = (c * i - 1) as u64;
            keys.push(k);
            full.apply(&mut h, Put(k, MAX));
        }
        for op in [Get(200), Remove(200), Put(200, 0), Put(MAX, MAX)] {
            let mut copy = full.clone();
            copy.apply(&mut h, op);
        }
        for &k in &keys {
            let mut s = full.clone();
            for op in [
                Get(k),
                Put(k, 0),
                Remove(k),
                Get(k),
                Remove(k),
                Put(k, MAX),
                Get(k),
                Clear,
            ] {
                s.apply(&mut h, op)
            }
        }
    }
    let mut s = State::empty(&mut h, 7);
    for op in [
        Put(0, 99),
        Put(1, 11),
        Put(8, 88),
        Put(2, 22),
        Get(7),
        Put(7, 77),
        Get(15),
        Remove(8),
        Remove(0),
        Put(6, 66),
        Remove(6),
        Clear,
        Put(MAX, 0),
        Get(MAX),
        Remove(MAX),
        Get(MAX),
    ] {
        s.apply(&mut h, op);
    }
    for k in 0..7 {
        s.apply(&mut h, Put(k, !k));
    }
    for op in [Put(7, 9), Remove(7), Get(7), Remove(3), Put(7, 9)] {
        s.apply(&mut h, op);
    }
    for cap in [LIMIT + 1, MAX] {
        for op in [Clear, Put(0, 0), Get(0), Remove(0)] {
            let mut m = h.machine(op, cap, &s.storage, 8, (false, false));
            m.run_isolated(FUEL).unwrap();
            h.cover(&m);
            let mut expected = vec![0; op.call().1.len() + 1];
            expected[0] = 3;
            assert_eq!(output(&m), expected);
            assert_eq!(m.allocation(9).unwrap().bytes(), s.storage.bytes());
            assert!(
                !m.trace()
                    .iter()
                    .any(|e| matches!(e.effect, Effect::Load(..) | Effect::Store(..)))
            );
        }
    }
    h.require_edges();
}

#[test]
fn deterministic_churn() {
    let mut h = Harness::new();
    let mut seed = 0x9e3779b97f4a7c15u64;
    for cap in [1, 2, 3, 7, 31, 64] {
        let mut s = State::empty(&mut h, cap);
        for i in 0..cap {
            s.apply(&mut h, Put(i as u64, 0));
        }
        for i in 0..(2 * cap) {
            let k = (i % cap) as u64;
            s.apply(&mut h, Remove(k));
            s.apply(&mut h, Put(k, !k));
        }
        for _ in 0..180 {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            let k = (seed >> 8) % (2 * cap as u64);
            let op = match seed % 5 {
                0 => Get(k),
                1 | 2 => Remove(k),
                _ => Put(k, seed),
            };
            s.apply(&mut h, op);
        }
    }
}

#[test]
fn grants_alignment_initialization_and_fuel_are_machine_faults() {
    let mut h = Harness::new();
    let fresh = Allocation::owned(vec![0; 80], false, 8, 0).unwrap();
    let mut s = State::empty(&mut h, 2);
    s.apply(&mut h, Put(0, 1));
    for (op, buf, offset, rights, budget, err) in [
        (
            Get(1),
            &fresh,
            8,
            (true, false),
            FUEL,
            "memory.uninitialized",
        ),
        (
            Put(0, 2),
            &s.storage,
            8,
            (true, false),
            FUEL,
            "contract.effect",
        ),
        (
            Remove(0),
            &s.storage,
            8,
            (true, false),
            FUEL,
            "contract.effect",
        ),
        (Clear, &fresh, 8, (false, false), FUEL, "contract.effect"),
        (
            Get(0),
            &s.storage,
            8,
            (false, true),
            FUEL,
            "contract.effect",
        ),
        (
            Get(0),
            &s.storage,
            9,
            (true, false),
            FUEL,
            "memory.alignment",
        ),
        (
            Put(1, 2),
            &s.storage,
            8,
            (true, true),
            3,
            "unresolved.step-budget",
        ),
    ] {
        let mut m = h.machine(op, 2, buf, offset, rights);
        assert_eq!(m.run_isolated(budget).unwrap_err().0, err);
        assert!(m.result(0).is_none());
        assert_eq!(m.allocation(9).unwrap().bytes(), buf.bytes());
    }
    let mut m = h.machine(Get(0), LIMIT, &s.storage, 8, (true, false));
    m.run_isolated(FUEL).unwrap();
    assert_eq!(output(&m), [0, 1]);
}
