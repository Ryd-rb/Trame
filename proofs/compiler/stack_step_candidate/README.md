# P78 stack-step candidate construction — PARTIAL AUTHORING FREEZE

Source base: `6080ea2d874b780df47a1633ca994de011b37029`.
Only this folder is owned. This authoring revision has not been built or
independently replayed. Prior coordinator outcomes are recorded below. This is not a completed P72 family
closure, source-equivalence result, native-stack proof or release certificate.

## Remaining open constructions and batch diagnostics

The untruncated P72 formula contract has been received: 41 domain coordinates
(including the distinct callWordS/T), 27 common hypotheses and families 0..9.
The constructor targets families 0..8 (with the family 6 gap below) using the saved caller bank,
next-word resume, stale/inactive slots, two saves, ordered one-slot updates,
actual resource/zero/nonzero guards, no-unwind fault branch, outer-vs-nested
return and supplied terminal disjunction. This is construction scope, NOT a
claim that those exact generated goals have been built or independently checked.

The coordinator reported generated/replayed 0,1,2,4,5,7,8 and passing lifecycle
controls, including the expected outside-goal refusal. This revision is UNRUN.
The remaining transport-3 refusal is traced to the target-side non-target frame:
the actual local premise is not(x=dt+j), while whole-expression destination
correlation normalizes the lookup to ds+j using the existing ds=dt hypothesis.
Previously the implication branch of premise lookup returned before attempting
that legitimate normalization. It now constructs the Boolean equality between
the original and normalized negative premise, then uses typed subst with the
identity Bool predicate to derive not(x=ds+j) in the ORIGINAL context. Existing
symmetry/contradiction supplies the lookup's reversed-key disequality. No
Eq-to-order or NE-to-order assumption is used, and H/B are unchanged. This is a
construction fix requiring exact regeneration/replay, not a new pass claim.

Family 6's minimal open subterm is get(ite(cs=0,A,B),2), with both concrete
state tuples A and B carrying the same Save map at component 2. Once that map
projection is established, read(Save,d) and its bank projection are ordinary
lookup/proj work already supported. Neither cs=0 nor its negation is assumed
by this unconditional clause. The current branch constructor requires one of
those proofs, while proj requires an explicit tuple. What is missing is a
proved branch-independent selector/projection law (or independently derived
case coverage), not callee success, a bank relation, extra resource budget or
an erasure/unwind premise. No such law or case split is inserted into H.
The goal remains OPEN; this is not a claim of kernel-theory impossibility.

Refusals during construction now print the exact supplied goal ID, numeric
phase, depth, current term tag and a bounded canonical subterm prefix (768
bytes, with full byte length if truncated), arena node count and emitted-node count to
stderr before re-raising the original failure. Phase 1=derive, 2=equality,
3=reduction, 4=linear construction. The last phase may be a failed exploratory
subgoal; counters describe construction state, not trusted evidence or new
resource limits. No proof evaluation or runtime-private access is added.

Family 9 remains OPEN. Its successor readback needs to distinguish an earlier
result index from the newly written one (j<n versus j=n under 0<=j<n+1), then
propagate frame/alias and paired-slot properties. The current constructor has
no construction of that integer partition from the stated premises. It never
inserts the partition, a final-bank equality, a completed invariant, or a fresh
Boolean split as a root assumption. This is an unresolved construction gap,
not a proof of mathematical or resource impossibility. The Nat fallback and
conditional per-index recurrence instantiation are implemented, but are not a
replacement for the full selected ordered-history root. N=0 is not filtered out.
The actual alias conjunct also needs exact reads for BOTH free indices j and x.
The selected induction predicate's direct readback clause concerns j; in a mixed
new/earlier alias case its IH alone does not furnish the earlier x readback.
A per-side readback lemma generalized over an Int index, proved from the
initial bank and per-step recurrence in a context independent of that index,
would address that strengthening requirement. Such a lemma must be DERIVED,
not installed as an extra quantified assumption. In addition, applying lookup
at the successor still needs the actual earlier/new-index partition and key
separation evidence. The supplied outside-prefix OR already permits orE; it
does not supply the missing partition for a valid result index. The extent
clauses can use the existing destination equality and toZ(N)=k gate; they are
not the reason to assume final banks equal. No feasibility or impossibility
claim follows from the present search result or arena counts.

A shard containing any unconstructed root refuses as a whole; no subset or
weaker goal is reported checked. Exact generated artifacts and final replay
remain the supervisor's independent gate.

## Implemented reusable construction

`candidate.trame` implements actual installed-rule candidate construction for:

* nested conjunction/implication and universal introduction;
* derived integer/zero guards, supplied-implication elimination, and cases
  ONLY on an actual supplied OR premise (including terminal guards);
* contradiction/absurd discharge of empty base-index ranges, not an
  inconsistent root context or an unreachable-edge exemption;
* bounded Int linear-certificate construction using the read-only native-fuel
  factory (up to 32 collected orders and three-premise trials), without an
  arithmetic evaluator or a new proof checker;
* whole-expression source/target variable-pair substitution using the
  read-only memory-step factory, without equating unrelated caller/callee banks;
* exact contextual equalities, symmetry, ordered constructor congruence;
* deep computed save/read/tuple projection (no restored-equal assumption);
* lookup hits and frames under actual same-key or unequal-key evidence;
* deriving key inequality from either actual strict Int ordering, by locally
  assuming equality, typed substitution, linear contradiction and impI;
* supplied universal equalities instantiated at matching typed domain locals;
* Nat induction fallback on the EXACT supplied universal predicate when direct
  universal introduction is unsupported: P(0), lifted H plus P(k), P(succ(k)).
  No extra quantified hypothesis or final-bank invariant is added to a root.
  This covers the construction pattern, not arbitrary guarded history schemas.

Reductions recurse through computed nested save/read/project expressions.
Map frames transport a caller's old equality only when that equality is in the
actual local context, for example after implication introduction. A consumed
slot remains a stale raw-map value: no clearing operation is invented. Pointer
identities, scalar bits, offsets and alias correlations remain full opaque
values. Arbitrary caller/private-callee banks are never equated by default.

Branch construction reuses only explicitly available integer/Boolean guards;
there is no order-totality axiom, arbitrary success Boolean, callee-success fact
or inferred unwinding. Unrecognized or unconstructible goals refuse the WHOLE
shard. IDs, D/H/B and ordered roots are preserved. Failed exploratory nodes are
removed by the reused root-dependency-closure serializer, not ignored by a
checker. No proof checker, evaluator or new trusted rule is implemented.

The manifest reuses the existing byte factory, selector record/construction
helpers and transfer, scalar-step, memory-step and native-fuel construction helpers
READ-ONLY, rather than copying their
large transport, substitution, case and canonicalization implementations.
No protected compiler/checker, inference oracle or independent obligation
producer is imported. Structural grammar/domain guards are construction
preconditions, not independent typechecking or acceptance authority.

## Library, CLI and output

`r_stc_package(c, problemRaw, goalsRaw)` returns owned refs of three independent
byte buffers: exact original problem, exact original goals, canonical complete
trame.derivation/1 bytes without final LF. Drop with the reused
`r_sel_package_drop`, which accepts nil. Inputs/context are borrowed. Packages
must not share a writable context concurrently. Strong recoverable-OOM cleanup
is not established by the unchanged helpers; abort after resource failure.

```text
stack_step_candidate PROBLEM GOALS NEW_DIRECTORY
stack_step_candidate_controls PROBLEM GOALS
```

The final problem goals reference must bind the received exact goal bytes;
other references are structurally retained, not authenticated against sources.
The derivation binds the original problem byte identity. No directory is created
until the entire shard has a candidate. The producer creates only a fresh output
directory and writes problem.trc/goals.trc unchanged and derivation.trc, reads
outputs back, re-reads both original inputs before receipt, and checks stdout
flush. The receipt binds all three artifacts, status candidate, released ~.
A failed write may leave unaccepted partial files in that new directory.
Use a private quiescent parent: snapshots do not defeat hostile path replacement.

The supplied controls exercise repeated packages, independent handles/buffers,
mutation/drop isolation, exact original input retention, absence of final LF,
malformed/missing/duplicate/unsupported goals, 32 deterministic randomized
byte-binding mutations, and successful reconstruction after refusals. They are
construction/lifecycle controls, not proof validation, allocator accounting or
coverage of the P72 families. A baseline unsupported shard cannot yield a passed
controls receipt. Separate process-level missing-file, existing-output, short
read/write, failed flush/close, final stdout flush and allocation-fault controls
remain required; no fault-injection result is claimed here.

Limits are inherited from selector/transfer construction: ordinary records up
to 4 MiB, 4,096 goals, domain 1,024, H 2,048, depth 64, 32,768 selector nodes,
8,192 transfer-helper nodes, bounded arenas/work, and canonical depth 128.
Exhaustion refuses instead of dropping a goal or assuming an unsupported case.
The bounded order helper additionally permits 32 collected order facts.
These are budgets, not measured feasibility limits for the forthcoming shards.

## Isolated build, program-specific INPUT_PIN and replay

Stage the exact quoted-path manifest source closure in a fresh scratch source
tree. Use this manifest as that scratch tree's bootstrap/host/tools.trc ONLY;
never replace protected worktree/installed wiring. Select startup and checker
independently. No source module receives host authority or runtime-private access.

```powershell
& $Start build stack_step_candidate $Candidate
& $Start check stack_step_candidate $Candidate $STACK_STEP_CANDIDATE_INPUT_PIN
& $Start build stack_step_candidate_controls $Controls
& $Start check stack_step_candidate_controls $Controls $STACK_STEP_CONTROLS_INPUT_PIN
& $Controls $Problem $Goals
& $Candidate $Problem $Goals $Out
& $Checker derivation "$Out/problem.trc" "$Out/goals.trc" "$Out/derivation.trc"
```

Each INPUT_PIN must come from its OWN program's build receipt and be independently
validated against the exact frozen manifest, selected source closure and startup.
No actual pin is asserted before build; neither HEAD, the source-base pin, a
product hash nor the other program's pin substitutes. Retain all receipt/product
identities, settings, exits and actual failures. Require exit 0 and exact checker
result `!1 (format trame.derivation-result/1 released ~ status checked)` for each
final candidate, not merely a candidate/controls receipt. Check every original
P72 shard and its independently authenticated site/family inventory when supplied.

Negative replay should mutate a used lookup hit/frame premise, a saved tuple
field, a nested restore level, a Nat induction successor premise, omit a root,
and alter goals against the unchanged problem. The original exact roots and
all assumptions must remain independently selected. Those controls have NOT
been run or pre-certified by this authoring task.

## Trust and open gates

P72's Frame is (function,resume,destination,count,OWN bank,block), with Value
(Nat allocation identity,Word128 bits,Word64 offset,Bool), Bank=Map Int Value,
Stack=Map Int Frame. Depth d is suspended callers; running depth is d+1, halted
d=-1. Abstract limits frame<=256, registers<=65536, transfer<=256 do not
instantiate native or actual interpreter resources. P27/P57 typed embedding,
P59 history instantiation/transition join, exact profile binding, complete CODE
and original compiler.trc/source/target/site correspondence, next-decoded-word
resume, callee behavior and status relation, effects/faults, pointer liveness,
stack/frame discipline, recursion, fuel/progress, termination and host/kernel
trust remain OPEN. Opcode3 nested return must not become whole-run halt.
None of these gates follows from metadata, a successful candidate construction,
a local Nat induction or a favorable sample. No release authority is granted.
