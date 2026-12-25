# Untrusted native CALL abort-prefix candidate

Standalone Trame !s2 library and two CLIs, compiler source base
6080ea2d874b780df47a1633ca994de011b37029. Only this folder is owned.
Prior P90/P74/P63/P45/P55/P34/P20 construction modules are read-only imports.
No independent obligation generator/checker implementation, evaluator or ISA
interpreter is imported or inspected. No builds/tests or proof replay run here.

## Exact-byte interface

```text
native_abort_candidate PROBLEM GOALS NEW_DIRECTORY
native_abort_candidate_controls PROBLEM GOALS
r_nac_package(c, problemRaw, goalsRaw)
    -> owned refs[exactProblemCopy, exactGoalsCopy, canonicalDerivation]
r_nac_package_drop(package)
```

Inputs are borrowed, nonnil immutable buffers. Returned package/buffers own
separate writable storage; drop once, nil-drop allowed. The final problem
Artifact must bind EXACT received goals bytes/count/SHA-256 under goals.
Preceding role order and complete problem bytes are retained, subject to
existing circular-role refusal. The derivation binds that complete received
problem. Original problem/goals bytes and spelling are copied UNCHANGED;
new derivation is canonical compact WITHOUT final LF. IDs, D, ordered H, B
and root order stay exact. No ID or expected root count selects a verdict.

Missing/empty/duplicate/unsupported goals stop the ENTIRE received pair before
directory creation. No filtered catalogue, replacement goals, weaker premises,
automatic resharding or partial proof. Independently validate the complete
catalogue and all role bytes: these two-input tools cannot detect a newly
authored well-bound omission, nor validate referenced external source files.

Fresh output only. CLI reads outputs back and rereads original inputs before
candidate receipt. Require exit 0 AND trame.proof-generation/1, status
candidate, released ~ and stdout flush. Quiescent private parents are required;
snapshots do not protect against privileged path replacement. Failed I/O may
leave unaccepted partial outputs. Core invalid/I/O exit 2, unsupported 3;
tagged M1 exits retain original 4/5. Diagnostics check stderr flush. Dispose
process and outputs after resource failure; no strong recoverable-resource
exception guarantee is claimed.

## Construction and current gate

P106's exact public seven-root schema has been received: exhausted, early-zero,
early-staged, late, frontier-zero, frontier-staged and distinguishable-late,
all native-abort. prefixed. Roots 0..5 retain the complete 23-slot D, their
ordered guard/binding/recurrence hypotheses and exact balanced B; root 6
retains its arbitrary M/R and independently selected concrete site witness.
This package does not manufacture those formulas, bindings or witness values.
The original full array and every mandatory singleton must all be retained.
All seven permitted exact public singleton records and the full goals array
have now been inspected read-only. Independent replay is still pending.

New code adds syntax admission for elementary Tuple sorts, tuple construction
and static get projections alongside the existing map/scalar vocabulary.
It is a bounded syntax strategy, NOT an independent type checker: every final
node still requires the separate kernel's full typing and inference checks.
Products must be nonempty; projection bounds are checked when the actual
constructor is visible. Unsupported operators/quantifier sorts fail closed.

Normalization produces explicit equalities, never rewrites submitted goals:
* Proj proves get(tuple(...),i) equals its exact selected component.
* Subst transports child equalities into the surrounding expression, lifting
  old variables under the fresh replacement binder. Static get indices are
  not treated as expression children. Quantifier bodies are not normalized
  without opening their binders.
* Tuple equality is constructed component by component through subst and
  reflexivity, preserving order and all fields. No tuple extensionality rule
  or observation-authority axiom is added.
* Variables stay symbolic during normalization. In particular P is not replaced
  by read(R,12), nor N by succ(succ(A)); preserving the exact history endpoint
  and guarded key spelling allows P90 to use the supplied recurrence/frame
  profile. Existing equality constructors discharge actual input correlations.
* Actual read-after-put hits/frames are reduced with the existing lookup
  constructors and supplied key guards. Multi-put banks are never assumed
  unchanged. The distinguishability NE reduces its two actual R12 hits to
  different closed Int values, then transports the proved NE back by subst.
* Ite uses an ACTUAL positive/negative premise or P63's supported closed-byte
  guard reduction. No arbitrary Bool split or unproved condition outcome.

And/imp introduction and Int universal introduction preserve exact contexts.
Non-product map/history leaves delegate to P90's existing arithmetic,
lookup, prefix induction and frame constructors. Scalar arithmetic EQ must
expand as paired LE where no actual equality rule is supplied; this author
never changes the received formulas. Nat universal map/frame facts delegate
to the existing induction implementation. Nat predicates requiring the NEW
product normalizer inside induction are not yet a supported strategy and
must remain unresolved unless separately implemented after exact disclosure.

Staging must use its actual finite one-put recurrence and exact guarded frame
premises. No Hist[N]=M, saved-slot readback, successful operand transfer or
private-state stutter is assumed. The adapter does not invent a relation
between Values and actual loaded limbs. Late failure may retain two saves,
pointer advances and all staging; those fields must NOT disappear from the
full-state theorem merely because a separate mathematical projection drops
them. A proved projection equality does not authorize observations or masking.

The received State=tuple(Private,Public) and all concrete constructors use only
the existing elementary vocabulary. Private retains Mem/Reg/Payload/PC/Cond/
phase; Public retains fault/L/events/tick/fuel. Projection reduction selects
the requested field instead of normalizing the unused opposite state half.
The positive frame theorem uses P90 Nat induction through Hist's EXACT one-put
recurrence, with the supplied all-Nat temporary-key exclusion; save-key
exclusions are discharged separately by lookup. No new mixed product/Nat
induction is required by these exact roots. Mode 4 R11 uses uint(Continuation),
not Capacity; mode 5 retains Qstage before REP, not a simultaneous copy result.
All seven actual selected roots have intended source-only construction paths.
The inspected witness uses closed extent 96 and continuation payload 21720;
these are data from the selected root, NEVER selectors or constants in the
constructor. Actual fit/replay remain pending; there is no claim of validated
compatibility or execution. No new static blocker was identified for either
the full array or any mandatory singleton.

## Bounds and trust

Existing limits unchanged: <=4 MiB each problem/goals/derivation; 1..4096
roots; <=1024 D entries, <=2048 H entries; depth <64; <=32768 construction
nodes/cache entries; 8,000,000 compact arena nodes; separate 20,000,000 work
budgets. P90's <=10 expanded orders, <=32 linear premises, <=16 protected
queries and <=16 derived protection lemmas remain unchanged. No cap bypass.
Final closure prunes construction scratch nodes and renumbers references.
References to larger evidence remain opaque exact Artifact references; actual
bounded-stream bytes/digests/coverage need independent binding, not parsing
as an oversized ordinary record. Fit/time/memory are unmeasured here.

All actual CALL discovery, cold/service/task/sentinel coverage, PE/map/TCODE
binding, source/executed-generator linkage, physical effects and partial
staging faults, payload/address representations, handler continuation, hooks,
caller history, ISA truth and observation admissibility remain OPEN gates.
No all-state-stutter, failure masking, execution, coverage or release claim.

## Supervisor replay and controls

Preserve exact manifest-relative source paths in isolated scratch. Copy this
quoted-path manifest ONLY to scratch bootstrap/host/tools.trc; never modify
protected host wiring. Select a separately trusted startup:

```text
START build native_abort_candidate NEW_EXECUTABLE
START check native_abort_candidate NEW_EXECUTABLE INPUT_PIN
START build native_abort_candidate_controls NEW_CONTROLS
START check native_abort_candidate_controls NEW_CONTROLS CONTROL_INPUT_PIN
NEW_CONTROLS PROBLEM GOALS
NEW_EXECUTABLE PROBLEM GOALS NEW_DIRECTORY
recovery-verify derivation NEW_DIRECTORY/problem.trc NEW_DIRECTORY/goals.trc NEW_DIRECTORY/derivation.trc
```

INPUT_PIN and CONTROL_INPUT_PIN are distinct PROGRAM-SPECIFIC receipt input
pins independently bound to actual ordered source/tool bytes, not Git HEAD
or executable digest. Retain all exact bytes, product/source identities,
commands/settings/timings and failures. Require checker exit 0 AND complete
trame.derivation-result/1, status checked, released ~. Independently validate
complete selected roots, every role byte, nonvacuity, source/executed-tool
provenance and all remaining gates. Startup/compiler/host/OS are trust inputs.

Controls construct four supplied packages, compare deterministic bytes and
separate writable ownership/lifetimes, retain exact originals, test nil-drop.
Eight strict negatives cover stale binding, missing/empty/duplicate/mixed
roots, unsupported division and malformed inputs; 64 reproducible pseudo-
random byte mutations keep stale bindings. These are stress controls, not
secret randomness or cryptographic tests. Require exit 0 AND complete
trame.proof-generation-test/1, bindingMutations 64, packages 4, refusals 72,
status passed, released ~. Wrong failure family/code/tag/exit never counts.
Expected proof refusals may emit extra stderr goal ID/ordinal/prepare-prove
context; inherited linear refusals also report an exact canonical leaf.

Owner replay should include every exact root, zero/positive arity, changed
late private state, preservation of staged memory, absence of charge/event,
source-word/fault stub fields, all full-state and projected observations, and
an actual distinguishability witness. Kernel negatives: mutate a projection
index, change a tuple field/premise, corrupt an induction successor or strict
lin slack, retaining exact problem/goals/roots; require separate rejection.
CLI negatives: malformed/extra arguments, stale inputs, unsupported late
root (no destination), existing sentinel paths, missing/denied/unsafe parents,
changed original/output bytes and write/flush/close failures. No validation
outcome is claimed by this writer.
