# Development checks

Source bytes are loaded by include_bytes and decoded directly with typed-02.
Tests select a test-only entry without changing those source bytes, validate all
declarations, then execute actual UM-S instructions in Machine. No generator or
host implementation substitutes for a library algorithm. Eight guard bytes on
both sides of every concrete buffer and explicit read/write ranges detect stray
access. Initialized test allocations are not evidence that callers can omit
initialization or permissions. Tests are concrete development evidence, not
universal proofs, independent admission checks or a hidden trial.

Run from the repository root with CARGO_BUILD_JOBS=3:

```powershell
$env:CARGO_BUILD_JOBS='3'
cargo fmt --check --manifest-path stdlib/graphs/checks/Cargo.toml
cargo test --offline --locked --manifest-path stdlib/graphs/checks/Cargo.toml --target-dir .trame-build/stdlib-graphs
cargo test --release --offline --locked --manifest-path stdlib/graphs/checks/Cargo.toml --target-dir .trame-build/stdlib-graphs
cargo clippy --offline --locked --manifest-path stdlib/graphs/checks/Cargo.toml --target-dir .trame-build/stdlib-graphs --all-targets -- -D warnings
```

The standalone package is `trame-graphs-checks`. Its `source(module)` and
`contracts(module)` functions support all three lowercase module names. The
dependency lock is pinned and checks run offline. Test budgets are five million
source steps per invocation; budget exhaustion is unresolved.

Worker validation on 2026-12-22: debug 9/9 passed, release 9/9 passed,
`cargo fmt --check` passed, strict all-targets Clippy passed. Commands used the
offline locked package above, CARGO_BUILD_JOBS=3, and only the stated target
directory. A test-harness compiler error from requiring Debug on Machine via
unwrap_err was corrected to inspecting the error result; final checks include
that correction. No library runtime failure was observed. No generated source,
network access, UI automation, Git mutation or cleanup was performed by this
worker. The lead owns integration, measured comparisons and output cleanup.

Cases cover all module decoding/static signatures; CSR neighbors and BFS against
an independently written Rust adjacency-list queue model; dense mutations and
edge count against Boolean matrices, closure against independent queue traversal;
and mixed disjoint-set queries/unions against component labels. Boundary sizes
include empty/singleton graphs and packed bit 63. Cases include repeated edges,
self edges, cycles, disconnected vertices, path compression, equal-size union,
stale nonroot sizes, out-of-range vertices, insufficient scratch capacity,
unrepresentable counts, decreasing/out-of-range/incorrect-terminal offsets,
out-of-range edges, malformed parent chains, root-size bounds and failed union
size sums. Refused operations must preserve buffers; successful writes preserve
unused capacity. No image tests or physical performance claims are included.

Final integration must rerun against the exact integrated bytes. Performance
comparison is recorded in [the paired table](../../benchmarks/collections/results/avl/README.md).

## Cases and limits

| Test | Contract exercised |
| --- | --- |
| source_and_contracts_validate | Every declaration/block, including helper signatures |
| csr_distances_and_neighbors_against_adjacency_queue_model | n=0,1,2,7,19; every start; shortest distances and immutable neighbor intervals |
| csr_malformed_offsets_edges_capacity_and_vertex_preserve_outputs | First/terminal/decreasing/overlong offsets; invalid vertices; scratch capacity; maximal count refusal |
| dense_mutations_and_reachability_against_boolean_model | n=0,1,2,7,17,64; mixed set/clear/has; count; closure; idempotence |
| dense_explicit_cycles_chains_isolation_and_high_bit | Diagonal semantics, chain expansion, disconnected vertex, packed bit 63 |
| dense_errors_preserve_storage_and_unused_bits | n=65; invalid indices; ignored padding in count |
| union_find_mixed_model_ties_sizes_and_compression | n=0,1,2,9,24; mixed operations, first-root ties, exact sizes, full compression |
| union_find_malformed_chains_and_failures_are_atomic | Cycles, invalid parent, bad root size, oversized sum, invalid second vertex/path; no stores on refused second path |
| read_only_refusals_and_initialization_use_exact_permissions | No-access scalar refusals; read-only CSR refusal; denied compression write; write-only uninitialized init; rejected uninitialized CSR read |

Concrete buffers have guards; successful BFS additionally checks untouched trailing
capacity. All tests are deterministic. Defensive root traversal is bounded by n;
all other loops are bounded by graph dimensions, CSR edge counts or set bits.
These are source observations and contract arguments, not mechanized loop proofs.

The final source identities (SHA-256, before any integration edits) are:

| File | Digest |
| --- | --- |
| csr.trame | 01610bd31d09081a26839af1a7031da9bd60647f7cc4eb09629e06453d30f27e |
| dense_graph.trame | a58a468cc7cd48398d503a74ed9011f4cbf8ecc39c7aea0ab3772eebf08ed9b6 |
| union_find.trame | bda52be61805239da7da3b03aee16ad128983c85921a8ba6e741d50851ce7fb6 |
