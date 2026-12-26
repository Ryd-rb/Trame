# Trame optimizations

Skip repeats unless a target or case is missing. [Tasks](OPTIMIZATION_QUEUE.md) · [Upkeep](DEVELOPMENT.md#optimization-research)

**On main**
- Windows x64: demand-paged WinFilesV1 workspace and lazy mark reset.
- Rivo: M2 rewrite ranking by bytes and ticks; opcode-directed literal folds and partial identities. Recovery: reusable VM edge storage and direct fixed-width operations.
- Replay: predecoded math terms and RV spans; streamed application proofs; rechecked proof reuse across edits; one frozen cross-target inventory.

**In verification, not on main**
- WebVM: size control labels by decoded nesting.
- UM-S: narrow permission checks to intersecting segments.
- Web: reuse Wasm row metadata in lowering.
- UM-S: reuse staged tuples and bounded frame storage on edge transfers.
- Windows x64: shared bounds, alignment, initialization, frame and fuel checks; guarded loops.
- Scalar forwarding, fused rotates, compare/branch and addressing; parallel tuple moves, identity removal, compact literals.
- Checked inlining, invariant call reuse, repeatable writes, counted accumulations, SIMD bits/scans/bounds, deque spans, heap sifts, hash probes, power-of-two masks and AVL paths.
- Project builds: shared source snapshots, checked product reuse and memory-aware worker limits.

**In progress**
- M2 x86: limit cut-marker resets across lowering attempts.

**Queued**
- UM-S: per-frame stack retirement.
- Bootstrap: size symbol buckets to input.
- x64: short displacements, fall-through branches, narrow arithmetic and division, live-slot reuse, leaf frames.
- Size: selective WinFiles imports, smaller PE file alignment, unreachable function bodies.
