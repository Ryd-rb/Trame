# Evidence for the interval index

Scope is provisional library development at `c55d99fc7c7063c5912672e834b3f6541de4894c`.
The four manifests and locks come from `node tools/start-collection.mjs interval_tree`.
The typed registry follows the existing AVL caller. Scalar addressing, shape,
rotation links, splice and compaction conventions adapt the in-project AVL
and treap modules to eight-word records. No shared source or registration
changes are required for the standalone lab.

## Tests

* `checks/tests/source.rs` uses the real decoder and typed-02 evaluator.
  Each call starts at offset 8 with separate allocation identities. The output
  starts uninitialized and write only. Effects exclude both guards. Malformed
  metadata must cause zero memory events. The fixture checks alignment,
  bounds, access grants, missing initialization and step exhaustion separately.
  The branch inventory is derived from declared conditional sites, compared
  with both outcomes in the interpreter trace.
* `checks/tests/common/model.rs` compares with a BTreeMap keyed by (low, id).
  The direct filter never uses tree augmentation. An independent recursive
  walk checks exact active reachability, key order, reverse links, balance,
  recomputed heights and maxima after each mutation. Tests compare all result
  words including prior values, insertion flags, empty output, tail bytes,
  inactive storage, unchanged states on rejection and both offset guards.
* Reproduce a deletion hazard with lows 8,4,14,2,6,10,16,11 and highs
  99,6,70,3,7,20,18,12. Delete (8,1) and query [70,MAX). The old maximum
  must disappear, even though the successor has its own right child.
  For high-only changes, fill three slots with [1,2), [2,3), [3,4), extend
  the first high to MAX, change the middle high under that maximum, then
  shrink both. These examples accompany LL/RR/LR/RL rotations, equal starts
  and ends, arbitrary ids, root collapse, missing keys and reuse.
* `lab/tests/native.rs` repeats the examples through the interpreter, native
  trace and native fast mode. It compares all completed sites, branches, load
  and store widths, offsets, bits, results, ticks and both allocations.
  Call, return and exit are ordinary steps in the native projection. Both
  machines record only completed steps. A failed access leaves the same
  prefix, with a separate native diagnostic for the rejected instruction. Fuel limits stop before a new tick.
  No faulting invocation is committed.
* The native suite constructs all 36 maps over endpoints 0..=2 and ids 0,1,
  in forward and reverse order. For each, it applies 16 candidate mutations
  separately and tests all nine endpoint pairs with first and collect at
  capacities 0..=4. This covers 1,152 transitions and 62,208 overlap calls.
  It also checks 3 x 2,048 seeded operations (11, 137, 0xdead_beef), each
  followed by a first and a collection query, at node capacity 96. This
  covers bounded states and histories, without exhausting arbitrary paths.

## Measuring

The lab has 25 cases and 50 measured rows. Test sizes are 1, 2, 7, 32, 63,
64, 65, 123 and 512. The deterministic shuffled keys and probe sequence are
created outside the timed batch. Four resident shapes exercise sparse,
nested, high-overlap and clustered results. First uses n+2 calls. Collect
uses min(n,16)+2 including a full range and a no-hit query. Each competitor
consumes status, payload and every emitted word through the same sink.
The immutable tree is populated outside timing on both sides. A full-size
output is preallocated, so Rust can emit in one pass knowing every hit fits.
The guest retains its general count-before-write behavior. The scans stop at
the upper start bound and stop on the first hit for first-witness requests.

Churn uses the matched arena only. It includes n inserts, n replacements,
n remove/missing-remove/reinsert triples and n final deletions. All returned
words, including the evolving root and length, are compared. Both finish
empty and reuse storage each round. The independent Rust AVL uses a reserved
Vec with a sentinel, recursion and key-guided relocation after deletion.
It uses no parent links. Sorted Vec stores triples. BTreeMap uses its normal
allocator. Profiles count distinct slots touched per public call and actual
maximum-field loads and stores, including repeated passes. Test-only trace
storage lasts one invocation. Timing retains all checks with full traces off.

The ordinary test budget is 200,000 steps per call, profile budget 500,000.
The paired lab uses the standard u64::MAX batch budget, finite precomputed
operation counts and the repository calibration cap. No energy, peak RSS,
CPU-cycle count, general proof, independent review or release is established.

## Reproduce from the root (PowerShell)

```powershell
$env:CARGO_BUILD_JOBS='2'
node tools/start-collection.mjs interval_tree --check
node tools/check-compact.mjs
rustfmt --edition 2024 --check stdlib/interval_tree/benchmark.rs
cargo fmt --manifest-path stdlib/interval_tree/checks/Cargo.toml -- --check
cargo test --manifest-path stdlib/interval_tree/checks/Cargo.toml --target-dir .trame-build/lab-interval_tree --locked --offline
cargo test --manifest-path stdlib/interval_tree/checks/Cargo.toml --target-dir .trame-build/lab-interval_tree --locked --offline --release
cargo clippy --manifest-path stdlib/interval_tree/checks/Cargo.toml --target-dir .trame-build/lab-interval_tree --locked --offline --all-targets -- -D warnings
cargo fmt --manifest-path stdlib/interval_tree/lab/Cargo.toml -- --check
cargo test --manifest-path stdlib/interval_tree/lab/Cargo.toml --target-dir .trame-build/lab-interval_tree --locked --offline
cargo test --manifest-path stdlib/interval_tree/lab/Cargo.toml --target-dir .trame-build/lab-interval_tree --locked --offline --release
cargo clippy --manifest-path stdlib/interval_tree/lab/Cargo.toml --target-dir .trame-build/lab-interval_tree --locked --offline --all-targets -- -D warnings
cargo build --manifest-path stdlib/interval_tree/lab/Cargo.toml --target-dir .trame-build/lab-interval_tree --locked --offline --release
.trame-build/lab-interval_tree/release/trame-collection-lab.exe --check
.trame-build/lab-interval_tree/release/trame-collection-lab.exe --probe
cargo test --manifest-path stdlib/interval_tree/checks/Cargo.toml --target-dir .trame-build/lab-interval_tree --locked --offline --release -- --nocapture
cargo test --manifest-path stdlib/interval_tree/lab/Cargo.toml --target-dir .trame-build/lab-interval_tree --locked --offline --release -- --nocapture
.trame-build/lab-interval_tree/release/trame-collection-lab.exe --sample ../VOLA-09-1.trc
.trame-build/lab-interval_tree/release/trame-collection-lab.exe --replay ../VOLA-09-1.trc
.trame-build/lab-interval_tree/release/trame-collection-lab.exe --sample ../VOLA-09-2.trc
.trame-build/lab-interval_tree/release/trame-collection-lab.exe --replay ../VOLA-09-2.trc
cargo run --example summary --manifest-path stdlib/interval_tree/lab/Cargo.toml --target-dir .trame-build/lab-interval_tree --locked --offline -- ../VOLA-09-1.trc
cargo run --example summary --manifest-path stdlib/interval_tree/lab/Cargo.toml --target-dir .trame-build/lab-interval_tree --locked --offline -- ../VOLA-09-2.trc
```

Use new sample names each time. Run samples only with project builds stopped.
Raw timing records and binaries stay outside the patch. Replay binds ordered
results, logical steps and executable bytes. It cannot certify elapsed time.
The lead must register native and benchmark modules together before running
the shared inventory against this new source.

## Observed results on 2026-12-22

On Windows x64, Rust 1.98.1 and Node 24.24.0, layout, compact guard,
formatting and strict all-target Clippy passed. Debug and release each passed
three source tests, three lab binary tests and four native integration tests.
The source suite observed all 90 conditional outcomes. The nonvisual baseline,
14 native bootstrap tests and the six- and 58-row reference probes passed
before and after the changes. The 50-row standalone probe digest was
`a44188247683db24882cb28a6e9f87b2a5864d5c39da8382bec1c41aac38b94d`.

The first profile at n=512 showed 24,180 maximum stores for 3,072 churn
operations. Passing child information from refresh to balance and propagating
only changed maxima for replacements reduced that to 20,706 stores and
reduced logical steps from 7,695,089 to 5,771,124. This is a step comparison.
It does not attribute elapsed-time differences to one change.

Both final samples passed same-executable replay. Trame had lower median
paired time in 3 of 50 comparisons in both samples, all at n=512 for first
witnesses (disjoint vs both scans and clustered vs BTreeMap). Rust won
the other 47, including all matched AVL comparisons. For n=512 churn, the
two Trame medians were 928.09 and 1,001.86 ns/op versus Rust at 123.02
and 124.39. The paired ratios were 7.94 and 7.91. See the accompanying
integration report for every row, spread, sample hashes and host limits.
