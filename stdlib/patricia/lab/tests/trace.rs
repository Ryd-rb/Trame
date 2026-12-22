#![forbid(unsafe_code)]
use subject::{Call, results};
use trame_native_bootstrap::{Fault, Machine, Observed, Region, Site, patricia::*};
use trame_systems_ir_provisional::machine::Effect;

#[derive(Debug)]
struct Run {
    output: Result<Vec<u64>, Fault>,
    ticks: u64,
    trace: Vec<Site>,
    failed: Option<Site>,
    bytes: Vec<u8>,
}
fn native<const TRACE: bool>(call: &Call, mut bytes: Vec<u8>, fuel: u64) -> Run {
    let mut marks = vec![false; bytes.len()];
    let reg = if !call.initialized {
        Region::uninitialized(&mut bytes, &mut marks, 8)
    } else if call.write.is_empty() {
        Region::input(&bytes, 8)
    } else {
        Region::owned(&mut bytes, 8)
    }
    .unwrap();
    let mut regions = [reg
        .restrict(
            call.read.start as usize..call.read.end as usize,
            call.write.start as usize..call.write.end as usize,
        )
        .unwrap()];
    let mut m = Machine::<TRACE>::new(&mut regions, fuel).unwrap();
    let p = m.off(m.base(0).unwrap(), call.offset.into()).unwrap();
    let a = call.args;
    let (c, n, r) = (a[0], a[1], a[2]);
    let output = match call.entry {
        "put" => {
            v_put(&mut m, p, c, n, r, a[3], a[4]).map(|(s, n, r, i, v)| vec![s.into(), n, r, i, v])
        }
        "remove" => v_remove(&mut m, p, c, n, r, a[3]).map(|(s, n, r, v)| vec![s.into(), n, r, v]),
        "get" => v_get(&mut m, p, c, n, r, a[3]).map(|(s, v)| vec![s.into(), v]),
        "first" => v_first(&mut m, p, c, n, r).map(|(s, k, v)| vec![s.into(), k, v]),
        "last" => v_last(&mut m, p, c, n, r).map(|(s, k, v)| vec![s.into(), k, v]),
        _ => unreachable!(),
    };
    Run {
        output,
        ticks: m.ticks(),
        trace: m.trace().to_vec(),
        failed: m.failed_site(),
        bytes: m.bytes(0).unwrap().to_vec(),
    }
}

fn compare(
    call: Call<'_>,
    bytes: &mut Vec<u8>,
    fuel: u64,
    failure: Option<(&str, Fault)>,
) -> (Vec<u64>, Vec<Site>) {
    let mut oracle = call.machine(bytes.clone()).unwrap();
    let result = oracle.run_isolated(fuel);
    let logged = native::<true>(&call, bytes.clone(), fuel);
    let plain = native::<false>(&call, bytes.clone(), fuel);
    assert!(plain.trace.is_empty());
    assert_eq!(plain.failed, None);
    assert_eq!(plain.output, logged.output);
    assert_eq!(plain.bytes, logged.bytes);
    assert_eq!(plain.ticks, logged.ticks);
    assert_eq!(logged.bytes, oracle.allocation(1).unwrap().bytes());
    assert_eq!(logged.trace.len() as u64, logged.ticks);
    assert_eq!(oracle.trace().len() as u64, oracle.tick());
    for (i, (a, b)) in logged.trace.iter().zip(oracle.trace()).enumerate() {
        assert_eq!(
            (a.function, a.site),
            (b.function.as_str(), b.site.as_str()),
            "step {i}"
        );
        let word = |v: &[u8]| u128::from(u64::from_le_bytes(v.try_into().unwrap()));
        let event = match &b.effect {
            Effect::Load(p, v) => {
                Observed::Load(p.allocation as usize - 1, p.offset, v.len(), word(v))
            }
            Effect::Store(p, v) => {
                Observed::Store(p.allocation as usize - 1, p.offset, v.len(), word(v))
            }
            Effect::Branch(choice) => Observed::Branch(*choice),
            Effect::None | Effect::Call(_) | Effect::Return(_) | Effect::Exit(_) => Observed::Step,
            _ => panic!("unexpected effect"),
        };
        assert_eq!(a.observed, event, "step {i}");
    }
    if let Some((code, fault)) = failure {
        assert_eq!(result.unwrap_err().0, code);
        assert_eq!(logged.output, Err(fault));
        assert_eq!(logged.ticks, oracle.tick());
        assert_eq!(logged.trace.len(), oracle.trace().len());
        if fault != Fault::Limit {
            let last = logged.failed.unwrap();
            let site = if call.entry == "put" {
                ("make_leaf", "s5")
            } else {
                ("descend", "s2")
            };
            assert_eq!((last.function, last.site), site);
            assert_eq!(last.observed, Observed::Step);
        } else {
            assert_eq!(logged.failed, None);
        }
        return (vec![], logged.trace);
    }
    result.unwrap();
    assert_eq!(logged.failed, None);
    let out = results(&oracle);
    assert_eq!(logged.output.unwrap(), out);
    assert_eq!(logged.ticks, oracle.tick());
    if out[0] != 0 || call.write.is_empty() {
        assert_eq!(logged.bytes, *bytes);
        assert!(
            !logged
                .trace
                .iter()
                .any(|e| matches!(e.observed, Observed::Store(..)))
        );
    }
    *bytes = logged.bytes;
    (out, logged.trace)
}

#[test]
fn public_results_choices_and_accesses() {
    use std::collections::BTreeSet;
    use trame_systems_ir_provisional::{
        Module,
        ir::{Decl, Term},
    };
    let mut visited = BTreeSet::new();
    let mut choices = BTreeSet::new();
    let max = u64::MAX;
    let mut bytes = vec![0xa5; 16 + 7 * 56];
    let mut check = |entry: &str, args: &[u64], want: &[u64]| {
        let write = if matches!(entry, "put" | "remove") {
            8..400
        } else {
            0..0
        };
        let call = Call {
            entry,
            args,
            offset: 8,
            initialized: true,
            read: 8..400,
            write,
        };
        let (out, trace) = compare(call, &mut bytes, 10_000, None);
        assert_eq!(out, want);
        for event in trace {
            visited.insert((event.function, event.site));
            if let Observed::Branch(b) = event.observed {
                choices.insert((event.function, event.site, b));
            }
        }
    };
    check("put", &[0, 0, 0, 0, 0], &[2, 0, 0, 0, 0]);
    check("first", &[1, 1, 0], &[3, 0, 0]);
    check("first", &[7, 0, 0], &[1, 0, 0]);
    check("last", &[7, 0, 0], &[1, 0, 0]);
    check("remove", &[7, 0, 0, 0], &[1, 0, 0, 0]);
    check("put", &[max, 7, 0, 1, 1], &[3, 7, 0, 0, 0]);
    check("get", &[7, 3, 4, 0], &[3, 0]);
    check("put", &[7, 0, 0, 0, max], &[0, 1, 1, 1, 0]);
    check("put", &[2, 1, 1, 1, 0], &[2, 1, 1, 0, 0]);
    check("put", &[7, 1, 1, 1, 0], &[0, 3, 3, 1, 0]);
    check("put", &[7, 3, 3, max, 1], &[0, 5, 5, 1, 0]);
    check("put", &[7, 5, 5, 8, 7], &[0, 7, 5, 1, 0]);
    check("first", &[7, 7, 5], &[0, 0, max]);
    check("last", &[7, 7, 5], &[0, max, 1]);
    check("put", &[7, 7, 5, 8, max], &[0, 7, 5, 0, 7]);
    check("get", &[7, 7, 5, 8], &[0, max]);
    check("get", &[7, 7, 5, 9], &[1, 0]);
    check("remove", &[7, 7, 5, 9], &[1, 7, 5, 0]);
    check("remove", &[7, 7, 5, 0], &[0, 5, 5, max]);
    check("remove", &[7, 5, 5, max], &[0, 3, 3, 1]);
    check("remove", &[7, 3, 3, 8], &[0, 1, 1, max]);
    check("remove", &[7, 1, 1, 1], &[0, 0, 0, 0]);
    let module = Module::decode(subject::source("patricia")).unwrap();
    for decl in &module.decls {
        let Decl::Function(f) = decl else {
            panic!("expected a closed module")
        };
        for block in &f.blocks {
            let name = f.name.as_str();
            let term = block.site.as_str();
            for step in &block.steps {
                assert!(
                    visited.contains(&(name, step.site.as_str())),
                    "{name} {}",
                    step.site
                );
            }
            assert!(visited.contains(&(name, term)), "{name} {term}");
            if matches!(block.term, Term::If(..)) {
                for b in [false, true] {
                    assert!(choices.contains(&(name, term, b)), "{name} {term} {b}");
                }
            }
        }
    }
}

#[test]
fn fault_prefixes_and_error_order() {
    let mut buf = vec![0; 72];
    for (offset, init, end, code, err) in [
        (8, false, 64, "memory.uninitialized", Fault::Uninitialized),
        (8, true, 8, "contract.effect", Fault::Access),
        (9, true, 72, "memory.alignment", Fault::Alignment),
        (72, true, 72, "memory.bounds", Fault::Access),
    ] {
        let call = Call {
            entry: "get",
            args: &[1, 1, 1, 0],
            offset,
            initialized: init,
            read: 8..end,
            write: 0..0,
        };
        compare(call, &mut buf, 10_000, Some((code, err)));
    }
    for (fuel, end, code, err) in [
        (10_000, 24, "contract.effect", Fault::Access),
        (24, 64, "unresolved.step-budget", Fault::Limit),
    ] {
        let call = Call {
            entry: "put",
            args: &[1, 0, 0, 11, 12],
            offset: 8,
            initialized: false,
            read: 0..0,
            write: 8..end,
        };
        compare(call, &mut buf, fuel, Some((code, err)));
    }
}

#[test]
fn tracked_initialization_survives_relocation() {
    let mut bytes = vec![0xa5; 16 + 7 * 56];
    let mut marks = vec![false; bytes.len()];
    let mut regions = [Region::uninitialized(&mut bytes, &mut marks, 8)
        .unwrap()
        .restrict(8..400, 8..400)
        .unwrap()];
    let mut m = Machine::<true>::new(&mut regions, 100_000).unwrap();
    let p = m.off(m.base(0).unwrap(), 8).unwrap();
    let (mut n, mut r) = (0, 0);
    for k in [0, 1, u64::MAX, 8] {
        let (s, len, top, i, old) = v_put(&mut m, p, 7, n, r, k, k).unwrap();
        assert_eq!((s, i, old), (0, 1, 0));
        (n, r) = (len, top);
    }
    let cut = m.trace().len();
    for k in [0, u64::MAX, 8, 1] {
        let (s, len, top, v) = v_remove(&mut m, p, 7, n, r, k).unwrap();
        assert_eq!((s, v), (0, k));
        (n, r) = (len, top);
    }
    assert_eq!((n, r), (0, 0));
    // Replay the initialization marks up to the first deletion. All inactive
    // words must still be untouched despite the arbitrary bytes underneath.
    let mut set = vec![false; 416];
    for event in &m.trace()[..cut] {
        if let Observed::Store(0, at, size, _) = event.observed {
            set[at as usize..at as usize + size].fill(true);
        }
    }
    for (i, branch) in [false, false, true, false, true, false, true]
        .into_iter()
        .enumerate()
    {
        for f in 0..7 {
            let at = 8 + 56 * i + 8 * f;
            let active = if branch { f != 1 && f != 2 } else { f != 6 };
            assert_eq!(set[at..at + 8], [active; 8]);
        }
    }
}
