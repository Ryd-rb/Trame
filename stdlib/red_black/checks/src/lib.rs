//! Exact compact module and type declarations for the provisional evaluators.
#![forbid(unsafe_code)]
use trame_systems_ir_provisional::{
    Type,
    ir::{Contract, Contracts},
};

pub fn source(module: &str) -> &'static [u8] {
    assert_eq!(module, "red_black");
    include_bytes!("../../red_black.trame")
}

pub fn contracts(module: &str) -> Contracts {
    assert_eq!(module, "red_black");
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
        ("address", "ptr u64 u64", "ptr"),
        ("get", "ptr u64 u64", "u64"),
        ("put", "ptr u64 u64 u64", ""),
        ("shape", "u64 u64 u64", "bool"),
        ("red", "ptr u64", "bool"),
        ("side", "ptr u64 u64", "u64"),
        ("adopt", "ptr u64 u64", ""),
        ("replace", "ptr u64 u64 u64 u64", "u64 u64"),
        ("turn", "ptr u64 u64 u64", "u64"),
        ("seek", "ptr u64 u64", "u64 u64 u64 u64"),
        ("contains", "ptr u64 u64 u64 u64", "u16 u64"),
        ("lower_bound", "ptr u64 u64 u64 u64", "u16 u64"),
        ("walk", "ptr u64 u64", "u64"),
        ("extreme", "ptr u64 u64 u64 u64", "u16 u64"),
        ("first", "ptr u64 u64 u64", "u16 u64"),
        ("last", "ptr u64 u64 u64", "u16 u64"),
        ("rise", "ptr u64 u64 u64", "u64"),
        ("insert", "ptr u64 u64 u64 u64", "u16 u64 u64 u64"),
        ("repair", "ptr u64 u64 u64", "u64"),
        ("unlink", "ptr u64 u64 u64", "u64"),
        ("compact", "ptr u64 u64 u64", "u64"),
        ("remove", "ptr u64 u64 u64 u64", "u16 u64 u64 u64"),
    ]
    .into_iter()
    .map(|(name, ins, outs)| {
        (
            format!("{name}_contract"),
            Contract {
                inputs: types(ins),
                outputs: types(outs),
                ..Default::default()
            },
        )
    })
    .collect()
}
