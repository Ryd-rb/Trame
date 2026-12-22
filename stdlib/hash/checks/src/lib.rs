//! Explicit bootstrap signatures. Both maps are implemented in UM-S.
#![forbid(unsafe_code)]
use trame_systems_ir_provisional::{
    Type,
    ir::{Contract, Contracts},
};
pub fn source(module: &str) -> &'static [u8] {
    match module {
        "hash_map" => include_bytes!("../../hash_map.trame"),
        "chain_map" => include_bytes!("../../chain_map.trame"),
        _ => panic!("uninstalled map"),
    }
}
pub fn contracts(module: &str) -> Contracts {
    let mut list = vec![
        ("slot", "ptr u64", "ptr"),
        ("get_word", "ptr u64", "u64"),
        ("set_word", "ptr u64 u64", ""),
        ("bucket", "u64 u64", "u64"),
        ("clear", "ptr u64", "u16"),
        ("get", "ptr u64 u64", "u16 u64"),
        ("put", "ptr u64 u64 u64", "u16 u64 u64"),
        ("remove", "ptr u64 u64", "u16 u64"),
    ];
    match module {
        "hash_map" => list.push(("probe", "ptr u64 u64", "u16 u64 u64")),
        "chain_map" => list.extend([
            ("probe", "ptr u64 u64", "u16 u64 u64 u64"),
            ("node", "u64 u64", "u64"),
        ]),
        _ => panic!("uninstalled map"),
    }
    let types = |s: &str| {
        s.split_ascii_whitespace()
            .map(|t| {
                if t == "ptr" {
                    Type::Ptr
                } else {
                    Type::integer(t)
                }
            })
            .collect()
    };
    list.into_iter()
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
