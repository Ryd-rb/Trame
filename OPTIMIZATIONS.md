# Trame optimizations

Skip repeats unless a target or case is missing. [Tasks](OPTIMIZATION_QUEUE.md) · [Upkeep](DEVELOPMENT.md#optimization-research)

**On main**
- Bootstrap: packet-sized symbol buckets, capped at the original 131,072 entries.
- [Project builds](bootstrap/verify/RECONSTRUCTION.md#incremental-project-builds): shared snapshots, interleaved site edits, checked reuse and separate small-build slots.
- Windows x64: demand-paged WinFilesV1 workspace, lazy mark reset, [local tuple snapshots and short staged copies](progress/provisional/self-host/compiler-01/work/TARGET.md#closed-program) and [scalar comparisons and native-width checked arithmetic with immediate forms](progress/provisional/self-host/compiler-01/work/TARGET.md#scalar-operations).
- Rivo: opcode-directed folds and identities; M2 ranking by bytes and ticks; x86 cut markers written only over emitted spans.
- Recovery: reusable VM transfers, fixed-width operations and straight-line cursor reuse in `r_vm_resume` (not `rf_run`).
- UM-S: staged edge tuple reuse, bounded frame storage, permission range lookup and per-frame stack retirement.
- Web: reuse Wasm row metadata; size WebVM labels by decoded nesting.
- Replay: predecoded math terms and RV spans, shared cross-target inventory.
- Proofs: streaming, rechecked hints across edits and jobs, early scratch release, compact interval and affine arithmetic.

**In verification, not on main**
- Compact Windows PE: short slot displacements and literals, 512-byte file alignment, direct-call closure.
- Windows x64: shared bounds, alignment, initialization, frame and fuel checks; guarded loops.
- Scalar forwarding, fused rotates, compare/branch and addressing; larger parallel tuple moves.
- Checked inlining, invariant call reuse, repeatable writes, counted accumulations, SIMD bits/scans/bounds, deque spans, heap sifts, hash probes, power-of-two masks and AVL paths.

**Queued**
- x64: fall-through branches, narrow division, live-slot reuse, leaf frames.
- Size: selective WinFiles imports.
