#![forbid(unsafe_code)]
use subject::{Call, result};
use trame_native_bootstrap::{Fault, Machine, Observed, Region, Site, monotone_queue as mq};
use trame_systems_ir_provisional::machine::Effect;

#[derive(Debug, PartialEq, Eq)]
struct Run {
    answer: Result<Vec<u64>, Fault>,
    ticks: u64,
    bytes: Vec<u8>,
    marks: Vec<bool>,
}

fn native<const TRACE: bool>(call: &Call<'_>, input: &[u8]) -> (Run, Vec<Site>, Option<Site>) {
    let mut bytes = input.to_vec();
    let mut marks = vec![call.initialized; input.len()];
    let region = if call.initialized {
        Region::owned(&mut bytes, 8)
    } else {
        Region::uninitialized(&mut bytes, &mut marks, 8)
    };
    let mut regions = [region
        .unwrap()
        .restrict(call.read.clone(), call.write.clone())
        .unwrap()];
    let mut vm = Machine::<TRACE>::new(&mut regions, call.fuel).unwrap();
    let p = vm.off(vm.base(0).unwrap(), call.offset as i128).unwrap();
    let answer = match (call.entry, call.args) {
        ("reset", &[c, w]) => {
            mq::v_reset(&mut vm, c, w).map(|(s, h, n, i)| vec![s.into(), h, n, i])
        }
        ("peek", &[c, w, h, n, i]) => {
            mq::v_peek(&mut vm, p, c, w, h, n, i).map(|(s, j, x)| vec![s.into(), j, x])
        }
        ("push", &[c, w, h, n, i, x]) => mq::v_push(&mut vm, p, c, w, h, n, i, x)
            .map(|(s, a, b, t, j, v)| vec![s.into(), a, b, t, j, v]),
        _ => panic!("invalid fixture"),
    };
    let ticks = vm.ticks();
    let trace = vm.trace().to_vec();
    let failed = vm.failed_site();
    (
        Run {
            answer,
            ticks,
            bytes,
            marks,
        },
        trace,
        failed,
    )
}

fn compare(call: Call<'_>, input: &[u8]) -> Run {
    let mut oracle = call.machine(input);
    let status = oracle.run_isolated(call.fuel);
    let (a, trace, failed) = native::<true>(&call, input);
    let (b, silent, untraced_failed) = native::<false>(&call, input);
    assert_eq!(a, b);
    assert!(silent.is_empty());
    assert_eq!(untraced_failed, None);
    assert_eq!(a.bytes, oracle.allocation(1).unwrap().bytes());
    let mut marks = vec![call.initialized; input.len()];
    let failed_access = match status {
        Ok(()) => {
            assert_eq!(a.answer, Ok(result(&oracle)));
            false
        }
        Err(err) => {
            let fault = match err.0.as_str() {
                "contract.effect" => Fault::Access,
                "memory.uninitialized" => Fault::Uninitialized,
                "memory.alignment" => Fault::Alignment,
                "unresolved.step-budget" => Fault::Limit,
                x => panic!("unexpected evaluator fault {x}"),
            };
            assert_eq!(a.answer, Err(fault));
            fault != Fault::Limit
        }
    };
    assert_eq!(a.ticks, oracle.tick());
    assert_eq!(trace.len() as u64, a.ticks);
    assert_eq!(trace.len(), oracle.trace().len());
    if failed_access {
        let last = failed.unwrap();
        assert_eq!(last.observed, Observed::Step);
        let attempted = match call.entry {
            "peek" => ("front", "index"),
            "push" if call.write.is_empty() => ("push", "save_index"),
            "push" => ("push", "save_value"),
            _ => panic!("unexpected failing entry"),
        };
        assert_eq!((last.function, last.site), attempted);
    } else {
        assert_eq!(failed, None);
    }
    let bits = |v: &[u8]| u64::from_le_bytes(v.try_into().unwrap()) as u128;
    for (i, (site, e)) in trace.iter().zip(oracle.trace()).enumerate() {
        assert_eq!(e.tick, i as u64 + 1);
        assert_eq!(e.actor, 0);
        assert_eq!(
            (site.function, site.site),
            (e.function.as_str(), e.site.as_str())
        );
        let observed = match &e.effect {
            Effect::Load(p, v) => {
                Observed::Load(p.allocation as usize - 1, p.offset, v.len(), bits(v))
            }
            Effect::Store(p, v) => {
                marks[p.offset as usize..p.offset as usize + v.len()].fill(true);
                Observed::Store(p.allocation as usize - 1, p.offset, v.len(), bits(v))
            }
            Effect::Branch(b) => Observed::Branch(*b),
            Effect::None | Effect::Call(_) | Effect::Return(_) | Effect::Exit(_) => Observed::Step,
            _ => panic!("unexpected effect"),
        };
        assert_eq!(site.observed, observed, "step {i}");
    }
    assert_eq!(a.marks, marks);
    a
}

#[test]
fn wrap_ties_partial_warmup_and_tail_collapse() {
    let mut buf = vec![0xdb; 16 * 6];
    for (c, w) in [(5, 5), (5, 3), (5, 1)] {
        let reset = compare(Call::new("reset", &[c, w], &buf), &buf);
        assert_eq!(reset.answer.unwrap(), [0, 0, 0, 0]);
        let (mut h, mut n, mut i) = (0, 0, 0);
        assert_eq!(
            compare(Call::new("peek", &[c, w, h, n, i], &buf), &buf)
                .answer
                .unwrap(),
            [1, 0, 0]
        );
        for x in [7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 1, 2, 3, 4, 5, 0, u64::MAX] {
            let args = [c, w, h, n, i, x];
            let mut call = Call::new("push", &args, &buf);
            if i == 0 {
                call.initialized = false;
                call.read = 0..0;
            }
            let out = compare(call, &buf);
            let r = out.answer.unwrap();
            assert_eq!(r[0], 0);
            (h, n, i) = (r[1], r[2], r[3]);
            buf = out.bytes;
            let q = [c, w, h, n, i];
            let mut peek = Call::new("peek", &q, &buf);
            let start = 8 + 16 * h as usize;
            peek.read = start..start + 16;
            let check = compare(peek, &buf);
            assert_eq!(check.answer.unwrap(), [0, r[4], r[5]]);
            assert_eq!(check.bytes, buf);
        }
    }
}

#[test]
fn final_legal_push_and_exhaustion_preserve_the_window() {
    const M: u64 = u64::MAX;
    // Equal stream of length M-1 has h=(M-1-3)%3=2.
    let mut bytes = vec![0x4d; 64];
    for (j, index) in [M - 3, M - 2, M - 4].into_iter().enumerate() {
        let start = 8 + 16 * j;
        bytes[start..start + 8].copy_from_slice(&index.to_le_bytes());
        bytes[start + 8..start + 16].copy_from_slice(&M.to_le_bytes());
    }
    let last = compare(Call::new("push", &[3, 3, 2, 3, M - 1, M], &bytes), &bytes);
    assert_eq!(last.answer.unwrap(), [0, 0, 3, M, M - 3, M]);
    bytes = last.bytes;
    let mut deny = Call::new("push", &[3, 3, 0, 3, M, 0], &bytes);
    deny.read = 0..0;
    deny.write = 0..0;
    let rejected = compare(deny, &bytes);
    assert_eq!(rejected.answer.unwrap(), [3, 0, 3, M, 0, 0]);
    assert_eq!(rejected.bytes, bytes);
    assert_eq!(
        compare(Call::new("peek", &[3, 3, 0, 3, M], &bytes), &bytes)
            .answer
            .unwrap(),
        [0, M - 3, M]
    );
    assert_eq!(
        compare(Call::new("peek", &[3, 0, 0, 0, 0], &bytes), &bytes)
            .answer
            .unwrap(),
        [3, 0, 0]
    );
    assert_eq!(
        compare(Call::new("reset", &[3, 4], &bytes), &bytes)
            .answer
            .unwrap(),
        [3, 0, 0, 0]
    );
}

#[test]
fn collapse_cost_by_site() {
    for w in [16_u64, 256] {
        let mut bytes = vec![0; 16 * w as usize];
        for (i, pair) in bytes.as_chunks_mut::<16>().0.iter_mut().enumerate() {
            pair[..8].copy_from_slice(&(i as u64).to_le_bytes());
            pair[8..].copy_from_slice(&(i as u64 + 1).to_le_bytes());
        }
        let mut regions = [Region::owned(&mut bytes, 8).unwrap()];
        let mut vm = Machine::<true>::new(&mut regions, 10_000).unwrap();
        let p = vm.base(0).unwrap();
        let out = mq::v_push(&mut vm, p, w, w, 0, w, w, 0).unwrap();
        assert_eq!(out, (0, 1, 1, w + 1, w, 0));
        let (mut loads, mut stores, mut removals) = (0, 0, 0);
        for event in vm.trace() {
            match event.observed {
                Observed::Load(..) => loads += 1,
                Observed::Store(..) => stores += 1,
                Observed::Branch(true) if event.function == "trim" && event.site == "dominated" => {
                    removals += 1
                }
                _ => {}
            }
        }
        let ticks = vm.ticks();
        eprintln!("width={w} ticks={ticks} loads={loads} stores={stores} removals={removals}");
        assert_eq!((loads, stores, removals), (w, 2, w - 1));
    }
}

#[test]
fn partial_writes_faults_and_exact_budgets() {
    let bytes = [0xc3; 48];
    let mut one = bytes;
    one[8..17].fill(0);
    let peek = Call::new("peek", &[2, 2, 0, 1, 1], &one);
    let new = Call::new("push", &[2, 2, 0, 0, 0, 2], &bytes);
    for call in [
        Call {
            read: 0..0,
            ..peek.clone()
        },
        Call {
            initialized: false,
            ..peek.clone()
        },
        Call { offset: 9, ..peek },
    ] {
        assert!(compare(call, &one).answer.is_err());
    }
    for call in [
        Call {
            write: 0..0,
            ..new.clone()
        },
        Call {
            write: 8..16,
            initialized: false,
            ..new.clone()
        },
    ] {
        assert!(compare(call, &bytes).answer.is_err());
    }
    let first = compare(new, &bytes);
    let second = Call::new("push", &[2, 2, 0, 1, 1, 1], &first.bytes);
    let full = compare(second.clone(), &first.bytes);
    for fuel in 0..=full.ticks {
        let run = compare(
            Call {
                fuel,
                ..second.clone()
            },
            &first.bytes,
        );
        if fuel == full.ticks {
            assert_eq!(run, full);
        } else {
            assert_eq!(run.answer, Err(Fault::Limit));
            assert_eq!(run.ticks, fuel);
        }
    }
}
