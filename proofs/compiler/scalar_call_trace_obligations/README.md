# P67: complete bounded direct-CALL scalar traces

Frozen author delivery; no builds/tests, proofs or release decisions were run.
P19/P37/P49/P51 and P33 remain read-only. Source inspection was limited to the
original public lexical module to ground a nonempty direct-call profile. No
name list, expected count, candidate proof or generated compiler output is stored.

## Build/run

Use this local manifest only as scratch `bootstrap/host/tools.trc`. Preserve the
shared manifest. Paths are single-quoted; program/group names use underscores.
Replace pin placeholders with independently reviewed program-specific source
packet SHA-256s (not executable hashes):

```text
start.exe build scalar_call_traces scratch/scalar_call_traces.exe INPUT_PIN_CALLS
start.exe check scalar_call_traces scratch/scalar_call_traces.exe INPUT_PIN_CALLS
start.exe build scalar_call_traces_cases scratch/scalar_call_traces_cases.exe INPUT_PIN_CASES
start.exe check scalar_call_traces_cases scratch/scalar_call_traces_cases.exe INPUT_PIN_CASES
start.exe pack scalar_call_traces_library scratch/scalar_call_traces_library.bin INPUT_PIN_LIBRARY
```

Commands use packet profile0, library profile2 with its own distinct pin. A packed
library is not an executable check subject. The reusable `scalar_call_library`
group supplies profile, expansion, goal and dependency APIs without an OS entry.
CLI packaging reuses P51's structural capture/store and P33 artifact primitives.
No prior driver is modified or whole CFG composer cloned.

From the original frozen repository root, with independently admitted binaries:

```text
scratch/scalar_call_traces.exe dependencies scratch/p67-dependencies.trc
scratch/scalar_call_traces_cases.exe
scratch/scalar_call_traces.exe pilot-generate compiler.trc scratch/p67-dependencies.trc scratch/p67-pilot
scratch/scalar_call_traces.exe pilot-compare compiler.trc scratch/p67-dependencies.trc scratch/p67-pilot
scratch/scalar_call_traces.exe generate compiler.trc inputs/code.words scratch/p67-dependencies.trc scratch/p67-selected
scratch/scalar_call_traces.exe compare compiler.trc inputs/code.words scratch/p67-dependencies.trc scratch/p67-selected
```

The original compiler manifest must have SHA-256
`1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff`.
Every original module pin/positive partition is checked and retained. Selected
mode compares complete selected CODE against `r_source_words` byte-for-byte;
pilot mode explicitly remains reconstruction-only with producer-match open.
The complete image is independently decoded, including all cold/unselected code,
function/block signatures, operands, destinations, qualifiers, edges and final
sentinel/EOF, through unchanged P51/P33 facilities. No supplied goal tree is read.

## Whole-function first slice

Root callers must have exactly one block ending in RETURN, one to four actual
CALLs, at most32 nonterminal instructions and128 registers, and scalar typed
inputs/outputs. Empty actual returns are allowed. Non-CALL steps use P51's pure
scalar algebra: checked/wrapping add/sub/mul, Bool logic, comparisons/select,
checked casts/widening and bits. No-CALL functions are explicitly excluded to
avoid overlap with P37/P51. Multi-block callers are open, not partially admitted.

Every called function must be a whole CALL-free P37/P51-compatible acyclic scalar
CFG, including all its cold blocks, at most32blocks,128instructions and128registers
per block. Unsupported effects/types, pointers, memory, division, shifts, integer
bitwise operations and cycles anywhere reject the entire caller. Nested calls
and recursion are explicitly open in this first direct-call slice. No successful
path/block is cherry-picked. Public lex_delimiter→lex_space and
lex_continue→lex_initial ground structural eligibility, not tested affordability
or acceptance. No source name appears in the selection algorithm.

`functions.trc` inventories every function with `included`, `excluded-no-call`,
or an explicit `open-*` reason. The complete compiler-wide `inventory.trc` remains
bound, including all original/cold sites and CALL qualifiers/typed operands.
Its preflight-only scope is census data, not this profile's admission verdict.
If no complete root fits the limits, generation refuses without an empty success.

## CALL correspondence without a callee premise

The original CALL operation/name is read from the original typed AST and resolved
to the immutable global definition. It must equal the independently decoded actual
CALL qualifier. Actual result/destination range and ordered arguments match the
callee signature. Literal/local/repeated identities remain bound in the full
source and decoded operand descriptors. All actual arguments are captured before
any caller destination is written; multiple/aliased returns are assigned in order.

For each source and target side separately, P51 regenerates the entire CALL-free
callee trace with its own typed formal-input variables. P37's bounded substitution
then replaces **every** formal input use with that side's actual argument term.
The substituted trace is type-checked under the caller's root domains. No formal
callee variables escape and no callee-output equality, safety condition or result
hypothesis is inserted. Callee mathematical expressions/interior observations are
not replaced by a functional summary, opaque result or successful candidate proof.

Append these fields in order:
1. CALL-enter with current caller activation and all ordered padded argument values.
2. Every callee instruction/edge/return observation, including unused results and
   cold/inactive sites, with presence/success/failure ANDed with caller activation
   and values padded to typed zero/false when the CALL is inactive.
3. CALL-exit only when a callee RETURN is active, with all ordered return values.

CALL-enter's success field denotes entry activation, not successful completion.
Callee RETURN presences are ORed, and each actual return value is selected from
those presences with stable zero/false padding. The caller resumes only under
that returned predicate. Callee first-failure flags remain the only failure event
for a failed CALL; no duplicate failure is invented at CALL-exit. If an earlier
caller/callee checked step fails, all later caller steps/CALL interiors remain
present but inactive and padded. Empty callee returns still carry RETURN presence,
so completion is not inferred from a missing value tuple. No machine stack,
allocation, call budget, permission/authorization or execution claim follows.

## Exact goals and event mapping

D/H/B are exactly P51/P37: interleaved typed **caller inputs only**, with H containing
only ordered equality of each input pair. L/R are complete inlined source/target
traces with no register/callee/result variables. T is the complete ordered Tuple
type. Each included ordinal N has `fN.total` then `fN.unique`:

```text
[fN.total  [D H [some T [and [eq [v 0] L'] [eq [v 0] R']]]]]
[fN.unique [D H [all T [all T [imp [and [eq [v 1] L''] [eq [v 0] R'']] [eq [v 1] [v 0]]]]]]]
```

Primes are capture-avoiding lifts by one/two. P37's formula constructor and kernel
type checker are reused unchanged. No derivation nodes or new inference rules.
Events are P51's shallow tuples: Word32 event index, presence, success, failure,
then typed values. The outer trace is flat, not a nested tuple per CALL/path.
`fN.layout.trc` has rows:

```text
[global_event caller_ordinal caller_instruction callee_or_self local_event_or_U64_MAX kind [origin_block origin_instruction edge_or_U64_MAX] value_type_codes]
```

The bound whole-source census identifies every original site/name/span through
those ordinals. Separate call occurrences retain separate context and event order.
Source/target layouts and trace types must agree byte/structurally exactly.

## Immutable package and dependencies

Common problem roles, in exact order, follow P51:

```text
originals partition compiler-manifest code dependencies generator
runtime runtime-parts inventory scope functions roles
```

Each function adds its exact `layout` Artifact then final `goals` Artifact to the
problem. External role IDs `layout-N`, `goals-N`, `problem-N` map to
`fN.layout.trc`, `fN.goals.trc`, `fN.problem.trc` in the separately bound roles table.
Role IDs are distinct lowercase/digit/hyphen identifiers <=96bytes, not paths.
Every count/SHA-256 is computed from consumed bytes. Finalize role paths before
problems, and the external manifest last, without a self-hash or proof/verdict cycle.

Dependencies are regenerated from this exact local manifest and every listed
source file, including reused independent code, plus P33 INTERFACE.md,
kernel/systems/compact specifications and P37/P51 public contracts. Exact source
bytes are retained in runtime.bin with path/offset/length/hash partitions. Generate
and compare require the supplied descriptor to equal the freshly recomputed one,
not merely match supplied hashes. The generator executable is captured separately.
These are bindings, not proof of source/binary or model correspondence.

Only new output paths may be written. Compare regenerates all goals/layouts/indices,
readbacks every member, and refuses missing, changed, renamed, unsafe or surplus
files. Compact records use canonical keys/atoms and no final LF; original source,
CODE and executable bytes are never normalized. No generated outputs belong in
Git; interrupted output directories are unusable and never automatically cleaned.

## Bounds and validation handoff

Caller limits are33instructions including RETURN,4CALLs,128registers. Each leaf
has the P51 limits above. Per-function construction shares P51's500000 node-visit
budget,8192-node constructor/complete-trace checks and48-level depth cap across
both sides and all callee templates. Substitution additionally enforces P37's
20000-node/40-level caps per CALL. Whole-root capacity exhaustion becomes
`open-expansion-capacity`, never a partial trace. At most512 roots are included;
goal/layout bytes total <=32MiB. Ordinary records <=4MiB, runtime <=16MiB,
executable <=32MiB, artifact count <=2048. Other resource/schema/binding failures
refuse the whole package. Intermediate allocations use a bounded process lifetime.

Synthetic controls (unrun) cover actual swapped arguments/returns, multiple CALLs,
empty callee returns, first-fault-capable callees, branched callee interiors,
unused operations, input-only D/H, exact event counts, no-CALL exclusion, recursion,
selected callee mutation and construction capacity. Owner validation must build/
check both products, run controls, pilot/replay, then repeat against selected C0
words and independently check all final kernel roots. Actual affordable population
and proof discharge remain unmeasured by the author. All stack, allocation,
budgets, authorization, coverage, reachability, runtime execution and production
gates stay OPEN.
