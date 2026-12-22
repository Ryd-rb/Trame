//! Execute the exact guest with eight guard bytes on each side. Allocation
//! clones preserve per-byte initialization across separate entry selections.
#![forbid(unsafe_code)]
use std::collections::{BTreeMap, BTreeSet};
use trame_rollback_dsu_checks::{contracts, source};
use trame_systems_ir_provisional::{
    Module,
    ir::{Decl, Term},
    machine::{Allocation, Data, Effect, Effects, Machine, Pointer, Range},
};

const NAME: &str = "rollback_dsu";
const N: u64 = u64::MAX / 8;
const C: u64 = u64::MAX / 32;
type Memory = BTreeMap<u64, Allocation>;

fn cell(words: &[u64], initialized: bool) -> Allocation {
    let mut bytes = vec![0xa5; 8];
    bytes.extend(words.iter().flat_map(|x| x.to_le_bytes()));
    bytes.extend([0xa5; 8]);
    Allocation::owned(bytes, initialized, 8, 0).unwrap()
}

fn blank(n: usize, c: usize) -> Memory {
    BTreeMap::from([
        (1, cell(&vec![99; n], false)),
        (2, cell(&vec![99; n], false)),
        (3, cell(&vec![99; 4 * c], false)),
    ])
}

fn words(mem: &Memory, id: u64) -> Vec<u64> {
    let b = mem[&id].bytes();
    b[8..b.len() - 8]
        .as_chunks::<8>()
        .0
        .iter()
        .copied()
        .map(u64::from_le_bytes)
        .collect()
}

fn call(mem: &Memory, name: &str, values: &[u64]) -> Machine {
    let mut module = Module::decode(source(NAME)).unwrap();
    module.entry = name.into();
    let (ptrs, read, write) = match name {
        "init" => (2, 0, 2),
        "snapshot" => (0, 0, 0),
        "union" => (3, 2, 3),
        "rollback" => (3, 3, 2),
        "find" | "same" | "component_size" => (2, 2, 0),
        _ => panic!(),
    };
    let ranges = |count: u64| {
        (1..=count)
            .filter_map(|id| {
                let end = mem[&id].bytes().len() as u64 - 8;
                (end > 8).then_some(Range {
                    allocation: id,
                    start: 8,
                    end,
                })
            })
            .collect()
    };
    let args = (1..=ptrs)
        .map(|allocation| {
            Data::Ptr(Pointer {
                allocation,
                offset: 8,
            })
        })
        .chain(values.iter().map(|&x| Data::integer("u64", x).unwrap()))
        .collect();
    Machine::new(
        module,
        &contracts(NAME),
        args,
        mem.clone(),
        Effects {
            reads: ranges(read),
            writes: ranges(write),
        },
    )
    .unwrap()
}

#[derive(Default)]
struct Suite(BTreeSet<(String, String, bool)>);
impl Suite {
    fn check(&mut self, mem: &mut Memory, name: &str, args: &[u64], expected: &[u64]) -> Machine {
        let mut m = call(mem, name, args);
        m.run_isolated(25_000).unwrap();
        let data: Vec<_> = expected
            .iter()
            .enumerate()
            .map(|(i, &x)| Data::integer(if i == 0 { "u16" } else { "u64" }, x).unwrap())
            .collect();
        assert_eq!(m.result(0).unwrap(), data, "{name} {args:?}");
        let mut stores = 0;
        for e in m.trace() {
            match e.effect {
                Effect::Branch(b) => {
                    self.0.insert((e.function.clone(), e.site.clone(), b));
                }
                Effect::Store(..) => stores += 1,
                _ => {}
            }
        }
        let count = match name {
            "init" if expected[0] == 0 => 2 * args[0],
            "union" => 6 * expected[2],
            "rollback" => 2 * expected[2],
            _ => 0,
        };
        assert_eq!(stores, count, "{name} {args:?}");
        for (&id, old) in mem.iter_mut() {
            let new = m.allocation(id).unwrap();
            let b = new.bytes();
            assert_eq!(&b[..8], &[0xa5; 8]);
            assert_eq!(&b[b.len() - 8..], &[0xa5; 8]);
            if count == 0 || (id == 3 && name != "union") {
                assert_eq!(b, old.bytes())
            }
            *old = new.clone();
        }
        m
    }

    fn observe(&mut self, mem: &mut Memory, labels: &[u64]) {
        let n = labels.len() as u64;
        for (i, &r) in labels.iter().enumerate() {
            let i = i as u64;
            self.check(mem, "find", &[n, i], &[0, r]);
            self.check(
                mem,
                "component_size",
                &[n, i],
                &[0, labels.iter().filter(|&&x| x == r).count() as u64],
            );
            for (j, &other) in labels.iter().enumerate() {
                self.check(mem, "same", &[n, i, j as u64], &[0, u64::from(r == other)]);
            }
        }
    }
}

#[test]
fn source_branches_atomicity_and_lineage() {
    assert_eq!(source(NAME), include_bytes!("../../rollback_dsu.trame"));
    let module = Module::decode(source(NAME)).unwrap();
    assert_eq!((&*module.name, &*module.entry), (NAME, "init"));
    module.validate(&contracts(NAME)).unwrap();
    let mut q = Suite::default();
    let mut m = blank(0, 0);
    q.check(&mut m, "init", &[0], &[0]);
    q.check(&mut m, "find", &[0, 0], &[1, 0]);
    q.check(&mut m, "rollback", &[0, 0, 0, 0], &[0, 0, 0]);
    q.check(&mut m, "init", &[N + 1], &[3]);
    q.check(&mut m, "component_size", &[N + 1, 0], &[3, 0]);
    q.check(&mut m, "find", &[N, N], &[1, 0]);
    q.check(&mut m, "snapshot", &[C], &[0, C]);
    q.check(&mut m, "snapshot", &[C + 1], &[3, 0]);
    q.check(&mut m, "rollback", &[N, C, C, C], &[0, C, 0]);
    q.check(&mut m, "rollback", &[4, C + 1, 1, 2], &[3, 1, 0]);
    q.check(&mut m, "rollback", &[4, 1, 2, 1], &[3, 2, 0]);
    q.check(&mut m, "union", &[N + 1, 1, 0, 0, 1], &[3, 0, 0]);
    q.check(&mut m, "union", &[1, C + 1, 0, 0, 0], &[3, 0, 0]);
    q.check(&mut m, "union", &[4, 1, 2, 0, 1], &[3, 2, 0]);
    q.check(&mut m, "same", &[0, 0, 0], &[1, 0]);
    q.check(&mut m, "union", &[0, 0, 0, 0, 0], &[1, 0, 0]);
    let mut m = blank(4, 3);
    q.check(&mut m, "init", &[4], &[0]);
    assert_eq!(words(&m, 1), [0, 1, 2, 3]);
    assert_eq!(words(&m, 2), [1; 4]);
    q.check(&mut m, "union", &[4, 0, 0, 1, 0], &[2, 0, 0]);
    q.check(&mut m, "union", &[4, 0, 0, 1, 1], &[0, 0, 0]);
    q.check(&mut m, "union", &[4, 3, 0, 1, 0], &[0, 1, 1]);
    q.check(&mut m, "snapshot", &[1], &[0, 1]);
    q.check(&mut m, "union", &[4, 3, 1, 2, 3], &[0, 2, 1]);
    q.check(&mut m, "union", &[4, 3, 2, 3, 0], &[0, 3, 1]);
    assert_eq!(words(&m, 3), [0, 1, 1, 0, 3, 2, 1, 3, 1, 2, 2, 1]);
    q.observe(&mut m, &[2, 2, 2, 2]);
    assert_eq!(words(&m, 1), [1, 2, 2, 2]);
    q.check(&mut m, "same", &[4, 0, 4], &[1, 0]);
    q.check(&mut m, "union", &[4, 3, 3, 0, 4], &[1, 3, 0]);
    q.check(&mut m, "union", &[4, 3, 3, 0, 3], &[0, 3, 0]);
    q.check(&mut m, "rollback", &[4, 3, 3, 4], &[1, 3, 0]);
    q.check(&mut m, "rollback", &[4, 3, 3, 3], &[0, 3, 0]);

    // Oldest entry is the last one inspected. Check all fields, including
    // hostile indices, plus an impossible newest winner size.
    for (i, bad) in [
        (0, u64::MAX),
        (1, 4),
        (1, 0),
        (2, 0),
        (2, 4),
        (3, 3),
        (10, 3),
    ] {
        let mut damaged = m.clone();
        let mut h = words(&damaged, 3);
        h[i] = bad;
        damaged.insert(3, cell(&h, true));
        q.check(&mut damaged, "rollback", &[4, 3, 3, 0], &[3, 3, 0]);
        if i == 0 {
            q.check(&mut damaged, "rollback", &[4, 3, 3, 1], &[0, 1, 2]);
        }
    }
    let mut bad = m.clone();
    bad.insert(1, cell(&[1, 2, 2, 9], true));
    q.check(&mut bad, "union", &[4, 3, 3, 0, 3], &[3, 3, 0]);
    q.check(&mut bad, "same", &[4, 0, 3], &[3, 0]);
    q.check(&mut bad, "rollback", &[4, 3, 3, 0], &[3, 3, 0]);
    bad.insert(1, cell(&[1, 0, 2, 3], true));
    let walk = q.check(&mut bad, "find", &[4, 0], &[3, 0]);
    assert_eq!(
        walk.trace()
            .iter()
            .filter(|e| matches!(e.effect, Effect::Load(..)))
            .count(),
        4
    );
    bad.insert(1, cell(&[0, 1, 2, 3], true));
    bad.insert(2, cell(&[3, 2, 0, u64::MAX], true));
    q.check(&mut bad, "union", &[4, 3, 1, 0, 1], &[3, 1, 0]);
    q.check(&mut bad, "component_size", &[4, 2], &[3, 0]);
    q.check(&mut bad, "find", &[4, 3], &[3, 0]);

    q.check(&mut m, "rollback", &[4, 3, 3, 1], &[0, 1, 2]);
    q.observe(&mut m, &[1, 1, 2, 3]);
    q.check(&mut m, "union", &[4, 3, 1, 3, 0], &[0, 2, 1]);
    q.check(&mut m, "rollback", &[4, 3, 2, 2], &[0, 2, 0]);
    q.observe(&mut m, &[1, 1, 2, 1]);
    q.check(&mut m, "union", &[4, 3, 2, 2, 1], &[0, 3, 1]);
    q.check(&mut m, "rollback", &[4, 3, 3, 0], &[0, 0, 3]);
    q.observe(&mut m, &[0, 1, 2, 3]);
    for decl in &module.decls {
        let Decl::Function(f) = decl else { panic!() };
        for b in &f.blocks {
            if matches!(b.term, Term::If(..)) {
                for side in [true, false] {
                    assert!(
                        q.0.contains(&(f.name.clone(), b.site.clone(), side)),
                        "missing {} {} {side}",
                        f.name,
                        b.site
                    );
                }
            }
        }
    }
    println!("{} observed conditional outcomes", q.0.len());
}

#[test]
fn unused_history_faults_until_fully_written() {
    let mut m = blank(3, 2);
    let mut q = Suite::default();
    q.check(&mut m, "init", &[3], &[0]);
    q.check(&mut m, "union", &[3, 2, 0, 0, 1], &[0, 1, 1]);
    let mut fault = call(&m, "rollback", &[3, 2, 2, 0]);
    assert_eq!(
        fault.run_isolated(1000).unwrap_err().0,
        "memory.uninitialized"
    );
    assert!(
        !fault
            .trace()
            .iter()
            .any(|e| matches!(e.effect, Effect::Store(..)))
    );
    q.check(&mut m, "union", &[3, 2, 1, 1, 2], &[0, 2, 1]);
    q.check(&mut m, "rollback", &[3, 2, 2, 0], &[0, 0, 2]);
}
