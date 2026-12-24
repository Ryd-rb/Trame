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
        let mut rows = BTreeSet::new();
        for c in &all {
            assert!(!c.rust.is_empty() && !c.workload.is_empty());
            assert!(0 < c.sizes[0] && c.sizes[0] < c.sizes[1]);
            assert!(c.sizes.into_iter().all(|n| (c.ops)(n) > 0));
            for n in c.sizes {
                assert!(
                    rows.insert((c.structure, c.rust, n)),
                    "duplicate comparison"
                );
            }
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
                    ("devices", "calibration") => {
                        // The calibration boundary is a scalar predicate. If
                        // it ever gains storage it needs its own workload.
                        let source = fs::read(&path).unwrap();
                        let module = trame_wire::compact::parse(&source).unwrap();
                        assert_eq!(module["entry"].as_str(), Some("energy"));
                        let decls = module["decls"].as_array().unwrap();
                        assert_eq!(decls.len(), 1);
                        assert_eq!(decls[0][0].as_str(), Some("fn"));
                        for item in decls[0][2]
                            .as_array()
                            .unwrap()
                            .iter()
                            .chain(decls[0][3].as_array().unwrap())
                        {
                            assert!(matches!(
                                item.as_str(),
                                Some("i32" | "bool" | "u16" | "u64")
                            ));
                        }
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
    // The returned controls use a 64-bit index permutation. On a
    // narrower host, keep the exact local oracle and coverage checks.
    #[cfg(target_pointer_width = "64")]
    #[test]
    fn installed_workloads_reproduce_each_standalone_control() {
        let suite = cases();
        let mut rest = suite.as_slice();
        for (structure, rows, expected) in [
            (
                "preexisting",
                58,
                "1d62ad8e3b8fd05810efd061b0e85f5705104d36f4ee61b9361bdbade363b901",
            ),
            (
                "robin_map",
                120,
                "f39fb8a71751c6d845e5491609ba29564c9d81c19721cb38f9ddd6432d8212fa",
            ),
            (
                "bplus",
                24,
                "a9d4e0b962de46bc23d2536593b178da0ff34e1e085f236ed215986805266310",
            ),
            (
                "red_black",
                16,
                "afd2881cfe64e534db17591aed1da98895f58603759723647722c853eb0ff266",
            ),
            (
                "indexed_heap",
                64,
                "5967a38f046e2e4171ab582fc161500b5f6353e7b9c2d6bbab562bb4141ff614",
            ),
            (
                "patricia",
                60,
                "e1ccec09d5bd16ca8aba423fc6deab411a146d8169a056a5499c434fe06a0e2d",
            ),
            (
                "rollback_dsu",
                12,
                "3843b3be942c9cbd69eff1f41361e939e8279aa28aed86879ff47051f8511d21",
            ),
            (
                "adjacency",
                38,
                "4801f667173dbd42a90af091bc3b2e93416cd55d4ff3673b8114fd15b205fc58",
            ),
            (
                "rank_select",
                34,
                "b0048d265cf461968d8cf8f09b57cfd3d6d01a3555090dc8ce7376b15df3e40e",
            ),
            (
                "interval_tree",
                50,
                "a44188247683db24882cb28a6e9f87b2a5864d5c39da8382bec1c41aac38b94d",
            ),
            (
                "monotone_queue",
                36,
                "e9756a9551ee20fac6d1010d79cff6b01a9c433403e435bd45820a89f88f9dd5",
            ),
        ] {
            let (group, later) = rest.split_at(rows / 2);
            if structure != "preexisting" {
                assert!(group.iter().all(|c| c.structure == structure));
            }
            let (count, actual) = probe::fingerprint(group);
            assert_eq!(count, rows, "{structure}");
            assert_eq!(actual, expected, "{structure}");
            rest = later;
        }
        assert!(rest.is_empty());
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
