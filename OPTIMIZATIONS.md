# Retained Trame optimizations

Skip repeats unless you find a missed case or target. [Upkeep](DEVELOPMENT.md#optimization-research).

**On main:** WinFilesV1 demand-paged workspace and lazy mark reset; Rivo M2 rewrite selection by bytes and ticks.

**Windows x64 in verification:**
- Shared bounds, alignment, initialization, frame and fuel checks across guarded regions and loops.
- Scalar forwarding, fused rotates, compare/branch and address operations; parallel tuple moves, identity removal, compact literals.
- Checked inlining, invariant call reuse, repeatable writes and counted accumulations.
- SIMD bits, scans and bounds; deque spans, heap sifts, hash probes, power-of-two masks and AVL paths.

**Selected ideas:**
- x64: narrow arithmetic and division, short displacements, live-slot reuse, leaf frames, omit jumps to the next block.
- Size: unreachable functions, smaller PE alignment, per-service WinFiles imports.
- UM-S interpreter: reuse edge transfer buffers.
