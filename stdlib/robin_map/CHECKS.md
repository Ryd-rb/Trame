# Development checks and paired measurements

Historical comparison at [`38d482a`](https://github.com/Ryd-rb/Trame/tree/38d482a31bf9d7e7791bc1f37767c46226208dfe). Use that revision in a separate checkout for the commands below. The Rust bridge is no longer part of the current build.

The lab build verifies the exact source bytes and module name and registers
the typed signatures in [checks/src/lib.rs](https://github.com/Ryd-rb/Trame/blob/38d482a31bf9d7e7791bc1f37767c46226208dfe/stdlib/robin_map/checks/src/lib.rs). It lowers the
guest through the existing checked bootstrap. The registry supplies type
information only. It cannot grant permissions or prove the invariants in
[README.md](README.md).

## Reproduce

From the repository root with Node 24.24.0, Rust 1.98.1, the host linker and
the locked Cargo cache, use two build jobs. The commands below target Windows.
Drop the executable suffix on Unix. Use fresh sample names outside the checkout
and keep the same executable for replay.

```powershell
$env:CARGO_BUILD_JOBS='2'
$env:RUST_TEST_THREADS='2'
node tools/start-collection.mjs robin_map --check
node tools/check-compact.mjs
rustfmt --edition 2024 --check stdlib/robin_map/benchmark.rs
cargo fmt --manifest-path stdlib/robin_map/checks/Cargo.toml -- --check
cargo test --manifest-path stdlib/robin_map/checks/Cargo.toml --target-dir .trame-build/lab-robin_map --locked --offline
cargo test --manifest-path stdlib/robin_map/checks/Cargo.toml --target-dir .trame-build/lab-robin_map --locked --offline --release
cargo clippy --manifest-path stdlib/robin_map/checks/Cargo.toml --target-dir .trame-build/lab-robin_map --locked --offline --all-targets -- -D warnings
cargo fmt --manifest-path stdlib/robin_map/lab/Cargo.toml -- --check
cargo test --manifest-path stdlib/robin_map/lab/Cargo.toml --target-dir .trame-build/lab-robin_map --locked --offline
cargo test --manifest-path stdlib/robin_map/lab/Cargo.toml --target-dir .trame-build/lab-robin_map --locked --offline --release
cargo clippy --manifest-path stdlib/robin_map/lab/Cargo.toml --target-dir .trame-build/lab-robin_map --locked --offline --all-targets -- -D warnings
cargo build --manifest-path stdlib/robin_map/lab/Cargo.toml --target-dir .trame-build/lab-robin_map --release --locked --offline
.trame-build/lab-robin_map/release/trame-collection-lab.exe --check
.trame-build/lab-robin_map/release/trame-collection-lab.exe --probe
.trame-build/lab-robin_map/release/trame-collection-lab.exe --sample ../VOLA-01-1.trc
.trame-build/lab-robin_map/release/trame-collection-lab.exe --replay ../VOLA-01-1.trc
cargo run --example summary --manifest-path stdlib/robin_map/lab/Cargo.toml --target-dir .trame-build/lab-robin_map --locked --offline -- ../VOLA-01-1.trc
```

## What is checked

* [Source tests](https://github.com/Ryd-rb/Trame/blob/38d482a31bf9d7e7791bc1f37767c46226208dfe/stdlib/robin_map/checks/tests/model.rs) preserve initialization marks by
  cloning the allocation. Each operation runs with a 20,000-step budget,
  an eight-byte offset, restricted grants and two guard words. A BTreeMap
  predicts all returned words. The tests reconstruct the live map, check
  occupancy, uniqueness, distance and every predecessor required for a
  successful search, and compare the entire image on misses and refusals.
  A nonzero status cannot hide an idempotent store. Clear must change only
  the flags.
* Short exhaustive paths use eight actions (put with two values, remove and
  get for each of two keys), depth three, capacities 0, 1, 2, 3 and 7.
  This gives 2,560 length-three histories and 2,920 prefix transitions.
  Separate sequences cover wraparound, tied and multiple displacements,
  every deletion position in a full cluster, repeated recycling and
  deterministic traces through capacity 64. One test derives required
  branch outcomes directly from the decoded graph.
* [Native tests](https://github.com/Ryd-rb/Trame/blob/38d482a31bf9d7e7791bc1f37767c46226208dfe/stdlib/robin_map/lab/tests/differential.rs) compare ordered sites and
  branches, allocation-relative memory accesses, transferred bytes, outputs,
  errors, logical ticks, guards and final memory with the source machine.
  Each case runs traced and untraced. A failed load or store leaves the
  completed tick count and trace equal to the interpreter prefix. The traced
  machine reports the attempted site separately.
  Budget exhaustion has no extra step. Partial writes are compared privately
  and faulted images discarded. Initialization tracking is also exercised
  across several native calls.
* The exact scalar maximum is exercised only on a bounded prefix. No enormous
  buffer is allocated. Larger invalid capacities get no grants. Typed tests
  and the bootstrap share infrastructure. These are public regressions,
  with no proof of all paths, external evaluation or release authority.

## Workloads

[benchmark.rs](https://github.com/Ryd-rb/Trame/blob/38d482a31bf9d7e7791bc1f37767c46226208dfe/stdlib/robin_map/benchmark.rs) supplies 60 cases at two capacities (40 and
1,280 slots, 1,280 and 40,960 bytes of guest storage). Each combination of
25, 50, 80, 95 and 100 percent occupancy and uniform or collision-heavy keys
has three workloads against two controls. The reported occupancies are exact
at both sizes. Tiny lab checks round the count down with a minimum of one.
For capacity `n` and live count `m`, input words determine a uniform
pseudorandom remainder or one of `ceil(n/8)` multiples of eight. Each key
uses a distinct quotient. Adding `n*n` produces an absent key at the same
home. Both sides use the same precomputed order.

| Workload | Count per round | Timed work |
| --- | ---: | --- |
| Read | `2*m` | Resident hits interleaved with misses, read-only guest grant |
| Fill | `1+2*m+(m==n)` | Clear, insert to target, refuse one new key if full, replace every value |
| Churn | `3*m` | Remove a resident, remove an absent key, reinsert the original key and value |

Setup, allocation and final logical state checks are outside the clock.
Read and churn are seeded once per batch. Churn restores the same mapping
after every triple. Fill includes each reset on both sides. Every returned
word reaches the sink. Exact sequence checks use two untimed rounds.
Measurements retain checks, digest consumption and guest ticks with trace
storage disabled. The matched Rust control uses exactly four u64 words per
slot and safe whole-slot swaps. The standard HashMap reserves at least the
requested capacity, uses its normal randomized hasher and enforces a separate
logical cap. Its physical buckets, probe sequence and metadata differ.
Collision-heavy here refers to the fixed guest remainder. BTreeMap is used
only for verification. The [paired protocol](../../benchmarks/collections/README.md)
uses three warmups and 20 alternating pairs. Timings compare native code
on this host only.

## Evidence and limits

On 2026-12-22 at base `c55d99fc7c7063c5912672e834b3f6541de4894c`,
the debug and release source suites each passed all four tests, including
both outcomes at each of 21 conditional sites. The initial Rust test build
needed a type inference fix in the empty-set diagnostic. The debug lab
passed two runner tests and three differential tests. In a full seven-slot
single-home cluster the absent same-home lookup took 183 guest ticks,
21 loads and no stores. Removing the first key took 243 ticks, 27 loads
and 19 stores (six shifts and the last occupancy flag). Rerun with
`--test differential -- --nocapture` on the lab test command to see the
logical counters. There was no speculative tuning.

The release lab passed `--check` and produced 120 rows with probe digest
`f39fb8a71751c6d845e5491609ba29564c9d81c19721cb38f9ddd6432d8212fa`.
Both common probe digests matched. Consult the VOLA-01 integration report
for the individual host timings, quartiles, paired ratios, replay identities
and the complete validation log summary. The lab remains standalone.
The lead must register the source and cases together in the native build
and collection inventory before running the integrated coverage check.
No shared registry or inventory was changed here.
