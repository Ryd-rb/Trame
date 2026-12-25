# P93: guarded raw-SSA DAG trace obligations

Frozen author delivery, unbuilt/untested. No derivations, candidate proofs or release
verdicts. P37/P51/P67/P84 and shared decoders remain unchanged. Public byte-module
inspection found pointer and integer-bitwise exclusions in larger lexers; this
profile does not pretend those functions are pure scalar DAGs. It targets the
existing pure finite scalar population obstructed by repeated padding expansion.
No function names, generated census or expected acceptance counts are embedded.

## Build/run

Use this local manifest only as scratch bootstrap/host/tools.trc; preserve the
shared manifest. Paths are single-quoted, names use underscores. Supply distinct
independently reviewed program input-packet SHA-256s, not executable hashes:

```text
start.exe build guarded_traces scratch/guarded_traces.exe INPUT_PIN_GUARDED
start.exe check guarded_traces scratch/guarded_traces.exe INPUT_PIN_GUARDED
start.exe build guarded_traces_cases scratch/guarded_traces_cases.exe INPUT_PIN_CASES
start.exe check guarded_traces_cases scratch/guarded_traces_cases.exe INPUT_PIN_CASES
start.exe pack guarded_traces_library scratch/guarded_traces_library.bin INPUT_PIN_LIBRARY
```

Commands use packet profile0, library profile2 with its own pin. A packed library
is not an executable check subject. guarded_trace_library exposes model helpers
without an OS entry; only the full bundle CLI enforces prior-profile exclusion.
From the original frozen repository root, using separately admitted binaries:

```text
scratch/guarded_traces.exe dependencies scratch/p93-dependencies.trc
scratch/guarded_traces_cases.exe
scratch/guarded_traces.exe pilot-generate compiler.trc scratch/p93-dependencies.trc scratch/p93-pilot
scratch/guarded_traces.exe pilot-compare compiler.trc scratch/p93-dependencies.trc scratch/p93-pilot
scratch/guarded_traces.exe generate compiler.trc inputs/code.words scratch/p93-dependencies.trc scratch/p93-selected
scratch/guarded_traces.exe compare compiler.trc inputs/code.words scratch/p93-dependencies.trc scratch/p93-selected
```

Compiler manifest SHA-256 must equal
`1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff`.
Every original module pin/positive byte partition is checked and retained.
Selected mode strictly compares complete selected CODE to independent source-word
reconstruction and independently decodes all actual bytes including cold code,
types/qualifiers, destinations, operand aliases/literals, branch polarity, targets,
simultaneous transfers and returns through exact sentinel/EOF. Pilot mode is
explicit reconstruction-only, not a closed producer-match or provenance gate.

## Whole-function scope and nonoverlap

Finite DAG scalar functions: GO/IF/RETURN; Bool logic; comparisons/select; checked
casts/widening and bits; checked/wrapping add/sub/mul. All Bool and integer widths
remain unchanged. No CALL, external/memory, pointer, division, shift or integer
bitwise operation is admitted. Every declared block, including cold blocks,
must be supported and acyclic. No partial function, successful-path-only root or
favorable input specialization. Direct calls remain open rather than duplicating
P67/P84 or growing this slice into a second call driver.

All original functions and sites remain in the common compiler-wide inventory.
functions.trc records every function with an exact included/excluded/open reason.
Generic P37 eligibility is excluded. P51 profile/construction is regenerated and
any non-nil product excluded; no old proof/verdict is consumed. CALL-free validation
and a regenerated P67 excluded-no-call check establish the empty P67 intersection.
P84 eligibility/construction is regenerated and any non-nil product excluded too.
Prior helper failures other than their explicit capacity result refuse. An empty
new population refuses, not an empty success. Actual final coverage is unmeasured.

## Exact guarded-SSA interpretation

Only the finite SSA block traversal is adapted. Decoding, scalar mathematics,
checked-operation predicates, tuple/event construction, exact P37 roots and
immutable binding/store primitives reuse the existing independent libraries.
No broad prior driver or opcode semantics module is rewritten. New helper files
separate constant-mask algebra, guarded traversal, profile/root logic and binding.

Block parameters remain P51 conditional simultaneous merges over predecessor
payloads; all payload terms are captured before any destination bank is updated.
Entry activation is true; other blocks start false. Kahn order contains every
block, lowest available ordinal first. Any cycle, including cold, excludes the
whole function. IF selects edge0 on true and edge1 on false. No path is pruned.

At each step with activation A, P51 computes total mathematical value V and exact
definedness d, including bounds for checked casts/add/sub/mul. Define success
A AND d and first-failure A AND NOT d. The event still observes the full typed
`ite(success,V,zero)` and continues under success. All unused steps, conditions,
edges, transfers and return values retain original event order and presence.

The new SSA bank stores **V**, not the event's padded value. This does not assume
d or A: under an active use all dominating checks succeeded, so the raw value is
the actual value; under an inactive use every eventual observable value is padded
and every failure/transfer mask is false. The admitted operations lower to total
mathematical Int/Word/Bool terms even when their checked source operation fails.
No raw unmasked value is exposed as an inactive/failed event. Guarded-SSA
interpretation is an explicit OPEN gate, not a new inference rule or root premise.
No equality of intermediates, safety or source/target state is assumed in H.

The small mask helpers use only literal Boolean identities:

```text
and(false,x)=false   and(true,x)=x   and(x,true)=x
or(true,x)=true      or(false,x)=x   or(x,false)=x
not(true)=false      not(false)=true
ite(true,a,b)=a      ite(false,a,b)=b
```

Symmetric annihilator cases are included. Unknown/variable Boolean expressions
are retained verbatim; SELECT's user value expression is unchanged. No general
closed-arithmetic evaluator is added. In particular, even closed-literal checked
bounds predicates stay exact symbolic terms unless already literal Bool. Checked
operations are never declared safe because they look constant or convenient.
Variable branch masks and guarded padded observations are not erased. Inactive
cold checks still have a site/event with false masks and typed zero padding.
Unreachable-code removal, physical execution/fault/cost and coverage stay OPEN.

## Unchanged formal roots/layout

D contains interleaved typed root input pairs only; H contains exactly their
ordered equalities. L/R are fully substituted complete source/target trace tuples,
with no register variables or intermediate hypotheses. T is their exact ordered
Tuple type. Each included ordinal N has one shard with two roots in order:

```text
[fN.total  [D H [some T [and [eq [v 0] L'] [eq [v 0] R']]]]]
[fN.unique [D H [all T [all T [imp [and [eq [v 1] L''] [eq [v 0] R'']] [eq [v 1] [v 0]]]]]]]
```

Primes use the existing capture-avoiding lifts by one/two. Traces and sequents
are kernel type-checked; no proof nodes, derivations, added constructor or trusted
rule. The existing generic external candidate interface needs no schema change.
Events keep P51's shallow Word32-ID/presence/success/failure/value tuple shape.
Outer tuples are flat, not recursively nested by paths. fN.layout.trc retains
`[event block instruction kind edge_or_U64_MAX type_codes]`, resolving original
site IDs/spans through the bound compiler inventory. Source/target layouts and
trace types must agree exactly. Alternate raw-SSA expressions only affect internal
term size, not event omission, flag meaning or result type.

## Immutable package

Common problem roles in exact order:

```text
originals partition compiler-manifest code dependencies generator
runtime runtime-parts inventory scope functions roles
```

Then each fN.problem.trc references its own layout Artifact and exact final role
goals for fN.goals.trc. External role IDs layout-N/goals-N/problem-N map to exact
flat filenames in separately finalized roles.trc. All roles are distinct lower
ASCII/digit/hyphen identifiers <=96bytes, not paths. Counts and SHA-256s are computed
from actual consumed bytes. No problem/proof/verdict self-reference. The external
manifest hashes every retained artifact except itself.

Dependency capture regenerates the exact local manifest and every listed reused
or new source file, P33 interface, kernel/systems/compact specifications and public
P37/P51/P67/P84 contracts. Supplied dependencies must match the fresh descriptor
byte-for-byte; sources/runtime are retained with offset/length/hash partitions,
and the actual generator executable is retained separately. Bindings do not prove
source/binary/model correspondence. Original bytes are never normalized. Generated
compact records are canonical and have no final LF. Fresh output paths only;
every emitted member is read back. Compare regenerates all fields and rejects
missing, changed, renamed, unsafe or surplus files. Partial directories are invalid.
No generated products in Git, cleanup, configuration change or release authority.

## Bounds and owner validation

No cap was raised:32blocks,128instructions,128registers/block;8192-node and48-level
constructor/complete-trace checks;500000cumulative node visits per function across
both sides. At most512included roots and32MiB goal/layout bytes. Ordinary records
<=4MiB, runtime <=16MiB, generator <=32MiB and artifacts <=2048. Capacity leaves
an explicit whole-function open reason; binding/schema/other resource errors refuse
the run. Prior-profile regeneration is conservative exclusion, not proof credit.
Intermediate allocations use a bounded process lifetime.

Synthetic controls (unrun) cover a formerly guarded-depth-limited multiblock chain,
variable activation and typed padding retention, exact input-only D/H and event
counts, literal branch/cold checked-site presence, first failure disabling return,
cold-cycle refusal and complete image mutation. Prior libraries supply independent
word/type/binding controls. Owner must build/check both products, regenerate deps,
run controls, pilot/replay and selected-C0 replay, examine every new/overlap/open
row, and independently check all exact final problems. Guarded-SSA interpretation,
model/binary correspondence, reachability/coverage, stack/allocation/budgets,
authorization, runtime faults/execution/cost and production remain OPEN.
