//! Compile only the named, checked development modules. No user text ever
//! becomes a Rust expression. The input is a validated typed instruction graph.
#![forbid(unsafe_code)]
mod lower;
use std::{env, fs, path::PathBuf};
use trame_bootstrap::Bootstrap;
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
    println!("cargo:rerun-if-changed=lower/scans.rs");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let mut generated = String::new();
    let encoder = Bootstrap::installed().expect("installed encoder");
    let (module, signatures) = encoder.linked();
    lower::module(&mut generated, "encoder", module, signatures);
    let (grammar, types) = trame_bootstrap::module_frontend().expect("installed compact frontend");
    generated.push_str("mod sealed { use super::*;\n");
    lower::module(&mut generated, "grammar", &grammar, &types);
    generated.push_str("}\n");
    macro_rules! install {
        ($checker:ident, $($name:literal),+) => {
            $(
                {
                    let module = Module::decode($checker::source($name)).expect("compact library");
                    assert_eq!(module.name, $name);
                    lower::module(&mut generated, $name, &module, &$checker::contracts($name));
                }
            )+
        };
    }
    install!(
        trame_collections_checks,
        "vector",
        "deque",
        "heap",
        "ordered_map",
        "bitset"
    );
    install!(trame_hash_checks, "hash_map", "chain_map");
    install!(trame_trees_checks, "fenwick", "segment_tree", "treap");
    install!(trame_graphs_checks, "csr", "dense_graph", "union_find");
    install!(trame_indexes_checks, "sparse_min", "radix_prefix");
    install!(trame_paths_checks, "weighted_csr");
    install!(trame_avl_checks, "avl");
    install!(trame_robin_map_checks, "robin_map");
    install!(trame_bplus_checks, "bplus");
    install!(trame_red_black_checks, "red_black");
    install!(trame_indexed_heap_checks, "indexed_heap");
    install!(trame_patricia_checks, "patricia");
    install!(trame_rollback_dsu_checks, "rollback_dsu");
    install!(trame_adjacency_checks, "adjacency");
    install!(trame_rank_select_checks, "rank_select");
    install!(trame_interval_tree_checks, "interval_tree");
    install!(trame_monotone_queue_checks, "monotone_queue");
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
