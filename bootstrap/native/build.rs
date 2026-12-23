//! Compile only the named, checked development modules. No user text ever
//! becomes a Rust expression. The input is a validated typed instruction graph.
#![forbid(unsafe_code)]
mod lower;
#[path = "lower/output.rs"]
mod output;
use std::{env, path::PathBuf};
use trame_bootstrap::Bootstrap;
use trame_systems_ir_provisional::Module;

fn main() {
    println!("cargo:rustc-check-cfg=cfg(trame_installed_frontend)");
    println!("cargo:rustc-cfg=trame_installed_frontend");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=lower.rs");
    println!("cargo:rerun-if-changed=lower/bit_loops.rs");
    println!("cargo:rerun-if-changed=lower/bits.rs");
    println!("cargo:rerun-if-changed=lower/structure.rs");
    println!("cargo:rerun-if-changed=lower/walks.rs");
    println!("cargo:rerun-if-changed=lower/stores.rs");
    println!("cargo:rerun-if-changed=lower/shift.rs");
    println!("cargo:rerun-if-changed=lower/sift.rs");
    println!("cargo:rerun-if-changed=lower/span.rs");
    println!("cargo:rerun-if-changed=lower/count.rs");
    println!("cargo:rerun-if-changed=lower/indexed.rs");
    println!("cargo:rerun-if-changed=lower/columns.rs");
    println!("cargo:rerun-if-changed=lower/bulk.rs");
    println!("cargo:rerun-if-changed=lower/bytes.rs");
    println!("cargo:rerun-if-changed=lower/reads.rs");
    println!("cargo:rerun-if-changed=lower/records.rs");
    println!("cargo:rerun-if-changed=lower/loan.rs");
    println!("cargo:rerun-if-changed=lower/packed.rs");
    println!("cargo:rerun-if-changed=lower/scans.rs");
    println!("cargo:rerun-if-changed=lower/scan.rs");
    println!("cargo:rerun-if-changed=lower/output.rs");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let mut generated = output::Output::create(&out).expect("stage installed.rs");
    let encoder = Bootstrap::installed().expect("installed encoder");
    let (module, signatures) = encoder.linked();
    lower::module(&mut generated, "encoder", module, signatures);
    // Release each linked graph before decoding the next family of modules.
    drop(encoder);
    let (grammar, types) = trame_bootstrap::linker_frontend().expect("installed compact frontend");
    generated.push_str("mod sealed { use super::*;\n");
    lower::module(&mut generated, "grammar", &grammar, &types);
    drop((grammar, types));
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
    // Compile synthetic position and fault probes only into the native
    // unit tests. They do not add an installed service or benchmark input.
    position_tests(&mut generated);
    generated.finish().expect("install generated Rust");
}

fn position_tests(out: &mut output::Output) {
    use trame_systems_ir_provisional::{Type, ir::Contract};
    println!("cargo:rerun-if-changed=tests/fixtures/positions.trame");
    let m =
        Module::decode(include_bytes!("tests/fixtures/positions.trame")).expect("position tests");
    let u = Type::integer("u64");
    let contracts = [
        (
            "address".into(),
            Contract {
                inputs: vec![Type::Ptr, u.clone()],
                outputs: vec![Type::Ptr],
                ..Contract::default()
            },
        ),
        (
            "update".into(),
            Contract {
                inputs: vec![Type::Ptr, u.clone(), u.clone(), u.clone()],
                outputs: vec![u.clone()],
                ..Contract::default()
            },
        ),
        (
            "adjusted_address".into(),
            Contract {
                inputs: vec![Type::Ptr, u.clone(), u.clone(), u.clone()],
                outputs: vec![Type::Ptr],
                ..Contract::default()
            },
        ),
        (
            "locate".into(),
            Contract {
                inputs: vec![Type::Ptr],
                outputs: vec![u.clone()],
                ..Contract::default()
            },
        ),
        (
            "arithmetic".into(),
            Contract {
                inputs: vec![u.clone(), u.clone()],
                outputs: vec![u.clone(), u.clone()],
                ..Contract::default()
            },
        ),
        (
            "traverse".into(),
            Contract {
                inputs: vec![Type::Ptr, u.clone()],
                outputs: vec![u],
                ..Contract::default()
            },
        ),
    ]
    .into_iter()
    .collect();
    out.push_str("#[cfg(test)] mod position_tests { use super::*;\n");
    lower::module(out, "positions", &m, &contracts);
    // Vary word width independently of the checked u8 counter. These
    // synthetic probes never enter a non-test build of the installed API.
    println!("cargo:rerun-if-changed=tests/fixtures/shift_count.trame");
    let source = include_str!("tests/fixtures/shift_count.trame");
    for (name, width) in [
        ("byte", "u8"),
        ("half", "u16"),
        ("word", "u32"),
        ("wide", "u64"),
        ("double", "u128"),
    ] {
        let m = Module::decode(source.replace("u128", width).as_bytes()).unwrap();
        let byte = Type::integer("u8");
        let contract = Contract {
            inputs: vec![Type::integer(width), byte.clone()],
            outputs: vec![byte],
            ..Contract::default()
        };
        let mut code = String::new();
        lower::module(&mut code, name, &m, &[("count".into(), contract)].into());
        assert!(code.contains(".leading_zeros()"));
        out.push_str(&code);
    }
    out.push_str(
        "include!(concat!(env!(\"CARGO_MANIFEST_DIR\"),\"/tests/fixtures/shift_count.rs\"));\n",
    );
    out.push_str(
        "include!(concat!(env!(\"CARGO_MANIFEST_DIR\"),\"/tests/fixtures/positions.rs\"));}\n",
    );
}
