//! Fixed development interface. Changing the Trame source requires a
//! new pin before either the seed or the standalone compiler can use it.
use sha2::{Digest, Sha256};
use trame_systems_ir_provisional::{
    Module, Type,
    ir::{Contract, Contracts, Decl, Kind},
};
pub const EMITTER: &[u8] =
    include_bytes!("../../progress/provisional/self-host/encoder-01/work/emitter.trame");
pub const PIN: &str = "a7c8c65947d1612dc6358aad5d7e429200e3a01ad530048f9b92d79e5d5f0601";

pub fn extend(core: Module, signatures: Contracts) -> (Module, Contracts) {
    assert_eq!(format!("{:x}", Sha256::digest(EMITTER)), PIN);
    let emitter = Module::decode(EMITTER).expect("fixed emitter");
    assert_eq!(emitter.name, "CodeEmitter");
    assert_eq!(emitter.entry, "emit_core");
    append(
        core,
        signatures,
        emitter,
        &[
            ("code_type", "u128", "u64"),
            ("code_op", "u128", "u64"),
            ("code_push", "ptr u64 u64 u64", "u64"),
            ("code_pair", "u64 u64", "u64"),
            ("code_name", "ptr u64 u64", "u64"),
            ("code_index", "ptr u64 ptr u64", "u8 u64"),
            ("code_lookup", "ptr u64 ptr u64 u64", "u64 u64"),
            ("code_types", "ptr u64 ptr u64 u64 u64 bool", "u8 u64"),
            ("code_integer", "ptr u64 u64", "u128"),
            ("code_value", "ptr u64 ptr u64 u64 ptr u64 u64", "u64 u64"),
            ("code_values", "ptr u64 ptr u64 u64 ptr u64 u64", "u64 u64"),
            (
                "code_edge",
                "ptr u64 ptr u64 u64 u64 ptr u64 u64",
                "u64 u64",
            ),
            ("code_term", "ptr u64 ptr u64 u64 u64 ptr u64 u64", "u8 u64"),
            ("code_instruction", "ptr u64 ptr u64", "u64"),
            ("code_step", "ptr u64 ptr u64 u64 ptr u64 u64", "u8 u64"),
            (
                "code_site",
                "ptr u64 ptr u64 u64 u64 u64 ptr u64 u64",
                "u8 u64",
            ),
            (
                "code_function",
                "ptr u64 ptr u64 u64 u64 u64 ptr u64 u64",
                "u8 u64 u64",
            ),
            ("emit_core", "ptr u64 ptr u64 ptr u64", "u8 u64"),
        ],
    )
}

pub(super) fn append(
    mut core: Module,
    mut signatures: Contracts,
    mut emitter: Module,
    declarations: &[(&str, &str, &str)],
) -> (Module, Contracts) {
    let parse = |s: &str| {
        s.split_ascii_whitespace()
            .map(|t| match t {
                "bool" => Type::Bool,
                "ptr" => Type::Ptr,
                _ => Type::integer(t),
            })
            .collect()
    };
    for &(name, args, results) in declarations {
        let contract = Contract {
            inputs: parse(args),
            outputs: parse(results),
            ..Contract::default()
        };
        assert!(
            signatures
                .insert(format!("{name}_contract"), contract)
                .is_none()
        );
    }
    emitter.validate(&signatures).expect("emitter signature");
    for d in &emitter.decls {
        match d {
            Decl::Import(symbol, Kind::Procedure, id) => {
                assert_eq!(id, &core.function(symbol).expect("core import").contract);
            }
            Decl::Function(f) => {
                assert_eq!(f.contract, format!("{}_contract", f.name));
                core.decls.push(d.clone());
            }
            _ => panic!("unsupported emitter service"),
        }
    }
    emitter.decls = core.decls;
    emitter
        .validate(&signatures)
        .expect("complete emitter closure");
    assert_eq!(emitter.decls.len(), signatures.len());
    (emitter, signatures)
}
