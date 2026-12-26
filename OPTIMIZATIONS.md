# Trame optimizations

Skip repeats unless a target or case is missing. [Tasks](OPTIMIZATION_QUEUE.md) · [Upkeep](DEVELOPMENT.md#optimization-research)

**On main**
- Windows x64: demand-paged WinFilesV1 workspace and lazy mark reset.
- Rivo: opcode-directed folds and identities; M2 ranking by bytes and ticks; x86 cut markers written only over emitted spans.
- Recovery: reusable VM transfers and fixed-width operations. UM-S: staged edge tuple reuse, bounded frame storage and permission range lookup.
- Web: reuse Wasm row metadata; size WebVM labels by decoded nesting.
- Replay: predecoded math terms and RV spans, streamed application proofs, rechecked proof reuse across edits and job changes, shared cross-target inventory.

**In verification, not on main**
- Windows x64: shared bounds, alignment, initialization, frame and fuel checks; guarded loops.
- Scalar forwarding, fused rotates, compare/branch and addressing; parallel tuple moves, identity removal, compact literals.
- Checked inlining, invariant call reuse, repeatable writes, counted accumulations, SIMD bits/scans/bounds, deque spans, heap sifts, hash probes, power-of-two masks and AVL paths.
- Project builds: shared source snapshots, checked product reuse and memory-aware worker limits.

**In progress**
- UM-S: per-frame stack retirement.

**Queued**
- Bootstrap: size symbol buckets to input.
- x64: short displacements, fall-through branches, narrow arithmetic and division, live-slot reuse, leaf frames.
- Size: selective WinFiles imports, smaller PE file alignment, unreachable function bodies.
