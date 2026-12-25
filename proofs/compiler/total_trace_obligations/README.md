# P84: exact total-operation trace specialization

Frozen author delivery, unbuilt/untested. No derivations or release decisions.
Prior P19/P37/P49/P51/P67 and independent P33 sources remain unchanged. No producer
implementation, candidate proof or expected compiler verdict is consumed.

## Commands and build

Use this local tools.trc only as scratch bootstrap/host/tools.trc; preserve the
shared manifest. All paths are single-quoted and names use underscores. Supply
independently reviewed program-specific source packet pins, not product hashes:

```text
start.exe build total_traces scratch/total_traces.exe INPUT_PIN_TOTAL
start.exe check total_traces scratch/total_traces.exe INPUT_PIN_TOTAL
start.exe build total_traces_cases scratch/total_traces_cases.exe INPUT_PIN_CASES
start.exe check total_traces_cases scratch/total_traces_cases.exe INPUT_PIN_CASES
start.exe pack total_traces_library scratch/total_traces_library.bin INPUT_PIN_LIBRARY
```

Commands use packet profile0, library profile2 with its own pin. A packed library
is not an executable check subject. The total_trace_library group is reusable
without an OS entry; low-level construction is not the overlap/admission gate.
From the original frozen source root, using independently admitted binaries:

```text
scratch/total_traces.exe dependencies scratch/p84-dependencies.trc
scratch/total_traces_cases.exe
scratch/total_traces.exe pilot-generate compiler.trc scratch/p84-dependencies.trc scratch/p84-pilot
scratch/total_traces.exe pilot-compare compiler.trc scratch/p84-dependencies.trc scratch/p84-pilot
scratch/total_traces.exe generate compiler.trc inputs/code.words scratch/p84-dependencies.trc scratch/p84-selected
scratch/total_traces.exe compare compiler.trc inputs/code.words scratch/p84-dependencies.trc scratch/p84-selected
```

The compiler manifest must hash to
`1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff`.
Every original module pin/positive partition is checked and retained. Selected
mode compares complete selected CODE to independent r_source_words reconstruction;
pilot mode explicitly remains reconstruction-only with producer-match open.
P51/P33 decode every actual instruction/qualifier/type/operand/destination, including
cold/unselected code, edge/return order and final sentinel. CALL names and immutable
source definitions must match separately decoded actual CALL qualifiers.

## Strict whole-function profile

Exactly one block ending in RETURN. Its complete direct-call closure must also
consist of single-block CALL-free RETURN functions. Empty actual returns are legal.
Allowed ordinary operations, for full typed inputs:

- signed/unsigned wrapping add/sub/mul (8/16/32/64/128 bits);
- Bool AND/OR/XOR/INV;
- typed scalar EQ and integer LT/LE;
- eager typed SELECT, with both value operands retained;
- equal-width integer bits reinterpretation.

Checked add/sub/mul, **all** checked casts (even syntactically safe examples),
branches/GO, cycles, nested/recursive calls, memory/external operations, division,
shifts, integer bitwise operations and pointers remain OPEN. Nothing is pruned to
make a function eligible. More than one declared block, even cold, is excluded.
All original cold functions/blocks/sites remain in the bound compiler inventory.
There is no function-name whitelist or baked-in generated population.

The intended additional lexical CALL case is structurally in scope; its actual
expanded affordability is unmeasured by the author. Selection regenerates old
gates, not an external result store: generic P37 eligibility is excluded; otherwise
P51/P67 public profile and whole-function constructors are rerun. A non-nil old
product is conservatively excluded-overlap-p51/p67. Only formerly unaffordable or
outside-old-profile roots can be included here. Old caps are never changed.
Unexpected old binding/schema failures refuse, not grant eligibility. No candidate
or externally supplied goal trees are read. Generation refuses an empty included
population. functions.trc lists every original function and its exact open,
overlap-excluded or included status. Included means obligations, not proofs.

## Allowed specialization and explicit interpretation gate

The structural profile establishes one unconditional entry, a finite sequence of
total operations, direct total calls, and an unconditional RETURN. All operands
are already typed and available. For both source and target separately, cg_eval
must return literal Boolean true as definedness; a conditional/list definedness
term refuses. Thus each modeled event has presence=true, success=true, fault=false.
These are derived structural facts, **not root assumptions**.

Only these constant-mask identities are used:

```text
and(true,true) = true
and(true,imp(true,false)) = false
ite(true,value,typed_zero) = value
or(false,true) = true
```

The final identity applies to the always-returning direct total callee, not an
unproved output relation. No arbitrary Boolean simplifier exists. No variable
guard, SELECT condition/value, literal, unused result or observation is removed.
No checked operation is assumed safe. Source/target operation algebra and typed
word interpretation are unchanged P51 helpers. total-mask-interpretation remains
an explicit OPEN gate; this generator supplies no new trusted kernel rule or
mask-equivalence derivation, native execution or resource correctness claim.

Each side starts with its own root input variables. For CALLs, all actual argument
terms are captured simultaneously, typed against the callee's exact signature,
and passed to a fresh callee environment. The full callee body and RETURN are
composed directly with those terms, not formal result variables or a proof summary.
Ordered returns are written to actual caller destinations only after the body.
CALL-enter, every callee interior site, CALL-exit, unused operations and the final
caller RETURN all remain separate observations. Distinct call instances stay
separate. Empty return arrays still require the explicit RETURN operation.

## Exact root schema and event layout

D/H/B are exactly P37/P51/P67: D contains interleaved typed **root inputs only**;
H contains only paired input equalities. L/R are fully substituted ordered trace
tuples and T their complete Tuple type. Each included ordinal N gets exactly:

```text
[fN.total  [D H [some T [and [eq [v 0] L'] [eq [v 0] R']]]]]
[fN.unique [D H [all T [all T [imp [and [eq [v 1] L''] [eq [v 0] R'']] [eq [v 1] [v 0]]]]]]]
```

Primes use the existing capture-avoiding lift by one/two. No callee-output, safety
or totality premise is added to H. Each trace/sequent is kernel type-checked before
serialization. No proof nodes, roots-to-derivation mapping or new rules generated.
Events remain shallow P51 tuples: Word32 index, presence, success, failure and
all typed values, with constant flags +,+,-. The trace is flat, not nested by CALL.
The separately bound fN.layout.trc has rows:

```text
[event root_ordinal caller_ordinal callsite_or_U64_MAX source_function instruction kind value_type_codes]
```

Source and target layouts/types must agree exactly. Original site IDs/spans are
resolved by those ordinals through the complete immutable compiler inventory.

## Bindings and refusal

Reuse P51 structural capture/store and P33 artifact primitives; no earlier helper
module is rewritten. Common problem roles remain, in exact order:

```text
originals partition compiler-manifest code dependencies generator
runtime runtime-parts inventory scope functions roles
```

Each problem then binds its own layout Artifact and exact final role goals. File
names are fN.layout.trc, fN.goals.trc and fN.problem.trc; external role IDs are
layout-N/goals-N/problem-N. A separately finalized roles.trc pins all paths. Role
IDs are distinct lowercase/digit/hyphen identifiers <=96bytes, not paths. All actual
byte counts and SHA-256s are computed; problems contain no self/proof/verdict cycle.
The external manifest binds everything except itself.

Dependency generation captures the exact local manifest and every listed source,
including P51/P67 reuse, P33 interface, kernel/systems/compact specifications and
P37/P51/P67 public contracts. Generation/replay compare the supplied dependency
record to a fresh exact descriptor, retaining concatenated source/runtime bytes
and offsets/lengths/hashes, plus the generator executable. Source/binary/model
correspondence remains OPEN. Original bytes are never normalized. Generated
compact records have canonical keys/atoms and no final LF. Fresh output paths
are mandatory; every member is read back. Compare regenerates all members and
rejects missing, changed, renamed, unsafe or surplus files. Partial directories
are unusable; no cleanup/Git operations or generated products in source control.

## Unchanged budgets and controls

No bound was raised:128registers/function,128instructions per no-CALL function
or callee; caller with CALLs <=33instructions and4calls, direct depth1. P51 tree
checks remain8192nodes and48levels,500000cumulative visits across both sides and
all bodies. Complete traces/types are checked too. At most512included functions,
goal/layout bytes <=32MiB, compact records <=4MiB, runtime <=16MiB, executable
<=32MiB and artifacts <=2048. Capacity omits the whole root with an open reason;
other binding/schema/resource faults refuse the run. Prior-constructor overlap
checks can consume time but never increase a proof budget or create permission.

Synthetic controls (unrun) cover a formerly guarded-depth-limited total chain,
constant flags with every event retained, exact input-only D/H, affordable-old
root exclusion, refusal of checked add even with zero, multiple call instances,
literal/alias propagation, unused operations, and operator/operand mutations.
Owner validation must build/check both programs, regenerate dependencies, run
controls, pilot/replay and selected-C0 replay, review all exclusions, and check
exact final kernel problems with the independent candidate route. Actual new
population/coverage and proof discharge remain unmeasured. All interpretation,
stack, memory/allocation/budgets, authorization, coverage/reachability, execution,
cost and production gates remain OPEN.
