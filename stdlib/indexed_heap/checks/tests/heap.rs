#![forbid(unsafe_code)]
use std::{collections::BTreeSet, sync::OnceLock};
use trame_indexed_heap_checks::{contracts, source};
use trame_systems_ir_provisional::{
    Module,
    ir::Contracts,
    machine::{Allocation, Data, Effect, Effects, Machine, Pointer, Range},
};

const MAX: u64 = u64::MAX;
const BOUND: u64 = MAX / 8;
const FUEL: u64 = 100_000;
#[derive(Clone, Copy, Debug)]
enum Op {
    Init,
    Insert(u64, u64),
    Decrease(u64, u64),
    Peek,
    Pop,
    Remove(u64),
    Contains(u64),
}
use Op::*;

fn program() -> &'static (Module, Contracts) {
    static CODE: OnceLock<(Module, Contracts)> = OnceLock::new();
    CODE.get_or_init(|| {
        let raw = source("indexed_heap");
        assert_eq!(raw, include_bytes!("../../indexed_heap.trame"));
        let module = Module::decode(raw).unwrap();
        assert_eq!(module.entry, "insert");
        let table = contracts("indexed_heap");
        module.validate(&table).unwrap();
        (module, table)
    })
}

#[derive(Clone)]
struct State {
    c: u64,
    m: u64,
    d: u64,
    storage: [Allocation; 3],
    live: BTreeSet<(u64, u64)>,
}

fn word(a: &Allocation, i: u64) -> u64 {
    let at = 8 + 8 * i as usize;
    u64::from_le_bytes(a.bytes()[at..at + 8].try_into().unwrap())
}

impl State {
    fn new(c: u64, m: u64, d: u64) -> Self {
        let mut state = Self {
            c,
            m,
            d,
            storage: [c, m, m].map(|size| {
                Allocation::owned(vec![0xa5; 16 + 8 * size as usize], false, 8, 0).unwrap()
            }),
            live: BTreeSet::new(),
        };
        state.step(Init);
        state
    }

    fn call(&self, op: Op, meta: [u64; 4], no_access: bool) -> (Vec<u64>, Machine) {
        let (template, table) = program();
        let mut module = template.clone();
        let (name, tail) = match op {
            Init => ("init", vec![meta[1]]),
            Insert(i, k) => ("insert", vec![i, k]),
            Decrease(i, k) => ("decrease", vec![i, k]),
            Peek => ("peek", vec![]),
            Pop => ("pop", vec![]),
            Remove(i) => ("remove", vec![i]),
            Contains(i) => ("contains", vec![i]),
        };
        module.entry = name.into();
        let ptr = |allocation| {
            Data::Ptr(Pointer {
                allocation,
                offset: 8,
            })
        };
        let mut args = if matches!(op, Init) {
            vec![ptr(2)]
        } else {
            vec![ptr(1), ptr(2), ptr(3)]
        };
        let uint = |v| Data::integer("u64", v).unwrap();
        if !matches!(op, Init) {
            args.extend(meta.map(uint));
        }
        args.extend(tail.into_iter().map(uint));
        let mut rights = Effects::default();
        for (j, a) in self.storage.iter().enumerate() {
            let r = Range {
                allocation: j as u64 + 1,
                start: 8,
                end: a.bytes().len() as u64 - 8,
            };
            if no_access {
                continue;
            }
            if match op {
                Init => false,
                Contains(_) => j == 1,
                Peek => j != 1,
                _ => true,
            } {
                rights.reads.push(r.clone());
            }
            if match op {
                Init => j == 1,
                Peek | Contains(_) => false,
                Remove(_) | Pop => j != 2,
                _ => true,
            } {
                rights.writes.push(r);
            }
        }
        let alloc = self
            .storage
            .iter()
            .cloned()
            .enumerate()
            .map(|(i, a)| (i as u64 + 1, a))
            .collect();
        let mut vm = Machine::new(module, table, args, alloc, rights).unwrap();
        vm.run_isolated(FUEL).unwrap();
        let out: Vec<u64> = vm
            .result(0)
            .unwrap()
            .iter()
            .map(|x| match x {
                Data::Int(_, v) => v.try_into().unwrap(),
                _ => panic!(),
            })
            .collect();
        if out[0] != 0
            || matches!(op, Peek | Contains(_))
            || matches!(op,Decrease(_,k) if out[2]==k)
        {
            assert!(
                vm.trace()
                    .iter()
                    .all(|e| !matches!(e.effect, Effect::Store(..)))
            );
            for (j, prior) in self.storage.iter().enumerate() {
                assert_eq!(prior.bytes(), vm.allocation(j as u64 + 1).unwrap().bytes());
            }
        }
        (out, vm)
    }

    // Only the ordered set knows the expected results. It has no heap positions.
    fn model(&mut self, op: Op) -> Vec<u64> {
        let n = self.live.len() as u64;
        let old = |i| self.live.iter().find(|p| p.1 == i).copied();
        match op {
            Init => {
                self.live.clear();
                vec![0]
            }
            Insert(i, k) => {
                if i >= self.m || old(i).is_some() {
                    vec![1, n]
                } else if n == self.c {
                    vec![2, n]
                } else {
                    self.live.insert((k, i));
                    vec![0, n + 1]
                }
            }
            Decrease(i, k) => match old(i) {
                Some((v, _)) if k <= v => {
                    self.live.remove(&(v, i));
                    self.live.insert((k, i));
                    vec![0, n, v]
                }
                _ => vec![1, n, 0],
            },
            Peek => self
                .live
                .first()
                .map_or(vec![1, 0, 0], |&(v, i)| vec![0, i, v]),
            Pop => self
                .live
                .pop_first()
                .map_or(vec![1, n, 0, 0], |(v, i)| vec![0, n - 1, i, v]),
            Remove(i) => match old(i) {
                Some(pair) => {
                    self.live.remove(&pair);
                    vec![0, n - 1, pair.0]
                }
                None => vec![1, n, 0],
            },
            Contains(i) => match old(i) {
                Some(_) => vec![0, 1],
                None => vec![1, 0],
            },
        }
    }

    fn step(&mut self, op: Op) {
        let n = self.live.len() as u64;
        let (out, vm) = self.call(op, [self.c, self.m, n, self.d], false);
        assert_eq!(out, self.model(op), "{op:?} d={} n={n}", self.d);
        // Keep byte initialization across calls, even for sparse keys.
        self.storage = std::array::from_fn(|i| vm.allocation(i as u64 + 1).unwrap().clone());
        let [h, pos, keys] = &self.storage;
        for a in &self.storage {
            assert_eq!(a.bytes()[..8], [0xa5; 8]);
            assert_eq!(a.bytes()[a.bytes().len() - 8..], [0xa5; 8]);
        }
        let mut actual = BTreeSet::new();
        let pair = |j| {
            let id = word(h, j);
            assert!(id < self.m);
            (word(keys, id), id)
        };
        for j in 0..self.live.len() as u64 {
            let x = pair(j);
            assert!(actual.insert(x));
            assert_eq!(word(pos, x.1), j + 1);
            if j > 0 {
                assert!(pair((j - 1) / self.d) < x);
            }
        }
        assert_eq!(actual, self.live);
        for id in 0..self.m {
            let rank = word(pos, id);
            if rank != 0 {
                assert!(rank <= self.live.len() as u64);
                assert_eq!(word(h, rank - 1), id);
            }
        }
    }
}

#[test]
fn scalar_rejection_precedes_all_access() {
    let s = State::new(1, 2, 2);
    for meta in [
        [0, 2, 1, 2],
        [3, 2, 1, 2],
        [1, BOUND + 1, 1, 2],
        [1, 2, 1, 0],
        [1, 2, 1, 1],
        [1, 2, 1, 17],
        [MAX; 4],
    ] {
        let n = meta[2];
        for (op, want) in [
            (Insert(MAX, 7), vec![3, n]),
            (Pop, vec![3, n, 0, 0]),
            (Peek, vec![3, 0, 0]),
            (Decrease(0, 0), vec![3, n, 0]),
            (Contains(MAX), vec![3, 0]),
            (Remove(0), vec![3, n, 0]),
        ] {
            assert_eq!(s.call(op, meta, true).0, want);
        }
    }
    assert_eq!(s.call(Init, [0, BOUND + 1, 0, 0], true).0, [3]);
    assert_eq!(
        s.call(Insert(BOUND, 0), [BOUND, BOUND, 0, 16], true).0,
        [1, 0]
    );
}

#[test]
fn boundaries_ties_and_reuse() {
    for d in [2, 3, 4, 8, 16] {
        for (c, m) in [(0, 0), (0, 2), (1, 3), (7, 12)] {
            let mut s = State::new(c, m, d);
            for op in [
                Peek,
                Pop,
                Contains(0),
                Insert(MAX, 0),
                Remove(m),
                Decrease(m, 1),
            ] {
                s.step(op);
            }
            for i in (0..c).rev() {
                s.step(Insert(i, MAX));
            }
            for op in [
                Insert(0, 1),
                Insert(c, 1),
                Insert(m, 0),
                Contains(c),
                Remove(c),
                Decrease(0, MAX),
                Peek,
                Pop,
                Contains(0),
                Insert(0, 0),
                Decrease(0, 1),
            ] {
                s.step(op);
            }
            for _ in 0..=c {
                s.step(Pop);
            }
        }
    }
}

#[test]
fn repair_in_both_directions() {
    for (keys, victim, moved_to) in [
        ([1, 10, 2, 11, 12, 3, 4], 3, 1),
        ([1, 2, 3, 4, 5, 6, 7], 1, 3),
    ] {
        let mut s = State::new(7, 8, 2);
        for (i, k) in keys.into_iter().enumerate() {
            s.step(Insert(i as u64, k));
        }
        s.step(Remove(victim));
        assert_eq!(word(&s.storage[0], moved_to), 6);
        let last = word(&s.storage[0], 5);
        s.step(Remove(last));
        s.step(Insert(last, MAX));
    }
    let mut s = State::new(32, 40, 2);
    for i in 0..32 {
        s.step(Insert(i, 100 + i));
    }
    for op in [
        Decrease(0, 200),
        Peek,
        Decrease(31, 0),
        Peek,
        Pop,
        Contains(31),
        Insert(31, 0),
        Pop,
        Init,
        Peek,
    ] {
        s.step(op);
    }
}

#[test]
fn exhaustive_three_step_histories() {
    // All operations on two valid IDs and two priorities, including all rejections.
    fn walk(s: &State, depth: u32) {
        if depth == 0 {
            return;
        }
        for op in [
            Insert(0, 0),
            Insert(0, 1),
            Insert(1, 0),
            Insert(1, 1),
            Decrease(0, 0),
            Decrease(0, 1),
            Decrease(1, 0),
            Decrease(1, 1),
            Remove(0),
            Remove(1),
            Contains(0),
            Contains(1),
            Peek,
            Pop,
        ] {
            let mut next = s.clone();
            next.step(op);
            walk(&next, depth - 1);
        }
    }
    walk(&State::new(2, 2, 2), 3);
}

#[test]
fn seeded_mixed_histories() {
    for d in [2, 3, 4, 8, 16] {
        let mut s = State::new(37, 53, d);
        let mut seed = 0x5c11_0cab_192a_b421_u64 ^ d;
        let mut next = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        for id in 0..37 {
            s.step(Insert(id, next()));
        }
        for _ in 0..350 {
            let i = next() % 55;
            let k = match next() % 5 {
                0 => MAX,
                1 => 0,
                2 => 3,
                _ => next(),
            };
            s.step(match next() % 10 {
                0..=3 => Insert(i, k),
                4 | 5 => Decrease(i, k),
                6 => Remove(i),
                7 => Pop,
                8 => Peek,
                _ => Contains(i),
            });
        }
        while !s.live.is_empty() {
            s.step(Pop);
        }
    }
}
