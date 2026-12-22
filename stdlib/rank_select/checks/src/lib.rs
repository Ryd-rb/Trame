//! Exact-byte registry and bounded, private UM-S test driver.
#![forbid(unsafe_code)]
use std::{collections::BTreeMap, sync::OnceLock};
use trame_systems_ir_provisional::{
    Module, Result, Type,
    ir::{Contract, Contracts},
    machine::{Allocation, Data, Effects, Machine, Pointer, Range},
};

pub fn source(module: &str) -> &'static [u8] {
    assert_eq!(module, "rank_select");
    include_bytes!("../../rank_select.trame")
}

pub fn contracts(module: &str) -> Contracts {
    assert_eq!(module, "rank_select");
    let specs = [
        ("shape", "u64 u64", "u16 u64 u64"),
        ("slot", "ptr u64", "ptr"),
        ("read", "ptr u64", "u64"),
        ("write", "ptr u64 u64", ""),
        ("population", "u64", "u64"),
        ("low", "u64 u64", "u64"),
        ("word", "ptr u64 u64 bool", "u64"),
        ("block", "ptr u64 u64 u64", "u64 u64"),
        ("build", "ptr ptr u64 u64", "u16 u64"),
        ("prefix", "ptr u64 u64 bool", "u64"),
        ("local", "ptr u64 u64", "u64"),
        ("rank", "ptr ptr u64 u64 u64 bool", "u16 u64"),
        ("within", "u64 u64", "u64"),
        ("locate", "ptr u64 u64 bool", "u64 u64"),
        ("select_bit", "ptr ptr u64 u64 u64 bool", "u16 u64"),
        ("rank1", "ptr ptr u64 u64 u64", "u16 u64"),
        ("rank0", "ptr ptr u64 u64 u64", "u16 u64"),
        ("select1", "ptr ptr u64 u64 u64", "u16 u64"),
        ("select0", "ptr ptr u64 u64 u64", "u16 u64"),
    ];
    let types = |spec: &str| {
        spec.split_whitespace()
            .map(|t| match t {
                "ptr" => Type::Ptr,
                "bool" => Type::Bool,
                _ => Type::integer(t),
            })
            .collect()
    };
    specs
        .into_iter()
        .map(|(name, ins, outs)| {
            (
                format!("{name}_contract"),
                Contract {
                    inputs: types(ins),
                    outputs: types(outs),
                    ..Contract::default()
                },
            )
        })
        .collect()
}

/// Half-open byte grants. Empty ranges confer no access. Tests keep p and q
/// in distinct allocations and inspect private state even after a fault.
#[derive(Clone)]
pub struct Buffer {
    pub bytes: Vec<u8>,
    pub offset: u64,
    pub alignment: u64,
    pub initialized: bool,
    pub read: std::ops::Range<usize>,
    pub write: std::ops::Range<usize>,
}

impl Buffer {
    pub fn guarded(words: &[u64], output: bool) -> Self {
        let mut bytes = vec![0xa5; 8];
        bytes.extend(words.iter().flat_map(|x| x.to_le_bytes()));
        let body = 8..bytes.len();
        bytes.extend([0x5a; 8]);
        Self {
            bytes,
            offset: 8,
            alignment: 8,
            initialized: !output,
            read: if output { 0..0 } else { body.clone() },
            write: if output { body } else { 0..0 },
        }
    }
}

pub const LIMIT: u64 = 100_000;

/// The returned isolated machine has not yet run. Its entry is selected
/// after decoding. Machine::new validates the entire module on each call.
pub fn prepare(entry: &str, scalars: &[u64], buffers: &[Buffer; 2]) -> Result<Machine> {
    static CODE: OnceLock<Module> = OnceLock::new();
    let mut module = CODE
        .get_or_init(|| Module::decode(source("rank_select")).unwrap())
        .clone();
    module.entry = entry.into();
    let mut allocations = BTreeMap::new();
    let mut args = vec![];
    let mut effects = Effects {
        reads: vec![],
        writes: vec![],
    };
    for (i, b) in buffers.iter().enumerate() {
        let id = i as u64 + 1;
        allocations.insert(
            id,
            Allocation::owned(b.bytes.clone(), b.initialized, b.alignment, 0)?,
        );
        args.push(Data::Ptr(Pointer {
            allocation: id,
            offset: b.offset,
        }));
        for (r, grants) in [
            (&b.read, &mut effects.reads),
            (&b.write, &mut effects.writes),
        ] {
            if !r.is_empty() {
                grants.push(Range {
                    allocation: id,
                    start: r.start as u64,
                    end: r.end as u64,
                });
            }
        }
    }
    for &arg in scalars {
        args.push(Data::integer("u64", arg)?);
    }
    Machine::new(
        module,
        &contracts("rank_select"),
        args,
        allocations,
        effects,
    )
}

pub fn result(machine: &Machine) -> (u16, u64) {
    let [Data::Int(_, rc), Data::Int(_, value)] = machine.result(0).expect("completed call") else {
        panic!("expected two integer results")
    };
    (rc.try_into().unwrap(), value.try_into().unwrap())
}

pub fn execute(entry: &str, scalars: &[u64], buffers: &[Buffer; 2]) -> Result<Machine> {
    let mut m = prepare(entry, scalars, buffers)?;
    m.run_isolated(LIMIT)?;
    Ok(m)
}
