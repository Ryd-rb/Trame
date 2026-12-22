//! Build the independent reference for this closed Trame pass. The example
//! rebuilds the exact module with the installed guest before invoking it.
use sha2::{Digest, Sha256};
use std::{fs, path::Path};
use trame_bootstrap::{Bootstrap, COMPILER, SCANNER};
use trame_systems_ir_provisional::{
    Module, Type,
    ir::{Contract, Contracts, Decl, Kind},
};
use trame_wire::compact;

const POWER: &[u8] =
    include_bytes!("../../progress/provisional/self-host/encoder-01/work/powers.trame");
const PARTS: [&[u8]; 3] = [SCANNER, COMPILER, POWER];

fn signatures() -> Contracts {
    let mut sigs = Bootstrap::installed().unwrap().linked().1.clone();
    let types = |s: &str| {
        s.split_ascii_whitespace()
            .map(|t| match t {
                "ptr" => Type::Ptr,
                _ => Type::integer(t),
            })
            .collect()
    };
    for (name, args, results) in [
        ("power_targets", "ptr u64", "u64"),
        ("power_fact", "u32", "u32"),
        ("power_get", "u128 u32", "u32"),
        ("power_set", "u128 u32 u32", "u128"),
        ("power_mul", "u32 u32 u32 u32 u32", "u32 u32"),
        ("power_step", "u32 u128", "u32 u128"),
        ("optimize", "ptr u64 ptr u64", "u8 u64"),
    ] {
        let c = Contract {
            inputs: types(args),
            outputs: types(results),
            ..Contract::default()
        };
        assert!(sigs.insert(format!("{name}_contract"), c).is_none());
    }
    sigs
}

fn reference(joined: &[u8], sigs: &Contracts) -> Module {
    let mut expected = compact::parse(POWER).unwrap();
    let mut defs = Vec::new();
    let mut imports = Vec::new();
    for part in PARTS {
        let module = Module::decode(part).unwrap();
        module.validate(sigs).expect("well typed power input");
        for d in module.decls {
            match d {
                Decl::Import(name, Kind::Procedure, id) => imports.push((name, id)),
                Decl::Function(f) => assert_eq!(f.contract, format!("{}_contract", f.name)),
                _ => panic!("only procedure imports and functions"),
            }
        }
        let source = compact::parse(part).unwrap();
        defs.extend(
            source["decls"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|d| d[0].as_str() == Some("fn"))
                .cloned(),
        );
    }
    assert_eq!(defs.len(), sigs.len());
    expected["decls"] = compact::Value::Array(defs);
    assert_eq!(expected, compact::parse(joined).unwrap());
    // Resolve every import against the independently assembled source.
    let m = Module::decode(&compact::encode(&expected).unwrap()).unwrap();
    assert_eq!(
        (m.name.as_str(), m.entry.as_str()),
        ("Strength", "optimize")
    );
    for (name, id) in imports {
        assert_eq!(m.function(&name).unwrap().contract, id);
    }
    m.validate(sigs).unwrap();
    m
}

pub fn install(out: &Path) {
    // The scanner and encoder are already pinned by the 14-input audit.
    assert_eq!(
        format!("{:x}", Sha256::digest(POWER)),
        "e677ab420c0b47295376657a93312d39b42eb9aa08022618f473a90b3b2b2992"
    );
    let source = PARTS.concat();
    let lengths: Vec<u8> = PARTS
        .iter()
        .flat_map(|p| (p.len() as u64).to_le_bytes())
        .collect();
    let (joined, link_ticks) = super::link(&source, &lengths);
    let sigs = signatures();
    let model = reference(&joined, &sigs);
    let (words, names, emit_ticks) = super::checked_emit(&joined, &model, &sigs);
    for (name, data) in [
        ("power.sources", source),
        ("power.lengths", lengths),
        ("power.trame", joined),
        ("power.words", words),
        ("power.tsv", names.into_bytes()),
    ] {
        fs::write(out.join(name), data).expect("write pass input or result");
    }
    fs::write(out.join("power.rs"), format!("({link_ticks},{emit_ticks})")).unwrap();
}
