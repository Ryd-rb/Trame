# 06 · Targets, exact encodings and physical models

## What a target claim covers

One portable program can have several independently checked implementations. Each claim names a single program version, target profile, final artifact, calling convention, observation model and environment. A virtual executable is useful in its own right. It grants no evidence about an untested native binary. A processor model and an actual board also have distinct identities.

| Milestone | Target and purpose | Exit evidence |
|---|---|---|
| M1 | UM16 reference machine | Independent decoding, all 65,536 inputs and all applicable coverage obligations |
| W1 | WebAssembly computation after M1 | Independently decode and replay the restricted module over the entire UM16 domain |
| W2 | Browser apps after W1 and UM-S region support | Verify reactive behavior, the generated host adapter and the exact package under a declared browser model |
| M2a | Little-endian RV64I without optional extensions | Validate a register-only translation against a small instruction subset |
| M2b | x86-64, then little-endian AArch64 | Reuse the same source, exercise different encodings, register constraints and flags |
| M3 | UM-S on the CPU profiles | Add allocation maps, external effects, synchronization and device contracts |
| M4 | GPU computation, digital circuits and specialized hardware | Validate a data-parallel mapping first, then extend per observable capability |

These are delivery stages. An unsupported profile stays unavailable. It never silently falls back to a different target under the same name.

The [browser track](11-browser.md) proceeds in parallel with CPU work once its own dependencies are ready. W1 identifies the exact Wasm module as the final binary for its virtual target. W2 also binds the DOM and Canvas 2D adapter, HTML, styles, assets and loading conditions. Neither profile establishes coverage of instructions generated privately by the browser engine. A native claim needs separate access to the actual emitted code, its execution model and coverage evidence.

## Backend interface

The following typed operations define the backend boundary. Store their immutable inputs and outputs with the build. A backend can produce candidate evidence. Only the independent checker can authorize a claim.

1. **plan(program, target, constraints)** returns prerequisites, calling convention, feature set, exact regions and admissible transformations. Identify ISA revision, endian order, alignment, mode, register classes, environment and instruction semantics revision. A required capability with no model blocks that target here.
2. **emit(plan, optimized program)** returns symbolic instructions, relocations, a register map, transition witnesses and a list of clobbers. Emit the map from every original instruction to its destination steps or to a proof of elimination. Include new branches, helpers and exceptional exits.
3. **seal(image, layout)** resolves all symbols and fixes the entry address, exit boundary and exact byte ranges. Capture every linked dependency and any final transformation by a loader. Freeze executable bytes for testing. If location changes are allowed, prove relocation equivalence over the admitted bases or reseal for each base.
4. **submit(sealed subject, witnesses, runs, cost report)** hands the exact subject to the checker. The checker decodes from the bytes independently, reconstructs all successors, validates the calling convention and step relation, and checks coverage and physical report scope. Record the first mismatching input, logical event and target PC. Changed bytes, assumptions or models invalidate dependent evidence.

Use the common stage names `source`, `preopt`, `postopt`, `target`, `binary`, `circuit` and `faults`. A target instruction branch can disappear in a later stage or several source edges can merge. Each applicable stage still needs its own inventory and concrete witnesses. A final executable claim cannot be issued from symbolic assembly alone.

## M2 internal CPU interface

This private convention describes a bounded code region executed by a matching runner. It is intentionally independent of operating-system process and C calling conventions. The first byte is the entry. Execution ends immediately before fetching the instruction at the exclusive end address. On a board, the runner installs a continuation there. Verify the continuation and any wrapper separately for a claim that includes them. Never pass a region directly to a platform function loader.

| Profile | Zero-extended input | Ordered zero-extended outputs | Clobber allowance beyond outputs |
|---|---|---|---|
| RV64I | x10 | x10, x11, x12 | x5–x7, x13–x17, x28–x31 |
| x86-64 | RDI | RAX, RDX, RCX | RDI, RSI, R8–R11 and arithmetic flags |
| AArch64 | X0 | X0, X1, X2 | X3–X15 and NZCV |

All other writable registers must retain their incoming values. For this convention, declare arithmetic flags or NZCV disposable only on the indicated profiles. Input-independent initial scratch values are arbitrary. A definite-assignment analysis must rule out reading unknown bits, including flags and high halves after partial writes, or supply an equivalent noninterference proof. The runner provides executable fetch access and a stable instruction image. The M2 region cannot perform data loads, stores, stack operations, system calls or unmodeled instructions. Prove alignment and address representability. Verify every direct destination is an instruction boundary or the unique end. Require acyclic control flow, no hidden traps and full byte accounting.

Evaluate operands before overwriting a destination. Reserve translation temporaries for overlapping inputs and parallel result moves. Keep each live UM16 value zero-extended or supply an extraction rule in the register map. Discharge wrapping arithmetic by projecting the low 16 bits. Normalize comparisons to 0 or 1. On RV64I a register can be reduced to 16 bits by a logical left shift of 48 followed by a logical right shift of 48. Implement multiplication without optional instructions using 16 unrolled masked additions modulo 65,536. Term i contributes `((0 - ((b >> i) & 1)) & (a << i))` in unsigned machine arithmetic for i from 0 to 15. Verify the sum by the binary expansion of b. Pack cells, recompute or report a register-allocation failure if needed. A memory spill would violate this profile.

### Worked RV64I region

The split objective returns (0, k, 2048 − k) for k at most 2048 and (1, 0, 0) otherwise. This candidate uses the private convention above.

```asm
entry:
    addi x5, x0, 1
    slli x5, x5, 11
    bltu x5, x10, invalid
    sub  x12, x5, x10
    addi x11, x10, 0
    addi x10, x0, 0
    jal  x0, end
invalid:
    addi x10, x0, 1
    addi x11, x0, 0
    addi x12, x0, 0
end:
```

For four-byte base instructions the branch at byte 8 targets byte 28. The jump at byte 24 targets byte 40. Two useful witnesses are k = 2048 and k = 2049. The valid path executes seven target instructions and the other executes six. The corresponding source paths in the UM16 split example take six and five logical ticks respectively. At the branch, reconstruct the first three source steps from the constant 2048, the input and the comparison. At exit, reconstruct the remaining three or two steps from that path and the returned values. Check this mapping for all inputs. Mutation tests reverse the comparison, move the assignment to x10 before copying the input, or change the jump target by one instruction. Each mutation must fail structural or semantic validation.

## Equivalence and exact control

For each fixed input and admissible environment trace, relate portable state to decoded target state at named boundaries. A witness records the source PC range or path, destination PC range or path, value reconstruction, logical events and tick delta. Intermediate target steps may emit zero logical events. A fused group must reconstruct each original event in order. Charge exactly one tick per executed original UM16 instruction including return. The checker recomputes deltas from the original path. It must bound all intermediate work or prove progress so that silent divergence cannot pass. Compare termination, results, errors and full required traces. Replay all 65,536 inputs on each M2 model after proving independence from unspecified entry state.

For UM-S, extend the relation with an injective map of live allocation identities to target ranges and compare logical offsets, widths, bytes, access order, I/O, scheduling choices, errors and logical time. Require exact layouts wherever requested. Private bookkeeping can be projected away only when permitted by the profile and proved disjoint and invisible. Validate synchronization under the pinned target memory model. A sequentially consistent source operation needs a checked lowering, including required ordering steps. If no such implementation exists, withhold that profile. For every admitted schedule establish both that target actions are permitted and that required source outcomes remain realizable.

An exact region identifies target, revision, start, length, required bytes, live inputs, permitted effects and clobbers. Compare the entire region after relocation and independently decode every byte. Forbid edits inside it, including alignment fill. Validate its contract exactly like generated code. A conditional refinement binds only its named profile. An unconditional exact hardware requirement blocks every incompatible target. Instruction scheduling directives can constrain issue slots or execution units only when the target exposes and models them. Place the same restrictions on microcode targets.

## Optimization and comparison with handwritten assembly

Start with direct instruction selection. Generate alternatives by fusing operations, replacing short branches with predication, specializing constants, changing register allocation and scheduling, or choosing a different verified algorithm. A transformation that changes the sequence of physical instructions must still preserve the logical trace. Check all candidates before claiming a result. Report elapsed time, energy and memory separately so that a weighted score cannot conceal a regression.

Run the split region and the independent assembly baseline with the same caller, input order, alignment policy, observable outputs and hardware conditions. Match access restrictions and clobber allowances. Keep the checker's work outside timed trials and identify any actual runtime assistance. For this example both regions can use zero data storage. Tying a zero footprint cannot establish a strict reduction. Report code footprint separately. Include larger workloads with actual storage traffic under the [performance protocol](08-performance.md). No instruction count, abstract tick bound or modeled cost constitutes a hardware performance win.

## M4 mapping and evidence

**GPU.** Begin with one logical invocation per independent active lane. Use an explicitly specified batch wrapper with immutable input words and disjoint triple-output slots. The wrapper's transfers and bounds checks belong in the verified trace of the batch program. The UM16 body remains register-only. Check the mapping for empty batches, a partial final group, divergent predicates, inactive lanes and integer overflow in slot computations. Prove independence before reordering lanes. Preserve output order by logical index. For a virtual GPU ISA, report the exact intermediate profile. If a driver rewrites code after validation, require access to the actual emitted bytes and recheck them before claiming final native coverage.

**Circuit.** Model synchronous components by state registers, reset condition, input assumptions, next-state function and outputs. A request commits once at the specified handshake. Associate committed transitions with logical events. Prove reset establishes the invariant, repeated stalls preserve state, no request is lost or duplicated, and progress holds under declared readiness assumptions. Inventory control transitions at each required design stage. Exercise them using concrete stimuli and record the simulator, netlist or board identity. A synthesized implementation needs equivalence after synthesis, including clock crossings and reset assumptions.

**Physical and fault layers.** Compose a versioned hierarchy of fetch, cache/address mapping, predictor, pipeline, switching/delay, power, thermal, device and fault models. Each component declares units, state initialization, calibration data, validated range, missing parameters and uncertainty. Record input workload, target revision, observations, physical cycles, elapsed time, energy, thermal conditions and method per metric. Distinguish measured, modeled and unavailable values. Report missed physical bounds. If a deadline miss drops an I/O event, reject on the changed logical trace. For a declared fault, bind site, injection time, affected state, persistence and recovery contract to a replay. Preserve separate normal and fault evidence. Never infer transistor or timing behavior from ISA replay alone.

**Probabilistic and quantum extensions.** For explicit random input, compare traces under the same choices. For intrinsic randomness preserve the distribution of observable traces, including termination probabilities, rather than expecting identical independent samples. Start with finite models and checked exact probabilities. For an exposed quantum output require equality of the modeled channels on the specified input space, including correlations with an external reference. A histogram of measured outputs cannot establish this. Require a checked equivalence argument plus concrete witnesses for feasible branches. If the checker cannot establish equality, leave the claim unresolved.

## Engineering references

Pin the actual manual revision in each target definition. Consult the RISC-V [base integer](https://docs.riscv.org/reference/isa/v20260120/unpriv/rv32.html) and [RV64I](https://docs.riscv.org/reference/isa/v20260120/unpriv/rv64.html) instruction definitions for the worked region. Use the [Intel instruction reference](https://www.intel.com/content/www/us/en/developer/articles/technical/intel-sdm.html) and [Arm A64 reference](https://developer.arm.com/documentation/ddi0602/latest/) for independent decoders. The [PTX introduction](https://docs.nvidia.com/cuda/parallel-thread-execution/) describes a virtual GPU instruction layer and subsequent translation. All calling conventions and acceptance rules here are Trame design choices.
