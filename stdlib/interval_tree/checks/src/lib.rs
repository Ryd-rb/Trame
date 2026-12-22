//! Typed bootstrap for the closed interval index. No host implementation.
#![forbid(unsafe_code)]
use trame_systems_ir_provisional::{
    Type,
    ir::{Contract, Contracts},
};

pub fn source(module: &str) -> &'static [u8] {
    assert_eq!(module, "interval_tree");
    include_bytes!("../../interval_tree.trame")
}
pub fn contracts(module: &str) -> Contracts {
    assert_eq!(module, "interval_tree");
    let signatures = [
        ("slot", "ptr u64", "ptr"),
        ("read", "ptr u64", "u64"),
        ("write", "ptr u64 u64", ""),
        ("field", "u64 u64", "u64"),
        ("get_field", "ptr u64 u64", "u64"),
        ("put_field", "ptr u64 u64 u64", ""),
        ("shape", "u64 u64 u64", "bool"),
        ("seek", "ptr u64 u64 u64", "u64 u64 u64"),
        ("rotate_links", "ptr u64", ""),
        ("reparent", "ptr u64 u64", ""),
        ("compact", "ptr u64 u64 u64", "u64"),
        ("metric", "ptr u64 u64", "u64"),
        ("maximum", "ptr u64 u64 u64", "u64"),
        ("propagate", "ptr u64", ""),
        ("refresh", "ptr u64", "u64 u64 u64 u64"),
        ("rotate", "ptr u64", ""),
        ("balance", "ptr u64", "u64"),
        ("rebalance", "ptr u64 u64", "u64"),
        ("minimum", "ptr u64", "u64"),
        ("erase", "ptr u64 u64", "u64"),
        ("get", "ptr u64 u64 u64 u64 u64", "u16 u64"),
        ("put", "ptr u64 u64 u64 u64 u64 u64", "u16 u64 u64 u64 u64"),
        ("remove", "ptr u64 u64 u64 u64 u64", "u16 u64 u64 u64"),
        ("descend", "ptr u64 u64 u64", "u64"),
        ("first", "ptr u64 u64 u64", "u64"),
        ("next_hit", "ptr u64 u64 u64", "u64"),
        (
            "first_overlap",
            "ptr u64 u64 u64 u64 u64",
            "u16 u64 u64 u64",
        ),
        ("collect", "ptr u64 u64 u64 u64 u64 ptr u64", "u16 u64"),
    ];
    let types = |s: &str| {
        s.split_whitespace()
            .map(|t| match t {
                "ptr" => Type::Ptr,
                "bool" => Type::Bool,
                _ => Type::integer(t),
            })
            .collect()
    };
    signatures
        .into_iter()
        .map(|(name, i, o)| {
            (
                format!("{name}_contract"),
                Contract {
                    inputs: types(i),
                    outputs: types(o),
                    ..Contract::default()
                },
            )
        })
        .collect()
}
