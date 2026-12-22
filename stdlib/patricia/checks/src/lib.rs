//! Typed registry and bounded execution of the adjacent compact program.
#![forbid(unsafe_code)]
use trame_systems_ir_provisional::{
    Module, Result, Type,
    ir::{Contract, Contracts},
    machine::{Allocation, Data, Effects, Machine, Pointer, Range},
};

pub fn source(module: &str) -> &'static [u8] {
    assert_eq!(module, "patricia");
    include_bytes!("../../patricia.trame")
}

pub fn contracts(module: &str) -> Contracts {
    assert_eq!(module, "patricia");
    let types = |spec: &str| {
        spec.split_whitespace()
            .map(|t| match t {
                "ptr" => Type::Ptr,
                "bool" => Type::Bool,
                _ => Type::integer(t),
            })
            .collect()
    };
    [
        ("valid", "u64 u64 u64", "bool"),
        ("node", "ptr u64", "ptr"),
        ("goes_left", "u64 u64", "bool"),
        ("split_bit", "u64", "u64"),
        ("descend", "ptr u64 u64", "u64 ptr"),
        ("splice_point", "ptr u64 u64", "u64 u64"),
        ("set_parent", "ptr u64 u64", ""),
        ("redirect", "ptr u64 u64 u64 u64", "u64"),
        ("make_leaf", "ptr u64 u64 u64 u64", ""),
        ("make_branch", "ptr u64 u64 u64 u64 u64", ""),
        ("find", "ptr u64 u64 u64 u64", "u16 u64 u64"),
        ("get", "ptr u64 u64 u64 u64", "u16 u64"),
        ("extreme", "ptr u64 u64 u64 u64", "u16 u64 u64"),
        ("first", "ptr u64 u64 u64", "u16 u64 u64"),
        ("last", "ptr u64 u64 u64", "u16 u64 u64"),
        ("put", "ptr u64 u64 u64 u64 u64", "u16 u64 u64 u64 u64"),
        ("close_hole", "ptr u64 u64 u64", "u64"),
        ("remove", "ptr u64 u64 u64 u64", "u16 u64 u64 u64"),
    ]
    .into_iter()
    .map(|(name, inputs, outputs)| {
        (
            format!("{name}_contract"),
            Contract {
                inputs: types(inputs),
                outputs: types(outputs),
                ..Contract::default()
            },
        )
    })
    .collect()
}

/// One isolated call with a live allocation. Retain the machine on a fault so
/// the lab can compare the completed prefix, including partial stores.
pub struct Call<'a> {
    pub entry: &'a str,
    pub args: &'a [u64],
    pub offset: u64,
    pub initialized: bool,
    pub read: std::ops::Range<u64>,
    pub write: std::ops::Range<u64>,
}

impl Call<'_> {
    pub fn machine(&self, bytes: Vec<u8>) -> Result<Machine> {
        let mut module = Module::decode(source("patricia"))?;
        module.entry = self.entry.into();
        let mut args = vec![Data::Ptr(Pointer {
            allocation: 1,
            offset: self.offset,
        })];
        for &v in self.args {
            args.push(Data::integer("u64", v)?);
        }
        let ranges = |r: &std::ops::Range<u64>| {
            if r.is_empty() {
                vec![]
            } else {
                vec![Range {
                    allocation: 1,
                    start: r.start,
                    end: r.end,
                }]
            }
        };
        Machine::new(
            module,
            &contracts("patricia"),
            args,
            [(1, Allocation::owned(bytes, self.initialized, 8, 0)?)].into(),
            Effects {
                reads: ranges(&self.read),
                writes: ranges(&self.write),
            },
        )
    }

    pub fn run(&self, bytes: Vec<u8>) -> Result<Machine> {
        let mut m = self.machine(bytes)?;
        m.run_isolated(10_000)?;
        Ok(m)
    }
}

pub fn results(m: &Machine) -> Vec<u64> {
    m.result(0)
        .expect("completed call")
        .iter()
        .map(|v| match v {
            Data::Int(_, n) => u64::try_from(n).expect("unsigned scalar"),
            _ => panic!("unexpected public result type"),
        })
        .collect()
}
