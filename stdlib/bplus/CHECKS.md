# Reproducing the standalone checks

From the repository root at `c55d99fc7c7063c5912672e834b3f6541de4894c`
with the locked dependencies in the Cargo cache, use the commands below.
Set `CARGO_BUILD_JOBS=2` for bounded concurrency. Omit `.exe` on non-Windows
hosts. Only the original checkout creation uses the scaffolding command without
`--check`. Do not regenerate the delivered files.

```sh
node tools/start-collection.mjs bplus --check
node tools/check-compact.mjs
rustfmt --edition 2024 --check stdlib/bplus/benchmark.rs
rustfmt --edition 2024 --check stdlib/bplus/pages.rs
cargo fmt --manifest-path stdlib/bplus/checks/Cargo.toml -- --check
cargo test --manifest-path stdlib/bplus/checks/Cargo.toml --target-dir .trame-build/lab-bplus --locked --offline
cargo test --manifest-path stdlib/bplus/checks/Cargo.toml --target-dir .trame-build/lab-bplus --locked --offline --release
cargo clippy --manifest-path stdlib/bplus/checks/Cargo.toml --target-dir .trame-build/lab-bplus --locked --offline --all-targets -- -D warnings
cargo fmt --manifest-path stdlib/bplus/lab/Cargo.toml -- --check
cargo test --manifest-path stdlib/bplus/lab/Cargo.toml --target-dir .trame-build/lab-bplus --locked --offline
cargo test --manifest-path stdlib/bplus/lab/Cargo.toml --target-dir .trame-build/lab-bplus --locked --offline --release
cargo clippy --manifest-path stdlib/bplus/lab/Cargo.toml --target-dir .trame-build/lab-bplus --locked --offline --all-targets -- -D warnings
cargo build --manifest-path stdlib/bplus/lab/Cargo.toml --target-dir .trame-build/lab-bplus --release --locked --offline
.trame-build/lab-bplus/release/trame-collection-lab.exe --check
.trame-build/lab-bplus/release/trame-collection-lab.exe --probe
```

## What the tests check

* `checks/tests/source.rs` decodes the exact included bytes, checks the module
  and registry, then uses the bounded source machine. Offset allocations with
  eight guard bytes, uninitialized storage, and separate read/write grants
  exercise a split, minimum change, merge, point and range results. Negative
  controls distinguish evaluator faults from library statuses.
* `lab/tests/history.rs` uses the native translation. After every operation it
  compares with a Rust `BTreeMap`, independently reconstructs live pages by DFS,
  checks leaf depth, ordered contents, exact separators, links and occupancy,
  checks the complement against the free list and runs a full inclusive scan.
  It derives page requirements independently from a downward walk. Failed
  operations preserve the entire map. Read-only and restricted output ranges
  detect writes beyond the exact result, even if a written value is unchanged.
* The tiny alphabet has eight operations, keys 0 and MAX and both payload
  extremes. All histories through length four run for capacities zero and one.
  Four deterministic 1,400-step histories use different capacities. Directed
  cases include ascending and reverse construction, right and left borrowing,
  both merge choices, multiple root collapses, recycled IDs and exhausting a
  three-page split with two pages available. For the latter, put keys 0 through
  134 into 19 pages, then try 135. Repeat with 20 pages to admit the split.
* `lab/tests/trace.rs` compares the interpreter with traced native execution
  at every completed site, including branch choices, region identity, offset,
  width, value, ticks, results, errors and final memory. The untraced path
  repeats each comparison. Both clocks count only completed instructions.
  The traced runtime reports a failed access site separately. Both must preserve the same
  preceding writes. Other controls use initialization marks through splits,
  removals and reuse, malformed headers, pointer offsets, and the complete set
  of declared conditional outcomes. Bounds of 100,000 or 200,000 steps cover
  individual source calls. Larger native histories have explicit finite loop
  counts and per-run budgets.
* `benchmark.rs` includes an independently written Rust page tree from
  `pages.rs`. The common lab compares complete sink sequences, nonzero guest
  ticks and replay digests. The extra occupancy test prints live and leaf
  counts with `cargo test --manifest-path stdlib/bplus/lab/Cargo.toml --target-dir .trame-build/lab-bplus --locked --offline occupancy_and_reference_exhaustion -- --nocapture`.

## Development evidence on Windows x86-64

The two checked-source debug tests passed on Rust 1.98.1. All five native
history tests passed, including a four-level tree followed by full deletion.
The first debug branch inventory lacked four false outcomes in the header,
sibling choice and minimum propagation. The final trace workload includes
poisoned metadata, two live pages and deletion of 8 then 9 from keys 0 through
24. Its five tests passed and covered 116 of 116 conditional outcomes. The
checker lint initially objected to constant-size chunk conversion in the test
reader. The reader now uses typed eight-byte chunks.

The release check passed. The 24-row subject probe returned
`a9d4e0b962de46bc23d2536593b178da0ff34e1e085f236ed215986805266310`.
The 64-key resident tree used 9 of 13 pages with 8 leaves. The 1,024-key
tree used 108 of 173 pages with 99 leaves. The integration report contains
the complete validation log summary and per-workload observations.

## Measurement

Stop other project builds. Each sample needs a fresh path. Run replay with
the identical executable. Keep the compact files locally.

```sh
.trame-build/lab-bplus/release/trame-collection-lab.exe --sample ../VOLA-02-1.trc
.trame-build/lab-bplus/release/trame-collection-lab.exe --replay ../VOLA-02-1.trc
cargo run --example summary --manifest-path stdlib/bplus/lab/Cargo.toml --target-dir .trame-build/lab-bplus --locked --offline -- ../VOLA-02-1.trc
.trame-build/lab-bplus/release/trame-collection-lab.exe --sample ../VOLA-02-2.trc
.trame-build/lab-bplus/release/trame-collection-lab.exe --replay ../VOLA-02-2.trc
cargo run --example summary --manifest-path stdlib/bplus/lab/Cargo.toml --target-dir .trame-build/lab-bplus --locked --offline -- ../VOLA-02-2.trc
```

Both sides derive the same shuffled even keys, values, removal order and
intervals from the shared input before timing. Point rows do one hit and one
adjacent miss per entry. Churn includes one empty reset and four operations per
entry, with new puts, replacements, successful removes and repeated absent
removes. Resident setup and its ticks are excluded. Range rows use min(n,64)
queries, each returning 0, 1, min(n,8) or min(n,64) pairs. The two output
columns store 16 bytes per result, with a 1,024-byte reservation even for
zero hits. All three implementations count before emitting. Each side
consumes status, every payload and every emitted pair. Length and all expected
lookups are checked after the batch, outside elapsed time and reported ticks.

Each page implementation uses c = ceil(n/6) + 2. Trame uses one caller buffer
of 32 + 512c bytes and no guest allocations. The Rust page tree reserves one
page vector and uses fixed stack arrays for overflow. Output storage, grant
creation, inputs and initial reservations are outside timing. Resetting the
free list is timed only in churn. Rust BTreeMap uses its normal node allocation
and deallocation inside mutations. No allocator hooks, RSS probes, energy
sensors or special CPU flags are used. Dynamic allocation counts are unknown.

The standalone manifests use the shared lab adapter without changing the
central registration table. The lead must register native signatures and
paired cases together before the central inventory can recognize this module.
A probe is a deterministic check. Replay cannot authenticate historical wall
times. These bounded developer tests do not establish exhaustive paths,
compiler refinement, independent review, a live trial or release approval.
