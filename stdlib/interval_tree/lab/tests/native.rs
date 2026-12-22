#![forbid(unsafe_code)]
extern crate subject;
#[path = "../../checks/tests/common/mod.rs"]
mod common;
use common::{
    Mode, machine, malformed,
    model::{self, Call, Engine, Index, Op::*},
    values,
};
use trame_native_bootstrap::{Fault, Machine, Observed, Region, Site, interval_tree as it};
use trame_systems_ir_provisional::machine::Effect;

#[derive(Debug)]
struct Run {
    result: Result<Vec<u64>, Fault>,
    ticks: u64,
    trace: Vec<Site>,
    failed: Option<Site>,
}

fn native<const TRACE: bool>(
    Call(c, n, r, op): Call,
    tree: &mut [u8],
    out: &mut [u8],
    mode: Mode,
) -> Run {
    let end = tree.len() - 8;
    let mut marks = vec![false; if mode == Mode::Uninit { tree.len() } else { 0 }];
    let region = match mode {
        Mode::Uninit => Region::uninitialized(tree, &mut marks, 8),
        Mode::Misaligned => Region::owned(tree, 4),
        _ if matches!(op, Put(..) | Remove(..)) => Region::owned(tree, 8),
        _ => Region::input(tree, 8),
    }
    .unwrap()
    .restrict(
        if n == 0 || mode == Mode::NoRead {
            0..0
        } else {
            8..end
        },
        if mode != Mode::NoWrite && matches!(op, Put(..) | Remove(..)) {
            8..end
        } else {
            0..0
        },
    )
    .unwrap();
    let extent = match op {
        Collect(_, _, cap) if mode != Mode::NoWrite => {
            24 * cap.min((out.len() as u64 - 16) / 24) as usize
        }
        _ => 0,
    };
    let mut regions = [
        region,
        Region::owned(out, 8)
            .unwrap()
            .restrict(0..0, 8..8 + extent)
            .unwrap(),
    ];
    let mut m = Machine::<TRACE>::new(&mut regions, mode.limit()).unwrap();
    let p = m.off(m.base(0).unwrap(), 8).unwrap();
    let q = m.off(m.base(1).unwrap(), 8).unwrap();
    let result = match op {
        Put(l, h, id) => it::v_put(&mut m, p, c, n, r, l, h, id)
            .map(|(s, n, r, f, h)| vec![s.into(), n, r, f, h]),
        Remove(l, id) => {
            it::v_remove(&mut m, p, c, n, r, l, id).map(|(s, n, r, h)| vec![s.into(), n, r, h])
        }
        Get(l, id) => it::v_get(&mut m, p, c, n, r, l, id).map(|(s, h)| vec![s.into(), h]),
        First(a, b) => it::v_first_overlap(&mut m, p, c, n, r, a, b)
            .map(|(s, l, h, id)| vec![s.into(), l, h, id]),
        Collect(a, b, k) => {
            it::v_collect(&mut m, p, c, n, r, a, b, q, k).map(|(s, k)| vec![s.into(), k])
        }
    };
    Run {
        result,
        ticks: m.ticks(),
        trace: m.trace().to_vec(),
        failed: m.failed_site(),
    }
}

fn bits(b: &[u8]) -> u128 {
    let mut word = [0; 16];
    word[..b.len()].copy_from_slice(b);
    u128::from_le_bytes(word)
}

fn compare(call: Call, tree: &mut [u8], out: &mut [u8], mode: Mode) -> Result<Vec<u64>, Fault> {
    let mut vm = machine(call, tree, out, mode);
    let result = vm.run_isolated(mode.limit());
    let mut plain_tree = tree.to_vec();
    let mut plain_out = out.to_vec();
    let guest = native::<true>(call, tree, out, mode);
    let plain = native::<false>(call, &mut plain_tree, &mut plain_out, mode);
    assert!(plain.trace.is_empty());
    assert_eq!(plain.failed, None);
    assert_eq!(plain.result, guest.result);
    assert_eq!(plain.ticks, guest.ticks);
    assert_eq!(tree, plain_tree);
    assert_eq!(out, plain_out);
    assert_eq!(tree, vm.allocation(1).unwrap().bytes());
    assert_eq!(out, vm.allocation(2).unwrap().bytes());
    if let Err(err) = result {
        let fault = match err.0.as_str() {
            "contract.effect" => Fault::Access,
            "memory.uninitialized" => Fault::Uninitialized,
            "memory.alignment" => Fault::Alignment,
            "unresolved.step-budget" => Fault::Limit,
            _ => panic!("{err}"),
        };
        assert_eq!(guest.result, Err(fault));
        if fault != Fault::Limit {
            let last = guest.failed.unwrap();
            assert_eq!(
                (last.function, last.site, last.observed),
                (
                    if mode == Mode::NoWrite {
                        "write"
                    } else {
                        "read"
                    },
                    "s1",
                    Observed::Step
                )
            );
        } else {
            assert_eq!(guest.failed, None);
        }
    } else {
        assert_eq!(guest.result, Ok(values(&vm)));
        assert_eq!(guest.failed, None);
    };
    assert_eq!(guest.ticks, vm.tick());
    assert_eq!(guest.trace.len(), vm.trace().len());
    for (a, b) in guest.trace.iter().zip(vm.trace()) {
        assert_eq!((a.function, a.site), (b.function.as_str(), b.site.as_str()));
        let observed = match &b.effect {
            Effect::Load(p, v) => {
                Observed::Load(p.allocation as usize - 1, p.offset, v.len(), bits(v))
            }
            Effect::Store(p, v) => {
                Observed::Store(p.allocation as usize - 1, p.offset, v.len(), bits(v))
            }
            Effect::Branch(choice) => Observed::Branch(*choice),
            Effect::None | Effect::Call(_) | Effect::Return(_) | Effect::Exit(_) => Observed::Step,
            _ => panic!("unsupported effect"),
        };
        assert_eq!(a.observed, observed, "{call:?}");
    }
    guest.result
}

struct Differential;
impl Engine for Differential {
    fn run(&mut self, call: Call, tree: &mut [u8], out: &mut [u8]) -> Vec<u64> {
        compare(call, tree, out, Mode::Normal).unwrap()
    }
}
#[test]
fn sites_results_memory_and_rejections() {
    model::examples(&mut Differential);
    malformed(|call| compare(call, &mut [0; 16], &mut [0; 16], Mode::Uninit).unwrap());
}

#[test]
fn fault_prefixes_and_fuel() {
    let mut tree = [0; 144];
    let mut out = [0; 64];
    let put = Call(2, 0, 0, Put(1, 10, 7));
    compare(put, &mut tree, &mut out, Mode::Uninit).unwrap();
    let get = Call(2, 1, 1, Get(1, 7));
    let collect = Call(2, 1, 1, Collect(1, 2, 1));
    for (call, mode, expected) in [
        (get, Mode::NoRead, Fault::Access),
        (get, Mode::Uninit, Fault::Uninitialized),
        (get, Mode::Misaligned, Fault::Alignment),
        (put, Mode::NoWrite, Fault::Access),
        (collect, Mode::NoWrite, Fault::Access),
        (get, Mode::Budget(0), Fault::Limit),
    ] {
        assert_eq!(compare(call, &mut { tree }, &mut out, mode), Err(expected));
    }
    let cost = native::<false>(collect, &mut tree, &mut out, Mode::Normal).ticks;
    for budget in [cost - 1, cost] {
        let result = compare(collect, &mut tree, &mut [0; 64], Mode::Budget(budget));
        assert_eq!(
            result,
            if budget == cost {
                Ok(vec![0, 1])
            } else {
                Err(Fault::Limit)
            }
        );
    }
}

struct Fast;
impl Engine for Fast {
    fn run(&mut self, call: Call, tree: &mut [u8], out: &mut [u8]) -> Vec<u64> {
        native::<false>(call, tree, out, Mode::Normal)
            .result
            .unwrap()
    }
}

#[test]
fn all_tiny_states_mutations_and_queries() {
    // Endpoints 0,1,2 and ids 0,1. Each (low,id) is absent or has one legal high.
    // Every subset and high assignment is built independently in both key orders.
    let keys = [(0, 0), (0, 1), (1, 0), (1, 1)];
    for code in 0..36 {
        for reverse in [false, true] {
            let mut base = Index::new(4);
            let mut state = code;
            let mut items = vec![];
            for (l, id) in keys {
                let k = state % (3 - l);
                state /= 3 - l;
                if k > 0 {
                    items.push(Put(l, l + k, id));
                }
            }
            if reverse {
                items.reverse();
            }
            for op in items {
                base.apply(&mut Fast, op);
            }
            let mut changes = vec![];
            for (l, id) in keys {
                base.apply(&mut Fast, Get(l, id));
                changes.push(Remove(l, id));
                for h in 0..=2 {
                    changes.push(Put(l, h, id));
                }
            }
            for op in changes {
                let mut t = base.clone();
                t.apply(&mut Fast, op);
                for a in 0..=2 {
                    for b in 0..=2 {
                        t.apply(&mut Fast, First(a, b));
                        for cap in 0..=4 {
                            t.apply(&mut Fast, Collect(a, b, cap));
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn seeded_churn_and_sparse_queries() {
    for seed in [11u64, 137, 0xdead_beef] {
        let mut state = seed;
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        let mut t = Index::new(96);
        for step in 0..2048 {
            let k = next() % 144;
            let l = k / 3;
            let id = k % 3;
            let h = if step % 29 == 0 {
                u64::MAX
            } else {
                l + 1 + next() % 45
            };
            let op = match next() % 5 {
                0 | 1 => Remove(l, id),
                2 => Get(l, id),
                _ => Put(l, h, id),
            };
            t.apply(&mut Fast, op);
            let a = next() % 100;
            let b = a + 1 + next() % 34;
            t.apply(&mut Fast, First(a, b));
            t.apply(
                &mut Fast,
                Collect(a, b, if step % 2 == 0 { 96 } else { next() % 32 }),
            );
        }
    }
}
