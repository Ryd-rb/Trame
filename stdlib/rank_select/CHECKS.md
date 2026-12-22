# Rank/select development checks

The [interface](README.md) is provisional. The checks registry binds types, not proofs. The interpreter decodes the exact compact bytes once, selects a test entry on a clone and validates it for each invocation. The lab verifies the embedded file against the same bytes before lowering. No central registration or extra dependency is required.

## Reproduce

From the repository root in PowerShell, with the locked packages cached and ordinary Rust and Node tools on PATH. The last three commands use a fresh sample name outside the repository. Keep the executable unchanged between collection and replay. Stop other project builds first.

```powershell
$env:CARGO_BUILD_JOBS='2'
node tools/start-collection.mjs rank_select --check
node tools/check-compact.mjs
rustfmt --edition 2024 --check stdlib/rank_select/benchmark.rs
cargo fmt --manifest-path stdlib/rank_select/checks/Cargo.toml -- --check
cargo test --manifest-path stdlib/rank_select/checks/Cargo.toml --target-dir .trame-build/lab-rank_select --locked --offline
cargo test --manifest-path stdlib/rank_select/checks/Cargo.toml --target-dir .trame-build/lab-rank_select --locked --offline --release
cargo clippy --manifest-path stdlib/rank_select/checks/Cargo.toml --target-dir .trame-build/lab-rank_select --locked --offline --all-targets -- -D warnings
cargo fmt --manifest-path stdlib/rank_select/lab/Cargo.toml -- --check
cargo test --manifest-path stdlib/rank_select/lab/Cargo.toml --target-dir .trame-build/lab-rank_select --locked --offline
cargo test --manifest-path stdlib/rank_select/lab/Cargo.toml --target-dir .trame-build/lab-rank_select --locked --offline --release
cargo clippy --manifest-path stdlib/rank_select/lab/Cargo.toml --target-dir .trame-build/lab-rank_select --locked --offline --all-targets -- -D warnings
cargo build --manifest-path stdlib/rank_select/lab/Cargo.toml --target-dir .trame-build/lab-rank_select --release --locked --offline
.trame-build/lab-rank_select/release/trame-collection-lab.exe --check
.trame-build/lab-rank_select/release/trame-collection-lab.exe --probe
.trame-build/lab-rank_select/release/trame-collection-lab.exe --sample ../VOLA-08-1.trc
.trame-build/lab-rank_select/release/trame-collection-lab.exe --replay ../VOLA-08-1.trc
cargo run --example summary --manifest-path stdlib/rank_select/lab/Cargo.toml --target-dir .trame-build/lab-rank_select --locked --offline -- ../VOLA-08-1.trc
```

## Coverage

* `checks/tests/source.rs` exercises both results and memory with the provisional interpreter, all patterns through length 3, selected longer queries and no-access scalar cases. A Boolean enumeration builds the expected positions and packs each directory word from independent prefix differences. Guards surround both allocations. Excess capacity is excluded from grants. The per-call limit is 100,000 logical steps.
* `lab/tests/enumerate.rs` exercises every position and both symbols' ordinals through the first missing one. It covers every pattern through length 10 and longer boundary, single-bit, complement, run, alternating and deterministic random cases with high padding set. Checks exact capacity, every slot and initialization marks, read-only queries and the inverse identities. Native bounds are 100,000 ticks per build and 20 million per vector's query sequence.
* `lab/tests/trace.rs` cross-checks the interpreter with traced and untraced native calls, plus a logical profile by function. It compares all completed steps, branch choices, little-endian memory events, outputs and both allocations. The original packet reproduced a disagreement on a denied, misaligned access and an extra native tick on fault. The integrated tests require identical completed tick counts, the exact event prefix and a separate failed site. Within a valid allocation, alignment takes precedence over the denied effect. These cases do not establish equivalence for arbitrary inputs.

## Paired workloads

17 cases, each at two bit lengths. The primary sizes are 8,191 and 524,301 bits, with 1 KiB and just over 64 KiB of input. The additional bit scan uses 511 and 8,191 bits to bound its work. Cache residency is uncontrolled. The harness also supplies nine small sizes. Input words use the shared deterministic generator, one match per full sparse word, or alternating 1,024-bit runs. Force the first two positions to one and zero where present so that tiny inputs exercise both symbols. Set every padding bit.

Build is one operation including all stores and consumption of the entire directory. Each repetition overwrites all required words without clearing or allocating. Rust uses u64 slices, count_ones and the same two-word layout and tail policy. Native uses byte regions with writes only to q. Resident rows start from the same prebuilt immutable bytes on both sides. Each round runs clamp(n,8,512)+4 calls, alternating symbols, with random or sequential rank positions or ordinals in the first or last 256 matches, followed by endpoint and missing probes. The sink consumes both status and value. The Rust query comparator uses packed rank and binary search, count_ones and trailing_zeros. Extra dense rank controls use one prefix per word or scan individual bits. These have different auxiliary space and are labeled separately.

Input creation, host representation conversion, setup and allocation are outside timing. Only untraced subject calls contribute guest ticks. The shared harness validates full sequences first, calibrates equal rounds, warms up three times and keeps all 20 alternating pairs. Report the two medians, middle halves and median of paired Trame/Rust ratios. Replay checks deterministic contents and executable identity. It cannot verify historical elapsed time. The logical profile counts guest steps, not cycles. No scan or search tuning was performed from unverified estimates.

## Observed on 2026-12-22

The Windows x64 development host used rustc 1.98.1 and Node 24.24.0. Both common probe digests matched before implementation. The exact-byte interpreter suite and native trace comparisons passed in the runs reported in the accompanying INTEGRATION.md. The profile reproduces with the lab test command above followed by `--test trace -- --nocapture`. The representative site replay covered 30 of 30 declared conditional outcomes, with 9,730 completed logical steps. Of these, 2,142 occurred in shape, 2,048 in within and 1,053 in population. The sample includes deliberately difficult ordinals and invalid calls. It does not estimate application frequencies or CPU costs. The implementation retains the checked scalar search and bit scan.

One negative case initially failed. With build length 3, capacity 3, a pointer at offset 1 and a read range of 8..16, the first 8-byte load is both denied and misaligned. The interpreter reports memory.alignment. Both native modes report Access. The test `denied_and_misaligned_reproducer` preserves this discrepancy and checks the common prefix and resulting memory. A separate range 1..9 isolates Alignment. No backend behavior was changed. A strict Clippy diagnostic on constant-size chunks was corrected using slice::as_chunks.

The companion report contains exact commands, hashes, replay evidence, timing spreads and integration limits. The integrated inventory is intentionally unchanged. No general verification, acceptance, resource advantage or blind-trial conclusion follows.
