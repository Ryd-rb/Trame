#![forbid(unsafe_code)]
mod avl_map;
mod basic;
mod graphs;
mod indexes;
mod maps;
mod measure;
mod paths;
mod trees;
use measure::{Case, measure, validate};
use sha2::{Digest, Sha256};
use std::io::Write;
use trame_wire::compact::{to_vec, value};

fn cases() -> Vec<Case> {
    let mut list = basic::cases();
    list.extend(maps::cases());
    list.extend(avl_map::cases());
    list.extend(paths::cases());
    list.extend(indexes::cases());
    list.extend(graphs::cases());
    list.extend(trees::cases());
    list
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if let [option, path] = args.as_slice()
        && option == "--replay"
        && !cfg!(debug_assertions)
    {
        let bytes = std::fs::read(path).unwrap();
        let data = trame_wire::compact::from_slice::<trame_wire::compact::Value>(&bytes).unwrap();
        let mut canonical = to_vec(&data).unwrap();
        canonical.push(b'\n');
        assert_eq!(bytes, canonical);
        let executable = std::fs::read(std::env::current_exe().unwrap()).unwrap();
        let digest = format!("{:x}", Sha256::digest(executable));
        measure::verify_record(&cases(), &data, &digest);
        println!("!1 (format trame.collection-replay/1 status pass)");
        return;
    }
    if args == ["--check"] {
        for c in cases() {
            for n in c.sizes {
                validate(&c, n)
            }
        }
        println!("!1 (format trame.collection-check/1 status pass)");
        return;
    }
    assert!(
        args.is_empty() && !cfg!(debug_assertions),
        "use --check or a release build without arguments"
    );
    let bytes = std::fs::read(std::env::current_exe().unwrap()).unwrap();
    let digest = format!("{:x}", Sha256::digest(&bytes));
    drop(bytes);
    let mut rows = vec![];
    for case in cases() {
        for n in case.sizes {
            rows.push(measure(&case, n));
        }
    }
    let report = value!({"format":"trame.collection-timing/1","backend":"checked-native-bootstrap",
        "executableSha256":digest,"target":env!("BENCH_TARGET"),"rustc":env!("BENCH_RUSTC"),
        "optimization":env!("BENCH_OPT"),"pairs":measure::PAIRS,"clock":"std.time.Instant",
        "order":"alternate-starting-trame","columns":["trameNs","rustNs"],"rows":rows});
    let raw = to_vec(&report).unwrap();
    let mut stdout = std::io::stdout().lock();
    stdout.write_all(&raw).unwrap();
    stdout.write_all(b"\n").unwrap();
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
                    ("bytes", "scan") | ("numbers", "bits" | "scalar") => continue, // scalar-only libraries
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
        ] {
            assert!(ids.contains(id), "missing comparison: {id}");
        }
    }
}
