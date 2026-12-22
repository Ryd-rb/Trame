# Reproducing VOLA-05

Use a private checkout of `c55d99fc7c7063c5912672e834b3f6541de4894c`, tree `357779ca0425feb4829cb7fbb5eda62667460ddb`. Run the common controls before applying the patch and repeat after the subject checks. Use Node 24.24.0, Rust/Cargo 1.98.1 and a matching host linker. Cargo needs all locked packages available locally. Run commands from the repository root in PowerShell. On Unix omit the executable suffix and use `export CARGO_BUILD_JOBS=2`.

```powershell
$env:CARGO_BUILD_JOBS='2'
git --version
node --version
rustc -Vv
cargo -V
node tools/verify.mjs --baseline
cargo fetch --manifest-path stdlib/avl/lab/Cargo.toml --locked
cargo run --manifest-path stdlib/avl/lab/Cargo.toml --target-dir .trame-build/lab-avl --locked --offline --release -- --probe
cargo test --manifest-path bootstrap/native/Cargo.toml --target-dir .trame-build/native-bootstrap --locked --offline --release
cargo run --manifest-path benchmarks/collections/Cargo.toml --target-dir .trame-build/collections-bench --locked --offline --release -- --probe
```

The six-row AVL and 58-row integrated probes at this base must give `bb5bec28f0b890ccc7710b3c94ce3120c95d2d429716933e053cf12cbb5cc9c0` and `1d62ad8e3b8fd05810efd061b0e85f5705104d36f4ee61b9361bdbade363b901`. Keep any different output and investigate the first diverging row before interpreting timings. The folder already includes its manifests. Use the generator in check mode only after applying the patch.

```powershell
node tools/start-collection.mjs patricia --check
node tools/check-compact.mjs
rustfmt --edition 2024 --check stdlib/patricia/benchmark.rs
cargo fmt --manifest-path stdlib/patricia/checks/Cargo.toml -- --check
cargo test --manifest-path stdlib/patricia/checks/Cargo.toml --target-dir .trame-build/lab-patricia --locked --offline
cargo test --manifest-path stdlib/patricia/checks/Cargo.toml --target-dir .trame-build/lab-patricia --locked --offline --release
cargo clippy --manifest-path stdlib/patricia/checks/Cargo.toml --target-dir .trame-build/lab-patricia --locked --offline --all-targets -- -D warnings
cargo fmt --manifest-path stdlib/patricia/lab/Cargo.toml -- --check
cargo test --manifest-path stdlib/patricia/lab/Cargo.toml --target-dir .trame-build/lab-patricia --locked --offline
cargo test --manifest-path stdlib/patricia/lab/Cargo.toml --target-dir .trame-build/lab-patricia --locked --offline --release
cargo clippy --manifest-path stdlib/patricia/lab/Cargo.toml --target-dir .trame-build/lab-patricia --locked --offline --all-targets -- -D warnings
cargo build --manifest-path stdlib/patricia/lab/Cargo.toml --target-dir .trame-build/lab-patricia --release --locked --offline
./.trame-build/lab-patricia/release/trame-collection-lab.exe --check
./.trame-build/lab-patricia/release/trame-collection-lab.exe --probe
cargo test --manifest-path stdlib/patricia/lab/Cargo.toml --target-dir .trame-build/lab-patricia --locked --offline query_profile -- --nocapture
```

## What each check covers

- The source tests validate the exact `!s1` bytes and registry. The interpreter uses a 10,000-step limit, guarded nonzero offsets and explicit read and write ranges. Invalid metadata runs without any memory grant, including one-past-end pointers. The source history compares the observable map with BTreeMap.
- Native histories use tracked initialization and 200 million ticks per history, with fewer than 10,000 ticks required per primary operation. The independent walker checks every reachable ID and both parent links, strict bit order, branch split at the first differing bit, all ancestor decisions, unique leaves and exact contents. It runs after every operation. The 24 by 24 order pairs, 5,040 ID permutations with four deletions each, three fixed 2,048-operation histories, bit reversal and a 64-decision path exercise different failure modes.
- Native trace tests compare every completed site, choice and access with the interpreter. They also compare results, accumulated ticks and final bytes against the untraced native path. Read-only calls use immutable host regions. Uninitialized, forbidden, misaligned, out-of-bounds and limited executions are separate controls. On an access fault both machines retain the same completed ticks. Traced execution also identifies the rejected site outside the committed trace. Exhausted fuel produces no attempted site. Do not treat a faulting private buffer as committed.
- The standalone runner validates the full output stream twice at sizes 1, 2, 7, 32, 63, 64, 65, 123 and 512. The clock-independent probe covers 60 rows. Central inventory, module installation, shared review and registration belong to the lead. The base suite cannot discover this workload until registration. Do not weaken its inventory test.

## Paired measurements

Stop competing builds. Keep each sample outside the checkout at a fresh name. Do not rebuild the lab between collection and replay. The summary example uses the debug profile.

```powershell
./.trame-build/lab-patricia/release/trame-collection-lab.exe --sample ../VOLA-05-1.trc
./.trame-build/lab-patricia/release/trame-collection-lab.exe --replay ../VOLA-05-1.trc
cargo run --example summary --manifest-path stdlib/patricia/lab/Cargo.toml --target-dir .trame-build/lab-patricia --locked --offline -- ../VOLA-05-1.trc
./.trame-build/lab-patricia/release/trame-collection-lab.exe --sample ../VOLA-05-2.trc
./.trame-build/lab-patricia/release/trame-collection-lab.exe --replay ../VOLA-05-2.trc
cargo run --example summary --manifest-path stdlib/patricia/lab/Cargo.toml --target-dir .trame-build/lab-patricia --locked --offline -- ../VOLA-05-2.trc
```

Each of five deterministic distributions has a BTreeMap and a second compressed binary trie comparison at 32 and 512 keys. The random stream uses a bijective finalizer on even/odd inputs. Shared-prefix keys agree on 48 leading bits. Sparse keys have two bits set. High-bit keys use reversed ordinals. The sequential stream uses consecutive integers. Generation and arena allocation precede the clock. Input indices give the common probe and update order.

| Work | Operations per round | Starting state and checks |
|---|---:|---|
| Resident | 2n | Preload n keys outside timing. Alternate an exact hit and a guaranteed miss. |
| Build | 2n+1 | Reset inside the clock. Insert n, invert all n values at full capacity and attempt one rejected insertion. |
| Churn | 3n | Preload n. For each index remove a missing key, delete the hit and reinsert it. End each round with original logical contents. |

The two arenas reserve exactly 2n-1 records of 56 bytes each. The Rust trie uses `leading_zeros`, a second root descent, and indexed `swap_remove`. The library B-tree uses its own timed allocations, enforces the same key limit and reports the equivalent logical node count. Consume status, length, root, insertion flags and payloads where returned. The arena pairing compares exact root IDs. For BTreeMap the sink consumes root presence and checks the guest root bounds since BTreeMap has no public arena ID. After timing, each side checks cardinality, all hits and all misses. Guest setup and final verification ticks are excluded.

The query profile counts actual decision sites, word loads and ticks outside timing. Each branch reads kind, bit and selected child. A miss adds kind and key at the leaf. A hit also reads value. Report wall time, logical work and allocated bytes separately. The [paired protocol](../../benchmarks/collections/README.md) retains 20 alternating pairs per row after three warmups. Replay checks identity and deterministic outcomes. Time, memory peaks, energy and general performance are separate questions.

## Recorded checks on Windows x64, 2026-12-22

The source suite passed all three tests in debug and release. The debug lab passed ten tests, including the paired controls, branch coverage, query profile, four native histories and three differential trace tests. The public trace sequence reached all 239 sites of the decoded module and covered both outcomes at every one of its 18 conditional sites. The paired lab exercises a checked bootstrap, with machine errors and logical ticks kept in force. See the accompanying VOLA-05 integration report for final release results, the baseline and subject probe records, timings, sample identities and replay evidence. These development runs do not establish formal verification, authorization, real-time guarantees or performance on another host.

### Query work outside timing

The guest uses 3,528 active bytes for 32 keys (110.25 bytes/key) and 57,288 for 512 (111.89 bytes/key). These are node bytes only, excluding any host bookkeeping. There is no estimate of BTreeMap’s internal memory. The table shows hit / miss, counting tested branches as depth. The averages come from one traced pass over each key set. Each decision costs three loads. Leaf verification adds two loads on a miss and three on a hit.

| Distribution | Keys | Mean depth | Max depth | Mean word loads | Mean steps |
|---|---:|---:|---:|---:|---:|
| Shared prefix | 32 | 5.06 / 5.06 | 6 / 6 | 18.19 / 17.19 | 146.38 / 144.38 |
| Shared prefix | 512 | 9.14 / 9.14 | 10 / 10 | 30.43 / 29.43 | 236.14 / 234.14 |
| Random bits | 32 | 5.44 / 4.69 | 7 / 7 | 19.31 / 16.06 | 154.63 / 136.13 |
| Random bits | 512 | 9.35 / 8.70 | 12 / 12 | 31.04 / 28.10 | 240.65 / 224.43 |
| Sequential | 32 | 5.00 / 5.00 | 5 / 5 | 18.00 / 17.00 | 145.00 / 143.00 |
| Sequential | 512 | 9.00 / 9.00 | 9 / 9 | 30.00 / 29.00 | 233.00 / 231.00 |
| Sparse | 32 | 16.47 / 16.47 | 31 / 31 | 52.41 / 51.41 | 397.31 / 395.31 |
| Sparse | 512 | 24.91 / 24.91 | 46 / 46 | 77.72 / 76.72 | 582.94 / 580.94 |
| High bits | 32 | 5.00 / 5.00 | 5 / 5 | 18.00 / 17.00 | 145.00 / 143.00 |
| High bits | 512 | 9.00 / 9.00 | 9 / 9 | 30.00 / 29.00 | 233.00 / 231.00 |

The sparse keys share long runs of identical decisions. At 512 keys their mean hit depth was 24.91, versus 9.00 for sequential keys. The deepest observed sparse path used 46 decisions. The separate one-hot chain regression reaches the 64-decision bound.
