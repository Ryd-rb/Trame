//! Development bootstrap. All index algorithms reside in the adjacent Trame files.
use std::collections::BTreeMap;
use trame_systems_ir_provisional::{
    Module, Type,
    ir::{Contract, Contracts},
    machine::{Allocation, Data, Effects, Machine, Pointer, Range},
};
pub fn source(module: &str) -> &'static [u8] {
    match module {
        "radix_prefix" => include_bytes!("../../radix_prefix.trame"),
        "sparse_min" => include_bytes!("../../sparse_min.trame"),
        _ => panic!("unknown index module"),
    }
}
pub fn contracts(module: &str) -> Contracts {
    let mut specs = vec![
        ("slot", "ptr u64", "ptr"),
        ("read", "ptr u64", "u64"),
        ("write", "ptr u64 u64", ""),
    ];
    match module {
        "radix_prefix" => specs.extend([
            ("shape", "u64 u64 u64 u64", "bool"),
            ("node_read", "ptr u64 u64", "u64"),
            ("node_write", "ptr u64 u64 u64", ""),
            ("zero_node", "ptr u64", ""),
            ("branch", "u64 u64", "u64"),
            ("init", "ptr u64", "u16 u64"),
            ("walk", "ptr u64 u64 u64", "u16 u64 u64"),
            ("put", "ptr u64 u64 u64 u64 u64", "u16 u64 u64"),
            ("get", "ptr u64 u64 u64 u64", "u16 u64 u64"),
            ("longest", "ptr u64 u64 u64", "u16 u64 u64"),
        ]),
        "sparse_min" => specs.extend([
            ("shape", "u64 u64", "u16 u64 u64"),
            ("choose", "ptr u64 u64", "u64"),
            ("build", "ptr ptr u64 u64", "u16 u64"),
            ("query", "ptr ptr u64 u64 u64 u64", "u16 u64 u64"),
        ]),
        _ => panic!("unknown index module"),
    }
    let types = |s: &str| {
        s.split_whitespace()
            .map(|t| match t {
                "ptr" => Type::Ptr,
                "bool" => Type::Bool,
                _ => Type::integer(t),
            })
            .collect()
    };
    specs
        .into_iter()
        .map(|(n, i, o)| {
            (
                format!("{n}_contract"),
                Contract {
                    inputs: types(i),
                    outputs: types(o),
                    ..Contract::default()
                },
            )
        })
        .collect()
}
pub fn uint(n: u64) -> Data {
    Data::integer("u64", n).unwrap()
}
pub fn pointer(id: u64) -> Data {
    Data::Ptr(Pointer {
        allocation: id,
        offset: 8,
    })
}
/// Explicit allocation/effect registry. Eight guard bytes surround each caller buffer.
pub fn execute(
    module: &str,
    function: &str,
    args: Vec<Data>,
    buffers: &[Vec<u64>],
    read: bool,
    write: bool,
) -> trame_systems_ir_provisional::Result<Machine> {
    let mut m = Module::decode(source(module))?;
    m.entry = function.into(); // Test-only entry selection; source bytes stay unchanged.
    let mut allocations = BTreeMap::new();
    let mut ranges = vec![];
    for (i, words) in buffers.iter().enumerate() {
        let id = i as u64 + 1;
        let mut bytes = vec![0xa5; 8];
        for word in words {
            bytes.extend_from_slice(&word.to_le_bytes());
        }
        bytes.extend_from_slice(&[0xa5; 8]);
        ranges.push(Range {
            allocation: id,
            start: 8,
            end: bytes.len() as u64 - 8,
        });
        allocations.insert(id, Allocation::owned(bytes, true, 8, 0)?);
    }
    let effects = Effects {
        reads: if read { ranges.clone() } else { vec![] },
        writes: if write { ranges } else { vec![] },
    };
    let mut machine = Machine::new(m, &contracts(module), args, allocations, effects)?;
    machine.run_isolated(2_000_000)?;
    for i in 0..buffers.len() {
        let bytes = machine.allocation(i as u64 + 1).unwrap().bytes();
        assert_eq!(&bytes[..8], &[0xa5; 8]);
        assert_eq!(&bytes[bytes.len() - 8..], &[0xa5; 8]);
    }
    Ok(machine)
}
#[cfg(test)]
mod tests;
