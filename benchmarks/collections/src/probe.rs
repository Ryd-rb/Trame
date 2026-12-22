//! Public, bounded cross-host control. Report capabilities visible to this
//! process and a digest over deterministic answers, independent of timings.
use crate::measure::{Case, control};
use sha2::{Digest, Sha256};
use std::io::Write;
use trame_wire::compact::{to_vec, value};

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
fn visible() -> Vec<&'static str> {
    [
        ("sse2", std::is_x86_feature_detected!("sse2")),
        ("sse4.2", std::is_x86_feature_detected!("sse4.2")),
        ("avx", std::is_x86_feature_detected!("avx")),
        ("avx2", std::is_x86_feature_detected!("avx2")),
        ("avx512f", std::is_x86_feature_detected!("avx512f")),
        ("bmi2", std::is_x86_feature_detected!("bmi2")),
        ("popcnt", std::is_x86_feature_detected!("popcnt")),
    ]
    .into_iter()
    .filter_map(|(name, on)| on.then_some(name))
    .collect()
}

#[cfg(target_arch = "aarch64")]
fn visible() -> Vec<&'static str> {
    [
        ("neon", std::arch::is_aarch64_feature_detected!("neon")),
        ("sve", std::arch::is_aarch64_feature_detected!("sve")),
        ("sve2", std::arch::is_aarch64_feature_detected!("sve2")),
    ]
    .into_iter()
    .filter_map(|(name, on)| on.then_some(name))
    .collect()
}

#[cfg(not(any(target_arch = "aarch64", target_arch = "x86", target_arch = "x86_64")))]
fn visible() -> Vec<&'static str> {
    vec![]
}

pub(super) fn fingerprint(cases: &[Case]) -> (usize, String) {
    let mut rows = Vec::new();
    for case in cases {
        for n in case.sizes {
            let (output, ticks) = control(case, n);
            let mut answer = Sha256::new();
            for v in output {
                answer.update(v.to_le_bytes());
            }
            rows.push(
                value!({"structure":case.structure,"rust":case.rust,"workload":case.workload,
                "size":n,"rounds":2u64,"ticks":ticks,"output":format!("{:x}",answer.finalize())}),
            );
        }
    }
    let bytes = to_vec(&rows).unwrap();
    (rows.len(), format!("{:x}", Sha256::digest(&bytes)))
}

pub fn report(cases: &[Case]) {
    let (count, controls) = fingerprint(cases);
    let threads = std::thread::available_parallelism().ok().map(|n| n.get());
    let record = value!({"format":"trame.collection-probe/1",
        "target":env!("BENCH_TARGET"),"rustc":env!("BENCH_RUSTC"),"optimization":env!("BENCH_OPT"),
        "wordBits":usize::BITS,"endian":if cfg!(target_endian="little"){"little"}else{"big"},
        "availableThreads":threads,"selectedFeatures":visible(),"rows":count,"controlsSha256":controls});
    let mut stdout = std::io::stdout().lock();
    stdout.write_all(&to_vec(&record).unwrap()).unwrap();
    stdout.write_all(b"\n").unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stable_across_replays_and_sensitive_to_coverage() {
        let cases = crate::cases();
        let fingerprint_one = fingerprint(&cases);
        assert!(fingerprint_one.0 > 0);
        assert_eq!(fingerprint_one, fingerprint(&cases));
        assert_ne!(fingerprint_one.1, fingerprint(&cases[1..]).1);
    }
}
