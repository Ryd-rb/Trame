# Optimization queue

[Retained work](OPTIMIZATIONS.md) · In priority order. Benefits are hypotheses until measured. Keep exact replay, independent checks and refusal behavior; record results in Git, not here.

## In progress

- **Rivo reducer** — Dispatch [`reduce`](bootstrap/rivo/opt/modules/rewrite.trame) by opcode instead of evaluating every operation. Profile [`fact_alu`](progress/provisional/self-host/compiler-01/work/facts.trame); check both outputs, rule precedence, shifts and unknown opcodes.

## Ready

- **UM-S edge storage** — Reuse frame capacity in [`r_s_jump`](bootstrap/recovery/trame/systems_frames.trame) after staging the full tuple. Count allocations on loops; verify swaps, prefixes, type checks and resource limits.
- **Wasm row metadata** — Share row, opcode and result count between [`wm_body` and `wm_lower`](progress/provisional/self-host/compiler-01/work/web_blocks.trame). Verify identical bytes, spans, terminators and result accounting.
- **UM-S permissions** — Find the first intersecting [permission segment](bootstrap/recovery/trame/systems_resources.trame) instead of scanning the entire sorted partition. Test gaps, exact shares, zero-width accesses and first-fault order.
- **WebVM labels** — Size [per-call control storage](bootstrap/recovery/trame/web_vm_execute.trame) from [decoded nesting](bootstrap/recovery/trame/web_vm_decode.trame) plus the function label rather than always reserving 8 KiB. Check recursion and depth refusals.
- **M2 x86 cut markers** — Avoid repeated 64 KiB clears in [`m2_lower`](progress/provisional/self-host/compiler-01/work/target.trame). Compare touched spans against packed bits; test stale cuts through guard, leaf and packed retries. Measure tape allocation separately.
- **UM-S stack retirement** — Index frame-owned allocations so [`r_s_finish_task`](bootstrap/recovery/trame/systems_frames.trame) need not visit unrelated objects. Preserve retirement order, escape checks, effects and early frees.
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
