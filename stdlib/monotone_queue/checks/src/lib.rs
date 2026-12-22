//! Typed development bindings. The compact module supplies every guest operation.
#![forbid(unsafe_code)]

use trame_systems_ir_provisional::{
    Type,
    ir::{Contract, Contracts},
};

pub fn source(module: &str) -> &'static [u8] {
    assert_eq!(module, "monotone_queue");
    include_bytes!("../../monotone_queue.trame")
}

pub fn contracts(module: &str) -> Contracts {
    assert_eq!(module, "monotone_queue");
    let signatures = [
        ("shape", "u64 u64", "bool"),
        ("valid", "u64 u64 u64 u64 u64", "bool"),
        ("reset", "u64 u64", "u16 u64 u64 u64"),
        ("slot", "ptr u64", "ptr"),
        ("ring", "u64 u64 u64", "u64"),
        ("front", "ptr u64", "u64 u64"),
        ("peek", "ptr u64 u64 u64 u64 u64", "u16 u64 u64"),
        ("expire", "ptr u64 u64 u64 u64 u64", "u64 u64"),
        ("trim", "ptr u64 u64 u64 u64", "u64"),
        (
            "push",
            "ptr u64 u64 u64 u64 u64 u64",
            "u16 u64 u64 u64 u64 u64",
        ),
    ];
    let types = |spec: &str| {
        spec.split_whitespace()
            .map(|t| match t {
                "bool" => Type::Bool,
                "ptr" => Type::Ptr,
                _ => Type::integer(t),
            })
            .collect()
    };
    signatures
        .into_iter()
        .map(|(name, input, output)| {
            (
                format!("{name}_contract"),
                Contract {
                    inputs: types(input),
                    outputs: types(output),
                    ..Default::default()
                },
            )
        })
        .collect()
}

use std::ops::Range as Span;
use trame_systems_ir_provisional::{
    Module,
    machine::{Allocation, Data, Effects, Machine, Pointer, Range},
};

/// A single bounded interpreter invocation on private caller bytes.
/// The input pointer is allocation 1 at the requested offset, except for reset.
#[derive(Clone)]
pub struct Call<'a> {
    pub entry: &'static str,
    pub args: &'a [u64],
    pub offset: usize,
    pub read: Span<usize>,
    pub write: Span<usize>,
    pub initialized: bool,
    pub fuel: u64,
}

impl<'a> Call<'a> {
    pub fn new(entry: &'static str, args: &'a [u64], bytes: &[u8]) -> Self {
        let active = 8..bytes.len() - 8;
        Self {
            entry,
            args,
            offset: 8,
            read: if entry == "reset" {
                0..0
            } else {
                active.clone()
            },
            write: if entry == "push" { active } else { 0..0 },
            initialized: true,
            fuel: 50_000,
        }
    }

    pub fn machine(&self, bytes: &[u8]) -> Machine {
        let mut module = Module::decode(source("monotone_queue")).unwrap();
        module.entry = self.entry.to_owned();
        let mut inputs = vec![];
        if self.entry != "reset" {
            inputs.push(Data::Ptr(Pointer {
                allocation: 1,
                offset: self.offset as u64,
            }));
        }
        inputs.extend(self.args.iter().map(|&v| Data::integer("u64", v).unwrap()));
        let alloc = Allocation::owned(bytes.to_vec(), self.initialized, 8, 0).unwrap();
        let ranges = |r: &Span<usize>| {
            if r.is_empty() {
                vec![]
            } else {
                vec![Range {
                    allocation: 1,
                    start: r.start as u64,
                    end: r.end as u64,
                }]
            }
        };
        let effects = Effects {
            reads: ranges(&self.read),
            writes: ranges(&self.write),
        };
        Machine::new(
            module,
            &contracts("monotone_queue"),
            inputs,
            [(1, alloc)].into(),
            effects,
        )
        .unwrap()
    }
}

pub fn result(m: &Machine) -> Vec<u64> {
    m.result(0)
        .unwrap()
        .iter()
        .map(|word| match word {
            Data::Int(_, x) => u64::try_from(x).unwrap(),
            _ => panic!("unexpected guest result"),
        })
        .collect()
}
