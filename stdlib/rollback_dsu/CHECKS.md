# Running the rollback DSU checks

Start at the pinned Trame root, commit `c55d99fc7c7063c5912672e834b3f6541de4894c`.
The four manifests and locks came from `node tools/start-collection.mjs rollback_dsu`.
That creation command runs only once on a clean base. On a patched tree use
the layout check below. No new dependency, feature flag or central registration
is needed. Use a host Rust linker, Node 24, rustfmt, Clippy and the locked
Cargo packages. The lab builds the exact compact bytes with the shared
native lowering. The integrated inventory remains the lead's responsibility.

```powershell
$env:CARGO_BUILD_JOBS='2'
cargo fetch --manifest-path stdlib/avl/lab/Cargo.toml --locked
node tools/start-collection.mjs rollback_dsu --check
node tools/check-compact.mjs
rustfmt --edition 2024 --check stdlib/rollback_dsu/benchmark.rs
cargo fmt --manifest-path stdlib/rollback_dsu/checks/Cargo.toml -- --check
cargo test --manifest-path stdlib/rollback_dsu/checks/Cargo.toml --target-dir .trame-build/lab-rollback_dsu --locked --offline
cargo test --manifest-path stdlib/rollback_dsu/checks/Cargo.toml --target-dir .trame-build/lab-rollback_dsu --locked --offline --release
cargo clippy --manifest-path stdlib/rollback_dsu/checks/Cargo.toml --target-dir .trame-build/lab-rollback_dsu --locked --offline --all-targets -- -D warnings
cargo fmt --manifest-path stdlib/rollback_dsu/lab/Cargo.toml -- --check
cargo test --manifest-path stdlib/rollback_dsu/lab/Cargo.toml --target-dir .trame-build/lab-rollback_dsu --locked --offline
cargo test --manifest-path stdlib/rollback_dsu/lab/Cargo.toml --target-dir .trame-build/lab-rollback_dsu --locked --offline --release
cargo clippy --manifest-path stdlib/rollback_dsu/lab/Cargo.toml --target-dir .trame-build/lab-rollback_dsu --locked --offline --all-targets -- -D warnings
cargo build --manifest-path stdlib/rollback_dsu/lab/Cargo.toml --target-dir .trame-build/lab-rollback_dsu --release --locked --offline
.trame-build/lab-rollback_dsu/release/trame-collection-lab.exe --check
.trame-build/lab-rollback_dsu/release/trame-collection-lab.exe --probe
.trame-build/lab-rollback_dsu/release/trame-collection-lab.exe --sample ../VOLA-06-1.trc
.trame-build/lab-rollback_dsu/release/trame-collection-lab.exe --replay ../VOLA-06-1.trc
.trame-build/lab-rollback_dsu/release/trame-collection-lab.exe --sample ../VOLA-06-2.trc
.trame-build/lab-rollback_dsu/release/trame-collection-lab.exe --replay ../VOLA-06-2.trc
cargo run --example summary --manifest-path stdlib/rollback_dsu/lab/Cargo.toml --target-dir .trame-build/lab-rollback_dsu --locked --offline -- ../VOLA-06-1.trc
cargo run --example summary --manifest-path stdlib/rollback_dsu/lab/Cargo.toml --target-dir .trame-build/lab-rollback_dsu --locked --offline -- ../VOLA-06-2.trc
```

On other platforms omit the executable suffix. Use fresh external filenames,
stop other project builds first and keep the release executable unchanged
through replay. Keep the samples local. The environment and timing rows for
this submission travel in INTEGRATION.md.

## What the tests check

* `checks/tests/source.rs` passes the exact source to the provisional decoder,
  selecting an entry only after decoding. It checks signatures, all conditional
  outcomes, status and output words, explicit effects, guards, exact store
  counts, cycle fuel, full-history redundancy, stale bytes, size corruption,
  malformed records, asymmetric ties and forked histories. It clones interpreter
  allocations to preserve byte initialization. The ordinary call budget is
  25,000 steps. The deliberate invalid active prefix has 1,000 steps.
* `lab/tests/differential.rs` compares the checked evaluator with traced and
  untraced generated guest calls. It compares all completed function/site pairs,
  branches, byte offsets, widths, values, results, errors and private memory.
  Committed ticks and events agree with the source machine on a denied or
  invalid access. The failed site is a separate diagnostic. Budget exhaustion stops both before
  a tick. The usual budget is 20,000 steps. Deliberate smaller budgets include
  a stop after a successful private store.
* `lab/tests/prefixes.rs` uses copied class labels for every live prefix.
  There is no parent walk in the oracle. Each action branches from a clone
  of the previous test state. The alphabet contains all ordered joins, one
  snapshot and every rollback depth from zero through c+1. Check every
  pair, size and representative with immutable regions after every action.
  The six (n,c,max actions) triples are (0,0,4), (1,0,5), (2,0,4), (2,1,5),
  (3,1,4) and (3,2,4). The total is 114,048 prefixes including the six
  initial states. Also test a longer six-vertex fork and native byte marks.
  Budgets are 2,000 for initialization, 3,000 for a mutation and 20,000
  for a query sweep. Host test recursion is bounded by the trace lengths.
* Reproduce an atomicity error by making records for joins (1,0), (2,3),
  (3,0) on four vertices, setting the oldest winner to 4, then rolling back
  from 3 to 0. Expect (3,3,0) with zero stores. Rolling back to 1 instead
  skips that damaged record. Reproduce size overflow against the logical
  domain with n=4 and distinct root sizes 3 and 2. Expect status 3 before
  even one history write. These are negative controls on deliberately
  damaged input. The public calls do not validate the full forest or certify
  the origin of history.

## Timed work

The input permutation and operation vector, storage allocation and native
region grants are prepared outside each batch. Every timed round initializes
both columns and starts with t=0. Both sides leave retired bytes alone.
The matched Rust side uses preallocated u64 columns, one four-word log slot
per merge, bounded iterative searches, same tie rule and suffix preflight.
Rust uses lengths and a maintained depth for scalar shape bounds. Its types
and memory checks differ from the guest. The separately named tiny alternative
copies both columns before each merge and restores one prior copy. It has no
log validation and reserves 16nc bytes for copies (192 and 3,840 bytes for
the measured sizes). No ordinary compressing baseline is used.

Consume status and all returned fields for every public invocation, then
depth, both final columns and, for the matched cases, all active log words.
Unused history is never read. The separate alternative has a different
history representation. Both sides check its final columns and depth.
Each operation count includes init and every unsuccessful call. Final state
consumption is timed but does not add calls. Each plan begins with a snapshot,
a future rollback and an invalid find after init. Tiny uses three branch
visits, the long plan uses sixteen. Branches keep a trunk, snapshot a middle
prefix, fill it, roll back, branch again and return to the trunk.

|Plan|n|Calls|Joins|Find / size / same|Snapshots / rollbacks|Peak records|Log bytes|
|---|---:|---:|---:|---:|---:|---:|---:|
|balanced|16|34|16|7|5 / 5|15|480|
|balanced|1024|1060|1024|13|11 / 11|1023|32736|
|queries|16|211|15|193|1 / 1|15|480|
|queries|1024|13315|1023|12289|1 / 1|1023|32736|
|pressure|16|62|40|17|1 / 3|7|224|
|pressure|1024|3590|2560|1025|1 / 3|511|16352|
|branches|32|1516|663|801|18 / 33|31|992|
|branches|512|22756|10383|12321|18 / 33|511|16352|
|tiny (each)|4|56|18|25|5 / 7|3|96|
|tiny (each)|16|158|66|79|5 / 7|15|480|

The paired driver first checks two full rounds then calibrates the same
round count for both sides, warms up three times and keeps twenty alternating
pairs. The timed sink uses a digest. Guest ticks include source operations
only. A replay verifies deterministic data and ticks, and cannot authenticate
historical elapsed time. The lab checks sizes 1, 2, 7, 32, 63, 64, 65, 123 and
512 in addition to the measured sizes. Even n=1 runs valid redundant calls,
a snapshot and failed requests. The lab's nonempty backing byte at c=0 has
empty history grants.

## Local evidence and limits

On Windows x64 with Rust 1.98.1, the source tests passed in debug and
release with all 48 outcomes of 24 conditional sites. The debug lab passed
all eight tests. Both all-target Clippy runs passed with warnings denied
after replacing a fixed-width chunk conversion. See the accompanying
integration report for the final release, replay and measurement results.

Run the following command to reproduce the separate logical profile.

```sh
cargo test --manifest-path stdlib/rollback_dsu/lab/Cargo.toml --target-dir .trame-build/lab-rollback_dsu --locked --offline --test profile -- --nocapture
```

| 64-vertex trace | Ticks | Steps in slot/read/write | Branches | Loads | Stores |
|---|---:|---:|---:|---:|---:|
| 63 balanced joins | 8442 | 4410 | 882 | 252 | 378 |
| Find at depth six | 119 | 56 | 16 | 8 | 0 |
| Undo all 63 | 9476 | 5740 | 382 | 694 | 126 |

The 694 reads comprise two passes of four history words per merge, three
column loads per record and one newest-root check. The second pass avoids
scratch allocation while keeping every status exit before mutation.
These counts identify logical work, not the distribution of CPU time.

The measurements include the cost of the checked bootstrap. No profile-guided
specialization, history shortcut or unchecked memory path was used. This
bounded evidence does not establish a general refinement theorem, independent
review, admission, live-trial success, a hardware comparison or release approval.
