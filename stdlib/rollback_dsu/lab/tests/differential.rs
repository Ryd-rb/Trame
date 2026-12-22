//! Compare completed transitions and the exact boundary of a rejected step.
#![forbid(unsafe_code)]
use subject::{contracts, source};
use trame_native_bootstrap::{Fault, Machine, Observed, Region, Site, rollback_dsu as d};
use trame_systems_ir_provisional::{
    Module,
    machine::{Allocation, Data, Effect, Effects, Machine as Interpreter, Pointer, Range},
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Normal,
    Uninit,
    Misaligned,
    DenyRead,
    ShortWrite,
    Limit(u64),
}
use Mode::*;

struct Run {
    result: Result<Vec<u64>, Fault>,
    ticks: u64,
    trace: Vec<Site>,
    failed: Option<Site>,
    memory: Vec<Vec<u8>>,
}

fn native<const TRACE: bool>(
    name: &str,
    a: &[u64],
    mut mem: Vec<Vec<u8>>,
    mode: Mode,
    limit: u64,
) -> Run {
    let mut marks: Vec<_> = mem.iter().map(|b| vec![false; b.len()]).collect();
    let mut regions: Vec<_> = mem
        .iter_mut()
        .zip(&mut marks)
        .enumerate()
        .map(|(i, (bytes, flags))| {
            let len = bytes.len();
            let region = if name == "init" || (i == 0 && mode == Uninit) {
                Region::uninitialized(bytes, flags, 8).unwrap()
            } else {
                Region::owned(bytes, if i == 0 && mode == Misaligned { 1 } else { 8 }).unwrap()
            };
            let read =
                if name == "init" || (i == 0 && mode == DenyRead) || (i == 2 && name == "union") {
                    0
                } else {
                    len
                };
            let write = match name {
                "init" if i == 1 && mode == ShortWrite => 0,
                "init" | "union" => len,
                "rollback" if i != 2 => len,
                _ => 0,
            };
            region.restrict(0..read, 0..write).unwrap()
        })
        .collect();
    let mut g = Machine::<TRACE>::new(&mut regions, limit).unwrap();
    let (p, s, h) = (g.base(0).unwrap(), g.base(1).unwrap(), g.base(2).unwrap());
    let pair = |(st, x): (u16, u64)| vec![st as u64, x];
    let triple = |(st, x, y): (u16, u64, u64)| vec![st as u64, x, y];
    let result = match name {
        "init" => d::v_init(&mut g, p, s, a[0]).map(|(st,)| vec![st as u64]),
        "find" => d::v_find(&mut g, p, s, a[0], a[1]).map(pair),
        "component_size" => d::v_component_size(&mut g, p, s, a[0], a[1]).map(pair),
        "same" => d::v_same(&mut g, p, s, a[0], a[1], a[2]).map(pair),
        "snapshot" => d::v_snapshot(&mut g, a[0]).map(pair),
        "union" => d::v_union(&mut g, p, s, h, a[0], a[1], a[2], a[3], a[4]).map(triple),
        "rollback" => d::v_rollback(&mut g, p, s, h, a[0], a[1], a[2], a[3]).map(triple),
        _ => panic!(),
    };
    Run {
        result,
        ticks: g.ticks(),
        trace: g.trace().to_vec(),
        failed: g.failed_site(),
        memory: mem,
    }
}

fn compare(name: &str, a: &[u64], data: [&[u64]; 3], mode: Mode, answer: &[u64]) {
    let mem: Vec<Vec<u8>> = data
        .iter()
        .map(|w| w.iter().flat_map(|x| x.to_le_bytes()).collect())
        .collect();
    let ptrs = match name {
        "snapshot" => 0,
        "rollback" | "union" => 3,
        _ => 2,
    };
    let args = (1..=ptrs)
        .map(|id| {
            Data::Ptr(Pointer {
                allocation: id,
                offset: 0,
            })
        })
        .chain(a.iter().map(|&x| Data::integer("u64", x).unwrap()))
        .collect();
    let mut grants = Effects {
        reads: vec![],
        writes: vec![],
    };
    let allocations = mem
        .iter()
        .enumerate()
        .map(|(i, b)| {
            let id = i as u64 + 1;
            let range = Range {
                allocation: id,
                start: 0,
                end: b.len() as u64,
            };
            if name != "init" && !(i == 0 && mode == DenyRead) && !(i == 2 && name == "union") {
                grants.reads.push(range.clone());
            }
            if (name == "init" && !(i == 1 && mode == ShortWrite))
                || name == "union"
                || (name == "rollback" && i < 2)
            {
                grants.writes.push(range);
            }
            (
                id,
                Allocation::owned(
                    b.clone(),
                    name != "init" && !(mode == Uninit && i == 0),
                    if mode == Misaligned && i == 0 { 1 } else { 8 },
                    0,
                )
                .unwrap(),
            )
        })
        .collect();
    let mut module = Module::decode(source("rollback_dsu")).unwrap();
    module.entry = name.into();
    let mut m = Interpreter::new(
        module,
        &contracts("rollback_dsu"),
        args,
        allocations,
        grants,
    )
    .unwrap();
    let limit = if let Limit(n) = mode { n } else { 20_000 };
    let src = m.run_isolated(limit);
    let r = native::<true>(name, a, mem.clone(), mode, limit);
    let plain = native::<false>(name, a, mem.clone(), mode, limit);
    assert_eq!(r.result, plain.result);
    assert_eq!(r.ticks, plain.ticks);
    assert_eq!(r.memory, plain.memory);
    assert!(plain.trace.is_empty());
    assert_eq!(plain.failed, None);
    let (error, fault, extra) = match mode {
        Normal => ("", None, None),
        Limit(_) => ("unresolved.step-budget", Some(Fault::Limit), None),
        Uninit => (
            "memory.uninitialized",
            Some(Fault::Uninitialized),
            Some(("read", "fetch")),
        ),
        DenyRead => (
            "contract.effect",
            Some(Fault::Access),
            Some(("read", "fetch")),
        ),
        Misaligned => (
            "memory.alignment",
            Some(Fault::Alignment),
            Some(("read", "fetch")),
        ),
        ShortWrite => (
            "contract.effect",
            Some(Fault::Access),
            Some(("write", "put")),
        ),
    };
    if let Some(f) = fault {
        assert_eq!(src.unwrap_err().0, error);
        assert_eq!(r.result, Err(f));
    } else {
        src.unwrap();
        let actual: Vec<_> = m
            .result(0)
            .unwrap()
            .iter()
            .map(|v| match v {
                Data::Int(_, n) => u64::try_from(n).unwrap(),
                _ => panic!(),
            })
            .collect();
        assert_eq!(actual, answer);
        assert_eq!(r.result.unwrap(), actual);
        if answer[0] != 0 {
            assert_eq!(r.memory, mem);
        }
    }
    assert_eq!(r.ticks, m.tick());
    assert_eq!(r.trace.len(), m.trace().len());
    if let Some((function, site)) = extra {
        assert_eq!(
            r.failed,
            Some(Site {
                function,
                site,
                observed: Observed::Step
            })
        );
    } else {
        assert_eq!(r.failed, None);
    }
    for (a, b) in r.trace.iter().zip(m.trace()) {
        assert_eq!((a.function, a.site), (b.function.as_str(), b.site.as_str()));
        let word = |v: &[u8]| u64::from_le_bytes(v.try_into().unwrap()) as u128;
        let obs = match &b.effect {
            Effect::Load(p, v) => {
                Observed::Load(p.allocation as usize - 1, p.offset, v.len(), word(v))
            }
            Effect::Store(p, v) => {
                Observed::Store(p.allocation as usize - 1, p.offset, v.len(), word(v))
            }
            Effect::Branch(choice) => Observed::Branch(*choice),
            Effect::None | Effect::Call(_) | Effect::Return(_) | Effect::Exit(_) => Observed::Step,
            _ => panic!(),
        };
        assert_eq!(a.observed, obs);
    }
    for (i, b) in r.memory.iter().enumerate() {
        assert_eq!(m.allocation(i as u64 + 1).unwrap().bytes(), b);
    }
}

#[test]
fn exact_sites_memory_choices_and_outputs() {
    let empty: [&[u64]; 3] = [&[0, 1, 2, 3], &[1; 4], &[99; 12]];
    let full: [&[u64]; 3] = [
        &[0, 0, 0, 2],
        &[4, 1, 2, 1],
        &[1, 0, 1, 1, 3, 2, 1, 3, 2, 0, 2, 2],
    ];
    compare("init", &[4], empty, Normal, &[0]);
    compare("init", &[0], empty, Normal, &[0]);
    compare("init", &[u64::MAX], empty, Normal, &[3]);
    compare("find", &[4, 3], full, Normal, &[0, 0]);
    compare("component_size", &[4, 3], full, Normal, &[0, 4]);
    compare("same", &[4, 1, 3], full, Normal, &[0, 1]);
    compare("same", &[4, 3, 4], full, Normal, &[1, 0]);
    compare("snapshot", &[3], full, Normal, &[0, 3]);
    compare("snapshot", &[u64::MAX], full, Normal, &[3, 0]);
    compare("union", &[4, 3, 0, 2, 0], empty, Normal, &[0, 1, 1]);
    compare("union", &[4, 0, 0, 0, 1], empty, Normal, &[2, 0, 0]);
    compare("union", &[4, 3, 3, 3, 1], full, Normal, &[0, 3, 0]);
    compare("union", &[4, 2, 3, 3, 1], full, Normal, &[3, 3, 0]);
    compare("union", &[4, 3, 3, 3, 4], full, Normal, &[1, 3, 0]);
    compare(
        "union",
        &[4, 3, 0, 0, 1],
        [empty[0], &[3, 2, 1, 1], empty[2]],
        Normal,
        &[3, 0, 0],
    );
    compare(
        "find",
        &[4, 3],
        [&[0, 1, 3, 2], full[1], full[2]],
        Normal,
        &[3, 0],
    );
    compare("rollback", &[4, 3, 3, 0], full, Normal, &[0, 0, 3]);
    compare("rollback", &[4, 3, 3, 4], full, Normal, &[1, 3, 0]);
    compare("rollback", &[4, 3, 3, 3], full, Normal, &[0, 3, 0]);
    let mut corrupt = full[2].to_vec();
    corrupt[1] = u64::MAX;
    compare(
        "rollback",
        &[4, 3, 3, 0],
        [full[0], full[1], &corrupt],
        Normal,
        &[3, 3, 0],
    );
}

#[test]
fn evaluator_limits_and_private_fault_state() {
    let mem: [&[u64]; 3] = [&[9; 2], &[9; 2], &[9; 4]];
    for mode in [Uninit, DenyRead, Misaligned] {
        compare("find", &[2, 0], mem, mode, &[]);
    }
    for mode in [ShortWrite, Limit(0), Limit(11), Limit(16)] {
        compare("init", &[2], mem, mode, &[]);
    }
}
