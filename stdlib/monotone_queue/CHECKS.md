# Reproducing the sliding minimum checks

Run from the root of revision `c55d99fc7c7063c5912672e834b3f6541de4894c` with the
patch applied. The standalone lab needs no shared registration. Node checks
the inventory and scaffold. The source tests use typed-02 and the lab lowers
the same compact bytes with the native development backend. Use an ordinary
host linker, Node 24.24.0, Rust/Cargo 1.98.1, rustfmt and Clippy. The lab
locks pin 21 registry packages. Keep build products outside tracked source.

```sh
export CARGO_BUILD_JOBS=2
cargo fetch --manifest-path stdlib/monotone_queue/lab/Cargo.toml --locked
node tools/start-collection.mjs monotone_queue --check
node tools/check-compact.mjs
rustfmt --edition 2024 --check stdlib/monotone_queue/benchmark.rs
cargo fmt --manifest-path stdlib/monotone_queue/checks/Cargo.toml -- --check
cargo test --manifest-path stdlib/monotone_queue/checks/Cargo.toml --target-dir .trame-build/lab-monotone_queue --locked --offline
cargo test --manifest-path stdlib/monotone_queue/checks/Cargo.toml --target-dir .trame-build/lab-monotone_queue --locked --offline --release
cargo clippy --manifest-path stdlib/monotone_queue/checks/Cargo.toml --target-dir .trame-build/lab-monotone_queue --locked --offline --all-targets -- -D warnings
cargo fmt --manifest-path stdlib/monotone_queue/lab/Cargo.toml -- --check
cargo test --manifest-path stdlib/monotone_queue/lab/Cargo.toml --target-dir .trame-build/lab-monotone_queue --locked --offline
cargo test --manifest-path stdlib/monotone_queue/lab/Cargo.toml --target-dir .trame-build/lab-monotone_queue --locked --offline --release
cargo clippy --manifest-path stdlib/monotone_queue/lab/Cargo.toml --target-dir .trame-build/lab-monotone_queue --locked --offline --all-targets -- -D warnings
cargo build --manifest-path stdlib/monotone_queue/lab/Cargo.toml --target-dir .trame-build/lab-monotone_queue --release --locked --offline
.trame-build/lab-monotone_queue/release/trame-collection-lab --check
.trame-build/lab-monotone_queue/release/trame-collection-lab --probe
.trame-build/lab-monotone_queue/release/trame-collection-lab --sample ../VOLA-10-1.trc
.trame-build/lab-monotone_queue/release/trame-collection-lab --replay ../VOLA-10-1.trc
.trame-build/lab-monotone_queue/release/trame-collection-lab --sample ../VOLA-10-2.trc
.trame-build/lab-monotone_queue/release/trame-collection-lab --replay ../VOLA-10-2.trc
cargo run --example summary --manifest-path stdlib/monotone_queue/lab/Cargo.toml --target-dir .trame-build/lab-monotone_queue --locked --offline -- ../VOLA-10-1.trc
cargo run --example summary --manifest-path stdlib/monotone_queue/lab/Cargo.toml --target-dir .trame-build/lab-monotone_queue --locked --offline -- ../VOLA-10-2.trc
```

In PowerShell use `$env:CARGO_BUILD_JOBS="2"` for the first line and append
`.exe` to the lab executable. Stop builds before measuring, keep both
records local and use new sample filenames for another run. Run the common
controls in [the lab guide](../../bootstrap/lab/README.md) on the same host.
Leave the integrated inventory test unchanged until registration.

## What is checked

* The source suite validates all signatures and executes the submitted bytes
  with a 50,000-step ceiling per ordinary call. It derives required branch
  outcomes from the module and compares them with observed choices. It
  checks every prefix of each three-sample binary input for all six width
  and capacity combinations through capacity 3, plus wrap, stale reuse,
  invalid scalars, narrow read grants, denied effects, alignment,
  initialization and fuel.
* The native raw-window oracle uses at most 1,000,000 steps per stream.
  It scans the unfiltered window by (value,index) after every sample. A
  separate backward scan checks all weak suffix minima and their physical
  order. The exhaustive grid is 729 six-sample inputs over 0,7,MAX times
  15 shapes through capacity 5, including every shorter prefix. Additional
  inputs cover 1,025 equal samples, repeated wraps, both monotone directions,
  alternating extremes and a single value displacing a rising window.
  The native allocation begins uninitialized and tracks every written byte.
* A second lab test compares interpreter events with traced native sites,
  branches, byte offsets, widths, values, results, errors and private memory.
  It compares silent native results, marks and ticks to the traced version.
  A head-only read interval and an eight-byte prefix exercise nonzero
  offsets. A width-3 all-equal history at next = MAX - 1 has physical
  indices [MAX - 3, MAX - 2, MAX - 4] and h = 2. One push reaches MAX,
  then even a push with no granted ranges must return 3 unchanged.
* For a failing access the source and native machines commit only completed
  steps. Tests compare ticks and the full committed prefix, then inspect
  the separate failed site. Fuel exhaustion has no attempted site. A partial
  store fixture grants only the index word. The test retains the private
  partial effect solely for comparison. No guest status is synthesized.

## Paired workloads

Each regular round includes a reset, empty peek, one push per sample and a
final peek (size + 3 calls). Width is fixed even for streams shorter than
the window. Inputs are built before timing from the lab generator or an
explicit monotone, equal or alternating pattern. Ring and VecDeque comparisons
consume all returned fields and the entire logical candidate sequence per
round. VecDeque tracks the equivalent logical head modulo the requested
capacity. The independent Rust ring uses native tuples, direct indexing and
index differences. Both preallocate. The extra scan and lazy min-heap
compare observable statuses and minima, omitting private representation
metadata on both sides. The heap can retain O(size) expired entries and
reserves that many slots. No stream allocation is timed.

For the collapse rows size means width and capacity. Each repetition starts
with a separate full increasing window of values 1 through size. Preparation
and postchecks are outside the clock. One timed push of 0 expires index 0,
removes size - 1 tails and consumes the complete result. Each side accesses a
fresh resident state. The Trame slots occupy consecutive regions of one byte
array. Each Rust queue has its own backing allocation. The average includes
dispatch and result handling, with cache and layout effects. This measures a
particular long-pop operation, not a worst-case wall-time guarantee.

The [paired protocol](../../benchmarks/collections/README.md) checks two
full rounds, calibrates equal repetition counts, warms up three times and
keeps twenty alternating pairs per row. Only native trace retention is off
during measurement. Both statuses and values enter the digest. The shared
lab additionally checks all cases at sizes 1, 2, 7, 32, 63, 64, 65, 123
and 512. Logical ticks do not measure processor cycles.

## Evidence at handoff

On Windows x64, all four source tests passed in debug and release, and
the debug lab passed both paired controls, two independent oracle tests
and four trace tests. The debug site counts for the prefilled single push
were 334 ticks, 16 loads, 15 tail removals and two stores at width 16.
At width 256 they were 4,654 ticks, 256 loads, 255 removals and two stores.
The extra 240 removals cost 4,320 guest steps in these two cases. This
profile describes the checked graph. No cycle or branch-miss estimate
follows. Recheck with the following command.

```sh
cargo test --manifest-path stdlib/monotone_queue/lab/Cargo.toml --target-dir .trame-build/lab-monotone_queue --locked --offline --release --test trace collapse_cost_by_site -- --nocapture
```

The access fixtures also exercise zeroed candidate indices for the first
sample and check the exact attempted site on faults. See the run table in
the integration report for final validation of this revision.

The handoff report contains host controls, paired data and replay identities.
These are finite development checks. Arbitrary corrupt histories, concurrent
mutation, constant worst-case push latency, universal refinement, energy,
peak memory, admission, independent review and release are outside the evidence.
