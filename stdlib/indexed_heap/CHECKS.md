# Reproducing the indexed heap checks

Run these commands from the repository root with Node 24, a host linker,
Rust and Cargo 1.98.1, rustfmt and Clippy. Use two Cargo jobs or fewer on a
constrained worker. The standalone manifests come from the pinned AVL templates
with only the subject package token changed. No shared registration is required.
If the cache is cold, first run `cargo fetch --manifest-path stdlib/indexed_heap/lab/Cargo.toml --locked` with approved package access.

```powershell
node tools/start-collection.mjs indexed_heap --check
node tools/check-compact.mjs
rustfmt --edition 2024 --check stdlib/indexed_heap/benchmark.rs
cargo fmt --manifest-path stdlib/indexed_heap/checks/Cargo.toml -- --check
cargo test --manifest-path stdlib/indexed_heap/checks/Cargo.toml --target-dir .trame-build/lab-indexed_heap --locked --offline
cargo test --manifest-path stdlib/indexed_heap/checks/Cargo.toml --target-dir .trame-build/lab-indexed_heap --locked --offline --release
cargo clippy --manifest-path stdlib/indexed_heap/checks/Cargo.toml --target-dir .trame-build/lab-indexed_heap --locked --offline --all-targets -- -D warnings
cargo fmt --manifest-path stdlib/indexed_heap/lab/Cargo.toml -- --check
cargo test --manifest-path stdlib/indexed_heap/lab/Cargo.toml --target-dir .trame-build/lab-indexed_heap --locked --offline
cargo test --manifest-path stdlib/indexed_heap/lab/Cargo.toml --target-dir .trame-build/lab-indexed_heap --locked --offline --release
cargo clippy --manifest-path stdlib/indexed_heap/lab/Cargo.toml --target-dir .trame-build/lab-indexed_heap --locked --offline --all-targets -- -D warnings
cargo build --manifest-path stdlib/indexed_heap/lab/Cargo.toml --target-dir .trame-build/lab-indexed_heap --locked --offline --release
.trame-build/lab-indexed_heap/release/trame-collection-lab.exe --check
.trame-build/lab-indexed_heap/release/trame-collection-lab.exe --probe
cargo test --manifest-path stdlib/indexed_heap/lab/Cargo.toml --target-dir .trame-build/lab-indexed_heap --locked --offline --release --test native fresh_storage_and_logical_profile -- --nocapture
```

## What is checked

* The source tests decode the exact included bytes, select an entry on a clone
  and run the bounded machine with explicit effects. The guards around each
  buffer are excluded from the grants. Storage starts uninitialized. Cloning
  allocations between calls preserves the initialization masks.
* A sorted set of (key, ID) pairs provides independent answers. After each call
  the test checks order, all active pairs, every inverse entry, guards, status
  payloads and preserved bytes on rejection. Failed calls, queries and equal
  decreases must have no store events. Invalid metadata runs without any
  access grants. Only valid scalar boundaries that avoid memory access are
  exercised at the theoretical maximum.
* The complete 14-operation alphabet over two IDs and keys 0 and 1 is explored
  to depth three from empty, including rejected prefixes. This covers 2,744
  histories. Deterministic xorshift histories start at capacity 37 in a domain
  of 53, then execute 350 mixed requests per arity before draining. Directed
  cases cover capacity 0 and 1, high keys, ties and reuse. To force a rise
  after deletion, insert keys [1,10,2,11,12,3,4] at consecutive IDs with d=2
  and remove ID 3. ID 6 must reach slot 1. With [1,2,3,4,5,6,7], removing
  ID 1 instead places ID 6 at slot 3.
* The native tests compare full logical events against the interpreter, including
  branch values, function and site, allocation, offset, width and little-endian
  value. Both native modes must agree on results, ticks and all private bytes.
  Both modes charge only completed steps. On denied loads and stores, the
  test checks the exact prefix, separate failed site and error class. An exhausted budget has no
  extra event. All fuel cuts of a three-item pop are replayed, including cuts
  after partial writes. Failed runs are discarded.
* Per-call interpreter limit is 100,000 steps. The separate traced storage test
  provides one million steps per arity across init, 257 descending inserts and
  257 pops. It counts direct child-scan sites and total loads/stores, and keeps
  byte marks for untouched heap and sparse key slots. These are logical counts,
  not hardware samples. No child-scan tuning is assumed.

## Observed checks on Windows x64

On 2026-12-22, the five source tests and all three native differential tests
passed in debug mode with the corrected absence rule. The common nonvisual
baseline passed before and after the addition. The 257-item drain used 143,703,
133,841, 135,223, 168,871 and 205,831 source ticks for d = 2, 3, 4, 8 and 16
respectively. These counts do not select a universal fastest arity.

The initial draft treated an absent ID as a successful false answer.
With c = 19, m = 23 and d = 2, insert ID 18, pop it and call contains on
ID 18. The required result is (1,0), consistent with the collection status
rule. Both test paths now exercise absence after a pop. An early strict lint
also rejected constant-size `chunks_exact` in the byte-mark test. The test
now uses `as_chunks::<8>()` and asserts an empty remainder.

## Paired timings

Use a fresh filename for each sample. Stop competing builds first and keep
the exact same executable until replay finishes. The example uses Windows
executable names. Remove the extension on Unix hosts.

```powershell
.trame-build/lab-indexed_heap/release/trame-collection-lab.exe --sample ../VOLA-04-1.trc
.trame-build/lab-indexed_heap/release/trame-collection-lab.exe --replay ../VOLA-04-1.trc
cargo run --example summary --manifest-path stdlib/indexed_heap/lab/Cargo.toml --target-dir .trame-build/lab-indexed_heap --locked --offline -- ../VOLA-04-1.trc
.trame-build/lab-indexed_heap/release/trame-collection-lab.exe --sample ../VOLA-04-2.trc
.trame-build/lab-indexed_heap/release/trame-collection-lab.exe --replay ../VOLA-04-2.trc
cargo run --example summary --manifest-path stdlib/indexed_heap/lab/Cargo.toml --target-dir .trame-build/lab-indexed_heap --locked --offline -- ../VOLA-04-2.trc
```

The runner validates full output sequences on two rounds, then calibrates
one repetition count for the two sides. After three warmups it records 20
alternating pairs and checks digests and logical ticks. Per-operation times
include reset and rejection handling. Scripts and buffers are allocated before
timing. Every round initializes the inverse or membership table, inserts n
distinct IDs, rejects a duplicate, an out-of-domain ID and a valid absent ID
at capacity, performs r complete strict decrease passes, then pops n items
and tests empty pop. The sink consumes reset status and all returned words,
padding short operations identically. Final size and empty membership are
checked. Operation count is (2+r)n+5.

| Script | r | Domain | Lazy peak | Obsolete pairs removed |
|---|---:|---:|---:|---:|
| Three decrease passes | 3 | n+1 | 4n | 3n |
| Push and pop | 0 | n+1 | n | 0 |
| Equal MAX keys | 0 | n+1 | n | 0 |
| Sparse IDs | 1 | 64n+1 | 2n | n |

The matched Rust baseline uses a preallocated runtime-arity indexed heap for
d = 2, 3, 4, 8, 16. The lazy baseline uses a binary heap of reversed immutable
pairs plus a current-key table. For this comparison d = 2, 4, 16 identifies
the Trame side only. A strict decrease adds a pair. The final unsuccessful pop
also drains any stale entries. Each obsolete pair costs one extra push and
one stale extraction compared with updating in place. The accounting test
checks peak, stale count, unchanged preallocation and equivalent output.
The lazy policy is scoped to one lifetime per ID per round. It is not a
general removal and reuse adapter.

Results are development evidence on the tested host. These checks do not
prove all paths, authorize release, change the shared registry or establish a
hardware-independent speed ranking. See the accompanying integration report
for observed status, probe records and every retained comparison.
