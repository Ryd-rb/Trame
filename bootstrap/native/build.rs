//! Compile only the named, checked development modules. No user text ever
//! becomes a Rust expression. The input is a validated typed instruction graph.
#![forbid(unsafe_code)]
mod lower;
use std::{env, fs, path::PathBuf};
use trame_bootstrap::Bootstrap;
use trame_collections_checks::{contracts, source};
use trame_systems_ir_provisional::Module;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=lower.rs");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let mut generated = String::new();
    let encoder = Bootstrap::installed().expect("installed encoder");
    let (module, signatures) = encoder.linked();
    lower::module(&mut generated, "encoder", module, signatures);
    for name in ["vector", "deque", "heap", "ordered_map", "bitset"] {
        let module = Module::decode(source(name)).expect("compact library");
        assert_eq!(module.name, name);
        lower::module(&mut generated, name, &module, &contracts(name));
    }
    for name in ["hash_map", "chain_map"] {
        let module = Module::decode(trame_hash_checks::source(name)).expect("compact map");
        assert_eq!(module.name, name);
        lower::module(
            &mut generated,
            name,
            &module,
            &trame_hash_checks::contracts(name),
        );
    }
    fs::write(out.join("installed.rs"), generated).unwrap();
}
