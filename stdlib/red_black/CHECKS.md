# Reproducing the red-black set checks

Work from the pinned repository root. The checks use the provisional typed-02 evaluator. The lab builds the same bytes via `bootstrap/lab/build.rs` and includes the local `benchmark.rs`. There is no shared registration in this slice. Both Cargo projects use the existing locks and add no external dependencies.

```powershell
$env:CARGO_BUILD_JOBS='2'
node tools/start-collection.mjs red_black --check
node tools/check-compact.mjs
rustfmt --edition 2024 --check stdlib/red_black/benchmark.rs
cargo fmt --manifest-path stdlib/red_black/checks/Cargo.toml -- --check
cargo test --manifest-path stdlib/red_black/checks/Cargo.toml --target-dir .trame-build/lab-red_black --locked --offline
cargo test --manifest-path stdlib/red_black/checks/Cargo.toml --target-dir .trame-build/lab-red_black --locked --offline --release
cargo clippy --manifest-path stdlib/red_black/checks/Cargo.toml --target-dir .trame-build/lab-red_black --locked --offline --all-targets -- -D warnings
cargo fmt --manifest-path stdlib/red_black/lab/Cargo.toml -- --check
cargo test --manifest-path stdlib/red_black/lab/Cargo.toml --target-dir .trame-build/lab-red_black --locked --offline
cargo test --manifest-path stdlib/red_black/lab/Cargo.toml --target-dir .trame-build/lab-red_black --locked --offline --release
cargo clippy --manifest-path stdlib/red_black/lab/Cargo.toml --target-dir .trame-build/lab-red_black --locked --offline --all-targets -- -D warnings
cargo build --manifest-path stdlib/red_black/lab/Cargo.toml --target-dir .trame-build/lab-red_black --release --locked --offline
.trame-build/lab-red_black/release/trame-collection-lab.exe --check
.trame-build/lab-red_black/release/trame-collection-lab.exe --probe
```

For case counters append `--test native -- --nocapture` to the lab test command. Keep new sample paths outside the checkout. Use the same binary for recording and replay.

```powershell
.trame-build/lab-red_black/release/trame-collection-lab.exe --sample ../VOLA-03-1.trc
.trame-build/lab-red_black/release/trame-collection-lab.exe --replay ../VOLA-03-1.trc
cargo run --example summary --manifest-path stdlib/red_black/lab/Cargo.toml --target-dir .trame-build/lab-red_black --locked --offline -- ../VOLA-03-1.trc
```

## What is compared

- Each call has a 200,000-step limit in the differential suites. Test storage starts eight bytes into a guarded allocation. In state histories every mutation is compared to an independent `BTreeSet`. A separate traversal checks live IDs, uniqueness, reachability, ordered keys, reciprocal parent links, permitted colors, root color, red edges and black height. Only this test traversal and the permutation enumerator use recursion.
- Every edit attempt is followed by first, last, membership and lower bounds at zero, the edited key and both saturating neighbors, and MAX. Queries have no write effect. Compare the entire buffer after queries, failed mutations and duplicate insertions. Check guards and untouched suffixes independently.
- The interpreter runs the 36 insertion/deletion order pairs on three keys, ordered and reversed histories including zero and MAX, a 96-step seeded history, empty/full/reuse cases and malformed metadata. Negative checks include unauthorized effects, uninitialized data, alignment and allocation bounds.
- The untraced native suite runs all 120 × 120 order pairs on five keys, four 2,048-step seeded histories, repeated root deletion and reuse. Traced histories identify fixup direction from the actual sibling-field load. They fail on a missing declared conditional outcome, missing mirrored case, absent deletion form or excess rotations.
- Differential replay uses the checked interpreter and both native modes. It checks outputs, final bytes, ticks, completed sites, choices, loads and stores, including width, address and data. Both clocks exclude a rejected access. Tests compare the full committed prefix and inspect the failed site separately. A fuel refusal adds no tick. A single fault at a time avoids assuming equivalent precedence for simultaneous violations. Native initialized-byte marks are compared across native modes.

### Observations

On Windows x64, rustc 1.98.1, the native witness suite visited all 64 outcomes of 32 conditionals. It observed both sides for red sibling, black sibling with black children, near-only red and direct far-red repair. Forms included singleton, red and black leaf, single child at and below the root, adjacent and deeper successor, and moving the last ID into the root's new slot. For example, insert 1, 3, 2 and remove 1 to relocate the root, then remove 2 to remove a root with one child.

The fixed edit trace reported 178,956 completed logical steps across its normal status paths, 7,795 loads, 4,630 stores and 86,975 steps in address calculation. The 203 rotations and 163 last-record copies contributed 2,233 direct steps in `turn` and 2,788 direct steps in `compact` including skip tests. Those function-local counts exclude their callees. Address steps also serve these operations. This is a count of executed guest sites, not attributed CPU time. The implementation retains the checked offsets and per-access grants.

## Workloads

Both sides receive the same precomputed order. Keys are 4j+2 on a permutation of 0 through n−1 or in increasing order. The comparison labels distinguish Rust's ordinary allocating BTreeSet from a preallocated, safe, 40-byte-per-node parent-linked Rust tree. The latter uses `Vec<Node>` with one-based links, a separate root, successor substitution, bottom-up repair and last-record compaction. It is included only by the benchmark binary.

| Round | Count | Work and consumption |
|---|---:|---|
| Resident | 3n | Build outside the clock. Probe each member, its preceding gap and an out-of-range key. Consume presence and key for every result. Exact probes enumerate the full resident set. |
| Sliding | 4n | Fill n, then alternate removing one old key and inserting its unused successor. Drain the replacements in reverse change order. |
| Increasing / shuffled | 2n + 2 | Fill, attempt a duplicate and an absent removal, then drain in fill order. |

Each edit contributes its returned flag. Every round consumes the final length and checks the expected cardinality. Mutating rounds return to empty inside the timing interval. BTreeSet node allocation and deallocation remain timed for edits. Input creation, initial storage and resident prefill are outside, including the prefill ticks. The shared harness compares full result sequences over two rounds before timing. Timed comparisons retain all 20 alternating pairs after calibration and three warmups. Only native trace recording is disabled. See the [paired method](../../benchmarks/collections/README.md).

The standalone target needs no inventory edits. The integrated inventory is expected to flag this folder until the lead registers the native module and benchmarks. Finite tests leave formal coverage, independent review, code-generation correctness, energy, peak memory, trial and admission open.
