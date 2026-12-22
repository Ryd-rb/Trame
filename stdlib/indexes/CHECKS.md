# Advanced index development checks

Scope: exact `radix_prefix.trame` and `sparse_min.trame` executed by the existing
provisional typed-02 evaluator. Independent Rust reference models are a canonical
prefix BTreeMap and exhaustive linear range scans. No Rust index algorithm is
called from the Trame modules. No generators or alternate source formats exist.

## Reproduction

Run from the repository root with `CARGO_BUILD_JOBS=3`. Build outputs are confined
to the named task directory.

```powershell
$env:CARGO_BUILD_JOBS='3'
cargo fmt --check --manifest-path stdlib/indexes/checks/Cargo.toml
cargo test --offline --locked --manifest-path stdlib/indexes/checks/Cargo.toml --target-dir .trame-build/stdlib-indexes
cargo test --release --offline --locked --manifest-path stdlib/indexes/checks/Cargo.toml --target-dir .trame-build/stdlib-indexes
cargo clippy --offline --locked --manifest-path stdlib/indexes/checks/Cargo.toml --target-dir .trame-build/stdlib-indexes --all-targets -- -D warnings
```

## Cases and bounds

The harness wraps caller buffers in eight-byte guards, sets explicit read/write
effect ranges and runs each entry with a 2,000,000-step bound. Guard checks concern
ordinary memory safety and do not process images. Model data are deterministic.

* Every declaration and edge validates against its typed development contract.
* Prefix cases cover the default route, overlapping /1, /24 and /32 prefixes,
  exact versus longest lookup, ignored host bits, missing values, full-capacity
  replacement, zero and maximum u64 values, exact suffix capacity and insufficient
  suffix capacity with byte preservation.
* A deterministic 80-insertion sequence compares mixed longest/exact probes with
  an independent canonical-prefix map. It includes capacity failures.
* Radix malformed scalar cases include n>c, n=0, huge capacity, addresses beyond
  u32 and prefix length 33. Traversed self-children, out-of-bounds children and
  invalid value flags are rejected. Failed calls preserve complete buffers.
* Sparse cases use sizes 0,1,2,3,7,8,17,32, including every half-open interval up
  to one position past the end. Every valid built table cell is checked by a
  linear argmin scan. Unused row tails and excess capacity retain their sentinel.
* Sparse ties choose the leftmost index, including repeated u64::MAX and zeros.
  Empty, reversed, partial out-of-domain and maximum scalar ranges are refused.
  Insufficient capacity, huge n/c and corrupt loaded indices are checked.
* Fresh radix and sparse storage is exercised with uninitialized unused bytes.
  Sparse construction has no source write grant. Queries have no write grant.
* Scalar refusal paths execute with every memory effect grant denied, confirming
  no load or store is needed before those refusals.

## Results and limitations

Final checks on 2026-12-22 passed: format check, debug 8/8 tests, release 8/8
tests and strict all-targets Clippy with warnings denied. The initial static check exposed an unsupported
`shr` spelling. The source now uses `lsr` with the required checked u8 shift
amount. This was an ordinary source correction with no runtime-policy change.

These concrete public cases are development evidence. They provide no independent
checker implementation, blind trial, exhaustive path closure, symbolic proof,
certification or release authorization. Corrupt in-range table contents and
non-tree aliasing violate caller content invariants and are outside the API.
[Measured comparisons](../../benchmarks/collections/results/avl/README.md) and [the measurement method](../../benchmarks/collections/README.md) document the actual workloads and results.


Exact source SHA-256 identities for this validation:

| Module | SHA-256 |
| --- | --- |
| radix_prefix | f2a60b32f43bb81737b0fadf48e3eea8f258cecb4eeca3aee3eceee3eac3f2c6 |
| sparse_min | acc779248f1271572190dd11c05ac61a959a2329a74b929cf1a60dd8622af284 |
