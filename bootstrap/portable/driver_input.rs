//! Development installation only. Obtain the expected closed program from
//! the pinned source set and the previous, separately checked seed. Never
//! use words or labels supplied by the program being installed as a pin.
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Component, Path};
use trame_systems_ir_provisional::{
    Module,
    ir::{Contract, Contracts, Decl, Kind},
};
use trame_wire::compact;

// Report failures for every independent body in a rejected module. Replace
// its peers by their typed declarations for diagnosis only. A successful
// installation always needs the original module and the full closed model.
fn describe_rejection(
    path: &str,
    module: &Module,
    signatures: &Contracts,
    errors: &mut Vec<String>,
) {
    for (i, decl) in module.decls.iter().enumerate() {
        let Decl::Function(f) = decl else { continue };
        let local = Module {
            entry: f.name.clone(),
            name: module.name.clone(),
            decls: module
                .decls
                .iter()
                .enumerate()
                .map(|(index, item)| match item {
                    Decl::Function(peer) if index != i => {
                        Decl::Import(peer.name.clone(), Kind::Procedure, peer.contract.clone())
                    }
                    _ => item.clone(),
                })
                .collect(),
        };
        if let Err(e) = local.validate(signatures) {
            errors.push(format!("{path}: {}: {e}", f.name));
        }
    }
}

pub fn install(
    out: &Path,
    old_source: &[u8],
    old_lengths: &[u8],
    mut model: Module,
    mut signatures: Contracts,
) {
    println!("cargo:rerun-if-changed=driver_input.rs");
    println!("cargo:rerun-if-changed=../../compiler.trc");
    let list = compact::parse(include_bytes!("../../compiler.trc")).expect("compiler manifest");
    assert_eq!(list["format"].as_str(), Some("trame.sources/1"));
    let parts = list["modules"].as_array().expect("compiler parts");
    let mut source = Vec::new();
    let mut lengths = Vec::new();
    let mut seen = BTreeSet::new();
    let mut errors = Vec::new();
    assert!((17..=256).contains(&parts.len()));
    for (i, row) in parts.iter().enumerate() {
        let fields = row.as_array().unwrap();
        assert_eq!(fields.len(), 2);
        let path = fields[0].as_str().unwrap();
        assert!(path.ends_with(".trame"));
        assert!(
            Path::new(path)
                .components()
                .all(|c| matches!(c, Component::Normal(_)))
        );
        println!("cargo:rerun-if-changed=../../{path}");
        let bytes = fs::read(Path::new("../..").join(path)).unwrap();
        assert!(!bytes.is_empty() && bytes.len() <= 4 * 1024 * 1024 - source.len());
        assert_eq!(
            format!("{:x}", Sha256::digest(&bytes)),
            fields[1].as_str().unwrap(),
            "{path}"
        );
        lengths.extend_from_slice(&(bytes.len() as u64).to_le_bytes());
        source.extend_from_slice(&bytes);
        let module = match Module::decode(&bytes) {
            Ok(module) => module,
            Err(e) => {
                errors.push(format!("{path}: {e}"));
                continue;
            }
        };
        if !seen.insert(module.name.clone()) {
            errors.push(format!("{path}: repeated module {}", module.name));
        }
        if i < 16 {
            if i == 15 {
                assert_eq!(source, old_source);
                assert_eq!(lengths, old_lengths);
            }
            continue;
        }
        for d in &module.decls {
            match d {
                Decl::Import(symbol, Kind::Procedure, id) => match model.function(symbol) {
                    Ok(f) if &f.contract == id => {}
                    Ok(f) => errors.push(format!(
                        "{path}: imported {symbol} as {id}, declared as {}",
                        f.contract
                    )),
                    Err(_) => errors.push(format!("{path}: no earlier provider of {symbol}")),
                },
                Decl::Function(f) => {
                    let abi = Contract {
                        inputs: f.inputs.clone(),
                        outputs: f.outputs.clone(),
                        ..Contract::default()
                    };
                    if model.function(&f.name).is_ok() {
                        errors.push(format!("{path}: repeated definition {}", f.name));
                    }
                    if signatures.insert(f.contract.clone(), abi).is_some() {
                        errors.push(format!("{path}: repeated contract {}", f.contract));
                    }
                }
                _ => errors.push(format!("{path}: service outside the closed installation")),
            }
        }
        if let Err(e) = module.validate(&signatures) {
            errors.push(format!("{path}: {e}"));
            describe_rejection(path, &module, &signatures, &mut errors);
        }
        model.entry = module.entry;
        model.name = module.name;
        model.decls.extend(
            module
                .decls
                .into_iter()
                .filter(|d| matches!(d, Decl::Function(_))),
        );
    }
    assert!(
        errors.is_empty(),
        "driver source diagnostics:\n{}",
        errors.join("\n")
    );
    assert_eq!(model.entry, "build_exe");
    assert_eq!(model.decls.len(), signatures.len());
    model.validate(&signatures).expect("installed driver");
    let (joined, _) = super::link_with_limit(&source, &lengths, 12_000_000_000);
    let (code, labels, _) = super::emit_with_limit(&joined, &model, &signatures, 12_000_000_000);
    assert!(code.len() <= 4 * 1024 * 1024 && labels.len() <= 4 * 1024 * 1024);
    for (name, data) in [
        ("driver.sources", source),
        ("driver.lengths", lengths),
        ("driver.trame", joined),
        ("driver.words", code),
        ("driver.tsv", labels.into_bytes()),
    ] {
        fs::write(out.join(name), data).expect("write closed driver");
    }
}
