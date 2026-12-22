#![forbid(unsafe_code)]
mod basic;
mod graphs;
mod maps;
mod measure;
mod trees;
use measure::{Case, measure, validate};
use sha2::{Digest, Sha256};
use std::io::Write;
use trame_wire::compact::{to_vec, value};

fn cases() -> Vec<Case> {
    let mut list = basic::cases();
    list.extend(maps::cases());
    list.extend(graphs::cases());
    list.extend(trees::cases());
    list
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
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
