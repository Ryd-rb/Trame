# Trame and Rust collection performance

[First measurements](results/initial/README.md) · [Raw nanoseconds](results/initial/samples.trc) · [Source-machine comparisons](../../bootstrap/native/tests/libraries.rs) · [Measurement decision](../../progress/0005-library-measurement.md)

The first run compared 16 named structures and interfaces at two sizes. Three structures have two Rust baselines each. Rust had the lower median paired time in all 38 rows. A slow result is retained in exactly the same way as a fast one.

## What ran

The collections are written in compact Trame. The [temporary native bootstrap](../../bootstrap/native/) lowers a validated subset of UM-S through checked Rust. Both sides run as native code in one optimized executable. The normal Trame path checks execution budgets, integer operations, shifts, buffer identities, alignment, access ranges and initialization. It counts logical steps. Full trace retention is off during timings. Source execution with the interpreter and step-by-step comparisons are separate tests. These figures do not isolate the cost of each guarantee.

The comparison uses identical key/value sequences, operation orders and output consumption. Workload generation, compilation, buffer allocation and initial host setup occur outside each timed interval. Setup required by the workload, including resets, remains timed. Rust uses preallocated vectors, queues, heaps and hash tables where practical. The Rust B-tree implementations retain their normal node allocations. Rust HashMap uses a single standard random state per execution. Its physical bucket count, keyed hashing and probe strategy differ from the two fixed-capacity Trame maps. The 50% occupancy label refers to live entries divided by requested capacity. Ordered collections include a sorted-vector baseline and the usual Rust B-tree alternative.

Each comparison checks the full returned value sequence on two untimed rounds. The harness selects the same repeat count for both sides, doubling until the faster side reaches 1 ms, the slower reaches 40 ms, or the count reaches 16,384. It then discards three warmup pairs and keeps 20 timed pairs in alternating order. Each timed pair rechecks the digest of all consumed results and the Trame step count against warmup. The summary uses the median pairwise ratio and medians of the two halves for the quartiles. Logical steps are distinct from processor cycles. Nothing here measures energy, peak memory or the research goal against tuned assembly.

Sizes are elements or keys except for bitset bits and graph vertices. CSR times include validation, traversal and consuming distances and discovery order. Dense graph times include initialization, assignments, positive-length closure, edge count and consuming final rows. Range queries use half-open intervals and modular u64 sums. The tree comparison includes a matched Rust treap using the same parent links, priorities and compact node storage.

## First run

Measured commit `ea7665e46ab7dee061289aa893dcba6933b53d4b` on 2026-12-22 from 07:01:17 through 07:01:44 UTC. Windows x64 build 26300, AMD Ryzen AI Z2 Extreme with 8 cores and 16 logical processors. Stable rustc 1.98.1, x86_64-pc-windows-msvc, opt-level 3, thin LTO, one codegen unit, overflow checks on. The executable and symbols are retained locally under `private/collection-measurements/initial`. The [sample record](results/initial/samples.trc) has SHA-256 `fbc7b719064934966673e188b7b805954f74a46e13f60bf05098d66aa5d99be8`.

The harness uses monotonic elapsed time. No concurrent project builds were active at measurement boundaries. CPU affinity, background activity, temperature and frequency were uncontrolled. The available Windows token is unelevated, so kernel ETW was unavailable. The measurements support this implementation and workload on this host. They supply no general language comparison, production authorization or universal performance ranking.

## Reproduce

Run from the repository root in PowerShell with the locked dependencies available. The final two commands write compact data to a fresh path and render it as Markdown.

```powershell
$crate = 'benchmarks/collections/Cargo.toml'
$target = '.trame-build/collections-bench'
cargo test --manifest-path $crate --target-dir $target --locked --offline --release
cargo build --manifest-path $crate --target-dir $target --locked --offline --release
& "$target/release/trame-collections-bench.exe" --check
node benchmarks/collections/measure.mjs new-samples.trc
cargo run --example summary --manifest-path $crate --target-dir $target --locked --offline -- new-samples.trc
```

Debug and release correctness checks, formatting and strict all-target lint are required during development. Run the benchmark after builds stop. Do not compare instrumented profiling times with the normal release executable.
