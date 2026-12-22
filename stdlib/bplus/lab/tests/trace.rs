use std::collections::{BTreeMap, BTreeSet};
use subject::{contracts, source};
use trame_native_bootstrap::{Fault, Machine, Observed, Region, Site, bplus};
use trame_systems_ir_provisional::{
    Module,
    ir::{Decl, Term},
    machine::{Allocation, Data, Effect, Effects, Machine as Source, Pointer, Range},
};

const MAX: u64 = u64::MAX;
const BUDGET: u64 = 200_000;
#[derive(Clone, Copy, Debug)]
enum Call {
    Init,
    Put(u64, u64),
    Get(u64),
    Remove(u64),
    Lower(u64),
    RangeOf(u64, u64, u64),
}
use Call::*;
fn arg(id: u64) -> Data {
    Data::Ptr(Pointer {
        allocation: id,
        offset: 0,
    })
}
fn num(n: u64) -> Data {
    Data::integer("u64", n).unwrap()
}
impl Call {
    fn source(self, c: u64) -> (&'static str, Vec<Data>) {
        let mut args = vec![arg(1), num(c)];
        let (name, rest) = match self {
            Init => ("init", vec![]),
            Put(k, v) => ("put", vec![num(k), num(v)]),
            Get(k) => ("get", vec![num(k)]),
            Remove(k) => ("remove", vec![num(k)]),
            Lower(k) => ("lower_bound", vec![num(k)]),
            RangeOf(l, h, n) => ("range", vec![num(l), num(h), arg(2), arg(3), num(n)]),
        };
        args.extend(rest);
        (name, args)
    }
    fn run<const TRACE: bool>(
        self,
        c: u64,
        m: &mut Machine<'_, '_, TRACE>,
    ) -> Result<Vec<u64>, Fault> {
        let p = m.base(0)?;
        Ok(match self {
            Init => vec![bplus::v_init(m, p, c)?.0.into()],
            Put(k, v) => {
                let (s, i, old) = bplus::v_put(m, p, c, k, v)?;
                vec![s.into(), i, old]
            }
            Get(k) => {
                let (s, v) = bplus::v_get(m, p, c, k)?;
                vec![s.into(), v]
            }
            Remove(k) => {
                let (s, v) = bplus::v_remove(m, p, c, k)?;
                vec![s.into(), v]
            }
            Lower(k) => {
                let (s, k, v) = bplus::v_lower_bound(m, p, c, k)?;
                vec![s.into(), k, v]
            }
            RangeOf(l, h, n) => {
                let a = m.base(1)?;
                let b = m.base(2)?;
                let (s, count) = bplus::v_range(m, p, c, l, h, a, b, n)?;
                vec![s.into(), count]
            }
        })
    }
}
type Memory = [Vec<u8>; 3];
fn memory(c: u64) -> Memory {
    [
        vec![0x67; 32 + 512 * c as usize],
        vec![0x75; 160],
        vec![0x81; 160],
    ]
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Grant {
    Both,
    NoRead,
    NoWrite,
    Uninit,
}
use Grant::*;
fn compare(
    mem: &mut Memory,
    c: u64,
    op: Call,
    grant: Grant,
    expected: Result<&[u64], (&str, Fault)>,
) {
    let (entry, args) = op.source(c);
    let mut module = Module::decode(source("bplus")).unwrap();
    module.entry = entry.into();
    let mut alloc = BTreeMap::new();
    let mut rights = Effects {
        reads: vec![],
        writes: vec![],
    };
    for (i, b) in mem.iter().enumerate() {
        let id = i as u64 + 1;
        alloc.insert(
            id,
            Allocation::owned(b.clone(), grant != Uninit, 8, 0).unwrap(),
        );
        let range = Range {
            allocation: id,
            start: 0,
            end: b.len() as u64,
        };
        if grant != NoRead {
            rights.reads.push(range.clone());
        }
        if grant != NoWrite {
            rights.writes.push(range);
        }
    }
    let mut vm = Source::new(module, &contracts("bplus"), args, alloc, rights).unwrap();
    let answer = vm
        .run_isolated(BUDGET)
        .map(|()| {
            vm.result(0)
                .unwrap()
                .iter()
                .map(|d| match d {
                    Data::Int(_, v) => u64::try_from(v).unwrap(),
                    _ => panic!(),
                })
                .collect::<Vec<_>>()
        })
        .map_err(|e| e.0);
    assert_eq!(
        answer.as_deref().map_err(String::as_str),
        expected.map_err(|e| e.0),
        "{op:?}"
    );
    let target = expected.map(|v| v.to_vec()).map_err(|e| e.1);
    let mut plain = mem.clone();
    let mut marks = vec![false; mem[0].len()];
    let len = mem[0].len();
    let mut profile = vec![];
    let mut failed = None;
    macro_rules! invoke {
        ($buffers:expr,$trace:literal) => {{
            let [tree, keys, values] = $buffers;
            let storage = match grant {
                Both => Region::owned(tree, 8).unwrap(),
                NoRead => Region::owned(tree, 8)
                    .unwrap()
                    .restrict(0..0, 0..len)
                    .unwrap(),
                NoWrite => Region::input(tree, 8).unwrap(),
                Uninit => Region::uninitialized(tree, &mut marks, 8).unwrap(),
            };
            let mut r = [
                storage,
                Region::owned(keys, 8).unwrap(),
                Region::owned(values, 8).unwrap(),
            ];
            let mut m = Machine::<$trace>::new(&mut r, BUDGET).unwrap();
            assert_eq!(op.run(c, &mut m), target, "{op:?}");
            assert_eq!(m.ticks(), vm.tick());
            if $trace {
                profile.extend_from_slice(m.trace());
                failed = m.failed_site();
            } else {
                assert!(m.trace().is_empty());
                assert_eq!(m.failed_site(), None);
            }
        }};
    }
    invoke!(&mut *mem, true);
    invoke!(&mut plain, false);
    assert_eq!(plain, *mem);
    for (i, b) in mem.iter().enumerate() {
        assert_eq!(b, vm.allocation(i as u64 + 1).unwrap().bytes());
    }
    assert_eq!(profile.len(), vm.trace().len());
    for (a, e) in profile.iter().zip(vm.trace()) {
        assert_eq!((a.function, a.site), (e.function.as_str(), e.site.as_str()));
        let bits = |v: &[u8]| {
            let mut b = [0; 16];
            b[..v.len()].copy_from_slice(v);
            u128::from_le_bytes(b)
        };
        let obs = match &e.effect {
            Effect::Load(p, v) => {
                Observed::Load(p.allocation as usize - 1, p.offset, v.len(), bits(v))
            }
            Effect::Store(p, v) => {
                Observed::Store(p.allocation as usize - 1, p.offset, v.len(), bits(v))
            }
            Effect::Branch(b) => Observed::Branch(*b),
            Effect::None | Effect::Call(_) | Effect::Return(_) | Effect::Exit(_) => Observed::Step,
            _ => panic!(),
        };
        assert_eq!(a.observed, obs);
    }
    if target.is_err() {
        let site = failed.unwrap();
        assert_eq!(site.observed, Observed::Step);
        assert_eq!(site.site, "s1");
        assert_eq!(
            site.function,
            if matches!(op, Init) { "write" } else { "read" }
        );
    } else {
        assert_eq!(failed, None);
    }
}
#[test]
fn trace_matches() {
    let mut b = memory(3);
    compare(&mut b, 3, Init, NoRead, Ok(&[0]));
    compare(&mut b, 3, Get(5), NoWrite, Ok(&[1, 0]));
    compare(&mut b, 3, Put(0, MAX), Both, Ok(&[0, 1, 0]));
    {
        let mut r = [Region::owned(&mut b[0], 8).unwrap()];
        let mut m = Machine::<false>::new(&mut r, BUDGET).unwrap();
        for k in 1..15 {
            Put(k, !k).run(3, &mut m).unwrap();
        }
    }
    compare(&mut b, 3, Put(MAX, 0), Both, Ok(&[0, 1, 0]));
    compare(&mut b, 3, Put(MAX, MAX), Both, Ok(&[0, 0, 0]));
    compare(&mut b, 3, Lower(15), NoWrite, Ok(&[0, MAX, MAX]));
    compare(&mut b, 3, RangeOf(7, MAX, 8), NoWrite, Ok(&[2, 0]));
    compare(&mut b, 3, RangeOf(7, MAX, 9), Both, Ok(&[0, 9]));
    compare(&mut b, 3, Remove(31), NoWrite, Ok(&[1, 0]));
    compare(&mut b, 3, Remove(8), Both, Ok(&[0, !8]));
    compare(&mut b, MAX, Get(0), Uninit, Ok(&[3, 0]));
    compare(&mut memory(0), 0, Put(0, 0), NoWrite, Ok(&[3, 0, 0]));
    let mut one = memory(1);
    let mut r = [Region::owned(&mut one[0], 8).unwrap()];
    let mut m = Machine::<false>::new(&mut r, BUDGET).unwrap();
    Init.run(1, &mut m).unwrap();
    for k in 0..15 {
        Put(k, k).run(1, &mut m).unwrap();
    }
    compare(&mut one, 1, Put(15, 9), NoWrite, Ok(&[2, 0, 0]));
}
#[test]
fn faults_and_partial_writes() {
    for (grant, op, source, fault) in [
        (Uninit, Get(2), "memory.uninitialized", Fault::Uninitialized),
        (NoRead, Get(0), "contract.effect", Fault::Access),
        (NoWrite, Init, "contract.effect", Fault::Access),
    ] {
        compare(&mut memory(0), 0, op, grant, Err((source, fault)));
    }
    let mut short = memory(0);
    short[0].truncate(16);
    compare(
        &mut short,
        0,
        Init,
        Both,
        Err(("memory.bounds", Fault::Access)),
    );
    let mut bytes = [0; 64];
    let mut r = [Region::owned(&mut bytes, 8).unwrap()];
    let mut m = Machine::<true>::new(&mut r, 10_000).unwrap();
    let p = m.base(0).unwrap();
    assert_eq!(m.off(p, -1), Err(Fault::Position));
    assert_eq!(m.off(p, 65), Err(Fault::Position));
    assert_eq!(m.ticks(), 0);
    assert!(m.trace().is_empty());
    assert_eq!(m.failed_site(), None);
    let unaligned = m.off(p, 1).unwrap();
    assert_eq!(bplus::v_get(&mut m, unaligned, 0, 0), Err(Fault::Alignment));
    let prefix = [
        ("get", "s0", Observed::Step),
        ("header", "s0", Observed::Step),
        ("header", "s1", Observed::Branch(true)),
        ("header", "s2", Observed::Step),
        ("read", "s0", Observed::Step),
        ("slot", "s0", Observed::Step),
        ("slot", "s1", Observed::Step),
        ("slot", "s2", Observed::Step),
        ("slot", "s3", Observed::Step),
    ]
    .map(|(function, site, observed)| Site {
        function,
        site,
        observed,
    });
    assert_eq!(m.ticks(), 9);
    assert_eq!(m.trace(), prefix);
    assert_eq!(
        m.failed_site(),
        Some(Site {
            function: "read",
            site: "s1",
            observed: Observed::Step
        })
    );
    let end = m.off(p, 64).unwrap();
    assert_eq!(bplus::v_get(&mut m, end, 0, 0), Err(Fault::Access));
    assert_eq!(m.ticks(), 18);
    assert_eq!(m.trace(), [prefix, prefix].concat());
    assert_eq!(
        m.failed_site(),
        Some(Site {
            function: "read",
            site: "s1",
            observed: Observed::Step
        })
    );
}
#[test]
fn unused_bytes_and_recycling() {
    let mut b = memory(48);
    let mut marks = vec![false; b[0].len()];
    let mut r = [Region::uninitialized(&mut b[0], &mut marks, 8).unwrap()];
    let mut m = Machine::<false>::new(&mut r, 20_000_000).unwrap();
    let p = m.base(0).unwrap();
    bplus::v_init(&mut m, p, 48).unwrap();
    for rev in [false, true] {
        for i in 0..280 {
            let k = if rev { 279 - i } else { i };
            assert_eq!(bplus::v_put(&mut m, p, 48, k, k).unwrap(), (0, 1, 0));
        }
        for i in 0..280 {
            let k = if rev { i } else { 279 - i };
            assert_eq!(bplus::v_remove(&mut m, p, 48, k).unwrap(), (0, k));
        }
    }
    for j in 0..48 {
        assert!(
            marks[32 + 512 * j + 280..32 + 512 * (j + 1)]
                .iter()
                .all(|v| !*v)
        );
    }
}

#[test]
fn branch_outcomes_and_search_profile() {
    let module = Module::decode(source("bplus")).unwrap();
    let mut missing = BTreeSet::new();
    for d in &module.decls {
        if let Decl::Function(f) = d {
            for b in &f.blocks {
                if matches!(b.term, Term::If(..)) {
                    for choice in [false, true] {
                        missing.insert((f.name.as_str(), b.site.as_str(), choice));
                    }
                }
            }
        }
    }
    let count = missing.len();
    let mut profile = BTreeMap::<&str, usize>::new();
    for c in [0, 1, 2, 3, 44] {
        let mut b = memory(c);
        if c == 2 {
            // Both pages live would require an internal root with just one child.
            for (i, x) in [1u64, 0, 2, 8].into_iter().enumerate() {
                b[0][i * 8..i * 8 + 8].copy_from_slice(&x.to_le_bytes());
            }
        }
        let mut execute = |op: Call, cap: u64| {
            let [tree, keys, values] = &mut b;
            let mut r = [
                Region::owned(tree, 8).unwrap(),
                Region::owned(keys, 8).unwrap(),
                Region::owned(values, 8).unwrap(),
            ];
            let mut m = Machine::<true>::new(&mut r, BUDGET).unwrap();
            let ret = op.run(cap, &mut m).unwrap();
            for event in m.trace() {
                if let Observed::Branch(value) = event.observed {
                    missing.remove(&(event.function, event.site, value));
                }
                if c == 44 && matches!(op, Get(_)) && cap == c {
                    *profile.entry(event.function).or_default() += 1;
                }
            }
            ret
        };
        for op in [
            Init,
            Put(0, 0),
            Get(1),
            Remove(0),
            Lower(0),
            RangeOf(0, 1, 1),
        ] {
            assert_eq!(execute(op, MAX)[0], 3);
        }
        assert_eq!(execute(Get(1), c), [3, 0]);
        execute(Init, c);
        execute(Lower(0), c);
        execute(RangeOf(2, 1, 0), c);
        execute(RangeOf(0, 1, MAX), c);
        execute(RangeOf(0, 1, 0), c);
        execute(Remove(0), c);
        if c == 44 {
            // The middle child cannot borrow from its left sibling.
            for i in 0..25 {
                execute(Put(i, i), c);
            }
            assert_eq!(execute(Remove(8), c), [0, 8]);
            assert_eq!(execute(Remove(9), c), [0, 9]);
            execute(Init, c);
        }
        for rev in [false, true] {
            let n = if c == 44 { 280 } else { 18 };
            let key = |i| if rev { 2 * (n - i - 1) } else { 2 * i };
            for i in 0..n {
                execute(Put(key(i), i), c);
            }
            execute(Put(0, MAX), c);
            for k in [0, 1, 15, 16, MAX] {
                execute(Get(k), c);
                execute(Lower(k), c);
            }
            for op in [
                RangeOf(0, MAX, 0),
                RangeOf(0, 30, 16),
                RangeOf(0, 2, 2),
                RangeOf(15, 21, 5),
            ] {
                execute(op, c);
            }
            for i in 0..n {
                execute(Remove(key(i)), c);
            }
        }
    }
    println!("outcomes {count}, get site counts {profile:?}");
    assert!(missing.is_empty(), "{missing:?}");
}

#[test]
fn scalar_and_header_rejections_preserve_memory() {
    for fields in [
        [2, 0, 1, 1],
        [0, 2, 0, 0],
        [0, 1, 2, 0],
        [0, 0, 0, 0],
        [1, 1, 1, 1],
        [1, 0, 0, 0],
        [1, 0, 1, 0],
        [1, 0, 1, 16],
        [1, 0, 1, MAX],
        [1, 0, MAX, MAX],
    ] {
        let mut b = memory(1);
        for (i, x) in fields.into_iter().enumerate() {
            b[0][8 * i..8 * i + 8].copy_from_slice(&x.to_le_bytes());
        }
        let before = b.clone();
        let [tree, a, v] = &b;
        let mut r = [
            Region::input(tree, 8).unwrap(),
            Region::input(a, 8).unwrap(),
            Region::input(v, 8).unwrap(),
        ];
        let mut m = Machine::<true>::new(&mut r, BUDGET).unwrap();
        for op in [Put(0, MAX), Remove(0), Get(0), Lower(0), RangeOf(9, 1, 0)] {
            let res = op.run(1, &mut m).unwrap();
            assert_eq!(res[0], 3);
            assert!(res[1..].iter().all(|&x| x == 0));
        }
        assert_eq!(before, b);
    }
    let mut bytes = [0; 32];
    let mut r = [Region::owned(&mut bytes, 8)
        .unwrap()
        .restrict(0..0, 0..0)
        .unwrap()];
    let mut m = Machine::<true>::new(&mut r, BUDGET).unwrap();
    let p = m.base(0).unwrap();
    assert_eq!(bplus::v_init(&mut m, p, 1 << 55).unwrap().0, 3);
    assert_eq!(
        bplus::v_range(&mut m, p, 0, 0, 0, p, p, 1 << 61).unwrap(),
        (3, 0)
    );
    assert!(
        !m.trace()
            .iter()
            .any(|e| matches!(e.observed, Observed::Load(..) | Observed::Store(..)))
    );
}
