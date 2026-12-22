//! Typed development boundary. The guest owns all seven operations.
#![forbid(unsafe_code)]
use trame_systems_ir_provisional::{
    Type,
    ir::{Contract, Contracts},
};

pub fn source(module: &str) -> &'static [u8] {
    assert_eq!(module, "rollback_dsu");
    include_bytes!("../../rollback_dsu.trame")
}

pub fn contracts(module: &str) -> Contracts {
    assert_eq!(module, "rollback_dsu");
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
        ("slot", "ptr u64", "ptr"),
        ("read", "ptr u64", "u64"),
        ("write", "ptr u64 u64", ""),
        ("shape", "u64 u64 u64", "bool"),
        ("root", "ptr ptr u64 u64", "u16 u64 u64"),
        ("record", "ptr u64", "u64 u64 u64 u64"),
        ("valid", "ptr ptr u64 u64 u64 u64 u64 bool", "bool"),
        ("init", "ptr ptr u64", "u16"),
        ("find", "ptr ptr u64 u64", "u16 u64"),
        ("same", "ptr ptr u64 u64 u64", "u16 u64"),
        ("component_size", "ptr ptr u64 u64", "u16 u64"),
        ("snapshot", "u64", "u16 u64"),
        ("union", "ptr ptr ptr u64 u64 u64 u64 u64", "u16 u64 u64"),
        ("rollback", "ptr ptr ptr u64 u64 u64 u64", "u16 u64 u64"),
    ]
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
