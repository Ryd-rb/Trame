//! Development signatures only. All operations execute from the compact source.
#![forbid(unsafe_code)]
use trame_systems_ir_provisional::{
    Type,
    ir::{Contract, Contracts},
};

pub fn source(module: &str) -> &'static [u8] {
    assert_eq!(module, "robin_map");
    include_bytes!("../../robin_map.trame")
}

pub fn contracts(module: &str) -> Contracts {
    assert_eq!(module, "robin_map");
    let types = |spec: &str| {
        spec.split_ascii_whitespace()
            .map(|name| match name {
                "ptr" => Type::Ptr,
                _ => Type::integer(name),
            })
            .collect()
    };
    [
        ("slot", "ptr u64", "ptr"),
        ("next", "u64 u64", "u64"),
        ("payload", "ptr u64 u64 u64", ""),
        ("clear", "ptr u64", "u16"),
        ("seek", "ptr u64 u64", "u16 u64 u64"),
        ("gap_after", "ptr u64 u64 u64", "u64"),
        ("place", "ptr u64 u64 u64 u64 u64 u64", ""),
        ("put", "ptr u64 u64 u64", "u16 u64 u64"),
        ("lookup", "ptr u64 u64", "u16 u64 u64"),
        ("get", "ptr u64 u64", "u16 u64"),
        ("remove", "ptr u64 u64", "u16 u64"),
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
