# P51: bounded complete scalar CFG trace obligations

Author delivery is frozen, **unbuilt and untested**. No proof derivations or release
verdicts. Earlier P19/P37/P49 and peer P33 folders are unchanged. The owner-admitted
inert preflight census was read only in memory for planning: it identified a
nonempty population with small multi-block and additional single-block functions.
No generated census, expected count, source label or candidate proof is embedded
in this implementation. Actual included count and kernel discharge are unmeasured.

## Build and run

Place only this local `tools.trc` at scratch `bootstrap/host/tools.trc` using the
owner's isolated build procedure; preserve the original shared manifest. Paths
are single-quoted. Pins below are independently reviewed program-specific source
packet SHA-256 placeholders, not executable hashes:

```text
start.exe build scalar_traces scratch/scalar_traces.exe INPUT_PIN_TRACES
start.exe check scalar_traces scratch/scalar_traces.exe INPUT_PIN_TRACES
start.exe build scalar_traces_cases scratch/scalar_traces_cases.exe INPUT_PIN_CASES
start.exe check scalar_traces_cases scratch/scalar_traces_cases.exe INPUT_PIN_CASES
start.exe pack scalar_traces_library scratch/scalar_traces_library.bin INPUT_PIN_LIBRARY
```

Commands use packet profile0, library profile2 and its own distinct pin. A packed
library is not an executable `start check` subject. The library group exports the
composition core, without CLI entry or a promised C ABI. Existing structural
preflight programs remain available; their usage is in PREFLIGHT.md (historical
milestone documentation, not the current composition status).

Run from the original frozen source root with separately admitted executables:

```text
scratch/scalar_traces.exe dependencies scratch/p51-final-dependencies.trc
scratch/scalar_traces_cases.exe
scratch/scalar_traces.exe pilot-generate compiler.trc scratch/p51-final-dependencies.trc scratch/p51-final-pilot
scratch/scalar_traces.exe pilot-compare compiler.trc scratch/p51-final-dependencies.trc scratch/p51-final-pilot
scratch/scalar_traces.exe generate compiler.trc inputs/code.words scratch/p51-final-dependencies.trc scratch/p51-final-selected
scratch/scalar_traces.exe compare compiler.trc inputs/code.words scratch/p51-final-dependencies.trc scratch/p51-final-selected
```

Regenerate dependencies after these source/manifest changes. Writes require new
paths. Source, partitions and manifest are captured through `r_read_frozen`.
The original manifest must hash to
`1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff`.
Selected mode requires complete separately selected TCODE01 bytes and whole-image
agreement with reconstruction. Pilot mode explicitly remains reconstruction-only;
producer provenance/match is not inferred. Every emitted file is read back.
Compare regenerates, byte-compares every member and rejects nonregular, renamed,
missing or extra members. Partial directories are unusable. No output cleanup or
Git operation is performed. Keep generated files outside source control.

## Grounded supported profile

Whole finite acyclic scalar functions, including cold blocks/functions, with:
GO, IF, RETURN; Bool AND/OR/XOR/INV; integer LT/LE, scalar EQ/SELECT; checked
casts/widenings, equal-width bits conversions; checked/wrapping add/sub/mul.
All signed/unsigned 8/16/32/64/128-bit integer widths and Bool are preserved.
No CALL, external/memory operation, division/remainder, shift, integer bitwise,
pointer, or cycle is admitted. No branch or inactive/cold site is pruned.
P37's generic single-block selector profile is distinctly `excluded-p37`, not a
name list. Unsupported/cyclic/capacity functions receive no partial goals.
An empty included population refuses instead of fabricating a nonempty profile.

`functions.trc` lists every function as `[ordinal original_name status]` with
`included`, `excluded-p37`, or explicit `open-*` reasons. `inventory.trc` remains
the complete structural census of original parts/spans/functions/blocks/sites,
all typed operands and edges, independent of goal selection. Its preflight-only
scope means census evidence, not proof acceptance. All statuses stay open at the
package level; inclusion means generated obligations, never discharged ones.

## Independent decoding and algebra

The complete original `!s1` typed graph and separately selected code bytes are
bound first. An independent ordered word reader consumes every function/block
signature and instruction including cold code, exact literal/local operands,
result widths, append-only destinations, opcode qualifiers and final sentinel.
GO/IF/RETURN decoding additionally retains actual condition/payload operands,
checks IF Bool type, branch0/branch1 order, actual target ordinal resolved to its
block index, payload arity/types and simultaneous predecessor binding, and exact
ordered returns. No target operand expression is copied from source expressions.
Source operation spelling has its own explicit numeric dispatch; target dispatch
uses decoded numeric opcodes/actual qualifier bits. Each has a separate symbolic
block environment and trace. The pure algebra constructors are shared normative
facilities, not producer semantics, supplied results or externally supplied trees.

Integer expressions use explicit `uint`/`sint`. Results use exact-width `wrap`.
Checked add/sub/mul and cast definedness are `min <= math AND math <= max` for
the declared result type. Min/max are exact signed/unsigned bit literals, including
128 bits; widening is not guessed safe. Bits uses equal-width unsigned bit
interpretation and wrap, preserving exact bits. Bool logic uses Bool connectives,
negated equality for XOR and implication-to-false for INV. Select operands are all
read and typed; source operands and target operands remain separate. Only typed
input pairs are assumed equal. No safety, result or state-match premise is added.

## Complete guarded SSA trace

Kahn ordering includes **all** blocks, with lowest available ordinal first. Any
cycle, including a cold cycle, rejects the whole function. Entry block activation
is true, others initially false; entry params are the corresponding typed inputs.
Other block params begin with stable typed zero/false. Every incoming edge merges
its predecessor payload with `ite(edge_guard,payload,old_param)` and ORs the block
activation. Payload nodes are all captured before any destination parameter is
updated. Conditions select branch0 when true and branch1 when false.

At each step with current activation A, compute total mathematical V and explicit
definedness d. Success is `A AND d`, failure `A AND NOT d`. Store/observe
`ite(success,V,typed_zero)` and continue with success. Thus the first checked
failure is explicit and disables every subsequent step/edge on that execution;
nonexecuted or failed values have stable typed padding. No operation's validity
is inserted into H or used to prune a path. Algebraic wrap/bounds expressions
remain total even for inactive sites. This models formal first-failure predicates,
not native trap/error-code behavior, execution or cost.

Each original instruction has an observation, even unused results. Each edge has
an additional observation with activation and ordered padded transfers. Return
observations include every return value. IF observations include its padded
condition; GO observations carry no value payload. All observations are flat
outer tuple fields; there is no recursive tuple nesting for branches/paths.
A field is a shallow tuple:

```text
[tuple [word 32 event_index] presence success first_failure value0 ...]
```

Terminal/edge success equals presence, failure is false. Step success/failure
follow the formulas above. `fN.layout.trc` maps each field to
`[event_index block_index instruction_index kind edge_index_or_U64_MAX type_codes]`.
Together with the full census this binds the original site ID and source span,
including cold sites. Field order is deterministic topological block order,
original instruction order, outgoing-edge order. Any activated execution's
observations retain their logical order; inactive fields are explicit, not erased.
Source/target layouts and trace types must match exactly.

## Exact P37 roots

D is interleaved typed **inputs only** S0,T0,S1,T1,... . H is exactly their paired
equalities in input order. SSA merge/step results are recursively substituted
expression trees, never root variables or hypotheses. Let L/R be the full source/
target trace tuples and T their ordered Tuple type. Each included ordinal N has
one shard with exactly `fN.total` then `fN.unique`:

```text
[fN.total  [D H [some T [and [eq [v 0] L'] [eq [v 0] R']]]]]
[fN.unique [D H [all T [all T [imp [and [eq [v 1] L''] [eq [v 0] R'']] [eq [v 1] [v 0]]]]]]]
```

Primes are existing capture-avoiding lifts by one/two. P37's read-only formula
constructor is reused. Every trace and generated sequent is independently kernel
type-checked before serialization. No derivation nodes, proofs or new rules.
Nonempty event tuples support void/constant signatures without inventing results.

## Immutable package

Common problem roles, in exact order:

```text
originals partition compiler-manifest code dependencies generator
runtime runtime-parts inventory scope functions roles
```

Their filenames are given in the separately bound `roles.trc` table. Runtime
capture includes actual bytes of every local manifest source, including reused
P19 base, P37 tree/formula helpers, P33 library and public recovery/host sources,
plus P33 INTERFACE.md and the kernel/systems/compact specifications. Every path
is checked, every byte count/SHA-256 computed; changed, extra, duplicate or omitted
dependencies refuse. The exact generator executable is retained too. These pins
do not prove executable/source correspondence or admitted-model authority.

Per included function, retain `fN.layout.trc`, `fN.goals.trc`, `fN.problem.trc`.
Each problem has the twelve common Artifact references, then role `layout` for
its own layout, then exact final role `goals`. External manifest roles are
`layout-N`, `goals-N`, `problem-N`; none are filenames in role fields. The
finalized role/path table is common to all problems, with no self-hash. Problems
never reference themselves, other goal shards, derivations or verdicts. The
external manifest hashes all retained artifacts except itself. Compact generated
records use canonical keys/atoms and no final LF. Original bytes are unmodified.

## Bounds, controls and remaining gates

Static whole-function caps:32blocks,128instructions (including terminators),
128registers/block; any excess stays open. Construction preflights every copied
operand/event tree at fewer than48levels, at most8192visited nodes per constructor
argument set, and500000cumulative node visits per function across both sides.
Complete traces and their flat types also fit8192nodes before lifting/goal copies.
This bounds downstream binder/tuple depth below the installed128limit. Capacity
exhaustion omits the whole function with `open-expansion-capacity`, never a prefix.
Goal/layout pairs total at most32MiB, at most512included functions; ordinary
records <=4MiB, runtime <=16MiB, generator <=32MiB, artifacts <=2048. Other host
allocation failures and binding/schema errors refuse the whole run. No bound is
silently increased. Intermediate graph allocations use a bounded process lifetime.

Synthetic controls (unrun) cover multi-block checked/wrapping branches, simultaneous
swapped transfers, widening/narrowing and bits, unused values, exact event counts,
input-only D/H, branch mutation, typed inactive padding and capacity refusal.
The original preflight controls remain separate. Owner validation must build/check
both products, run controls, regenerate/pilot-compare, then repeat against the
independently selected C0 code. Review every open reason and kernel-check every
exact final shard. Generic candidate generation is external; no proof result is
claimed. Generator/model correspondence, reachability, native execution/fault/cost,
full-compiler composition and production gates remain open.
