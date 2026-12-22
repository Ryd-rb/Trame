# Tree development checks

Scope: `stdlib/trees/`, worker `sol-trees`. Dependency:
`progress/provisional/systems-ir/typed-02/work`, compact successor decisions
0001/0004/0005 and unchanged chapter 03/13 semantics. No independent reviewer
or secret trial boundary is supplied by this shared-workspace development run.
No acceptance case or production admission is closed here.

Reproduce from repository root in PowerShell, with Rust/Cargo 1.98.1:

```powershell
$env:CARGO_BUILD_JOBS='3'
cargo test --manifest-path stdlib/trees/checks/Cargo.toml --target-dir .trame-build/stdlib-trees --offline --locked
cargo test --manifest-path stdlib/trees/checks/Cargo.toml --target-dir .trame-build/stdlib-trees --offline --locked --release
cargo fmt --manifest-path stdlib/trees/checks/Cargo.toml --check
cargo clippy --manifest-path stdlib/trees/checks/Cargo.toml --target-dir .trame-build/stdlib-trees --offline --locked --all-targets -- -D warnings
```

The library crate exports `source(module)` and `contracts(module)` for all three
modules and concrete test helpers for bounded evaluation. Source bytes are
included directly; tests only select a declared entry in a decoded test instance.
Each invocation has an explicit 200,000-step limit and eight guard bytes on each
side of its actual caller buffer. No algorithm is replaced by a Rust operation.

Seven tests cover:

- Exact source decoding, every declaration and typed contract signature.
- Fenwick and segment tree operations against independent linear Rust vectors
  with wrapping sums; n=0,1,2,3,7,8,17,32; 64 mixed update/query rounds per size.
  Every Fenwick cell and every segment internal node/leaf is checked.
- Treap against Rust BTreeMap: four 160-operation streams including ascending and
  descending keys, increasing/decreasing/random/equal priorities, full capacity,
  updates, misses, lower bounds, mixed removal and reinsertion, and draining.
  Every active node is reached once; ordering, parent relationships, heap
  priority, count and map contents are checked after every mutation.
- u64::MAX key/value/priority, zero key/value, exact full-capacity update,
  failed new-key insertion preserving bytes, complete removal and capacity reuse.
- Invalid scalar metadata, zero capacity, out-of-domain indices and reversed or
  excessive query ranges. Metadata refusals have no load/store events.
- Missing read/write grants, short allocation and misaligned pointer rejection.
- Clear with no read grant; query with no write grant; untouched segment slot 0;
  queries and status refusals preserve buffer bytes.

Limits: concrete tests are not universal proofs. Entry structural invariants,
allocation extent, initialization, access shares and exact external authority
binding remain admission obligations. Tests start from valid initialized
concrete allocations and deliberately violate selected memory obligations.
Corrupt stored links are outside the treap precondition. Native trace/translation
correspondence and paired performance results are handled separately by the lead.
No speed, memory, energy, hardware or release claim is made here.

Source SHA-256 identities:

| Source | SHA-256 |
| --- | --- |
| fenwick.trame | a90f3666734ed28c0a54a0329b55344dd4d9cb25f677295b1eb8868306105d9f |
| segment_tree.trame | 4ec325241ea516c87bd0ca51afea9576db3d418d52b4f6a63bc7d7dcf77d3543 |
| treap.trame | 4e528a059d08d85dad98bdc3fd733b05efa6d9e934ae69d25cb98de6e735d8fe |

Initial checking found a test-harness compiler error from accessing the private
`Machine.trace` field; the harness now uses its public `trace()` method. No Trame
algorithm change was needed. Final command outcomes are recorded below after the
checks complete. The lead owns Git integration and cleanup of the explicit
`.trame-build/stdlib-trees` output; the worker performs neither.

Validation on 2026-12-22, Windows x86_64, rustc 1.98.1
(48a229cea 2026-09-01), cargo 1.98.1 (797e8a9bc 2026-08-05):

- Final debug test run: 7 passed, 0 failed; no doc tests (50.31 seconds of test
  harness execution, not a collection performance measurement).
- `cargo fmt --check`: passed.
- Strict Clippy, all targets: passed with warnings denied.
- Final release test run: 7 passed, 0 failed; no doc tests (32.07 seconds of test
  harness execution, not a collection performance measurement).

Next action: lead review and native correspondence/performance comparisons for
these exact bytes, then normal repository integration. No worker Git mutation,
cleanup, release authorization or external action was performed.
