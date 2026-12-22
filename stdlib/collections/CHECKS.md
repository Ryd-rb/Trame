# Collection development checks

Owner: sol-lib1. Output: `stdlib/collections/`. Dependency: existing
`progress/provisional/systems-ir/typed-02/work`, package
`trame-systems-ir-provisional` 0.1.0, with its locked local transitive sources.
Host: Windows x64, rustc 1.98.1, Cargo 1.98.1. Checked 2026-12-22.

The five `.trame` files are authoritative. They implement 32 public operations
using typed scalar operations, calls, checked pointer offsets, loads/stores and
explicit control flow. They import no service and allocate no memory.

Reproduce from repository root in PowerShell:

```powershell
$env:CARGO_BUILD_JOBS='3'
cargo fmt --check --manifest-path stdlib/collections/checks/Cargo.toml
cargo test --locked --offline --manifest-path stdlib/collections/checks/Cargo.toml --target-dir .trame-build/stdlib-collections
cargo test --release --locked --offline --manifest-path stdlib/collections/checks/Cargo.toml --target-dir .trame-build/stdlib-collections
cargo clippy --locked --offline --manifest-path stdlib/collections/checks/Cargo.toml --target-dir .trame-build/stdlib-collections --all-targets -- -D warnings
cargo run --locked --offline --manifest-path stdlib/collections/checks/Cargo.toml --target-dir .trame-build/stdlib-collections --example stack
```

Results: 11 tests passed in debug and release. Formatting and strict all-target
Clippy passed. The example prints `!1 (example stack_roundtrip length 0 status 0 value 9)`.

Tests decode the exact included source bytes using `Module::decode`, validate
against an explicit input/output contract registry, select the function in the
test-only module, then invoke the existing bounded `Machine`. They preserve
independent host reference models using Vec, VecDeque, BinaryHeap, BTreeSet,
BTreeMap and scalar bitsets. The same developer authored source and models.
This is concrete development evidence with no blind review or admission role.

Checks cover empty/full/absent cases, all small vector shift positions,
`u64::MAX` values and indices, ring wrap in both directions, heap parent ordering,
map replacement while full, set duplicate handling, bitset word boundaries,
algebra with exact alias, unchanged source buffers, eight-byte guard bands,
metadata failures without memory effects, denied grants, exact allowed store
ranges, uninitialized reads and alignment faults. The interpreter is bounded at
200,000 source steps per development call. Tests create no files.

Initial negative outcome: 7/8 tests passed. The remaining assertion expected an
`effect.*` error prefix, while the evaluator correctly reported `contract.effect`.
The assertion was corrected. Subsequent 9-test and final 11-test debug runs
passed. Strict Clippy initially identified two constant-sized chunk iterators
and a cloned one-element slice. These were fixed without lint suppressions.
No evaluator change was made.

Capacity choices: sequence buffers admit `floor(u64::MAX/8)` words. Bitsets admit
`floor(u64::MAX/64)` words so popcount accumulation also fits u64. Scalar metadata
is checked before memory access. Actual extent, alignment, initialization,
permission, map-buffer separation and content invariants are caller obligations.
All failure cases return their scalar metadata and leave bytes unchanged.
Trailing removed slots retain stale contents. Logical tick counts are unspecified.

Open integration: full proof contracts, immutable Artifact registry binding,
coverage closure, target ABI validation, hidden trial and release admission.
Native timing, energy and peak-memory comparisons belong to the lead's separate
benchmark work. This crate supplies no physical-performance claim. The worker
left all build outputs in the assigned `.trame-build/stdlib-collections` location
for the lead's bounded completion cleanup.
