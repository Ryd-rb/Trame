//! Typed development contracts for the closed indexed heap.
#![forbid(unsafe_code)]
use trame_systems_ir_provisional::{
    Type,
    ir::{Contract, Contracts},
};

pub fn source(module: &str) -> &'static [u8] {
    assert_eq!(module, "indexed_heap");
    include_bytes!("../../indexed_heap.trame")
}

pub fn contracts(module: &str) -> Contracts {
    assert_eq!(module, "indexed_heap");
    let types = |spec: &str| {
        spec.split_whitespace()
            .map(|name| match name {
                "ptr" => Type::Ptr,
                "bool" => Type::Bool,
                t => Type::integer(t),
            })
            .collect()
    };
    [
        ("shape", "u64 u64 u64 u64", "bool"),
        ("slot", "ptr u64", "ptr"),
        ("read", "ptr u64", "u64"),
        ("write", "ptr u64 u64", ""),
        ("less", "u64 u64 u64 u64", "bool"),
        ("place", "ptr ptr u64 u64", ""),
        ("sift_up", "ptr ptr ptr u64 u64 u64 u64", ""),
        ("min_child", "ptr ptr u64 u64", "u64 u64 u64"),
        ("sift_down", "ptr ptr ptr u64 u64 u64 u64 u64", ""),
        ("erase", "ptr ptr ptr u64 u64 u64 u64", "u64 u64"),
        ("init", "ptr u64", "u16"),
        ("insert", "ptr ptr ptr u64 u64 u64 u64 u64 u64", "u16 u64"),
        (
            "decrease",
            "ptr ptr ptr u64 u64 u64 u64 u64 u64",
            "u16 u64 u64",
        ),
        ("peek", "ptr ptr ptr u64 u64 u64 u64", "u16 u64 u64"),
        ("pop", "ptr ptr ptr u64 u64 u64 u64", "u16 u64 u64 u64"),
        ("remove", "ptr ptr ptr u64 u64 u64 u64 u64", "u16 u64 u64"),
        ("contains", "ptr ptr ptr u64 u64 u64 u64 u64", "u16 u64"),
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
