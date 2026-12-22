#![forbid(unsafe_code)]
use std::collections::{BTreeSet, VecDeque};
use trame_monotone_queue_checks::{Call, contracts, result, source};
use trame_systems_ir_provisional::{
    Module,
    ir::{Decl, Term},
    machine::Effect,
};

const MAX: u64 = u64::MAX;

#[derive(Default)]
struct Coverage(BTreeSet<(String, String, bool)>);

impl Coverage {
    fn run(&mut self, call: Call<'_>, bytes: &mut [u8]) -> Vec<u64> {
        let mut m = call.machine(bytes);
        m.run_isolated(call.fuel).unwrap();
        for e in m.trace() {
            if let Effect::Branch(b) = e.effect {
                self.0.insert((e.function.clone(), e.site.clone(), b));
            }
        }
        let after = m.allocation(1).unwrap().bytes();
        assert_eq!(&after[..8], &bytes[..8]);
        assert_eq!(&after[bytes.len() - 8..], &bytes[bytes.len() - 8..]);
        let out = result(&m);
        if call.entry != "push" || out[0] != 0 {
            assert_eq!(after, bytes);
        }
        bytes.copy_from_slice(after);
        out
    }

    fn stream(&mut self, c: u64, w: u64, values: &[u64], bytes: &mut [u8]) {
        let mut raw = VecDeque::new();
        let state = self.run(Call::new("reset", &[c, w], bytes), bytes);
        assert_eq!(state, [0, 0, 0, 0]);
        let (mut h, mut n, mut next) = (state[1], state[2], state[3]);
        assert_eq!(
            self.run(Call::new("peek", &[c, w, h, n, next], bytes), bytes),
            [1, 0, 0]
        );
        for (i, &value) in values.iter().enumerate() {
            raw.push_back((i as u64, value));
            if raw.len() > w as usize {
                raw.pop_front();
            }
            let &(index, min) = raw.iter().min_by_key(|&&(j, x)| (x, j)).unwrap();
            let args = [c, w, h, n, next, value];
            let mut call = Call::new("push", &args, bytes);
            if i == 0 {
                call.initialized = false;
                call.read = 0..0;
            }
            let out = self.run(call, bytes);
            assert_eq!(out[0], 0);
            (h, n, next) = (out[1], out[2], out[3]);
            assert!(h < c && (1..=w).contains(&n));
            assert_eq!(&out[3..], &[i as u64 + 1, index, min]);
            let query = [c, w, h, n, next];
            let mut peek = Call::new("peek", &query, bytes);
            let start = 8 + 16 * h as usize;
            peek.read = start..start + 16;
            assert_eq!(self.run(peek, bytes), [0, index, min]);
        }
    }
}

#[test]
fn exact_bytes_both_outcomes_and_reuse() {
    let src = source("monotone_queue");
    assert_eq!(src, include_bytes!("../../monotone_queue.trame"));
    let module = Module::decode(src).unwrap();
    assert_eq!((&*module.name, &*module.entry), ("monotone_queue", "push"));
    module.validate(&contracts("monotone_queue")).unwrap();
    let mut cov = Coverage::default();
    let mut bytes = [0xa5; 80];
    cov.stream(
        4,
        3,
        &[1, 1, 1, 1, 1, 1, 1, 1, 1, 0, MAX, 2, 0, MAX],
        &mut bytes,
    );
    cov.stream(4, 4, &[1, 2, 3, 4, 0, 7, 3, 0], &mut bytes);
    cov.stream(4, 1, &[MAX, 0, MAX, MAX], &mut bytes);
    assert_eq!(
        cov.run(Call::new("peek", &[4, 0, 0, 0, 0], &bytes), &mut bytes),
        [3, 0, 0]
    );
    assert_eq!(
        cov.run(Call::new("push", &[4, 0, 0, 0, 0, 1], &bytes), &mut bytes),
        [3, 0, 0, 0, 0, 0]
    );
    let mut expected = BTreeSet::new();
    for d in &module.decls {
        let Decl::Function(f) = d else {
            panic!("module must be closed")
        };
        for b in &f.blocks {
            if matches!(b.term, Term::If(..)) {
                for choice in [false, true] {
                    expected.insert((f.name.clone(), b.site.clone(), choice));
                }
            }
        }
    }
    assert_eq!(cov.0, expected);
}

#[test]
fn all_binary_streams_of_length_three_including_prefixes() {
    for c in 1..=3 {
        for w in 1..=c {
            let mut bytes = vec![0xb7; 16 * (1 + c as usize)];
            for bits in 0..8 {
                let v = [0, 1, 2].map(|i| if bits & (1 << i) == 0 { 0 } else { MAX });
                Coverage::default().stream(c, w, &v, &mut bytes);
            }
        }
    }
}

#[test]
fn scalar_failures_precede_every_access() {
    let mut bytes = [0x5a; 64];
    let mut cov = Coverage::default();
    let cap = MAX / 16;
    for (c, w, s) in [
        (0, 0, 3),
        (0, 1, 3),
        (1, 0, 3),
        (1, 2, 3),
        (cap, cap, 0),
        (cap + 1, 1, 3),
        (MAX, MAX, 3),
    ] {
        assert_eq!(
            cov.run(Call::new("reset", &[c, w], &bytes), &mut bytes),
            [s, 0, 0, 0]
        );
    }
    for [c, w, h, n, i] in [
        [0, 0, 0, 0, 0],
        [0, 1, 0, 0, 0],
        [2, 0, 0, 0, 0],
        [2, 3, 0, 0, 0],
        [cap + 1, 1, 0, 0, 0],
        [3, 2, 3, 1, 2],
        [3, 2, 1, 0, 0],
        [3, 2, 0, 3, 3],
        [3, 2, 0, 2, 1],
        [3, 2, 0, 1, 0],
        [3, 1, MAX, MAX, MAX],
    ] {
        let args = [c, w, h, n, i, MAX];
        for (entry, nums, expected) in [
            ("peek", &args[..5], vec![3, 0, 0]),
            ("push", &args[..], vec![3, h, n, i, 0, 0]),
        ] {
            let mut call = Call::new(entry, nums, &bytes);
            call.read = 0..0;
            call.write = 0..0;
            call.initialized = false;
            assert_eq!(cov.run(call, &mut bytes), expected);
        }
    }
}

#[test]
fn evaluator_errors_are_separate_from_status() {
    let mut bytes = [0x55; 32];
    // Sample zero is the sole candidate, including at the shifted address.
    bytes[8..17].fill(0);
    let peek = Call::new("peek", &[1, 1, 0, 1, 1], &bytes);
    let put = Call::new("push", &[1, 1, 0, 0, 0, 1], &bytes);
    for (call, err) in [
        (
            Call {
                read: 0..0,
                ..peek.clone()
            },
            "contract.effect",
        ),
        (
            Call {
                write: 0..0,
                ..put.clone()
            },
            "contract.effect",
        ),
        (
            Call {
                initialized: false,
                ..peek.clone()
            },
            "memory.uninitialized",
        ),
        (Call { offset: 9, ..peek }, "memory.alignment"),
        (Call { fuel: 1, ..put }, "unresolved.step-budget"),
    ] {
        let mut m = call.machine(&bytes);
        assert_eq!(m.run_isolated(call.fuel).unwrap_err().0, err);
        assert!(m.result(0).is_none());
        assert_eq!(m.allocation(1).unwrap().bytes(), &bytes);
    }
}
