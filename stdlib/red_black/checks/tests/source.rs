#![forbid(unsafe_code)]
use trame_red_black_checks as subject;
mod common;
use common::*;
use trame_systems_ir_provisional::machine::Effect;

#[test]
fn guarded_source_histories() {
    assert_eq!(
        subject::source("red_black"),
        include_bytes!("../../red_black.trame")
    );
    let source = Interpreter::new();
    let run = |q: Call, b: &mut [u8]| {
        let (vm, outcome) = source.run(q, b, Access::normal(q));
        outcome.unwrap();
        b.copy_from_slice(vm.allocation(1).unwrap().bytes());
        result(&vm)
    };
    let mut empty = State::new(0);
    empty.change(false, 0, run);
    empty.change(true, u64::MAX, run);
    for reverse in [false, true] {
        let mut tree = State::new(9);
        let mut keys = [0, 2, 4, 6, 8, 10, 12, 14, u64::MAX];
        if reverse {
            keys.reverse()
        }
        for k in keys {
            tree.change(true, k, run)
        }
        tree.change(true, keys[0], run);
        tree.change(true, 3, run);
        tree.change(false, 7, run);
        for i in [3, 0, 7, 5, 4, 1, 2, 6, 8] {
            tree.change(false, keys[i], run)
        }
        tree.change(true, 0, run);
        tree.change(false, 0, run);
    }
    let orders = [
        [0, 3, 7],
        [0, 7, 3],
        [3, 0, 7],
        [3, 7, 0],
        [7, 0, 3],
        [7, 3, 0],
    ];
    for insertion in orders {
        for deletion in orders {
            let mut s = State::new(3);
            for k in insertion {
                s.change(true, k, run);
            }
            for k in deletion {
                s.change(false, k, run);
            }
        }
    }
    let mut s = State::new(12);
    let mut x = 1307u64;
    for _ in 0..96 {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1);
        s.change(x >> 63 != 0, (x % 19) * 5, run);
    }
}

#[test]
fn scalars_precede_effects() {
    let source = Interpreter::new();
    malformed(|q, b| {
        let (vm, out) = source.run(
            q,
            b,
            Access {
                init: false,
                read: false,
                write: false,
                ..Access::normal(q)
            },
        );
        out.unwrap();
        assert!(
            !vm.trace()
                .iter()
                .any(|e| matches!(e.effect, Effect::Load(..) | Effect::Store(..)))
        );
        assert_eq!(vm.allocation(1).unwrap().bytes(), b);
        result(&vm)
    });
    let q = Call {
        op: "first",
        c: CAP_MAX,
        n: 0,
        root: 0,
        key: 0,
    };
    let (vm, status) = source.run(q, &[0; 16], Access::normal(q));
    status.unwrap();
    assert_eq!(result(&vm), [1, 0]);
}

#[test]
fn rights_initialization_and_bounds() {
    let src = Interpreter::new();
    let q = Call {
        op: "insert",
        c: 2,
        n: 0,
        root: 0,
        key: 19,
    };
    let a = Access {
        init: false,
        read: false,
        ..Access::normal(q)
    };
    let b = [0x5a; 96];
    let (m, out) = src.run(q, &b, a);
    out.unwrap();
    assert_eq!(result(&m), [0, 1, 1, 1]);
    let bytes = m.allocation(1).unwrap().bytes();
    assert_eq!(record(bytes, 1), [19, 0, 0, 0, 0]);
    assert_eq!(bytes[48..], b[48..]);
    let check = |req, bytes: &[u8], access, error: &str| {
        let (m, r) = src.run(req, bytes, access);
        assert_eq!(r.unwrap_err(), error);
        assert_eq!(m.allocation(1).unwrap().bytes(), bytes);
    };
    check(q, &b, Access { write: false, ..a }, "contract.effect");
    check(q, &b, Access { offset: 9, ..a }, "memory.alignment");
    check(q, &b[..16], a, "contract.effect");
    let read = Call {
        op: "contains",
        n: 1,
        root: 1,
        ..q
    };
    let normal = Access::normal(read);
    check(
        read,
        bytes,
        Access {
            init: false,
            ..normal
        },
        "memory.uninitialized",
    );
    check(
        read,
        bytes,
        Access {
            read: false,
            ..normal
        },
        "contract.effect",
    );
    check(
        read,
        &b[..16],
        Access {
            offset: 16,
            ..normal
        },
        "memory.bounds",
    );
    let (m, r) = src.run(read, bytes, normal);
    r.unwrap();
    assert_eq!(result(&m), [0, 1]);
    assert_eq!(m.allocation(1).unwrap().bytes(), bytes);
}
