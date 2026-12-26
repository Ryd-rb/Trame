# Optimization queue

[Retained work](OPTIMIZATIONS.md) · In priority order. Benefits are hypotheses until measured. Keep exact replay, independent checks and refusal behavior; record results in Git, not here.

## In progress

- **UM-S stack retirement** — Index frame-owned allocations so [`r_s_finish_task`](bootstrap/recovery/trame/systems_frames.trame) need not visit unrelated objects. Preserve retirement order, escape checks, effects and early frees.

## Ready

- **Bootstrap symbol buckets** — Size [`host_NAMES`](bootstrap/host/start.trame) to the input instead of reserving 1 MiB unconditionally. Check collision chains, duplicate names, malformed inputs and deterministic bootstrap replay.

## After Windows x64 integration

Recheck against the integrated emitter before claiming these. Do not duplicate the active verification work.

- **Short displacements** — Use disp8 where each half of a [local load or store](bootstrap/recovery/trame/native.trame) fits; check the signed boundary and staging slots.
- **Fall-through** — Omit [edge jumps](bootstrap/recovery/trame/native_body.trame) only to the physical successor after transfer. Check both branch arms, fixups and site maps.
- **Narrow arithmetic** — Specialize proven narrow add, subtract and divide in [scalar lowering](bootstrap/recovery/trame/native_scalar.trame). Preserve signed overflow, division faults and the wide fallback.
- **Live slots** — Reuse nonoverlapping native local slots without changing logical values, tuple transfers or fault observations. Compare peak frame bytes.
- **Leaf frames** — Elide redundant [leaf call setup](bootstrap/recovery/trame/native_body.trame) only when frame limits, fuel and return behavior are unchanged.
- **WinFiles imports** — Emit only required [PE imports](bootstrap/recovery/trame/pe_container.trame); recheck thunk offsets and service combinations independently.
- **PE padding** — Reduce file alignment separately from virtual alignment. Check raw extents, loader behavior and [independent replay](bootstrap/recovery/trame/pe.trame).
- **Cold functions** — Omit bodies only with proven unreachability and complete source-site accounting. Retain validation of every cold operation.
