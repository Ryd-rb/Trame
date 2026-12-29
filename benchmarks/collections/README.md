# Trame and Rust collection performance

[Windows x64 immediate arithmetic](results/immediate-z2/README.md): 1.008x median speedup over the comparison compiler. Rust led 99 of 99 rows.

[Windows x64 scalar comparisons](results/compare-z2/README.md): 1.041x median speedup over the snapshot compiler. Rust led 99 of 99 rows.

[Windows x64 local tuple snapshots](results/snapshot-z2/README.md): 2.278x median speedup over the staged compiler. Rust still led all 99 rows.

[Windows x64 checked arithmetic and staged transfers](results/staged-z2/README.md): 1.37x median speedup over the previous Trame compiler. Rust still led all 99 rows.

**[Sparse Windows x64 file adapter](results/sparse-z2/README.md):** across 99 matched cases Trame's median peak working set fell from 71.52 to 3.43 MiB, versus 5.38 MiB for the Rust control. Rust remained faster in every case. The measurements include the respective drivers.

**After the cutover:** [99 Windows x64 comparisons with Rust, C++ and handwritten assembly](results/self-host-z2/README.md) use the migrated `tramec-native`. They cover all four current collection clients and selected library kernels, not the historical 512-row suite below.

[Checked record and column workloads on Z2 Extreme](results/z2/README.md) · [30-structure measurements](results/7945hx/README.md#ten-new-collections) · [Raw nanoseconds](results/7945hx/vola.zip) · [Source-machine comparisons](../../bootstrap/native/tests/libraries.rs) · [Measurement decision](../../progress/0005-library-measurement.md)

The combined suite covers 512 workload, size and Rust control combinations. Four recorded builds ran on a Ryzen 9 7945HX. Rust led all 238 comparisons selected for algorithm or storage similarity across the ten new structures. Trame led both extra naive bit-scan cases on every run. The [shift measurements](results/shifts/README.md) and [raw shift samples](results/shifts/samples.trc) retain an earlier comparison.

The [20-structure run](results/avl/README.md) compares 58 workloads by size and Rust counterpart, with 1,160 alternating pairs. Rust had the lower median paired time in every row. Each new collection needs real paired workloads before the inventory test will pass. The [first run](results/initial/README.md) compared 16 named structures and interfaces at two sizes. Three structures have two Rust baselines each. Rust had the lower median paired time in all 38 rows. A slow result is retained in exactly the same way as a fast one.

## Checked loops and profile-guided builds

The [512 comparisons and four-size controls](results/7945hx/checked.md) include complete results for regressions, timing schedules and held-out sizes. The release executable can also check an older schedule with `--schedule-check ORIGINAL_EXE FILE`. Use `--train` only for separate profile training. Build the `scans` example for the 32-row suite and run `summary --scans FILE` for its report.

Two standalone examples use the same release profile. The
[bit operations](examples/bit_ops.rs) compare public calls with Rust
integer methods and check ticks and results before reporting 20 alternating
pairs after four warmups. The [prefix and page probes](examples/prefix_pages.rs)
use the standard collection runner, including explicit replay and schedule
checks. Neither changes the existing schedules.

## Direct branches and loops

The [structured run](results/structured/README.md) measured commit `385ea6b3bb9c7b4ff11939595d0c6003ec48a6cf` on 2026-12-22 from 07:47:03 to 07:47:26 UTC. The [raw record](results/structured/samples.trc) has SHA-256 `a648eaf008bd70c738432d75644ef95fa20eb087914f6e4281e14fded4d7b22d`. All 58 rows passed replay with the original executable.

The [native counters and assembly](results/avl/profile.md) motivated replacing a block dispatcher with structured control flow. The installed set contains 246 functions, including 152 multi-block functions. All of these graphs fit the structured lowering. Larger or irreducible graphs retain the dispatcher. The branch and memory traces on the source cross-checks, including compiler workloads, still matched.

Relative to the [AVL baseline](results/avl/README.md), 56 of 58 Trame medians fell. The geometric mean of the earlier times divided by the new times was 1.62. Both sparse-table build medians rose, by about 1% at 32 and 5% at 512. Logical ticks per round matched for every row and all 37 equal-batch pairs had the same consumed result digest. Rust still had a lower median paired time in every row.

## Reproduce across machines

The [single-collection lab](../../bootstrap/lab/README.md) runs one module through the native compiler and this same paired measurement code. It can exercise the existing AVL example without adding a subject to the central inventory. The release executable accepts `--probe` for deterministic, clock-independent cross-host controls, `--sample NEW.trc` for a fresh byte-exact measurement file and `--replay NEW.trc` for verification. Both the full and standalone executables use these commands.

## Checked overlapping moves

The [shifts run](results/shifts/README.md) measured commit `1aede7e2a9732fa8999f34ceed10c153b2ec2702` on 2026-12-22 from 07:49:57 to 07:50:16 UTC. The [raw record](results/shifts/samples.trc) has SHA-256 `9f46e245cdb3672358b545bc05a14315c0f32a30609f02c79cc7017ab59d64c5`. All 58 rows passed replay with the original executable.

A typed recognizer identifies counted shifts over one or two word columns. The preflight covers all lanes before any mutation. The [native controls](../../bootstrap/native/tests/shifts.rs) covered 168,168 combinations of operation, storage mode and budget. A first strict lint pass found a redundant clone. The corrected build passed lint, both test profiles and the paired validation.

Against the [direct branches run](results/structured/README.md), at size 512 the sorted-vector map comparison moved from 1,218.90 to 93.93 ns per operation, with Rust at 30.30. The corresponding set went from 629.48 to 77.98, with Rust at 24.67. Across all rows 32 Trame medians fell and 26 rose. These include unaffected algorithms. The geometric mean of old divided by new medians was 1.27. Logical ticks per round matched in all 58 rows and result digests matched across the 43 equal batch sizes. Rust had the lower paired median in every row.

## Second CPU and toolchain

[All 58 comparisons on the Ryzen 9 7945HX](results/7945hx/README.md) include six process runs, the original raw samples, two toolchains and cross-host replay. These rows are kept separate from the local measurements.

## What ran

The collections are written in compact Trame. The [temporary native bootstrap](../../bootstrap/native/) lowers a validated subset of UM-S through checked Rust. Both sides run as native code in one optimized executable. The normal Trame path checks execution budgets, integer operations, shifts, buffer identities, alignment, access ranges and initialization. It counts logical steps. Full trace retention is off during timings. Source execution with the interpreter and step-by-step comparisons are separate tests. These figures do not isolate the cost of each guarantee.

The comparison uses identical key/value sequences, operation orders and output consumption. Workload generation, compilation, buffer allocation and initial host setup occur outside each timed interval. Setup required by the workload, including resets, remains timed. Rust uses preallocated vectors, queues, heaps and hash tables where practical. The Rust B-tree implementations retain their normal node allocations. Rust HashMap uses a single standard random state per execution. Its physical bucket count, keyed hashing and probe strategy differ from the two fixed-capacity Trame maps. The 50% occupancy label refers to live entries divided by requested capacity. Ordered collections include a sorted-vector baseline and the usual Rust B-tree alternative.

Each comparison checks the full returned value sequence on two untimed rounds. The harness selects the same repeat count for both sides, doubling until the faster side reaches 1 ms, the slower reaches 40 ms, or the count reaches 16,384. It then discards three warmup pairs and keeps 20 timed pairs in alternating order. Each timed pair rechecks the digest of all consumed results and the Trame step count against warmup. The summary uses the median pairwise ratio and medians of the two halves for the quartiles. Logical steps are distinct from processor cycles. Nothing here measures energy, peak memory or the research goal against tuned assembly.

Sizes are elements or keys except for bitset bits and graph vertices. CSR times include validation, traversal and consuming distances and discovery order. Dense graph times include initialization, assignments, positive-length closure, edge count and consuming final rows. Range queries use half-open intervals and modular u64 sums. The tree comparison includes a matched Rust treap using the same parent links, priorities and compact node storage.

## First run

Measured commit `ea7665e46ab7dee061289aa893dcba6933b53d4b` on 2026-12-22 from 07:01:17 through 07:01:44 UTC. Windows x64 build 26300, AMD Ryzen AI Z2 Extreme with 8 cores and 16 logical processors. Stable rustc 1.98.1, x86_64-pc-windows-msvc, opt-level 3, thin LTO, one codegen unit, overflow checks on. The executable and symbols are retained locally under `private/collection-measurements/initial`. The [sample record](results/initial/samples.trc) has SHA-256 `fbc7b719064934966673e188b7b805954f74a46e13f60bf05098d66aa5d99be8`.

The harness uses monotonic elapsed time. No concurrent project builds were active at measurement boundaries. CPU affinity, background activity, temperature and frequency were uncontrolled. The available Windows token is unelevated, so kernel ETW was unavailable. The measurements support this implementation and workload on this host. They supply no general language comparison, production authorization or universal performance ranking.

## Inlining short checked functions

The [second run](results/inline/README.md) measured commit `caec7de726ad41db0eb9c70680d6f288fc7155ea` from 07:08:15 to 07:08:34 UTC on the same host with the same method. Its [raw record](results/inline/samples.trc) has SHA-256 `0598d0b3cad8bac74a59e2105ad3f9971102540954219cd7f1c0ba774ce328da`. The [instrumented workload](results/initial/profile.md) motivated inlining small straight-line functions, tick and checked memory access. Each row retained its logical ticks per round. All 29 rows with equal batch sizes also had the same result digest across executables. The remaining nine changed batch size during calibration. Every row matched its Rust implementation within each run.

30 of 38 Trame medians fell. The geometric mean of initial divided by second median times across the rows was 1.30. At size 512 the open-addressed and chained maps fell from 61.53 to 54.69 and 71.33 to 55.95 nanoseconds per operation respectively. The stack regressed from 3.50 to 11.98. Small Fenwick and treap workloads, both vector sizes and both disjoint-set sizes also had higher medians. Rust still won all 38 pairs of medians. Separate run timing and variable host conditions limit the conclusions one can draw about individual compiler changes.

## Index and graph workloads

The current harness checks each library module against its named workloads and fails if a new collection omits a corresponding Rust comparison. It also checks the stack, queue and set interfaces implemented in other modules. Scalar and scanner modules are excluded. The initial benchmark tables above cover the first 16 interfaces.

* The binary radix tree uses 32-bit addresses. Insertion includes root initialization and previous values. Resident lookup mixes exact searches and longest-prefix matches, with both stored addresses and separate probes. The Rust trie uses indices into preallocated nodes with two children. Both use a default prefix and the same maximum capacity. The Trame root ID is one and Rust uses index zero.
* Sparse range minima use a fixed rectangular table of leftmost source indices. One build time includes consuming the table and its initially zero padding. A separate query time includes the returned value and index over half-open ranges. Setup and its logical ticks are excluded from resident-query rows for both indexes.
* Weighted CSR uses 16 and 256 vertices. Dijkstra includes full validation, a linear scan for the next vertex with lowest-ID tie breaks, three outgoing edges per vertex, zero or positive weights, unreachable vertices and consumption of every distance, parent and state. The independent Rust version uses checked addition.
* Two more rows per size exercise Kahn's algorithm with a fixed FIFO on an acyclic graph and one with a cycle. Both consume status, processed count, lowest blocked vertex, residual indegrees and the exact queue prefix. The empty-edge one-vertex test originally exposed an invalid zero-byte grant in the comparison harness. It now supplies one unused word with a logical edge count of zero.

## Expanded baseline

The [52 comparisons across 19 structures and interfaces](results/expanded/README.md) at commit `11786a3e8c533371ce0bdd68ecee8534202eeabf` ran on the same host from 07:19:46 to 07:20:14 UTC. Rust had the lower median paired time in all 52. The [compact report](results/expanded/samples.trc) has SHA-256 `3c8b0b2b10a1ac1aa2b58b61b6c553f84e21544247d3f1160c3ebc99c5b4a2f9`. The original executable and matching symbols are retained locally under `private/collection-measurements/expanded`. The same executable passed `--replay`, rechecking all operation counts, step counts, consumed results and sample shapes. See [the stack investigation](results/stack-profile.md) for the next experiment.

## Short multi-block functions

[The next run](results/short/README.md) at commit `a5fd98e581d1b9570990f79e36270bd58d6f817a` used the same 52 workload pairs from 07:24:53 to 07:25:18 UTC. The [compact report](results/short/samples.trc) SHA-256 is `a2d7b01431b9a9c8ade06a768e7141adf689b6665c8b2651aab80d8e8bd9b07f`. The original executable and matching symbols are retained locally under `private/collection-measurements/short`. Replaying all rows with that executable passed. A concurrent new AVL source under development was outside this executable. The inventory test correctly flagged it for an additional comparison.

Inlining through five blocks and nine combined instructions and terminators reduced the stack median at 512 from 12.14 ns to 2.92 ns. The Rust vector took 0.69 ns. The two hash maps averaged 45.48 ns and 44.70 ns per operation in the 512-entry rows versus 9.56 ns and 8.67 ns for Rust HashMap. Trame medians fell in 35 of 52 comparisons with a geometric mean of 1.12 for expanded divided by short timings. Several graph times increased, including both Dijkstra sizes and acyclic topological sorts. Rust retained lower paired medians across the board. The guest step counts per round were unchanged across all 52 rows. The 30 matching batch sizes have identical consumed digests between builds. Calibration changed the other batch sizes.

## AVL comparison

The [AVL run](results/avl/README.md) used commit `d1695dce1319dc29e3a41b6a78666f1ec0d03dd2` from 07:33:35 to 07:34:07 UTC on the same host. The [record](results/avl/samples.trc) has SHA-256 `9bae2bab9adaef7daf5293a4711f0319baa2e19646761b025e1b127e775fcd17`. The measured executable and matching symbols are retained locally under `private/collection-measurements/avl`. Replay passed on the exact measured executable.

The new rows compare two passes of insertion and replacement, then get and remove, against Rust BTreeMap and a hand-written Rust AVL with the same parent indices, heights, subtree sizes and compacted node pool. A separate resident run compares lower bound, rank and select against the latter. Rank counts keys strictly less than the probe. Selection uses zero-based order. Setup for resident queries is excluded. The matched Rust tree reserves one extra sentinel record. BTreeMap uses its normal node allocations. The Trame tree uses seven caller-owned words per entry and no allocator.

| 512-entry AVL operation mix | Trame ns | Rust ns |
|---|---:|---:|
| Updates and lookups vs BTreeMap | 648.03 | 21.99 |
| Updates and lookups vs indexed AVL | 642.04 | 49.58 |
| Resident lower bound, rank and select vs indexed AVL | 194.84 | 17.00 |

Each row is a separately timed workload. Both mixed rows have the same guest step count per operation.

## Reproduce

Run from the repository root in PowerShell with the locked dependencies available. Use a fresh output path. Replay uses the same executable and rechecks every case, pair count, operation count, logical step count and output digest before rendering the report. Timing values are historical observations. Replay checks their form and cannot establish how long the original run took.

```powershell
$crate = 'benchmarks/collections/Cargo.toml'
$target = '.trame-build/collections-bench'
cargo test --manifest-path $crate --target-dir $target --locked --offline --release
cargo build --manifest-path $crate --target-dir $target --locked --offline --release
& "$target/release/trame-collections-bench.exe" --check
node benchmarks/collections/measure.mjs new-samples.trc
& "$target/release/trame-collections-bench.exe" --replay new-samples.trc
cargo run --example summary --manifest-path $crate --target-dir $target --locked --offline -- new-samples.trc
```

Debug and release correctness checks, formatting and strict all-target lint are required during development. Run the benchmark after builds stop. Do not compare instrumented profiling times with the normal release executable.
