//! Standalone development target for a single source module.
#![forbid(unsafe_code)]
use std::{env, fs, path::PathBuf};
use trame_systems_ir_provisional::Module;
#[path = "../native/lower.rs"]
mod lower;
#[path = "../native/lower/output.rs"]
mod output;

mod metadata {
    include!("../../benchmarks/collections/build.rs");
    pub fn record() {
        main();
    }
}

fn main() {
    println!("cargo:rustc-check-cfg=cfg(trame_installed_frontend)");
    metadata::record();
    let dir = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    assert_eq!(dir.file_name().unwrap(), "lab");
    let area = dir.parent().unwrap();
    let name = area.file_name().unwrap().to_str().unwrap();
    assert!(!name.is_empty() && name.bytes().all(|b| b.is_ascii_lowercase() || b == b'_'));
    println!("cargo:rustc-env=TRAME_SUBJECT={name}");
    let file = area.join(format!("{name}.trame"));
    println!("cargo:rerun-if-changed={}", file.display());
    for path in [
        "../../../bootstrap/lab",
        "../../../bootstrap/native/lower.rs",
        "../../../bootstrap/native/lower",
        "../../../benchmarks/collections/build.rs",
    ] {
        println!("cargo:rerun-if-changed={path}");
    }
    let bytes = fs::read(file).unwrap();
    assert_eq!(
        subject::source(name),
        bytes.as_slice(),
        "source must be the exact module"
    );
    let module = Module::decode(&bytes).expect("compact Trame module");
    assert_eq!(module.name, name);
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let mut output = output::Output::create(&out).expect("stage installed.rs");
    lower::module(&mut output, name, &module, &subject::contracts(name));
    output.finish().expect("install generated Rust");
}
