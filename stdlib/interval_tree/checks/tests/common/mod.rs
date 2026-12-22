pub mod model;
use crate::subject::{contracts, source};
use model::{Call, Op::*};
use std::collections::BTreeMap;
use trame_systems_ir_provisional::{
    Module,
    machine::{Allocation, Data, Effects, Machine, Pointer, Range},
};
const NAME: &str = "interval_tree";
pub const LIMIT: u64 = 200_000;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Normal,
    NoRead,
    NoWrite,
    Uninit,
    Misaligned,
    Budget(u64),
}

impl Mode {
    pub fn limit(self) -> u64 {
        if let Self::Budget(x) = self { x } else { LIMIT }
    }
}

pub fn machine(Call(c, n, r, op): Call, tree: &[u8], out: &[u8], mode: Mode) -> Machine {
    let mut module = Module::decode(source(NAME)).unwrap();
    let pointer = |allocation| {
        Data::Ptr(Pointer {
            allocation,
            offset: 8,
        })
    };
    let u = |v| Data::integer("u64", v).unwrap();
    let mut args = vec![pointer(1), u(c), u(n), u(r)];
    let (entry, a, b) = match op {
        Put(l, h, _) => ("put", l, h),
        Remove(l, id) => ("remove", l, id),
        Get(l, id) => ("get", l, id),
        First(a, b) => ("first_overlap", a, b),
        Collect(a, b, _) => ("collect", a, b),
    };
    module.entry = entry.into();
    args.extend([u(a), u(b)]);
    if let Put(_, _, id) = op {
        args.push(u(id));
    }
    if let Collect(_, _, cap) = op {
        args.extend([pointer(2), u(cap)]);
    }
    let alloc = BTreeMap::from([
        (
            1,
            Allocation::owned(
                tree.to_vec(),
                mode != Mode::Uninit,
                if mode == Mode::Misaligned { 4 } else { 8 },
                0,
            )
            .unwrap(),
        ),
        (2, Allocation::owned(out.to_vec(), false, 8, 0).unwrap()),
    ]);
    let range = Range {
        allocation: 1,
        start: 8,
        end: tree.len() as u64 - 8,
    };
    let reads = if mode == Mode::NoRead || n == 0 {
        vec![]
    } else {
        vec![range.clone()]
    };
    let writes = match op {
        _ if mode == Mode::NoWrite => vec![],
        Put(..) | Remove(..) => vec![range],
        Collect(_, _, cap) => vec![Range {
            allocation: 2,
            start: 8,
            end: 8 + 24 * cap.min((out.len() as u64 - 16) / 24),
        }],
        _ => vec![],
    };
    Machine::new(
        module,
        &contracts(NAME),
        args,
        alloc,
        Effects { reads, writes },
    )
    .unwrap()
}

pub fn values(m: &Machine) -> Vec<u64> {
    m.result(0)
        .unwrap()
        .iter()
        .map(|d| match d {
            Data::Int(_, v) => u64::try_from(v).unwrap(),
            _ => panic!("scalar result required"),
        })
        .collect()
}

pub fn malformed(mut run: impl FnMut(Call) -> Vec<u64>) {
    for (c, n, r) in [
        (0, 1, 1),
        (1, 0, 1),
        (2, 1, 0),
        (2, 1, 2),
        (u64::MAX / 64 + 1, 1, 1),
    ] {
        for (op, expected) in [
            (Put(4, 4, 0), vec![3, n, r, 0, 0]),
            (Remove(2, 1), vec![3, n, r, 0]),
            (Get(0, 0), vec![3, 0]),
            (First(2, 1), vec![3, 0, 0, 0]),
            (Collect(2, 1, 0), vec![3, 0]),
        ] {
            assert_eq!(run(Call(c, n, r, op)), expected);
        }
    }
    assert_eq!(run(Call(1, 1, 1, Collect(1, 1, u64::MAX / 24 + 1))), [3, 0]);
    assert_eq!(run(Call(1, 1, 1, Collect(0, 1, u64::MAX))), [3, 0]);
    assert_eq!(
        run(Call(u64::MAX / 64, 0, 0, Collect(0, 1, u64::MAX / 24))),
        [0, 0]
    );
}
