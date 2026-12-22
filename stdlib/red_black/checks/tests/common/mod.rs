use super::subject;
use std::collections::{BTreeMap, BTreeSet};
use trame_systems_ir_provisional::{
    Module,
    ir::Contracts,
    machine::{Allocation, Data, Effects, Machine, Pointer, Range},
};

pub const OFFSET: usize = 8;
pub const LIMIT: u64 = 200_000;
pub const CAP_MAX: u64 = u64::MAX / 40;
pub const OPS: [&str; 6] = [
    "insert",
    "remove",
    "contains",
    "lower_bound",
    "first",
    "last",
];

#[derive(Debug, Clone, Copy)]
pub struct Call {
    pub op: &'static str,
    pub c: u64,
    pub n: u64,
    pub root: u64,
    pub key: u64,
}
impl Call {
    pub fn edit(self) -> bool {
        matches!(self.op, "insert" | "remove")
    }
}
#[derive(Clone, Copy)]
pub struct Access {
    pub offset: usize,
    pub init: bool,
    pub read: bool,
    pub write: bool,
    pub fuel: u64,
}
impl Access {
    pub fn normal(req: Call) -> Self {
        Self {
            offset: OFFSET,
            init: true,
            read: true,
            write: req.edit(),
            fuel: LIMIT,
        }
    }
}
pub struct Interpreter {
    module: Module,
    contracts: Contracts,
}
impl Interpreter {
    pub fn new() -> Self {
        let module = Module::decode(subject::source("red_black")).unwrap();
        assert_eq!(module.name, "red_black");
        assert_eq!(module.entry, "insert");
        let contracts = subject::contracts("red_black");
        module.validate(&contracts).unwrap();
        Self { module, contracts }
    }
    pub fn run(&self, q: Call, bytes: &[u8], access: Access) -> (Machine, Result<(), String>) {
        let mut m = self.module.clone();
        m.entry = q.op.into();
        let mut args = vec![Data::Ptr(Pointer {
            allocation: 1,
            offset: access.offset as u64,
        })];
        for v in [q.c, q.n, q.root] {
            args.push(Data::integer("u64", v).unwrap())
        }
        if !matches!(q.op, "first" | "last") {
            args.push(Data::integer("u64", q.key).unwrap())
        }
        let range = Range {
            allocation: 1,
            start: OFFSET as u64,
            end: (bytes.len() - OFFSET) as u64,
        };
        let effects = Effects {
            reads: if access.read {
                vec![range.clone()]
            } else {
                vec![]
            },
            writes: if access.write { vec![range] } else { vec![] },
        };
        let allocation = Allocation::owned(bytes.to_vec(), access.init, 8, 0).unwrap();
        let mut vm = Machine::new(
            m,
            &self.contracts,
            args,
            BTreeMap::from([(1, allocation)]),
            effects,
        )
        .unwrap();
        let result = vm.run_isolated(access.fuel).map_err(|e| e.0);
        (vm, result)
    }
}
pub fn result(vm: &Machine) -> Vec<u64> {
    vm.result(0)
        .unwrap()
        .iter()
        .map(|v| match v {
            Data::Int(_, n) => u64::try_from(n).unwrap(),
            _ => panic!("expected scalar output"),
        })
        .collect()
}

pub fn record(bytes: &[u8], id: u64) -> [u64; 5] {
    let start = OFFSET + 40 * (usize::try_from(id).unwrap() - 1);
    std::array::from_fn(|j| {
        let i = start + 8 * j;
        u64::from_le_bytes(bytes[i..i + 8].try_into().unwrap())
    })
}

// This traversal is independent of the subject's search and repair helpers.
pub fn invariant(bytes: &[u8], n: u64, root: u64, model: &BTreeSet<u64>) {
    struct Walk<'a> {
        bytes: &'a [u8],
        seen: Vec<bool>,
        keys: Vec<u64>,
    }
    impl Walk<'_> {
        fn visit(&mut self, id: u64, parent: u64, red_parent: bool) -> usize {
            if id == 0 {
                return 1;
            }
            let i = usize::try_from(id).unwrap() - 1;
            assert!(
                i < self.seen.len() && !self.seen[i],
                "bad or duplicate ID {id}"
            );
            self.seen[i] = true;
            let [key, l, r, up, color] = record(self.bytes, id);
            assert_eq!(parent, up, "parent of {id}");
            assert!(color <= 1 && !(red_parent && color == 1));
            if up == 0 {
                assert_eq!(color, 0, "red root")
            }
            let left = self.visit(l, id, color == 1);
            assert!(self.keys.last().is_none_or(|k| *k < key), "order at {id}");
            self.keys.push(key);
            let right = self.visit(r, id, color == 1);
            assert_eq!(left, right, "black heights at {id}");
            left + usize::from(color == 0)
        }
    }
    assert_eq!(n, model.len() as u64);
    assert_eq!(root == 0, n == 0);
    let mut walk = Walk {
        bytes,
        seen: vec![false; model.len()],
        keys: Vec::new(),
    };
    walk.visit(root, 0, false);
    assert!(walk.seen.iter().all(|&b| b));
    assert!(walk.keys.iter().copied().eq(model.iter().copied()));
}

pub fn malformed(mut run: impl FnMut(Call, &mut [u8]) -> Vec<u64>) {
    for op in OPS {
        for (c, n, root) in [
            (0, 1, 1),
            (1, 1, 2),
            (1, 1, 0),
            (1, 0, 1),
            (CAP_MAX + 1, 0, 0),
            (u64::MAX, 0, 0),
        ] {
            let q = Call {
                op,
                c,
                n,
                root,
                key: 0,
            };
            let mut storage = [0xa5; 16];
            let out = run(q, &mut storage);
            assert_eq!(storage, [0xa5; 16]);
            assert_eq!(
                out,
                if q.edit() {
                    vec![3, n, root, 0]
                } else {
                    vec![3, 0]
                },
                "{q:?}"
            );
        }
    }
}

pub struct State {
    pub bytes: Vec<u8>,
    pub n: u64,
    pub root: u64,
    model: BTreeSet<u64>,
    c: u64,
}
impl State {
    pub fn new(cap: usize) -> Self {
        Self {
            bytes: vec![0xa5; 16 + cap * 40],
            n: 0,
            root: 0,
            model: BTreeSet::new(),
            c: cap as u64,
        }
    }
    pub fn change(
        &mut self,
        add: bool,
        key: u64,
        mut run: impl FnMut(Call, &mut [u8]) -> Vec<u64>,
    ) {
        let mut q = Call {
            op: if add { "insert" } else { "remove" },
            c: self.c,
            n: self.n,
            root: self.root,
            key,
        };
        let old = self.bytes.clone();
        let (status, changed) = if add {
            if self.n == self.c && !self.model.contains(&key) {
                (2, false)
            } else {
                (0, self.model.insert(key))
            }
        } else if self.model.remove(&key) {
            (0, true)
        } else {
            (1, false)
        };
        let out = run(q, &mut self.bytes);
        let len = self.model.len() as u64;
        assert_eq!(out, [status, len, out[2], u64::from(changed)], "{q:?}");
        if !changed {
            assert_eq!(out[2], self.root);
            assert_eq!(old, self.bytes)
        }
        self.n = len;
        self.root = out[2];
        assert_eq!(&self.bytes[..OFFSET], &old[..OFFSET]);
        let end = OFFSET + 40 * q.n.max(len) as usize;
        assert_eq!(
            &self.bytes[end..],
            &old[end..],
            "write beyond touched records"
        );
        invariant(&self.bytes, len, self.root, &self.model);
        q.n = len;
        q.root = self.root;
        let snapshot = self.bytes.clone();
        let mut query = |op, k, value: Option<u64>| {
            let call = Call { op, key: k, ..q };
            let actual = run(call, &mut self.bytes);
            assert_eq!(
                actual,
                [u64::from(value.is_none()), value.unwrap_or(0)],
                "{call:?}"
            );
            assert_eq!(self.bytes, snapshot, "query wrote memory");
        };
        query("first", 0, self.model.first().copied());
        query("last", 0, self.model.last().copied());
        query("contains", key, self.model.contains(&key).then_some(1));
        for k in [
            0,
            key.saturating_sub(1),
            key,
            key.saturating_add(1),
            u64::MAX,
        ] {
            query("lower_bound", k, self.model.range(k..).next().copied());
        }
    }
}
