# AVL development checks

Scope: compact UM-S AVL ordered map under `stdlib/avl/`, owner `sol-avl`.
Dependency: repository `progress/provisional/systems-ir/typed-02/work`, with the
existing compact/data/wire transitive dependencies pinned in `checks/Cargo.lock`.
No external data, holdout inputs, UI or image tests are used. Scalar memory access,
search, rotation-link and dense-compaction conventions follow `stdlib/trees`;
AVL balancing and deletion are in this module. The independent Rust control is
`std::collections::BTreeMap`, with a separate structural traversal checking all
active records, ordering, parent relationships, exact heights and subtree sizes.
This traversal supplies no implementation path to the Trame program.

From the repository root in PowerShell:

```powershell
$env:CARGO_BUILD_JOBS='3'
cargo test --manifest-path stdlib/avl/checks/Cargo.toml --target-dir .trame-build/stdlib-avl --locked --offline -- --nocapture
cargo test --manifest-path stdlib/avl/checks/Cargo.toml --target-dir .trame-build/stdlib-avl --locked --offline --release -- --nocapture
cargo fmt --manifest-path stdlib/avl/checks/Cargo.toml -- --check
cargo clippy --manifest-path stdlib/avl/checks/Cargo.toml --target-dir .trame-build/stdlib-avl --locked --offline --all-targets -- -D warnings
```

The differential suite exercises sorted/reversed/mixed insertions, all four
three-key rotation patterns, multiple removal orders, mixed replacements and
removals, successor splicing, dense record movement, repeated capacity reuse,
full-capacity replacement/refusal, empty maps, absent keys, and zero/MAX keys
and values. Every mutation checks lossless map state against BTreeMap and checks
all AVL structural invariants. Queries compare exact, lower-bound, rank and
select answers with the independent sorted Rust map, while asserting unchanged
storage. Each guarded execution checks the eight bytes on both sides of the
caller buffer. Every declared conditional has both outcomes inventoried from
evaluator trace events; the suite fails if any declared outcome is missing.

Negative controls check malformed scalar metadata before any access, missing
read/write effects, insufficient extent and misalignment. A separate control
starts with uninitialized unused records, inserts using only write effects and
reads its initialized record with read-only effects. Structural corruption is
outside the documented precondition; this suite does not claim arbitrary corrupt
node records are detected by the library.

Environment: Windows PowerShell, rustc 1.98.1 (48a229cea 2026-09-01), Node v24.24.0.
All algorithm operations run through exact source bytes in the provisional
bounded evaluator with a 200,000 tick limit per call. The registry checks types,
not full immutable semantic proof contracts. No isolated review, live trial,
release admission, native physical timing, peak memory or joules are established
by these tests. Paired native/Rust performance is retained separately by the lead.

An initial strict Clippy run detected only a cloned-slice test-style
lint; replacing that clone with `std::slice::from_ref` made strict Clippy pass.

Exact algorithm artifact: `avl.trame`, 17,991 bytes, SHA-256
`8bfc2a7e00c18e4bf35617ab7f5b19c7d09432652a978fcd93f0c005b527e45b`.
Lockfile SHA-256:
`3402d751d9bf597d64fdaed8a9d75a6b3e0f7ec5b47d4c39708af90f2609fb13`.

Observed 2026-12-22: release suite PASS, 2 tests, all 66 declared branch outcomes
covered, 137.88 seconds in the provisional evaluator. Strict Clippy and fmt
checks PASS. Debug suite PASS, 2 tests, all 66 declared branch outcomes covered,
366.85 seconds. No Trame runtime source correction was required during validation.

Manual source review checked both double-rotation directions, refresh ordering
(old parent before promoted child), root changes during ancestor ascent,
successor splicing before rebalance, and compaction after rebalance. Compaction
changes IDs and links while retaining the moved record's exact height and size.
All scalar index, height and size arithmetic is checked; the documented entry
invariants bound these operations. This is author review, not independent review.
