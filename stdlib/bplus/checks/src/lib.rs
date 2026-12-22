//! Development bootstrap only. Library algorithms reside exclusively in ../*.trame.
use trame_systems_ir_provisional::{
    Type,
    ir::{Contract, Contracts},
};

pub fn contracts(module: &str) -> Contracts {
    assert_eq!(module, "bplus");
    let specs = [
        ("slot", "ptr u64", "ptr"),
        ("read", "ptr u64", "u64"),
        ("write", "ptr u64 u64", ""),
        ("field", "u64 u64", "u64"),
        ("load_field", "ptr u64 u64", "u64"),
        ("set_field", "ptr u64 u64 u64", ""),
        ("key_at", "ptr u64 u64", "u64"),
        ("payload", "ptr u64 u64", "u64"),
        ("page", "ptr u64 u64 u64 u64", ""),
        ("init", "ptr u64", "u16"),
        ("header", "ptr u64", "bool u64"),
        ("acquire", "ptr u64 u64", "u64"),
        ("release", "ptr u64", ""),
        ("bound", "ptr u64 u64 u64 u64", "u64"),
        ("seek", "ptr u64 u64", "u64 u64 bool"),
        ("get", "ptr u64 u64", "u16 u64"),
        ("first", "ptr u64 u64", "u64 u64"),
        ("lower_bound", "ptr u64 u64", "u16 u64 u64"),
        ("count_range", "ptr u64 u64 u64", "u64"),
        ("emit_range", "ptr u64 u64 ptr ptr u64", ""),
        ("range", "ptr u64 u64 u64 ptr ptr u64", "u16 u64"),
        ("units", "ptr u64 u64", "u64"),
        ("resize", "ptr u64 u64 u64", ""),
        ("pair", "ptr u64 u64 u64", "u64 u64"),
        ("place", "ptr u64 u64 u64 u64 u64", ""),
        ("adopt", "ptr u64 u64 u64", ""),
        ("append_tail", "ptr u64 u64 u64 u64 u64 u64", ""),
        ("insert_at", "ptr u64 u64 u64 u64 u64 u64", ""),
        ("erase_at", "ptr u64 u64 u64 u64", ""),
        ("child_index", "ptr u64 u64", "u64"),
        ("needed", "ptr u64", "u64"),
        ("split", "ptr u64 u64 u64 u64 u64 u64", "u64 u64"),
        ("grow", "ptr u64 u64 u64 u64", ""),
        ("put", "ptr u64 u64 u64", "u16 u64 u64"),
        ("raise_min", "ptr u64 u64", ""),
        ("neighbors", "ptr u64 u64 u64", "u64 u64 u64"),
        ("balance", "ptr u64 u64 u64 u64 u64", "bool"),
        ("repair", "ptr u64", ""),
        ("remove", "ptr u64 u64", "u16 u64"),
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
    assert_eq!(module, "bplus");
    include_bytes!("../../bplus.trame")
}
