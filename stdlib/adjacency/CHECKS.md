# Adjacency development checks

From the clean root set `CARGO_BUILD_JOBS=2`. Build products use ignored paths. Commands below use Windows executable names and PowerShell paths. Run controls on the pinned base before creating the collection and repeat after the edit. The bootstrap script is for a new authoring checkout only. Skip creation when applying the patch.

```powershell
$env:CARGO_BUILD_JOBS='2'
$env:CARGO_NET_RETRY='1'
git --version
node --version
rustc -Vv
cargo -V
rustfmt --version
cargo clippy --version
node tools/verify.mjs --baseline
cargo fetch --manifest-path stdlib/avl/lab/Cargo.toml --locked
cargo run --manifest-path stdlib/avl/lab/Cargo.toml --target-dir .trame-build/lab-avl --locked --offline --release -- --probe
cargo test --manifest-path bootstrap/native/Cargo.toml --target-dir .trame-build/native-bootstrap --locked --offline --release
cargo run --manifest-path benchmarks/collections/Cargo.toml --target-dir .trame-build/collections-bench --locked --offline --release -- --probe
# Once when authoring from a clean base, never over the patch
node tools/start-collection.mjs adjacency
```

With the subject present, run the focused checks.

```powershell
node tools/start-collection.mjs adjacency --check
node tools/check-compact.mjs
rustfmt --edition 2024 --check stdlib/adjacency/benchmark.rs
cargo fmt --manifest-path stdlib/adjacency/checks/Cargo.toml -- --check
cargo test --manifest-path stdlib/adjacency/checks/Cargo.toml --target-dir .trame-build/lab-adjacency --locked --offline
cargo test --manifest-path stdlib/adjacency/checks/Cargo.toml --target-dir .trame-build/lab-adjacency --locked --offline --release
cargo clippy --manifest-path stdlib/adjacency/checks/Cargo.toml --target-dir .trame-build/lab-adjacency --locked --offline --all-targets -- -D warnings
cargo fmt --manifest-path stdlib/adjacency/lab/Cargo.toml -- --check
cargo test --manifest-path stdlib/adjacency/lab/Cargo.toml --target-dir .trame-build/lab-adjacency --locked --offline
cargo test --manifest-path stdlib/adjacency/lab/Cargo.toml --target-dir .trame-build/lab-adjacency --locked --offline --release
cargo clippy --manifest-path stdlib/adjacency/lab/Cargo.toml --target-dir .trame-build/lab-adjacency --locked --offline --all-targets -- -D warnings
cargo build --manifest-path stdlib/adjacency/lab/Cargo.toml --target-dir .trame-build/lab-adjacency --release --locked --offline
.trame-build/lab-adjacency/release/trame-collection-lab.exe --check
.trame-build/lab-adjacency/release/trame-collection-lab.exe --probe
```

Finish all project builds before timing. Use fresh output names and the unchanged optimized binary. Each replay checks the executable hash, ordered results, logical steps and sample structure. It cannot authenticate wall times.

```powershell
.trame-build/lab-adjacency/release/trame-collection-lab.exe --sample ../VOLA-07-1.trc
.trame-build/lab-adjacency/release/trame-collection-lab.exe --replay ../VOLA-07-1.trc
.trame-build/lab-adjacency/release/trame-collection-lab.exe --sample ../VOLA-07-2.trc
.trame-build/lab-adjacency/release/trame-collection-lab.exe --replay ../VOLA-07-2.trc
cargo run --example summary --manifest-path stdlib/adjacency/lab/Cargo.toml --target-dir .trame-build/lab-adjacency --locked --offline -- ../VOLA-07-1.trc
cargo run --example summary --manifest-path stdlib/adjacency/lab/Cargo.toml --target-dir .trame-build/lab-adjacency --locked --offline -- ../VOLA-07-2.trc
```

## Evidence and limits

The source tests decode the exact bytes and validate all 15 function signatures. They inventory both outcomes at every one of the 25 conditional sites. The suite compares an ordered Vec of rows with the lists in storage and a separate set of ordered pairs. A fixed-point reachability calculation over that set is independent of the FIFO distance and discovery oracle. The partition checker consumes the expected row lengths and free count, rejecting repeated or missing records without looking at unused destinations. It runs after every modeled mutation, including rejected requests.

The interpreter runs all 16 directed graphs on two vertices from both starts. Focused examples cover an empty header, self edges, disconnected cycles, an isolated vertex, head/interior/tail deletion, reinsertion, missing edges, full and zero capacity, invalid second arguments, scratch tails and short scratch. An out-of-range head, bad successor, overlong walk, impossible count and malformed free head exercise atomic failures. Boundary-only calls use denied memory grants to distinguish an accepted scalar shape from a rejected one without allocating huge buffers. The exact word limit uses widened u128 additions and comparisons. Multiplying two u64 quantities fits u128.

The native suite runs all 512 three-vertex graphs including loops from every start, a 4,096-step deterministic history on 32 vertices and 97 slots, and 1,024 alternating updates on one slot. These exhaust edge subsets in one construction order per subset. They do not exhaust all insertion orders or mutation histories. Additional cases use tracked initialization of free records and scratch, read-only graph grants and eight-byte offset guards. Paired source/native executions compare functions, sites, branch outcomes, memory identities, positions, widths, values, results, errors and complete storage. The untraced run must reproduce the native return, ticks and bytes. Native access and alignment faults preserve the same committed clock and event prefix as the interpreter. The test checks the exact prefix and the fault site separately. Exhausted fuel has no extra event. These observations are specific to this bootstrap.

Source invocations have a 200,000-step ceiling or a smaller negative-test budget. Larger native histories get 200 million ticks. Benchmark invocations use finite operation arrays with a u64::MAX tick ceiling, standard calibrated round limits and untraced execution. No physical memory, power, external device, compiler proof, trial or acceptance claim is made.

## Paired workloads

Both sides receive the same input permutation and operation order. Allocation, reservation, empty setup and resident construction occur outside the timer. No timed allocation is needed in either algorithm. The runner's verification trace is disabled during timing. Each comparison uses the full ordered return sequence in verification and consumes the same data in timed rounds. Guest tick totals exclude setup.

| Shape | n | Directed edges | Outdegrees | Scratch bytes |
|---|---|---|---|---|
| Cycle churn | 16 / 128 | 0 to n | 1 each at peak | 0 |
| Hub churn | 16 / 128 | 0 to n | n at 0, otherwise 0 at peak | 0 |
| Uniform BFS | 32 / 512 | 128 / 2,048 | 4 each | 512 / 8,192 |
| Hub BFS | 32 / 512 | 32 / 512 | n at 0 including self, others 0 | 512 / 8,192 |
| Path BFS | 32 / 512 | 31 / 511 | 1 except last, which has 0 | 512 / 8,192 |
| Cycle BFS | 32 / 512 | 32 / 512 | 1 each | 512 / 8,192 |
| Disconnected BFS | 32 / 512 | 16 / 256 | first half 1 in reciprocal pairs, others 0 | 512 / 8,192 |

- Churn uses c=n. Each round fills the pool, repeats all inserts at capacity, attempts a new pair, removes every edge, repeats all removals, refills and drains. That is exactly 6n+1 operations. At n=1 the extra insertion uses an invalid endpoint because the sole pair is already present. Both status and payload are consumed. Empty heads, counts and complete slot recovery are checked after the batch. No timed reset is needed. The Rust pool stores indexed records with a separately preallocated stack of spare IDs. Reserved Vec rows append and traverse in reverse order. Ordered removal retains tie order.
- BFS is two resident traversals per round, from 0 and n−1. Every call includes validation, distance initialization and consumption of status, reached count, every distance and the whole queue including retained tails. Both scratch arrays start with zeros once per batch. Only the live queue prefix is overwritten on a call. The same ordered edges build the Trame pool, Rust pool and rows. CSR offsets and targets are materialized from reversed rows outside timing. The CSR comparison measures reuse of an immutable representation and omits that conversion cost. Pool and row validation walks the resident edge set. CSR checks offsets, count and targets. Rust uses bounds-checked native types without guest permissions or a logical clock.
- For smaller controls uniform degree is min(n,4). The path at n=1 has no edges. The disconnected pattern uses source IDs below floor(n/2) pointing to their low-bit partner. The lab tests also compare n=1,2,7,32,63,64,65,123,512. The runner takes two verification rounds, calibrates a common power-of-two repeat count, discards three warmup pairs and keeps 20 alternating pairs. Report median Trame/Rust within pairs and the two median ns/op values with their middle 50% intervals.

Run the optional logical profile on the same host.

```powershell
cargo test --manifest-path stdlib/adjacency/lab/Cargo.toml --target-dir .trame-build/lab-adjacency --locked --offline --test profile -- --nocapture
```

### Logical profile on Windows x64, Rust 1.98.1

| Full 64-edge hub | Destination visits | Graph loads | Guest steps |
|---|---:|---:|---:|
| Duplicate at head | 1 | 5 | 99 |
| Duplicate at tail | 64 | 131 | 2,241 |
| BFS from 0 | 128 | 386 | 9,597 |

The tail adds 34 steps per extra examined record in this example. BFS pays for both validation and traversal. Shortening a duplicate search by reordering the list would change subsequent queue ties. Skipping validation would sacrifice the stated error behavior. The implementation retains both properties. These site counts do not estimate CPU cycles.

## Verified development results · 2026-12-22

On Windows x86_64-pc-windows-msvc with Rust 1.98.1 and Node 24.24.0, both profiles passed the three source tests and eight lab tests, including the two harness tests, label uniqueness, four differential tests and profile. Formatting, strict all-target lint, layout, compact inventory and standalone validation passed. The compiler occasionally fell back to copying incremental cache files. The 38-row probe digest was `4801f667173dbd42a90af091bc3b2e93416cd55d4ff3673b8114fd15b205fc58`.

The first summary exposed shared labels across two phases. Assigning the same label to an update and a traversal with different size pairs passes the runner's pair key test but gives the summary four sizes. The mutation labels now include churn. The test `each_summary_group_has_one_case` rejects a repeated label before measurement. On the corrected executable both fresh 38-row records replayed and the official summary succeeded. The command examples use 1 and 2 as fresh names. The final evidence files used 3 and 4 after retaining the earlier diagnostic runs locally.

The six public operations passed the bounded functional checks on this host. The performance goal was missed. Rust had the lower paired median in all 38 comparisons in both final processes. Across those 76 rows the median paired Trame/Rust ratios ranged from 6.41 to 23.83. For a 512-vertex path, the checked traversal took 31,090 and 29,635 ns/op versus 3,227 and 3,415 ns/op for the Rust pool. The comparisons include validation and result consumption. The timings do not separate the costs of pointer checks, ticks, storage layout and generated code.

The return report contains the per-row measurements, spread, control records, rerun details and integration steps. No shared inventory or installed bootstrap registration is part of this standalone folder.
