# Untrusted native private-record save/restore candidate

Standalone Trame `!s2` library/CLI; frozen compiler source base
`6080ea2d874b780df47a1633ca994de011b37029`. This is native-private memory-map
and arithmetic construction, NOT a restatement of P72's logical TCODE stack
or GO/IF. No builds/tests, proof replay or generated artifacts were run here.
Only this directory is owned; prior P74/P63/P45/P55/P34/P20 code is read-only.

## Exact-byte interface

```text
native_stack_candidate PROBLEM GOALS NEW_DIRECTORY
native_stack_candidate_controls PROBLEM GOALS
r_nsc_package(c, problemRaw, goalsRaw)
    -> owned refs[exactProblemCopy, exactGoalsCopy, canonicalDerivation]
r_nsc_package_drop(package)
```

Inputs are borrowed, nonnil immutable buffers. Returned package/buffers own
separate writable storage; drop once (nil-drop allowed). The final problem
Artifact must bind EXACT received goals bytes/count/SHA-256 under `goals`.
Every preceding role/order is retained, subject to circular-role refusal.
The derivation binds complete received problem bytes. Original problem/goals
spelling/LF are copied unchanged; new derivation is canonical compact WITHOUT
final LF. Every supplied ID, D, ordered H, B and root order is retained.
Empty/missing/duplicate/unsupported goals stop the ENTIRE received pair before
directory creation. No filtered catalogue, weaker assumptions or partial proof.

Fresh files only. The CLI reads all outputs back and rereads original inputs
before a candidate-only receipt. Require exit 0 AND complete
trame.proof-generation/1, status candidate, released ~, plus stdout flush.
Private quiescent parents are required; snapshots do not establish protection
against privileged path replacement. Failed I/O may leave unaccepted partial
files in the new directory. Tagged M1 exits 4/5 remain tagged exits; core
invalid/I/O is 2, unsupported 3. Diagnostics check stderr flush. Constructors
and local temporaries have no proved strong recoverable-resource exception
guarantee; discard process/outputs after resource failure.

## Constructibility and implemented strategy

P89's exact nine-root public schema has now been reviewed statically. The
roots, in supplied order, are save-pair, nested-pair, nested-frame,
capacity-room, capacity-full, retreat, destination-index, relative and
examples (all native-stack. prefixed). No root ID/count selects a verdict.
The profile adapter matches the supplied Nat history of Map Int Word64,
exact bounded one-put transition and above-record premise:

```text
all p:Nat, p<N -> Hist[succ p]=put(Hist[p],Key[p],Value[p])
all p:Nat, p<N -> SP+16 <= Key[p]
```

Here p<N is literally lt(toZ(p),toZ(N)). The two save cells are SP and SP+8
(SP+0 is accepted), and Hist[0] may be the actual two-put save of old bank
frame pointer and continuation. Values are arbitrary Word64 values, not
assumed saved-slot readbacks. No machine cell semantics is inferred.

Own code derives the missing bounded NE profiles for each requested saved
cell from the ACTUAL above-record order hypothesis. It lifts old H under a
fresh Nat, instantiates that order premise, uses the actual p<N guard, then
constructs strict key order, local equality contradiction and impI/allI.
No protected-cell invariant or desired load is made a root assumption.
Queries are discovered from actual history reads, not goal IDs or site counts;
bound-variable-dependent query keys are unsupported by this profile adapter.

P74's existing prefix/frame induction can then operate with these proved
profiles. Temporary local profile hypotheses are discharged via impI and
reapplied with the corresponding constructed proofs through impE, restoring
EXACT original root D/H/B. Nat induction opens the supplied predicate at zero
and successor; Int universal introduction lifts H. P55 lookup handles the
actual adjacent puts and other-key frames; no load at a saved slot is simply
asserted. Source/continuation values and all other correlated inputs remain
those supplied by the independent obligation author.

Arithmetic reuses existing exact bounded linear construction and equality-to-
order substitution. When ordinary search is insufficient, it constructs
coefficient-8 and coefficient-16 order consequences by lin, then combines
up to three premises using the existing search. For strict a<b the scaled
consequence is f*a+f<=f*b, not merely f*a<f*b: this preserves the full
integer gap. Both strict and nonstrict scaling use lin slack zero. At most ten original order
facts are expanded, retaining the existing 32-order search cap. This handles
the destination bound's scale-8 plus limit/max chain without assuming its
conclusion. It also permits false from the full-capacity strict-room premise.
No machine-word approximation of symbolic pointers/counts is used.

P89 clarified that the ACTUAL frozen arithmetic EQ in roots 3-7 expands to
and(le(a,b),le(b,a)); it is NOT an eq term. The earlier manuscript's lowercase
eq spelling was not the selected formula. The supplied paired-order
arithmetic is handled directly, with no change to IDs, D, ordered H, B or
problem binding and no new assumption. Original eq terms, including maps
and saved payloads, remain eq and are proved by the existing equality rules.
No antisymmetry-to-eq inference is added or needed for the paired-order goals.

Concrete linear witnesses explain the corrected shapes without asserting a
verification result. Here d abbreviates TZ(d). Writing each premise as its nonnegative affine form:
capacity-room uses 16*(255-d) with slack 15 for P<E and slack 0 for A<=E;
A<=MAX adds MAX-B-4096. Nonnegativity combines B>=0 with 16*d>=0.
Retreat uses 16*(d-1), optionally plus B>=0; its final upper bound combines
MAX-B-4096 with 16*(256-d) and slack 8. Destination-index uses
8*(2*count-index-1); its MAX bound adds E<=L and L<=MAX, while K>=0 combines
F>=0, 16*slot>=0 and 8*index>=0. Full-capacity contradiction combines
16*(d-256) with 4095-16*d, yielding constant -1; its paired-order boundary
uses 16*(256-d) and 16*(d-256). The unconditional arithmetic cancellation
identities cancel affinely in each direction and need only empty-premise lin.
These are candidate-construction strategies, not accepted proofs or timings.

Supervisor reported seven of nine exact singleton replays and lifecycle
controls passed; roots 3/6 and the aggregate refused at bounded arithmetic.
Read-only inspection of the permitted actual goals-3.trc and goals-6.trc
identified loss of strict-gap strength in the old scaled lt consequence.
The source-only correction above preserves f*(b-a-1) exactly. Regression
obligations are unchanged: root 3 A<=E requires 16*(255-d), not merely
4095-16*d; root 6 K+8<=E requires 8*(2*count-index-1), not merely
16*count-8*index-1. The respective MAX chains use that SAME sharp fact plus
one/two limit premises. Root 4's contradiction instead scales a NONSTRICT
boundary, so its successful path stays unchanged. Roots 0/1/2/5/7/8 retain
their lookup/induction, nonstrict scaling or empty-premise cancellation paths.
No replay of this correction was performed here. Require replays of 3/6,
all other exact singleton regressions, aggregate and lifecycle controls.

Retained bounded arithmetic refusal now writes the exact canonical leaf to
stderr with phase linear-search. Preparation/proof failures also write the
actual received goal ID, array ordinal and phase prepare/prove, then rethrow
the ORIGINAL failure without changing its code/kind/tag/exit contract.
There is no success/verdict diagnostic on stdout from this wrapper. Controls
may therefore have extra contextual stderr for expected proof refusals.
Diagnostic I/O failure is an I/O failure, not an accepted proof/refusal.

The optional structural genuine-eq constructor remains: from an ACTUAL
supplied eq(operand,literal), substitute into reflexivity of a shared-base
scaled expression; emit closed eval for eq(mul(factor,literal),total); then
substitute the closed equality. It reads syntax/hypothesis orientation and
has no root-ID selector. Neither base nor factor may contain the replaced
operand. The corrected capacity-full paired-order formula does NOT use or
assume this optional genuine-eq path. It does not solve general open Int eq.

P63 selector reduction uses only actual guard premises or supported closed
byte forms, never arbitrary Bool splitting. Pure map/clock leaves reuse
existing constructors. All nine corrected roots, both singleton shards and
the original complete array, now match intended construction strategies
statically. The common parser accepts one or many complete supplied roots;
no per-ID selection, dropping or automatic resharding is implemented here.
All nine exact singleton shards AND the original full array must be retained
by the independent author/owner; selected singleton success alone is not
complete-array acceptance. Actual replay and size/resource fit remain OPEN.
Unsupported syntax, coefficients, guards or rewrite paths fail closed for
the entire pair. No partial candidate is emitted. Empty/outer/task/service,
exceptional/fault, record-reuse, R12/R14, continuation, copy-count and actual
restore-jump binding remain independent source/machine/caller gates.

## Evidence size, caps and trust

Only the two supplied ordinary problem/goals records are parsed, each <=4 MiB.
A reference to larger evidence remains an EXACT count/digest/name reference;
the candidate neither opens it nor parses it as an oversized ordinary record.
Existing Artifact count limits apply (byte counts <=2147483647); no new large-
record decoder or cap bypass exists. A separately specified bounded opaque
stream must have its actual bound, digest, content/coverage and selected source
closure independently checked. Merely referencing it is NOT verification.
Oversized problem/goals or derivation reject; large evidence cannot be moved
into unchecked inline formulas or silently truncated.

The local quoted-path manifest imports only existing candidate construction,
compact/Artifact/container/value factories, and exact arithmetic data helpers.
No independent P89 generator/checker implementation, evaluator or ISA
interpreter is imported/inspected. No long helper body is copied. Existing
guards stay unchanged: <=4 MiB each record; 1..4096 received roots; <=1024
domain entries and <=2048 hypotheses; depth <64; <=32768 construction proof/
cache nodes; 8,000,000 compact arena nodes; separate 20,000,000 instrumented
work budgets. Profile discovery/augmentation has additional limits of 16
queries and 16 derived protection lemmas. Overflow/resource failure stops
the attempt, never weakens a formula or raises a cap.

All CALL/RET discovery including cold and imported-service sites, typed counts,
low/high staging, capacity arms, exact native save/restore/commit/hook matching,
private stack/state, caller/ISA/canonical/payload/failure/history/progress,
PE/map reconstruction and source/executed-tool provenance remain independent
P89/owner gates. Logical map preservation is not a trace or physical-memory
safety theorem. No acceptance, fit/time/memory or whole-program claim is made.

## Supervisor build, replay and controls

Preserve exact manifest-relative source paths in isolated scratch and copy
this quoted-path manifest to scratch bootstrap/host/tools.trc ONLY. Use a
separately selected trusted startup; never edit protected wiring:

```text
START build native_stack_candidate NEW_EXECUTABLE
START check native_stack_candidate NEW_EXECUTABLE INPUT_PIN
START build native_stack_candidate_controls NEW_CONTROLS
START check native_stack_candidate_controls NEW_CONTROLS CONTROL_INPUT_PIN
NEW_CONTROLS PROBLEM GOALS
NEW_EXECUTABLE PROBLEM GOALS NEW_DIRECTORY
recovery-verify derivation NEW_DIRECTORY/problem.trc NEW_DIRECTORY/goals.trc NEW_DIRECTORY/derivation.trc
```

INPUT_PIN and CONTROL_INPUT_PIN are distinct program-specific receipt input
pins independently bound to actual ordered source/tool bytes, not Git HEAD
or executable digest. Retain all exact bytes, tool/product identities,
commands/settings/timings and failures. Require checker exit 0 and
trame.derivation-result/1, status checked, released ~. Independently validate
ALL role references, complete exact per-site coverage and cold/service cases,
opaque stream bounds/content, nonvacuity, caller/representation/state bridges,
and selected-generator-source/executed-tool linkage. Startup/compiler/host/OS
remain explicit trust inputs.

Controls construct four real supplied packages; compare deterministic bytes,
separate writable ownership, input retention and lifetimes. Eight strict
negatives cover stale binding, empty/missing/duplicate/mixed goals,
unsupported division and malformed problem/goals. Another 64 reproducible
pseudorandom byte-offset mutations retain stale bindings; these are stress
controls, not secret randomness or cryptographic tests. Require exit 0 and
trame.proof-generation-test/1, bindingMutations 64, packages 4, refusals 72,
status passed, released ~. Wrong diagnostic family/exit/kind/code never counts
as an expected refusal. These controls are not proof acceptance.

Owner replay must include zero/nested positive cases, full/empty/task/service
sentinels and each selected exceptional profile without inventing ISA facts.
Rejection controls: alter a saved-slot lookup key/value, an ind successor
predicate, a protection theorem's actual guard or coefficient-16 lin slack;
keep problem/goals/roots and require independent kernel rejection. CLI
negatives include malformed/extra arguments, stale inputs, unsupported late
goal (destination absent), existing sentinel paths, unsafe/missing/denied
parents, altered originals/readback and file/stdout write/flush/close failures.
No validation/control outcome is claimed by this writer.
