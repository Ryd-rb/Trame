//! Development signatures only. Every guest body comes from the included module.
#![forbid(unsafe_code)]
use trame_systems_ir_provisional::{
    Type,
    ir::{Contract, Contracts},
};

pub fn source(module: &str) -> &'static [u8] {
    assert_eq!(module, "adjacency");
    include_bytes!("../../adjacency.trame")
}

pub fn contracts(module: &str) -> Contracts {
    assert_eq!(module, "adjacency");
    let types = |spec: &str| {
        spec.split_whitespace()
            .map(|name| match name {
                "ptr" => Type::Ptr,
                "bool" => Type::Bool,
                _ => Type::integer(name),
            })
            .collect()
    };
    [
        ("slot", "ptr u64", "ptr"),
        ("read", "ptr u64", "u64"),
        ("write", "ptr u64 u64", ""),
        ("base", "u64 u64", "u64"),
        ("shape", "u64 u64", "bool"),
        ("init", "ptr u64 u64", "u16"),
        ("header", "ptr u64 u64", "u16 u64 u64"),
        ("walk", "ptr u64 u64 u64 u64 u64", "u16 u64 u64 u64 u64"),
        (
            "lookup",
            "ptr u64 u64 u64 u64 u64",
            "u16 u64 u64 u64 u64 u64 u64",
        ),
        ("has", "ptr u64 u64 u64 u64", "u16 u64"),
        ("degree", "ptr u64 u64 u64", "u16 u64"),
        ("remove", "ptr u64 u64 u64 u64", "u16 u64"),
        ("add", "ptr u64 u64 u64 u64", "u16 u64"),
        ("audit", "ptr u64 u64 u64", "u16"),
        ("bfs", "ptr u64 u64 u64 ptr ptr u64", "u16 u64"),
    ]
    .into_iter()
    .map(|(name, input, output)| {
        (
            format!("{name}_contract"),
            Contract {
                inputs: types(input),
                outputs: types(output),
                ..Contract::default()
            },
        )
    })
    .collect()
}
