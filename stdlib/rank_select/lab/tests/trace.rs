//! Compare completed steps and diagnose the separate uncompleted access.
use std::collections::{BTreeMap, BTreeSet};
use subject::{Buffer, LIMIT, prepare, result};
use trame_native_bootstrap::{Fault, Machine, Observed, Region, Site, rank_select as rs};
use trame_systems_ir_provisional::{
    Module,
    ir::{Decl, Term},
    machine::Effect,
};
#[path = "../../checks/tests/support/mod.rs"]
mod support;
use support::Example;

#[derive(Debug, PartialEq)]
struct Run {
    answer: Result<(u16, u64), Fault>,
    ticks: u64,
    trace: Vec<Site>,
    failed: Option<Site>,
    memory: [Vec<u8>; 2],
}
fn region<'a>(b: &'a mut Buffer, marks: &'a mut [bool]) -> Region<'a> {
    let a = b.alignment as usize;
    let r = if b.initialized {
        Region::owned(&mut b.bytes, a)
    } else {
        Region::uninitialized(&mut b.bytes, marks, a)
    }
    .unwrap();
    r.restrict(b.read.clone(), b.write.clone()).unwrap()
}
fn native<const TRACE: bool>(entry: &str, argv: &[u64], buffers: &[Buffer; 2]) -> Run {
    let [mut p, mut q] = buffers.clone();
    let mut pm = vec![true; p.bytes.len()];
    let mut qm = vec![true; q.bytes.len()];
    let mut regions = [region(&mut p, &mut pm), region(&mut q, &mut qm)];
    let mut m = Machine::<TRACE>::new(&mut regions, LIMIT).unwrap();
    let base = |i: usize| m.off(m.base(i).unwrap(), buffers[i].offset.into()).unwrap();
    let (a, b) = (base(0), base(1));
    let (n, c) = (argv[0], argv[1]);
    let answer = match entry {
        "build" => rs::v_build(&mut m, a, b, n, c),
        "rank1" => rs::v_rank1(&mut m, a, b, n, c, argv[2]),
        "rank0" => rs::v_rank0(&mut m, a, b, n, c, argv[2]),
        "select1" => rs::v_select1(&mut m, a, b, n, c, argv[2]),
        "select0" => rs::v_select0(&mut m, a, b, n, c, argv[2]),
        _ => panic!(),
    };
    Run {
        answer,
        ticks: m.ticks(),
        trace: m.trace().to_vec(),
        failed: m.failed_site(),
        memory: [m.bytes(0).unwrap().to_vec(), m.bytes(1).unwrap().to_vec()],
    }
}

fn compare(
    entry: &str,
    args: &[u64],
    buffers: &[Buffer; 2],
    expected: Result<(u16, u64), Fault>,
) -> Vec<Site> {
    let mut oracle = prepare(entry, args, buffers).unwrap();
    let status = oracle.run_isolated(LIMIT);
    let mut traced = native::<true>(entry, args, buffers);
    let trace = std::mem::take(&mut traced.trace);
    let failed_site = traced.failed.take();
    assert_eq!(traced, native::<false>(entry, args, buffers));
    assert_eq!(traced.answer, expected, "{entry} {args:?}");
    assert_eq!(traced.ticks, trace.len() as u64);
    match status {
        Ok(()) => {
            assert_eq!(Ok(result(&oracle)), expected);
            assert_eq!(failed_site, None);
        }
        Err(e) => {
            let (fault, site) = match e.0.as_str() {
                "memory.uninitialized" => (Fault::Uninitialized, ("read", "fetch")),
                "memory.alignment" => (Fault::Alignment, ("read", "fetch")),
                "contract.effect" => (
                    Fault::Access,
                    if entry == "build" {
                        ("write", "save")
                    } else {
                        ("read", "fetch")
                    },
                ),
                _ => panic!("{e}"),
            };
            assert_eq!(Err(fault), expected);
            let failed = failed_site.unwrap();
            assert_eq!((failed.function, failed.site), site);
            assert_eq!(failed.observed, Observed::Step);
        }
    }
    assert_eq!(traced.ticks, oracle.tick());
    assert_eq!(trace.len(), oracle.trace().len());
    assert_eq!(oracle.tick() as usize, oracle.trace().len());
    for (i, e) in oracle.trace().iter().enumerate() {
        let a = trace[i];
        assert_eq!(e.tick, i as u64 + 1);
        assert_eq!((a.function, a.site), (e.function.as_str(), e.site.as_str()));
        let word = |v: &[u8]| u64::from_le_bytes(v.try_into().unwrap()) as u128;
        let obs = match &e.effect {
            Effect::Branch(choice) => Observed::Branch(*choice),
            Effect::Load(p, v) => {
                Observed::Load(p.allocation as usize - 1, p.offset, v.len(), word(v))
            }
            Effect::Store(p, v) => {
                Observed::Store(p.allocation as usize - 1, p.offset, v.len(), word(v))
            }
            Effect::None | Effect::Call(_) | Effect::Return(_) | Effect::Exit(_) => Observed::Step,
            _ => panic!(),
        };
        assert_eq!(a.observed, obs, "step {i}");
    }
    for (i, b) in buffers.iter().enumerate() {
        assert_eq!(
            traced.memory[i],
            oracle.allocation(i as u64 + 1).unwrap().bytes()
        );
        if i == 0 || entry != "build" || !matches!(expected, Ok((0, _))) {
            assert_eq!(traced.memory[i], b.bytes);
        }
    }
    trace
}

#[test]
fn site_replay_and_branch_coverage() {
    let module = Module::decode(subject::source("rank_select")).unwrap();
    let mut missing = BTreeSet::new();
    for d in &module.decls {
        let Decl::Function(f) = d else { panic!() };
        for b in &f.blocks {
            if matches!(b.term, Term::If(..)) {
                for taken in [false, true] {
                    missing.insert((f.name.as_str(), b.site.as_str(), taken));
                }
            }
        }
    }
    let edges = missing.len();
    let mut profile = BTreeMap::new();
    let mut run = |name: &str, args: &[u64], buffers: &[Buffer; 2], answer| {
        let trace = compare(name, args, buffers, Ok(answer));
        let mut loads = 0;
        for e in trace {
            *profile.entry(e.function).or_insert(0usize) += 1;
            if let Observed::Branch(b) = e.observed {
                missing.remove(&(e.function, e.site, b));
            }
            if matches!(e.observed, Observed::Load(0, ..)) {
                loads += 1;
            }
        }
        if name.starts_with("rank") {
            assert!(loads <= 1);
        }
        if name.starts_with("select") {
            assert!(loads <= 8);
        }
    };
    for n in [0, 65, 1541] {
        let x = Example::new(
            &(0..n)
                .map(|i| i == 63 || (1024..1536).contains(&i) || i == 1540)
                .collect::<Vec<_>>(),
        );
        let c = x.directory.len() as u64;
        let p = Buffer::guarded(&x.words, false);
        let b = [
            p.clone(),
            Buffer::guarded(&vec![7; x.directory.len()], true),
        ];
        run("build", &[x.n, c], &b, (0, x.positions[1].len() as u64));
        run("build", &[x.n, c - 1], &b, (2, 0));
        let q = [p, Buffer::guarded(&x.directory, false)];
        for (symbol, (rank, sel)) in [("rank0", "select0"), ("rank1", "select1")]
            .into_iter()
            .enumerate()
        {
            let list = &x.positions[symbol];
            for pos in [0, 63, 64, 512, 1537, x.n, x.n + 1] {
                let ans = if pos > x.n {
                    (1, 0)
                } else {
                    (0, list.partition_point(|&v| v < pos) as u64)
                };
                run(rank, &[x.n, c, pos], &q, ans);
            }
            for k in [0, 1, 62, 63, 512, list.len().saturating_sub(1), list.len()] {
                run(
                    sel,
                    &[x.n, c, k as u64],
                    &q,
                    list.get(k).map_or((1, 0), |&v| (0, v)),
                );
            }
            run(sel, &[x.n, c - 1, 0], &q, (2, 0));
            run(rank, &[x.n, u64::MAX, 0], &q, (3, 0));
        }
    }
    assert!(missing.is_empty(), "{missing:?}");
    eprintln!("{edges} branch outcomes, completed logical steps by function {profile:?}");
}

#[test]
fn attempted_access_faults() {
    let p = Buffer::guarded(&[7], false);
    let q = Buffer::guarded(&[0; 3], true);
    let mut x = p.clone();
    x.initialized = false;
    compare("build", &[3, 3], &[x, q.clone()], Err(Fault::Uninitialized));
    let mut x = p.clone();
    x.offset = 1;
    x.read = 1..9;
    compare("build", &[3, 3], &[x, q.clone()], Err(Fault::Alignment));
    let mut y = q.clone();
    y.write = 0..0;
    compare("build", &[3, 3], &[p.clone(), y], Err(Fault::Access));
    let mut y = q;
    y.read = 8..32;
    compare(
        "rank0",
        &[3, 3, 3],
        &[p.clone(), y],
        Err(Fault::Uninitialized),
    );
    let mut y = Buffer::guarded(&[0, 0, 3], false);
    y.read = 0..0;
    compare("select1", &[3, 3, 0], &[p, y], Err(Fault::Access));
}

// Alignment has precedence over denied access on doubly invalid input.
#[test]
fn denied_and_misaligned_reproducer() {
    let mut p = Buffer::guarded(&[7], false);
    p.offset = 1; // [1,9) is misaligned and falls outside [8,16).
    let buffers = [p, Buffer::guarded(&[0; 3], true)];
    let args = [3, 3];
    let mut oracle = prepare("build", &args, &buffers).unwrap();
    assert_eq!(
        oracle.run_isolated(LIMIT).unwrap_err().0,
        "memory.alignment"
    );
    let mut run = native::<true>("build", &args, &buffers);
    let sites = std::mem::take(&mut run.trace);
    let failed = run.failed.take();
    assert_eq!(run, native::<false>("build", &args, &buffers));
    assert_eq!(run.answer, Err(Fault::Alignment));
    assert_eq!(run.ticks, oracle.tick());
    assert_eq!(sites.len() as u64, run.ticks);
    assert_eq!(sites.len(), oracle.trace().len());
    for (a, b) in sites.iter().zip(oracle.trace()) {
        assert_eq!((a.function, a.site), (b.function.as_str(), b.site.as_str()));
        assert_eq!(
            a.observed,
            match b.effect {
                Effect::Branch(choice) => Observed::Branch(choice),
                Effect::None | Effect::Call(_) | Effect::Return(_) => Observed::Step,
                _ => panic!("unexpected effect before first load"),
            }
        );
    }
    let last = failed.unwrap();
    assert_eq!(
        (last.function, last.site, last.observed),
        ("read", "fetch", Observed::Step)
    );
    for (i, b) in buffers.iter().enumerate() {
        assert_eq!(run.memory[i], b.bytes);
        assert_eq!(oracle.allocation(i as u64 + 1).unwrap().bytes(), b.bytes);
    }
}
