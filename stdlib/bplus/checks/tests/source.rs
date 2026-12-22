use std::collections::BTreeMap;
use trame_bplus_checks::{contracts, source};
use trame_systems_ir_provisional::{
    Module,
    machine::{Allocation, Data, Effects, Machine, Pointer, Range},
};

fn ptr(id: u64, offset: u64) -> Data {
    Data::Ptr(Pointer {
        allocation: id,
        offset,
    })
}
fn num(n: u64) -> Data {
    Data::integer("u64", n).unwrap()
}
fn run(
    name: &str,
    args: Vec<Data>,
    mem: Vec<Allocation>,
    read: &[u64],
    write: &[u64],
) -> Result<Machine, String> {
    let mut m = Module::decode(source("bplus")).unwrap();
    m.entry = name.into();
    let ranges = |ids: &[u64]| {
        ids.iter()
            .map(|&id| Range {
                allocation: id,
                start: 8,
                end: mem[id as usize - 1].bytes().len() as u64 - 8,
            })
            .collect()
    };
    let effects = Effects {
        reads: ranges(read),
        writes: ranges(write),
    };
    let alloc: BTreeMap<_, _> = (1..).zip(mem).collect();
    let mut vm = Machine::new(m, &contracts("bplus"), args, alloc, effects).map_err(|e| e.0)?;
    vm.run_isolated(100_000).map_err(|e| e.0)?;
    for id in 1.. {
        let Some(a) = vm.allocation(id) else { break };
        let b = a.bytes();
        assert_eq!(&b[..8], &[0xa5; 8]);
        assert_eq!(&b[b.len() - 8..], &[0xa5; 8]);
    }
    Ok(vm)
}
fn result(vm: &Machine) -> Vec<u64> {
    vm.result(0)
        .unwrap()
        .iter()
        .map(|x| match x {
            Data::Int(_, n) => u64::try_from(n).unwrap(),
            _ => panic!(),
        })
        .collect()
}
fn blank(words: usize) -> Allocation {
    Allocation::owned(vec![0xa5; words * 8 + 16], false, 8, 0).unwrap()
}
fn words(a: &Allocation) -> Vec<u64> {
    let b = a.bytes();
    b[8..b.len() - 8]
        .as_chunks::<8>()
        .0
        .iter()
        .map(|w| u64::from_le_bytes(*w))
        .collect()
}
#[test]
fn exact_module_and_returned_grants() {
    let bytes = source("bplus");
    assert_eq!(bytes, include_bytes!("../../bplus.trame"));
    let m = Module::decode(bytes).unwrap();
    assert_eq!((m.name.as_str(), m.entry.as_str()), ("bplus", "put"));
    let sig = contracts("bplus");
    m.validate(&sig).unwrap();
    assert_eq!(sig.len(), m.decls.len());
    let p = ptr(1, 8);
    let initial = run("init", vec![p.clone(), num(3)], vec![blank(196)], &[], &[1]).unwrap();
    assert_eq!(result(&initial), [0]);
    let mut tree = initial.allocation(1).unwrap().clone();
    let mut model = BTreeMap::new();
    for k in (0..15).rev().chain([u64::MAX, 8]) {
        let old = model.insert(k, !k);
        let vm = run(
            "put",
            vec![p.clone(), num(3), num(k), num(!k)],
            vec![tree],
            &[1],
            &[1],
        )
        .unwrap();
        assert_eq!(
            result(&vm),
            [0, u64::from(old.is_none()), old.unwrap_or_default()]
        );
        tree = vm.allocation(1).unwrap().clone();
    }
    for (name, k, expected) in [
        ("get", 0, vec![0, u64::MAX]),
        ("lower_bound", 15, vec![0, u64::MAX, 0]),
        ("get", 16, vec![1, 0]),
    ] {
        let vm = run(
            name,
            vec![p.clone(), num(3), num(k)],
            vec![tree.clone()],
            &[1],
            &[],
        )
        .unwrap();
        assert_eq!(result(&vm), expected);
        assert_eq!(vm.allocation(1).unwrap().bytes(), tree.bytes());
    }
    for cap in [0, 15, 16] {
        let vm = run(
            "range",
            vec![
                p.clone(),
                num(3),
                num(0),
                num(u64::MAX),
                ptr(2, 8),
                ptr(3, 8),
                num(cap),
            ],
            vec![tree.clone(), blank(17), blank(17)],
            &[1],
            if cap == 16 { &[2, 3] } else { &[] },
        )
        .unwrap();
        assert_eq!(vm.allocation(1).unwrap().bytes(), tree.bytes());
        let keys = words(vm.allocation(2).unwrap());
        let values = words(vm.allocation(3).unwrap());
        let sentinel = 0xa5a5a5a5a5a5a5a5;
        if cap == 16 {
            assert_eq!(result(&vm), [0, 16]);
            assert_eq!(keys[..16], model.keys().copied().collect::<Vec<_>>());
            assert_eq!(values[..16], model.values().copied().collect::<Vec<_>>());
            assert_eq!((keys[16], values[16]), (sentinel, sentinel));
        } else {
            assert_eq!(result(&vm), [2, 0]);
            assert_eq!(keys, [sentinel; 17]);
            assert_eq!(values, keys);
        }
    }
    let removed = run("remove", vec![p, num(3), num(8)], vec![tree], &[1], &[1]).unwrap();
    assert_eq!(result(&removed), [0, !8]);
    assert_eq!(&words(removed.allocation(1).unwrap())[..4], &[1, 3, 1, 15]);
}
#[test]
fn guards_are_faults_not_statuses() {
    let p = ptr(1, 8);
    let get = |q| vec![q, num(0), num(0)];
    let ready = || Allocation::owned(vec![0; 48], true, 8, 0).unwrap();
    assert_eq!(
        run("get", get(p.clone()), vec![blank(4)], &[1], &[])
            .err()
            .unwrap(),
        "memory.uninitialized"
    );
    assert_eq!(
        run("get", get(p.clone()), vec![ready()], &[], &[])
            .err()
            .unwrap(),
        "contract.effect"
    );
    assert_eq!(
        run("init", vec![p.clone(), num(0)], vec![blank(4)], &[1], &[])
            .err()
            .unwrap(),
        "contract.effect"
    );
    assert_eq!(
        run("get", get(ptr(1, 9)), vec![ready()], &[1], &[])
            .err()
            .unwrap(),
        "memory.alignment"
    );
    assert_eq!(
        run("get", get(ptr(1, 48)), vec![ready()], &[1], &[])
            .err()
            .unwrap(),
        "memory.bounds"
    );
    assert_eq!(
        run("get", get(ptr(1, 49)), vec![ready()], &[1], &[])
            .err()
            .unwrap(),
        "entry.pointer"
    );
    let wrong_owner = Allocation::owned(vec![0; 48], true, 8, 1).unwrap();
    assert_eq!(
        run("get", get(p.clone()), vec![wrong_owner], &[1], &[])
            .err()
            .unwrap(),
        "permission.initial-conservation"
    );
    let vm = run("init", vec![p, num(1 << 55)], vec![blank(0)], &[], &[]).unwrap();
    assert_eq!(result(&vm), [3]);
}
