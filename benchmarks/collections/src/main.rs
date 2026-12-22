#![forbid(unsafe_code)]
mod avl_map;
mod basic;
#[path = "../../../stdlib/adjacency/benchmark.rs"]
mod bench_adjacency;
#[path = "../../../stdlib/bplus/benchmark.rs"]
mod bench_bplus;
#[path = "../../../stdlib/indexed_heap/benchmark.rs"]
mod bench_indexed_heap;
#[path = "../../../stdlib/interval_tree/benchmark.rs"]
mod bench_interval_tree;
#[path = "../../../stdlib/monotone_queue/benchmark.rs"]
mod bench_monotone_queue;
#[path = "../../../stdlib/patricia/benchmark.rs"]
mod bench_patricia;
#[path = "../../../stdlib/rank_select/benchmark.rs"]
mod bench_rank_select;
#[path = "../../../stdlib/red_black/benchmark.rs"]
mod bench_red_black;
#[path = "../../../stdlib/robin_map/benchmark.rs"]
mod bench_robin_map;
#[path = "../../../stdlib/rollback_dsu/benchmark.rs"]
mod bench_rollback_dsu;
mod graphs;
mod indexes;
mod maps;
mod measure;
mod paths;
mod probe;
mod runner;
mod trees;
use measure::Case;
#[cfg(test)]
use measure::validate;

fn cases() -> Vec<Case> {
    let mut list = basic::cases();
    list.extend(maps::cases());
    list.extend(avl_map::cases());
    list.extend(paths::cases());
    list.extend(indexes::cases());
    list.extend(graphs::cases());
    list.extend(trees::cases());
    list.extend(bench_robin_map::cases());
    list.extend(bench_bplus::cases());
    list.extend(bench_red_black::cases());
    list.extend(bench_indexed_heap::cases());
    list.extend(bench_patricia::cases());
    list.extend(bench_rollback_dsu::cases());
    list.extend(bench_adjacency::cases());
    list.extend(bench_rank_select::cases());
    list.extend(bench_interval_tree::cases());
    list.extend(bench_monotone_queue::cases());
    list
}

fn main() {
    runner::run(cases);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_outputs_including_wrap_and_partial_words() {
        for c in cases() {
            for n in [1, 2, 7, 32, 63, 64, 65, 123, 512] {
                if c.structure != "dense_graph" || n <= 64 {
                    validate(&c, n);
                }
            }
        }
    }
    #[test]
    fn every_library_structure_has_a_real_paired_workload() {
        use std::{collections::BTreeSet, fs, path::Path};
        let all = cases();
        let mut names = BTreeSet::new();
        for c in &all {
            assert!(!c.rust.is_empty() && !c.workload.is_empty());
            assert!(0 < c.sizes[0] && c.sizes[0] < c.sizes[1]);
            assert!(c.sizes.into_iter().all(|n| (c.ops)(n) > 0));
            names.insert(c.structure);
        }
        let lib = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../stdlib");
        let mut expected = BTreeSet::new();
        for area in fs::read_dir(lib).unwrap() {
            let area = area.unwrap();
            if !area.file_type().unwrap().is_dir() {
                continue;
            }
            for entry in fs::read_dir(area.path()).unwrap() {
                let entry = entry.unwrap();
                let path = entry.path();
                if path.extension().and_then(|x| x.to_str()) != Some("trame") {
                    continue;
                }
                let name = path.file_stem().unwrap().to_str().unwrap();
                let collection = match (area.file_name().to_str().unwrap(), name) {
                    ("bytes", "scan" | "lex" | "decode") | ("numbers", "bits" | "scalar") => {
                        // Stateless routines take scalar arguments and read
                        // caller bytes. No container storage belongs to them.
                        continue;
                    }
                    ("collections", "vector") => {
                        expected.insert("stack".to_owned());
                        expected.insert("ordered_set".to_owned());
                        "vector"
                    }
                    ("collections", "deque") => {
                        expected.insert("fifo".to_owned());
                        "deque"
                    }
                    ("collections", "heap") => "min_heap",
                    _ => name,
                };
                assert!(
                    expected.insert(collection.to_owned()),
                    "duplicate {collection}"
                );
            }
        }
        assert_eq!(names, expected.iter().map(String::as_str).collect());
    }
    #[test]
    fn coverage_per_data_structure() {
        let ids: std::collections::BTreeSet<_> = cases().iter().map(|c| c.structure).collect();
        for id in [
            "vector",
            "stack",
            "deque",
            "fifo",
            "min_heap",
            "ordered_set",
            "ordered_map",
            "bitset",
            "hash_map",
            "chain_map",
            "avl",
            "weighted_csr",
            "radix_prefix",
            "sparse_min",
            "csr",
            "dense_graph",
            "union_find",
            "fenwick",
            "segment_tree",
            "treap",
            "robin_map",
            "bplus",
            "red_black",
            "indexed_heap",
            "patricia",
            "rollback_dsu",
            "adjacency",
            "rank_select",
            "interval_tree",
            "monotone_queue",
        ] {
            assert!(ids.contains(id), "missing comparison: {id}");
        }
    }
}
