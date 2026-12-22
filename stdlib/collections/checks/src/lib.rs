//! Development bootstrap only. Library algorithms reside exclusively in ../*.trame.
use std::collections::BTreeMap;
use trame_systems_ir_provisional::{
    Module, Type,
    ir::{Contract, Contracts},
    machine::{Allocation, Data, Effects, Machine, Pointer, Range},
};

pub fn contracts(module: &str) -> Contracts {
    let mut specs = vec![
        ("shape", "u64 u64", "bool"),
        ("slot", "ptr u64", "ptr"),
        ("read", "ptr u64", "u64"),
        ("write", "ptr u64 u64", ""),
    ];
    match module {
        "vector" => specs.extend([
            ("get", "ptr u64 u64 u64", "u16 u64 u64"),
            ("set", "ptr u64 u64 u64 u64", "u16 u64 u64"),
            ("push", "ptr u64 u64 u64", "u16 u64 u64"),
            ("pop", "ptr u64 u64", "u16 u64 u64"),
            ("insert", "ptr u64 u64 u64 u64", "u16 u64 u64"),
            ("remove", "ptr u64 u64 u64", "u16 u64 u64"),
            ("find", "ptr u64 u64 u64", "u16 u64 u64"),
            ("lower_bound", "ptr u64 u64 u64", "u16 u64 u64"),
            ("set_insert", "ptr u64 u64 u64", "u16 u64 u64"),
            ("set_remove", "ptr u64 u64 u64", "u16 u64 u64"),
            ("set_contains", "ptr u64 u64 u64", "u16 u64 u64"),
        ]),
        "deque" => specs.extend([
            ("ring_index", "u64 u64 u64", "u64"),
            ("push_back", "ptr u64 u64 u64 u64", "u16 u64 u64 u64"),
            ("push_front", "ptr u64 u64 u64 u64", "u16 u64 u64 u64"),
            ("pop_back", "ptr u64 u64 u64", "u16 u64 u64 u64"),
            ("pop_front", "ptr u64 u64 u64", "u16 u64 u64 u64"),
            ("get", "ptr u64 u64 u64 u64", "u16 u64 u64 u64"),
        ]),
        "heap" => specs.extend([
            ("sift_up", "ptr u64 u64", ""),
            ("sift_down", "ptr u64 u64 u64", ""),
            ("push", "ptr u64 u64 u64", "u16 u64 u64"),
            ("pop", "ptr u64 u64", "u16 u64 u64"),
            ("peek", "ptr u64 u64", "u16 u64 u64"),
            ("replace", "ptr u64 u64 u64", "u16 u64 u64"),
        ]),
        "ordered_map" => specs.extend([
            ("lower_bound", "ptr u64 u64 u64", "u16 u64 u64"),
            ("get", "ptr ptr u64 u64 u64", "u16 u64 u64"),
            ("put", "ptr ptr u64 u64 u64 u64", "u16 u64 u64"),
            ("remove", "ptr ptr u64 u64 u64", "u16 u64 u64"),
        ]),
        "bitset" => specs.extend([
            ("test", "ptr u64 u64", "u16 u64"),
            ("assign", "ptr u64 u64 bool", "u16 u64"),
            ("toggle", "ptr u64 u64", "u16 u64"),
            ("clear", "ptr u64", "u16 u64"),
            ("count", "ptr u64", "u16 u64"),
            ("union", "ptr ptr u64", "u16 u64"),
            ("intersection", "ptr ptr u64", "u16 u64"),
            ("difference", "ptr ptr u64", "u16 u64"),
            ("symmetric_difference", "ptr ptr u64", "u16 u64"),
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
        "vector" => include_bytes!("../../vector.trame"),
        "deque" => include_bytes!("../../deque.trame"),
        "heap" => include_bytes!("../../heap.trame"),
        "ordered_map" => include_bytes!("../../ordered_map.trame"),
        "bitset" => include_bytes!("../../bitset.trame"),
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
    machine.run_isolated(200_000)?;
    for i in 0..buffers.len() {
        let bytes = machine.allocation(i as u64 + 1).unwrap().bytes();
        assert_eq!(&bytes[..8], &[0xa5; 8]);
        assert_eq!(&bytes[bytes.len() - 8..], &[0xa5; 8]);
    }
    Ok(machine)
}
#[cfg(test)]
mod tests;
