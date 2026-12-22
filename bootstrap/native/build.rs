//! Compile only the named, checked development modules. No user text ever
//! becomes a Rust expression. The input is a validated typed instruction graph.
#![forbid(unsafe_code)]
mod lower;
use std::{env, fs, path::PathBuf};
use trame_bootstrap::Bootstrap;
use trame_collections_checks::{contracts, source};
use trame_systems_ir_provisional::Module;

fn main() {
    println!("cargo:rustc-check-cfg=cfg(trame_installed_frontend)");
    println!("cargo:rustc-cfg=trame_installed_frontend");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=lower.rs");
    println!("cargo:rerun-if-changed=lower/structure.rs");
    println!("cargo:rerun-if-changed=lower/shift.rs");
    println!("cargo:rerun-if-changed=lower/count.rs");
    println!("cargo:rerun-if-changed=lower/reads.rs");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let mut generated = String::new();
    let encoder = Bootstrap::installed().expect("installed encoder");
    let (module, signatures) = encoder.linked();
    lower::module(&mut generated, "encoder", module, signatures);
    let (grammar, types) = trame_bootstrap::record_frontend().expect("installed compact frontend");
    generated.push_str("mod sealed { use super::*;\n");
    lower::module(&mut generated, "grammar", &grammar, &types);
    generated.push_str("}\n");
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
    for name in ["fenwick", "segment_tree", "treap"] {
        let module = Module::decode(trame_trees_checks::source(name)).expect("compact tree");
        assert_eq!(module.name, name);
        lower::module(
            &mut generated,
            name,
            &module,
            &trame_trees_checks::contracts(name),
        );
    }
    for name in ["csr", "dense_graph", "union_find"] {
        let module = Module::decode(trame_graphs_checks::source(name)).expect("compact graph");
        assert_eq!(module.name, name);
        lower::module(
            &mut generated,
            name,
            &module,
            &trame_graphs_checks::contracts(name),
        );
    }
    for name in ["sparse_min", "radix_prefix"] {
        let module = Module::decode(trame_indexes_checks::source(name)).expect("compact indexes");
        assert_eq!(module.name, name);
        lower::module(
            &mut generated,
            name,
            &module,
            &trame_indexes_checks::contracts(name),
        );
    }
    {
        let name = "weighted_csr";
        let module = Module::decode(trame_paths_checks::source(name)).expect("compact paths");
        assert_eq!(module.name, name);
        lower::module(
            &mut generated,
            name,
            &module,
            &trame_paths_checks::contracts(name),
        );
    }
    {
        let name = "avl";
        let module = Module::decode(trame_avl_checks::source(name)).expect("compact avl");
        assert_eq!(module.name, name);
        lower::module(
            &mut generated,
            name,
            &module,
            &trame_avl_checks::contracts(name),
        );
    }
    for (name, src) in [
        ("numbers", trame_numbers_checks::SCALAR),
        ("bits", trame_numbers_checks::BITS),
    ] {
        let module = Module::decode(src).expect("compact numeric functions");
        lower::module(
            &mut generated,
            name,
            &module,
            &trame_numbers_checks::contracts(),
        );
    }
    fs::write(out.join("installed.rs"), generated).unwrap();
}
