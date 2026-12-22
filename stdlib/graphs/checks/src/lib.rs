//! Development bootstrap only. Library algorithms reside exclusively in ../*.trame.
use std::collections::BTreeMap;
use trame_systems_ir_provisional::{
    Module, Type,
    ir::{Contract, Contracts},
    machine::{Allocation, Data, Effects, Machine, Pointer, Range},
};

pub fn contracts(module: &str) -> Contracts {
    let mut specs = vec![
        ("slot", "ptr u64", "ptr"),
        ("read", "ptr u64", "u64"),
        ("write", "ptr u64 u64", ""),
    ];
    match module {
        "csr" => specs.extend([
            ("validate", "ptr ptr u64 u64", "u16"),
            ("neighbors", "ptr ptr u64 u64 u64", "u16 u64 u64"),
            ("bfs", "ptr ptr u64 u64 u64 ptr ptr u64", "u16 u64"),
        ]),
        "dense_graph" => specs.extend([
            ("shape", "u64", "bool"),
            ("mask", "u64", "u64"),
            ("init", "ptr u64", "u16"),
            ("has", "ptr u64 u64 u64", "u16 u64"),
            ("assign", "ptr u64 u64 u64 bool", "u16 u64"),
            ("closure", "ptr u64", "u16"),
            ("edge_count", "ptr u64", "u16 u64"),
        ]),
        "union_find" => specs.extend([
            ("shape", "u64", "bool"),
            ("root", "ptr ptr u64 u64", "u16 u64 u64"),
            ("compress", "ptr u64 u64", ""),
            ("init", "ptr ptr u64", "u16"),
            ("find", "ptr ptr u64 u64", "u16 u64"),
            ("union", "ptr ptr u64 u64 u64", "u16 u64 u64"),
            ("same", "ptr ptr u64 u64 u64", "u16 u64"),
            ("component_size", "ptr ptr u64 u64", "u16 u64"),
        ]),
        _ => panic!("unknown test module"),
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
pub fn source(module: &str) -> &'static [u8] {
    match module {
        "csr" => include_bytes!("../../csr.trame"),
        "dense_graph" => include_bytes!("../../dense_graph.trame"),
        "union_find" => include_bytes!("../../union_find.trame"),
        _ => panic!("unknown module"),
    }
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
    machine.run_isolated(5_000_000)?;
    for i in 0..buffers.len() {
        let bytes = machine.allocation(i as u64 + 1).unwrap().bytes();
        assert_eq!(&bytes[..8], &[0xa5; 8]);
        assert_eq!(&bytes[bytes.len() - 8..], &[0xa5; 8]);
    }
    Ok(machine)
}
#[cfg(test)]
mod tests;
