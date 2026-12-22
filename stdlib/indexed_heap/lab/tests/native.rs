#![forbid(unsafe_code)]
use subject::{contracts, source};
use trame_native_bootstrap::{Fault, Machine, Observed, Region, Site, indexed_heap as heap};
use trame_systems_ir_provisional::{
    Module,
    machine::{Allocation, Data, Effect, Effects, Machine as Oracle, Pointer, Range},
};

const MAX: u64 = u64::MAX;
const LIMIT: u64 = 100_000;
type Bytes = [Vec<u8>; 3];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Normal,
    NoRead,
    NoWrite,
    Uninit,
    Short,
    Misaligned,
}
use Mode::*;
#[derive(Clone, Copy, Debug)]
struct Call {
    op: &'static str,
    meta: [u64; 4],
    id: u64,
    key: u64,
    mode: Mode,
    fuel: u64,
}
impl Call {
    fn new(op: &'static str, meta: [u64; 4], id: u64, key: u64) -> Self {
        Self {
            op,
            meta,
            id,
            key,
            mode: Normal,
            fuel: LIMIT,
        }
    }
    fn grants(&self, j: usize) -> (bool, bool) {
        let read = match self.op {
            "init" => false,
            "peek" => j != 1,
            "contains" => j == 1,
            _ => true,
        };
        let write = match self.op {
            "init" => j == 1,
            "peek" | "contains" => false,
            "pop" | "remove" => j != 2,
            _ => true,
        };
        (read && self.mode != NoRead, write && self.mode != NoWrite)
    }
    fn align(&self, j: usize) -> usize {
        if self.mode == Misaligned && j == 1 {
            4
        } else {
            8
        }
    }
    fn oracle(self, b: &Bytes) -> (Oracle, Option<String>) {
        let mut module = Module::decode(source("indexed_heap")).unwrap();
        module.entry = self.op.into();
        let pointer = |allocation| {
            Data::Ptr(Pointer {
                allocation,
                offset: 0,
            })
        };
        let num = |n| Data::integer("u64", n).unwrap();
        let mut args = if self.op == "init" {
            vec![pointer(2), num(self.meta[1])]
        } else {
            let mut a = vec![pointer(1), pointer(2), pointer(3)];
            a.extend(self.meta.map(num));
            a
        };
        match self.op {
            "insert" | "decrease" => args.extend([num(self.id), num(self.key)]),
            "contains" | "remove" => args.push(num(self.id)),
            _ => {}
        }
        let mut effects = Effects::default();
        let allocations = b
            .iter()
            .enumerate()
            .map(|(j, bytes)| {
                let allocation = j as u64 + 1;
                let (r, w) = self.grants(j);
                let range = Range {
                    allocation,
                    start: 0,
                    end: bytes.len() as u64,
                };
                if r {
                    effects.reads.push(range.clone());
                }
                if w {
                    effects.writes.push(range);
                }
                let initialized = !(self.mode == Uninit && j == 1);
                (
                    allocation,
                    Allocation::owned(bytes.clone(), initialized, self.align(j) as u64, 0).unwrap(),
                )
            })
            .collect();
        let mut vm = Oracle::new(
            module,
            &contracts("indexed_heap"),
            args,
            allocations,
            effects,
        )
        .unwrap();
        let error = vm.run_isolated(self.fuel).err().map(|e| e.0);
        (vm, error)
    }

    fn native<const TRACE: bool>(
        self,
        b: &mut Bytes,
    ) -> (Result<Vec<u64>, Fault>, u64, Vec<Site>, Option<Site>) {
        let mut flags = vec![false; b[1].len()];
        let mut marks = Some(flags.as_mut_slice());
        let mut regions: Vec<_> = b
            .iter_mut()
            .enumerate()
            .map(|(j, bytes)| {
                let len = bytes.len();
                let (read, write) = self.grants(j);
                let region = if j == 1 && self.mode == Uninit {
                    Region::uninitialized(bytes, marks.take().unwrap(), 8)
                } else {
                    Region::owned(bytes, self.align(j))
                }
                .unwrap();
                region
                    .restrict(
                        0..if read { len } else { 0 },
                        0..if write { len } else { 0 },
                    )
                    .unwrap()
            })
            .collect();
        let mut vm = Machine::<TRACE>::new(&mut regions, self.fuel).unwrap();
        let [h, p, k] = [0, 1, 2].map(|j| vm.base(j).unwrap());
        let [c, m, n, d] = self.meta;
        let (id, x) = (self.id, self.key);
        let result =
            match self.op {
                "init" => heap::v_init(&mut vm, p, m).map(|(s,)| vec![s.into()]),
                "insert" => heap::v_insert(&mut vm, h, p, k, c, m, n, d, id, x)
                    .map(|(s, l)| vec![s.into(), l]),
                "decrease" => heap::v_decrease(&mut vm, h, p, k, c, m, n, d, id, x)
                    .map(|(s, l, y)| vec![s.into(), l, y]),
                "remove" => heap::v_remove(&mut vm, h, p, k, c, m, n, d, id)
                    .map(|(s, l, y)| vec![s.into(), l, y]),
                "contains" => heap::v_contains(&mut vm, h, p, k, c, m, n, d, id)
                    .map(|(s, v)| vec![s.into(), v]),
                "peek" => {
                    heap::v_peek(&mut vm, h, p, k, c, m, n, d).map(|(s, i, y)| vec![s.into(), i, y])
                }
                "pop" => heap::v_pop(&mut vm, h, p, k, c, m, n, d)
                    .map(|(s, l, i, y)| vec![s.into(), l, i, y]),
                _ => unreachable!(),
            };
        (result, vm.ticks(), vm.trace().to_vec(), vm.failed_site())
    }

    fn compare(self, b: &mut Bytes) -> (Result<Vec<u64>, Fault>, Vec<Site>) {
        let (oracle, error) = self.oracle(b);
        let mut fast = b.clone();
        let (actual, ticks, trace, failed) = self.native::<true>(b);
        let (untraced, count, none, untraced_failed) = self.native::<false>(&mut fast);
        assert!(none.is_empty());
        assert_eq!(untraced_failed, None);
        assert_eq!(fast, *b);
        assert_eq!(untraced, actual);
        assert_eq!(count, ticks);
        let expected = match error.as_deref() {
            None => Ok(oracle
                .result(0)
                .unwrap()
                .iter()
                .map(|x| match x {
                    Data::Int(_, n) => u64::try_from(n).unwrap(),
                    _ => panic!(),
                })
                .collect::<Vec<_>>()),
            Some("unresolved.step-budget") => Err(Fault::Limit),
            Some("contract.effect" | "memory.bounds") => Err(Fault::Access),
            Some("memory.uninitialized") => Err(Fault::Uninitialized),
            Some("memory.alignment") => Err(Fault::Alignment),
            Some(e) => panic!("unexpected evaluator fault {e}"),
        };
        assert_eq!(actual, expected, "{self:?}");
        let attempted = actual.is_err() && actual != Err(Fault::Limit);
        assert_eq!(ticks, oracle.tick());
        assert_eq!(trace.len() as u64, ticks);
        assert_eq!(failed.is_some(), attempted);
        if attempted {
            let site = failed.unwrap();
            assert_eq!(
                (site.function, site.site, site.observed),
                (
                    if self.mode == NoWrite {
                        "write"
                    } else {
                        "read"
                    },
                    "s1",
                    Observed::Step
                )
            );
        }
        assert_eq!(oracle.trace().len() as u64, oracle.tick());
        for (index, (a, e)) in trace.iter().zip(oracle.trace()).enumerate() {
            assert_eq!(e.tick, index as u64 + 1);
            assert_eq!(e.actor, 0);
            assert_eq!((a.function, a.site), (e.function.as_str(), e.site.as_str()));
            let bits = |v: &[u8]| u64::from_le_bytes(v.try_into().unwrap()) as u128;
            let effect = match &e.effect {
                Effect::Load(p, v) => {
                    Observed::Load(p.allocation as usize - 1, p.offset, v.len(), bits(v))
                }
                Effect::Store(p, v) => {
                    Observed::Store(p.allocation as usize - 1, p.offset, v.len(), bits(v))
                }
                Effect::Branch(choice) => Observed::Branch(*choice),
                Effect::None | Effect::Call(_) | Effect::Return(_) | Effect::Exit(_) => {
                    Observed::Step
                }
                e => panic!("unexpected effect {e:?}"),
            };
            assert_eq!(a.observed, effect, "{self:?} at {index}");
        }
        for (j, bytes) in b.iter().enumerate() {
            assert_eq!(bytes, oracle.allocation(j as u64 + 1).unwrap().bytes());
        }
        (actual, trace)
    }
}

#[test]
fn public_results_and_complete_observations() {
    for d in [2, 3, 4, 8, 16] {
        let mut b = [19, 23, 23].map(|n| vec![0xa5; n * 8]);
        let mut n = 0;
        let mut step = |op, id, key| {
            let (r, _) = Call::new(op, [19, 23, n, d], id, key).compare(&mut b);
            let r = r.unwrap();
            if matches!(op, "pop" | "insert" | "remove" | "decrease") {
                n = r[1];
            }
            r
        };
        assert_eq!(step("init", 0, 0), [0]);
        assert_eq!(step("peek", 0, 0), [1, 0, 0]);
        assert_eq!(step("pop", 0, 0), [1, 0, 0, 0]);
        assert_eq!(step("decrease", 22, 0), [1, 0, 0]);
        assert_eq!(step("remove", 22, 0), [1, 0, 0]);
        for id in (0..19).rev() {
            assert_eq!(step("insert", id, MAX), [0, 19 - id]);
        }
        assert_eq!(step("insert", 0, 0), [1, 19]);
        assert_eq!(step("insert", 19, 0), [2, 19]);
        assert_eq!(step("insert", 23, 0), [1, 19]);
        assert_eq!(step("contains", MAX, 0), [1, 0]);
        assert_eq!(step("contains", 18, 0), [0, 1]);
        assert_eq!(step("decrease", 18, 0), [0, 19, MAX]);
        assert_eq!(step("decrease", 18, 0), [0, 19, 0]);
        assert_eq!(step("decrease", 18, 1), [1, 19, 0]);
        assert_eq!(step("peek", 0, 0), [0, 18, 0]);
        assert_eq!(step("pop", 0, 0), [0, 18, 18, 0]);
        assert_eq!(step("contains", 18, 0), [1, 0]);
        assert_eq!(step("insert", 18, MAX), [0, 19]);
        assert_eq!(step("remove", 7, 0), [0, 18, MAX]);
        for id in (0..19).filter(|i| *i != 7) {
            let r = step("pop", 0, 0);
            assert_eq!(r[0], 0);
            assert_eq!(r[2..], [id, MAX]);
        }
    }
    for (op, meta, want) in [
        ("insert", [0, 0, 0, 2], vec![1, 0]),
        ("peek", [0, 0, 0, 16], vec![1, 0, 0]),
        ("pop", [0, 1, 1, 2], vec![3, 1, 0, 0]),
        ("decrease", [1, 0, 0, 3], vec![3, 0, 0]),
        ("remove", [1, 1, 1, 17], vec![3, 1, 0]),
        ("contains", [0, MAX, 0, 1], vec![3, 0]),
        ("init", [0, MAX, 0, 0], vec![3]),
    ] {
        let mut b = [8; 3].map(|size| vec![0; size]);
        assert_eq!(Call::new(op, meta, MAX, 0).compare(&mut b).0.unwrap(), want);
    }
}

#[test]
fn faults_and_partial_execution() {
    for (mode, want) in [
        (Uninit, Fault::Uninitialized),
        (NoRead, Fault::Access),
        (Short, Fault::Access),
        (Misaligned, Fault::Alignment),
        (NoWrite, Fault::Access),
    ] {
        let mut b = [8; 3].map(|size| vec![0; size]);
        if mode == Short {
            b[1].truncate(7);
        }
        let mut call = Call::new("insert", [1, 1, 0, 2], 0, 7);
        call.mode = mode;
        let (result, _) = call.compare(&mut b);
        assert_eq!(result, Err(want));
    }
    let mut b = [24; 3].map(|size| vec![0; size]);
    for i in 0..3 {
        Call::new("insert", [3, 3, i, 2], i, i)
            .compare(&mut b)
            .0
            .unwrap();
    }
    let mut pop = Call::new("pop", [3, 3, 3, 2], 0, 0);
    let mut complete = b.clone();
    let (answer, full) = pop.compare(&mut complete);
    assert_eq!(answer, Ok(vec![0, 2, 0, 0]));
    for budget in 0..=full.len() {
        pop.fuel = budget as u64;
        let mut partial = b.clone();
        let (result, trace) = pop.compare(&mut partial);
        assert_eq!(trace, full[..budget]);
        if budget == full.len() {
            assert_eq!(result, answer);
            assert_eq!(partial, complete);
        } else {
            assert_eq!(result, Err(Fault::Limit));
        }
    }
}

#[test]
fn fresh_storage_and_logical_profile() {
    // Count guest work by function. The trace is never enabled in timing batches.
    for d in [2, 3, 4, 8, 16] {
        let mut data = [259, 521, 521].map(|n| vec![0xa5; n * 8]);
        let mut marks = [259, 521, 521].map(|n| vec![false; n * 8]);
        {
            let mut r: Vec<_> = data
                .iter_mut()
                .zip(&mut marks)
                .map(|(b, m)| Region::uninitialized(b, m, 8).unwrap())
                .collect();
            let mut vm = Machine::<true>::new(&mut r, 1_000_000).unwrap();
            let [h, p, k] = [0, 1, 2].map(|j| vm.base(j).unwrap());
            assert_eq!(heap::v_init(&mut vm, p, 521).unwrap(), (0,));
            for i in 0..257 {
                assert_eq!(
                    heap::v_insert(&mut vm, h, p, k, 259, 521, i, d, 2 * i, 256 - i).unwrap(),
                    (0, i + 1)
                );
            }
            let start = vm.trace().len();
            for i in 0..257 {
                assert_eq!(
                    heap::v_pop(&mut vm, h, p, k, 259, 521, 257 - i, d).unwrap(),
                    (0, 256 - i, 2 * (256 - i), i)
                );
            }
            let trace = &vm.trace()[start..];
            let scans = trace.iter().filter(|e| e.function == "min_child").count();
            let loads = trace
                .iter()
                .filter(|e| matches!(e.observed, Observed::Load(..)))
                .count();
            let stores = trace
                .iter()
                .filter(|e| matches!(e.observed, Observed::Store(..)))
                .count();
            assert!(scans > 0 && loads > 0 && stores > 0);
            println!(
                "d={d} drain ticks={} min_child_direct={scans} loads={loads} stores={stores}",
                trace.len()
            );
            assert!(vm.bytes(1).unwrap().iter().all(|&b| b == 0));
        }
        let (words, tail) = marks[2].as_chunks::<8>();
        assert!(tail.is_empty());
        for (i, word) in words.iter().enumerate() {
            assert!(word.iter().all(|&b| b == (i <= 512 && i % 2 == 0)));
        }
        assert!(marks[0][257 * 8..].iter().all(|&b| !b));
    }
}
