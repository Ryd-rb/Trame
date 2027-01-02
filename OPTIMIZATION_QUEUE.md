# Optimization queue

Dispatch native performance work through the [local queue](PERFORMANCE.md).
The candidates below are inputs to its ownership audit, not a second list
of claimable tasks.

[Retained work](OPTIMIZATIONS.md) · In priority order. Benefits are hypotheses until measured. Keep exact replay, independent checks and refusal behavior; record results in Git, not here.

## Awaiting integration

The compact PE draft already covers these. Integrate with the x64 emitter and replay the combined result rather than starting duplicate work.

- **Short displacements** — Use disp8 where each half of a [local load or store](bootstrap/recovery/trame/native.trame) fits; check the signed boundary and staging slots.
- **PE padding** — Reduce file alignment separately from virtual alignment. Check raw extents, loader behavior and [independent replay](bootstrap/recovery/trame/pe.trame).
- **Cold functions** — Omit bodies only with proven unreachability and complete source-site accounting. Retain validation of every cold operation.

## After Windows x64 integration

Recheck against the integrated emitter before claiming these. Do not duplicate the active verification work.

- **Fall-through** — Omit [edge jumps](bootstrap/recovery/trame/native_body.trame) only to the physical successor after transfer. Check both branch arms, fixups and site maps.
- **Narrow division** — Specialize proven narrow divide and remainder in [scalar lowering](bootstrap/recovery/trame/native_scalar.trame). Preserve signed overflow, division faults and the wide fallback.
- **Live slots** — Reuse nonoverlapping native local slots without changing logical values, tuple transfers or fault observations. Compare peak frame bytes.
- **Leaf frames** — Elide redundant [leaf call setup](bootstrap/recovery/trame/native_body.trame) only when frame limits, fuel and return behavior are unchanged.
- **WinFiles imports** — Emit only required [PE imports](bootstrap/recovery/trame/pe_container.trame); recheck thunk offsets and service combinations independently.
