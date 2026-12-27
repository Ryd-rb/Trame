# Untrusted native-fuel arithmetic candidate

Original authoring metadata below remains historical. Refreshed obligations for
the current fixed selection require full new binding, regeneration, independent
admission and exact kernel replay; prior artifacts/results do not transfer.
No new validation is claimed here.

Standalone Trame `!s2` library/CLI; frozen compiler base
`6080ea2d874b780df47a1633ca994de011b37029`. It constructs candidates for
received mathematical charge/guard/progress goals. No native implementation,
execution, assembly, hook/body/caller linkage or coverage is inferred.
No builds/tests, generated artifacts or independent replay were run here.

## Interface and byte identity

```text
native_fuel_candidate PROBLEM GOALS NEW_DIRECTORY
native_fuel_candidate_controls PROBLEM GOALS
r_nfc_package(c, problemRaw, goalsRaw)
    -> owned refs[exactProblemCopy, exactGoalsCopy, canonicalDerivation]
r_nfc_package_drop(package)
```

Inputs are borrowed, nonnil immutable buffers. Returned package/buffers own
separate writable storage; drop once (nil-drop allowed). The final problem
Artifact must bind EXACT received goals bytes/count/SHA-256 under `goals`.
Every other role remains untouched. The derivation binds the complete
received problem bytes. Original problem/goals spelling/LF are copied
unchanged; derivation is canonical compact without final LF.

Every supplied ID, context, conclusion and root order is retained. Empty,
missing/duplicate/unsupported goals and exhausted budgets reject the WHOLE
shard before output-directory creation. No weakened assumptions, filtered
sites, altered catalogue or automatic resharding. The two-input candidate
cannot detect a newly authored well-bound incomplete catalogue: independent
problem/inventory completeness remains mandatory.

Fresh files only. After writing, the CLI reads all outputs back and rereads
both original inputs for exact equality before its candidate-only receipt.
Use private quiescent directories; this is not protection against privileged
concurrent path replacement. Failure can leave unaccepted partial files in
the newly created directory. Require exit 0 plus complete
`trame.proof-generation/1`, status candidate, released ~, and successful
stdout flush. Tagged M1 rejection/unresolved exits 4/5 remain tagged exits;
core invalid/I/O is 2 and unsupported 3. Diagnostics check stderr flush.

## P44 public statements and strategy

The supplied six-root public schema is supported by construction strategies,
not special-cased IDs or a hardcoded bound:

* charge: nonnegative F-1 when F>=1, exact pre/post fuel and clock arithmetic;
* exhausted: F=0 transported to both order directions, and unchanged clock;
* failure-frame: projection from the explicitly supplied precharge tuple;
* prefix: arbitrary Nat horizon with source/target clock correlations, a
  guarded nonnegative remainder, conservation and equal clock increments;
* prefix-step: successor remainder/increment identities;
* nonvacuity: supplied closed arithmetic witness.

These describe abstract mathematical contracts. The DEC-derived charge,
clock interpretation, arbitrary horizon, native accumulator and all
provenance/state/history/body/hook/caller/coverage bridges remain P44/owner
obligations. Actual P44 byte compatibility and successful replay are pending.

The producer builds only existing kernel rules: hyp, andL/R/I, impI/E,
orE under supplied partitions, branch under supplied guards, refl/subst,
proj, allE, ind, and lin; closed supported formulas receive eval candidates
WITHOUT evaluation here. No evaluator, inference checker, native oracle or
new axiom is imported/implemented. A false closed goal can yield an invalid
eval candidate; only the separate kernel can reject/accept that proof.

Linear search is bounded proof generation, not general proof checking. It
normalizes add/sub, toZ(succ), small-literal multiplication and integer-order
forms to choose at most THREE available premises (repetition allowed), each
with coefficient one and exact nonnegative slack. Integer equality
hypotheses yield both inequalities using typed subst, never an equality
axiom. Orders are obtained from actual hypotheses/conjunctions, bounded Nat
universal instantiation, and enabled supplied implications. Two collection
passes allow later guards to enable earlier step hypotheses.

At most 32 order facts and 64 symbolic atoms participate. Signed host
arithmetic holds only construction coefficients/small constant deltas, with
checked overflow: no wrapping approximation. Decimal literals with more
than six digits stay exact opaque symbolic atoms; identical occurrences may
cancel, but no magnitude/range is guessed. Thus an arbitrary fuel variable
or the supplied 64-bit bound is not truncated. This deliberately incomplete
search refuses unsupported combinations or overflows rather than inventing
coefficients/slack. Products not covered by small-literal expansion remain
opaque exact terms.

Nat induction opens the ACTUAL supplied predicate at zero, lifts old
hypotheses under a fresh Nat, appends that exact induction hypothesis and
proves the successor before constructing ind. Capture-aware opening/shifting
is explicit. No finite sampling, circular premises or assumed prefix result.
AllE supplies real available Nat instances, not guessed universal facts.
Tuple projection discharges only the explicitly supplied mathematical frame.

## Bounds, ownership and trust

Exact-context DAG memoization and backward root-closure serialization are
reused read-only from selector_candidate. Scalar-step data/congruence helpers
are also read-only; no prior assignment file is edited. Local arithmetic
and logic construction lives here. Manifest paths are all single-quoted.
No independent P44 generator or proof-kernel implementation was inspected or
selected. Existing compact/Artifact/container/value factories are shared
infrastructure, not a second verifier.

Inherited guards: <=4 MiB each record, 1..4096 goals, <=1024 domain entries,
<=2048 hypotheses, depth <64, <=32768 construction proof/cache nodes,
8,000,000 arena nodes and separate 20,000,000 instrumented work budgets.
Additional limits above can stop earlier. These are guards, not measured
memory/time guarantees. Normal registered state is cleaned on failure;
inherited constructors and local arithmetic temporaries have no proved
strong recoverable-resource exception guarantee. Resource/overflow failure
ends the CLI attempt; discard process/outputs rather than resume a session.

## Supervisor build, replay and controls

Preserve all manifest-relative source paths in isolated scratch and copy
this manifest to scratch bootstrap/host/tools.trc ONLY. Use a separately
selected trusted startup, never protected-installation edits:

```text
START build native_fuel_candidate NEW_EXECUTABLE
START check native_fuel_candidate NEW_EXECUTABLE INPUT_PIN
START build native_fuel_candidate_controls NEW_CONTROLS
START check native_fuel_candidate_controls NEW_CONTROLS CONTROL_INPUT_PIN
NEW_CONTROLS PROBLEM GOALS
NEW_EXECUTABLE PROBLEM GOALS NEW_DIRECTORY
recovery-verify derivation NEW_DIRECTORY/problem.trc NEW_DIRECTORY/goals.trc NEW_DIRECTORY/derivation.trc
```

INPUT_PIN and CONTROL_INPUT_PIN are distinct program-specific receipt input
pins independently bound to actual ordered source/tool bytes, not a Git HEAD
or executable digest. Retain all exact bytes, tool/product identities,
commands/settings/timings and failures. Require checker exit 0 plus
`trame.derivation-result/1`, status checked, released ~. Independently validate
all role pins, complete six-root schema, nonvacuity, selected generator-source
and executed-tool linkage. Startup/compiler/host/OS remain trust inputs.

Controls construct four real supplied packages; check deterministic exact
bytes, independent writable ownership, input retention and lifetimes. Eight
strict negatives cover stale binding, empty/missing/duplicate/mixed goals,
unsupported division and malformed problem/goals. Another 64 reproducible
pseudorandom byte-offset mutations retain stale goal bindings; these are
stress controls, not secret randomness or cryptographic tests. Require exit 0
and `trame.proof-generation-test/1`, bindingMutations 64, packages 4,
refusals 72, status passed, released ~. Wrong diagnostic family/exit/kind/code
never counts as an expected refusal. These controls do not check proofs.

Supervisor CLI regressions: missing/extra arguments, stale bindings,
unsupported late goal (destination absent), sentinel existing destinations,
missing/unsafe/denied parents, altered originals/readback and file/stdout
write/flush/close failures. For independent proof rejection, increase a
reachable lin node's final slack by one without changing its sequent or
roots/problem/goals; require proof.lin rejection. Also corrupt the ind
successor's discharged predicate or omit a selected root; require rejection.
No control or validation outcome is claimed by this writer.
