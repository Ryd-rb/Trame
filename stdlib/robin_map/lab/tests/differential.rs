#![forbid(unsafe_code)]
use std::collections::BTreeMap;
use trame_native_bootstrap::{Fault, Machine, Observed, Region, Site, robin_map};
use trame_systems_ir_provisional::{
    Module,
    machine::{Allocation, Data, Effect, Effects, Machine as Source, Pointer, Range},
};

#[derive(Clone, Copy, Debug)]
enum Op {
    Clear,
    Put(u64, u64),
    Get(u64),
    Remove(u64),
}
use Op::*;

#[derive(Clone, Copy)]
struct Call {
    op: Op,
    c: u64,
    fuel: u64,
    offset: u64,
    fresh: bool,
    read: bool,
    write: bool,
}

impl Call {
    fn new(op: Op, c: u64) -> Self {
        Self {
            op,
            c,
            fuel: 20_000,
            offset: 8,
            fresh: false,
            read: !matches!(op, Clear),
            write: !matches!(op, Get(_)),
        }
    }

    fn source(self, bytes: &[u8]) -> (Source, Option<String>) {
        let mut module = Module::decode(subject::source("robin_map")).unwrap();
        let (name, args) = match self.op {
            Clear => ("clear", vec![self.c]),
            Put(k, v) => ("put", vec![self.c, k, v]),
            Get(k) => ("get", vec![self.c, k]),
            Remove(k) => ("remove", vec![self.c, k]),
        };
        module.entry = name.into();
        let mut values = vec![Data::Ptr(Pointer {
            allocation: 1,
            offset: self.offset,
        })];
        values.extend(args.into_iter().map(|x| Data::integer("u64", x).unwrap()));
        let alloc = Allocation::owned(bytes.to_vec(), !self.fresh, 8, 0).unwrap();
        let grant = |on| {
            if on {
                vec![Range {
                    allocation: 1,
                    start: 8,
                    end: bytes.len() as u64 - 8,
                }]
            } else {
                vec![]
            }
        };
        let effects = Effects {
            reads: grant(self.read),
            writes: grant(self.write),
        };
        let mut vm = Source::new(
            module,
            &subject::contracts("robin_map"),
            values,
            BTreeMap::from([(1, alloc)]),
            effects,
        )
        .unwrap();
        let fault = vm.run_isolated(self.fuel).err().map(|e| e.0);
        (vm, fault)
    }

    fn native<const TRACE: bool>(self, image: &[u8]) -> Execution {
        let mut bytes = image.to_vec();
        let mut marks = vec![true; bytes.len()];
        let grant = |on| if on { 8..image.len() - 8 } else { 0..0 };
        let region = if self.fresh {
            Region::uninitialized(&mut bytes, &mut marks, 8)
        } else if self.write {
            Region::owned(&mut bytes, 8)
        } else {
            Region::input(&bytes, 8)
        }
        .unwrap()
        .restrict(grant(self.read), grant(self.write))
        .unwrap();
        let mut regions = [region];
        let mut m = Machine::<TRACE>::new(&mut regions, self.fuel).unwrap();
        let p = m.off(m.base(0).unwrap(), self.offset.into()).unwrap();
        let c = self.c;
        let result = match self.op {
            Clear => robin_map::v_clear(&mut m, p, c).map(|(s,)| vec![u64::from(s)]),
            Put(k, v) => {
                robin_map::v_put(&mut m, p, c, k, v).map(|(s, b, old)| vec![s.into(), b, old])
            }
            Get(k) => robin_map::v_get(&mut m, p, c, k).map(|(s, v)| vec![s.into(), v]),
            Remove(k) => robin_map::v_remove(&mut m, p, c, k).map(|(s, v)| vec![s.into(), v]),
        };
        let ticks = m.ticks();
        let trace = m.trace().to_vec();
        let failed = m.failed_site();
        Execution {
            result,
            ticks,
            trace,
            failed,
            bytes,
            marks,
        }
    }
}

struct Execution {
    result: Result<Vec<u64>, Fault>,
    ticks: u64,
    trace: Vec<Site>,
    failed: Option<Site>,
    bytes: Vec<u8>,
    marks: Vec<bool>,
}

fn compare(
    call: Call,
    image: &mut Vec<u8>,
    expected: Option<(&str, Fault, &str, &str)>,
) -> [usize; 4] {
    let (src, error) = call.source(image);
    let logged = call.native::<true>(image);
    let fast = call.native::<false>(image);
    assert!(fast.trace.is_empty());
    assert_eq!(fast.failed, None);
    assert_eq!(fast.ticks, logged.ticks);
    assert_eq!(fast.result, logged.result);
    assert_eq!(fast.bytes, logged.bytes);
    assert_eq!(fast.marks, logged.marks);
    assert_eq!(logged.bytes, src.allocation(1).unwrap().bytes());
    assert_eq!(logged.bytes[..8], image[..8]);
    assert_eq!(logged.bytes[image.len() - 8..], image[image.len() - 8..]);
    if let Some((reason, fault, function, site)) = expected {
        assert_eq!(error.as_deref(), Some(reason));
        assert_eq!(logged.result, Err(fault));
        assert!(src.result(0).is_none());
        if fault != Fault::Limit {
            let attempted = logged.failed.unwrap();
            assert_eq!(
                (attempted.function, attempted.site, attempted.observed),
                (function, site, Observed::Step)
            );
        } else {
            assert_eq!(logged.failed, None);
        }
    } else {
        assert_eq!(error, None);
        assert_eq!(logged.failed, None);
        let result: Vec<u64> = src
            .result(0)
            .unwrap()
            .iter()
            .map(|x| match x {
                Data::Int(_, v) => v.try_into().unwrap(),
                _ => panic!("scalar output"),
            })
            .collect();
        assert_eq!(logged.result, Ok(result));
    }
    assert_eq!(logged.ticks, src.tick());
    assert_eq!(logged.trace.len(), src.trace().len());
    let mut marks = vec![!call.fresh; image.len()];
    let mut counts = [src.trace().len(), 0, 0, 0];
    for (i, (a, b)) in logged.trace.iter().zip(src.trace()).enumerate() {
        assert_eq!(
            (a.function, a.site),
            (b.function.as_str(), b.site.as_str()),
            "step {i}"
        );
        assert_eq!(b.actor, 0);
        let word = |v: &[u8]| u64::from_le_bytes(v.try_into().unwrap()) as u128;
        let observation = match &b.effect {
            Effect::Load(p, v) => {
                counts[1] += 1;
                Observed::Load(p.allocation as usize - 1, p.offset, v.len(), word(v))
            }
            Effect::Store(p, v) => {
                counts[2] += 1;
                marks[p.offset as usize..p.offset as usize + v.len()].fill(true);
                Observed::Store(p.allocation as usize - 1, p.offset, v.len(), word(v))
            }
            Effect::Branch(b) => {
                counts[3] += 1;
                Observed::Branch(*b)
            }
            Effect::None | Effect::Call(_) | Effect::Return(_) | Effect::Exit(_) => Observed::Step,
            _ => panic!("unsupported effect"),
        };
        assert_eq!(a.observed, observation, "step {i}");
    }
    assert_eq!(logged.marks, marks);
    if expected.is_none() {
        *image = logged.bytes
    }
    counts
}

#[test]
fn wrap_displacement_backward_shifts_and_full_ring() {
    for c in [0, 1, 2, 3, 7] {
        let mut image = vec![0xad; 16 + 32 * c as usize];
        let mut run = |op| compare(Call::new(op, c), &mut image, None);
        run(Clear);
        for k in [6, 0, 7, 1, 13, 20, 2, u64::MAX] {
            run(Put(k, !k));
        }
        for op in [
            Get(6),
            Get(99),
            Put(6, 0),
            Put(55, 0),
            Remove(13),
            Remove(13),
            Remove(6),
            Put(u64::MAX, 0),
            Get(u64::MAX),
            Clear,
        ] {
            run(op);
        }
        for j in 1..=c {
            run(Put(j * c - 1, j));
        }
        run(Put(1000, 1));
        if c > 0 {
            let miss = run(Get((c + 1) * c - 1));
            let shift = run(Remove(c - 1));
            if c == 7 {
                println!("ticks, loads, stores, branches at c=7: miss {miss:?}, delete {shift:?}");
                assert_eq!(miss[2], 0);
                assert_eq!(shift[2], 3 * 6 + 1);
            }
            run(Put(c - 1, 0));
        }
    }
}

#[test]
fn scalar_boundaries_and_partial_initialization() {
    let mut image = vec![0xad; 80];
    compare(
        Call {
            fresh: true,
            ..Call::new(Clear, 2)
        },
        &mut image,
        None,
    );
    for c in [0, u64::MAX / 32 + 1, u64::MAX] {
        for op in [Clear, Get(0), Remove(1), Put(2, 3)] {
            let stats = compare(
                Call {
                    read: false,
                    write: false,
                    ..Call::new(op, c)
                },
                &mut image,
                None,
            );
            assert_eq!(stats[1..3], [0, 0]);
        }
    }
    compare(Call::new(Get(0), u64::MAX / 32), &mut image, None);
    // Keep initialization tracking live from clear through the first empty reads.
    let mut marks = vec![true; 80];
    let mut regions = [Region::uninitialized(&mut image, &mut marks, 8)
        .unwrap()
        .restrict(8..72, 8..72)
        .unwrap()];
    let mut m = Machine::<false>::new(&mut regions, 1000).unwrap();
    let p = m.off(m.base(0).unwrap(), 8).unwrap();
    assert_eq!(robin_map::v_clear(&mut m, p, 2), Ok((0,)));
    assert_eq!(robin_map::v_put(&mut m, p, 2, 1, 0), Ok((0, 1, 0)));
    assert_eq!(robin_map::v_get(&mut m, p, 2, 3), Ok((1, 0)));
    assert_eq!(robin_map::v_remove(&mut m, p, 2, 1), Ok((0, 0)));
    assert!(marks[16..40].iter().all(|b| !*b));
}

#[test]
fn access_failures_and_exact_fuel_prefixes() {
    let mut image = vec![0; 112];
    let get = Call::new(Get(0), 3);
    for (call, reason, fault, function, site) in [
        (
            Call { fresh: true, ..get },
            "memory.uninitialized",
            Fault::Uninitialized,
            "seek",
            "state",
        ),
        (
            Call { offset: 9, ..get },
            "memory.alignment",
            Fault::Alignment,
            "seek",
            "state",
        ),
        (
            Call { read: false, ..get },
            "contract.effect",
            Fault::Access,
            "seek",
            "state",
        ),
        (
            Call {
                write: false,
                ..Call::new(Clear, 3)
            },
            "contract.effect",
            Fault::Access,
            "clear",
            "reset",
        ),
        (
            Call {
                write: false,
                ..Call::new(Put(0, 0), 3)
            },
            "contract.effect",
            Fault::Access,
            "payload",
            "key",
        ),
    ] {
        compare(call, &mut image, Some((reason, fault, function, site)));
    }
    for k in [2, 0] {
        compare(Call::new(Put(k, k), 3), &mut image, None);
    }
    let put = Call::new(Put(5, 55), 3);
    let full = put.native::<true>(&image);
    let first = full
        .trace
        .iter()
        .position(|s| matches!(s.observed, Observed::Store(..)))
        .unwrap() as u64;
    for fuel in [0, 1, first, first + 1, full.ticks - 1] {
        compare(
            Call { fuel, ..put },
            &mut image,
            Some(("unresolved.step-budget", Fault::Limit, "", "")),
        );
    }
    compare(
        Call {
            fuel: full.ticks,
            ..put
        },
        &mut image,
        None,
    );
    compare(
        Call {
            write: false,
            ..Call::new(Remove(2), 3)
        },
        &mut image,
        Some(("contract.effect", Fault::Access, "payload", "key")),
    );
}
