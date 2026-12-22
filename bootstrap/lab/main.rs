//! Use the same timings and replay checks as the integrated suite.
#![forbid(unsafe_code)]
#[path = "../../benchmarks/collections/src/measure.rs"]
pub mod measure;
#[path = "../../benchmarks/collections/src/probe.rs"]
mod probe;
#[path = "../../benchmarks/collections/src/runner.rs"]
mod runner;
mod workload {
    include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../benchmark.rs"));
}

fn cases() -> Vec<measure::Case> {
    let list = workload::cases();
    assert!(!list.is_empty(), "need a real paired comparison");
    let mut keys = std::collections::BTreeSet::new();
    for c in &list {
        assert_eq!(c.structure, env!("TRAME_SUBJECT"));
        assert!(!c.rust.is_empty() && !c.workload.is_empty());
        assert!(0 < c.sizes[0] && c.sizes[0] < c.sizes[1]);
        for n in c.sizes {
            assert!(keys.insert((c.rust, n)) && (c.ops)(n) > 0);
        }
    }
    list
}

fn main() {
    runner::run(cases);
}

#[test]
fn paired_controls() {
    for case in cases() {
        for n in [1, 2, 7, 32, 63, 64, 65, 123, 512] {
            measure::validate(&case, n);
        }
    }
}
