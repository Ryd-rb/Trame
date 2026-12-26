# Current-state PC step candidates

Untrusted ordinary Trame proof construction for source base
`6080ea2d874b780df47a1633ca994de011b37029`. Only this folder is owned.
P127 and every earlier component are unchanged. Only the public P138 schema
and twenty supplied goal records were read, never the independent producer,
checker, private subjects or other scratch outputs. No checker/evaluator,
new kernel rule or source semantics is implemented here.

## Exact input and candidate boundary

Programs in the quoted-path local `manifest.trc`:

- `pc_step_candidate PROBLEM GOALS NEW_DIRECTORY`
- `pc_step_candidate_controls PROBLEM GOALS`

Each invocation consumes one exact mandatory singleton. The twenty IDs, in
public order, are current preservation; saved-frame push; pop depth/frame;
eight reductions (stutter, terminal, internal return, call, go, IF true,
IF false, ordinary); Nat trichotomy; successor injectivity; byte decisions;
guard cover; paired terminal; and the four call/pop/fault-halt/stutter witnesses.
`package.trame` spells every exact public ID. None is omitted, replaced with
a weaker goal or assigned a hardcoded proof/verdict. A construction attempt
that cannot close its original singleton reports unresolved before creating
output. There is no partial-success aggregate or certificate for a subgoal.

The final goals Artifact binds the exact raw input goal bytes. Output copies
problem/goals byte-for-byte and binds the real raw problem digest in canonical
`derivation.trc`, with no final LF. No role, N bound, subject coverage or
source-to-model bridge is authorized by candidate ID recognition: those must
be independently regenerated and checked against the supplied statements.

## Proof construction

`store.trame` keeps six immutable AST references per 48-byte proof entry:
rule, premises, arguments, D, H, B. It avoids copying complete contexts into
intermediate node/sequent trees. Formula/context ASTs must remain immutable.
`serialization.trame` marks exact backward root closure, remaps premise
indices, and directly expands retained records into canonical bytes. It does
not evaluate a rule, check a type, infer acceptance or import a replay receipt.
No live premise is removed. Final context repetition still counts toward the
normal output budget; delayed storage is not a trusted compression rule.

The Nat library reuses P40 and P127 constructors read-only. Their actual nodes
are imported into this same dependency store. Equality decidability is proved
from trichotomy by substitution and linear contradiction; separate pop
successor equations and current-depth equality yield predecessor equality
through the constructed injectivity theorem, not cancellation by `lin`.
Word8 decisions use all 256 literal cases, exact `eval` requests and `enum`.
There is no unrestricted Bool-split construction.

`frame_proofs.trame` gives direct compositional push/pop constructions. Push
splits j versus d, proves old-slot misses and new-slot hits through real
`lookup` nodes, and excludes j>d under j<succ(d). Frame facts are transported
through the separate source/target read equalities. Pop derives js=jt, proves
js<ds, reads the old live-frame relation, transports only the target read
index, and restricts the old live prefix. No pop equality, updated stack
relation or popped-frame relation is installed as a hypothesis.

`guard_proofs.trame` builds the eight-way control cover in a small internal
context: done, opcode, depth, branch byte, status byte, with only Dec(done)
as a premise. Byte and Nat decisions are constructed in its dependency
closure. The helper is closed and instantiated at the actual current terms;
Dec(done) comes from the exact current invariant. Source/target IF arms remain
separate, and fault+halt tag 3 retains both flags.

The structural constructor handles exact hypotheses/projections, activated
implications, equality symmetry/substitution/congruence, guarded ite choices,
tuple projections and map hit/miss reads. Only established disjunctions can
be eliminated. Demand normalization selects a proved ite guard before its
arm. Syntactic literal requests become kernel `eval` nodes; the candidate
supplies no local evaluation verdict. Empty natural ranges use constructed
nonnegativity and explicit linear contradictions.

All twenty roots have construction paths. The combined current invariant,
paired-terminal and large witness paths also use this bounded structural
constructor; **no complete success or final size fit is claimed**. In
particular, the combined current-state path does not yet compose a dedicated
branch-wise preservation theorem from the push/pop factors. It can refuse
unresolved rather than pretending those factors establish the main root.
Exact integration diagnostics must determine which complete paths close.
Even a checked factor would not establish P126/P127 s4 or s5.

## Budgets and diagnostics

Unchanged bounds: 131072 construction nodes, 32768 retained nodes, 512 facts
per local context, 64 goal levels, 48 normalization levels, 128 compact
containers and 4 MiB final derivation. No proof cap is increased to admit a
shard. The persistent record store grows geometrically only within the
construction-node cap.

A preallocated eight-entry ring reports
`[stage proofNodes arenaValues proofWorkConsumed depth serializedBytes]`.
Top-level phases: 1 problem/binding, 2 singleton selection, 100+public ordinal
construction, 20 closure, 21 serialization. Structural stages 40/42/43/49 are
goal entry/equality/case split/unresolved. Serialization samples exact byte
progress and captures it before freeing a failed builder. Both M1 and core
failures print the profile. Snapshot/output allocate nothing after failure;
no host-private runtime context is read. Errors retain their original exit
statuses and print no-specific-input as `~`, never as 65536.

## Independent build/check and replay

Copy the frozen relative manifest closure into fresh private scratch, and
place this manifest at scratch `bootstrap/host/tools.trc`, never the checkout.
Use an independently trusted startup and verifier:

~~~powershell
& $Start build pc_step_candidate $Candidate
& $Start check pc_step_candidate $Candidate $CandidateInputPin
& $Start build pc_step_candidate_controls $Controls
& $Start check pc_step_candidate_controls $Controls $ControlsInputPin
& $Candidate $Problem $Goals $Out
& $Controls $Problem $Goals
& $Verify derivation "$Out/problem.trc" "$Out/goals.trc" "$Out/derivation.trc"
~~~

Use each program's own independently bound source INPUT_PIN from its frozen
build receipt. HEAD, the source-base pin, another program's INPUT_PIN and a
product hash are not substitutes. Check every exit. Repeat for all twenty
mandatory singleton pairs; successes of selected factors do not discharge
the combined theorem or any original history obligation.

Controls repeat candidate generation with independent owned output buffers,
mutate/drop sibling buffers while retaining the original, reject eight
reproducible changed-goal bindings, malformed problem and missing goals,
and rebuild a valid goals binding around an unsupported ID to exercise
actual profile refusal. They also attempt unrestricted Bool excluded middle
with no such premise and require construction to remain unresolved.
For kernel negatives, mutate a retained lin coefficient or byte eval literal
in a scratch derivation and require rejection. Append LF to scratch goals
without updating their problem binding and require binding rejection.
No build, control run, candidate run or kernel replay was performed by this
author. Static source audits are not validation evidence.

## OPEN joins and trust

The installed kernel, independently generated complete statements and frozen
source/problem identities remain the proof boundary. Exact cell/map
interpretation from all concrete rows, binder-safe local-to-history
instantiation, original P126/P127 s4/s5, initial/history induction, physical
state/stack/pointer/alias representation, actual terminal/event/payload
encoding, P59/P111 observation joins, ownership/validity, exhaustion/fault,
charge/commit and progress remain independently OPEN. The local witness
prefix is a mathematical model, not actual-site reachability or native
execution evidence. No runtime or release authority follows.

## Witness-focused follow-up

Supervisor replay reported positive kernel results for singletons 1..14.
The current-preservation attempt remained unresolved, paired terminal reached
the construction-node bound, and all four witnesses stopped at their first
legality leaf. These are integration observations, not new proof claims.

This narrow follow-up adds a kernel eval request after normalization of a
final closed goal leaf, so tuple-projected literal PCs can discharge their
actual legality formula. Guard availability never treats an arbitrary
closed formula as true: ite selection still requires a proof of its positive
or negative guard. Before final eval requests, small assumed guard facts are
normalized and any resulting false fact is transported explicitly to false,
then eliminated with absurd. Double negation of an already proved formula
is constructed by implication introduction/elimination, not a Bool rule.
The empty-natural-range contradiction also recognizes the exact toZ(succ(0))
upper bound used by the CALL witness; the existing lin rule supplies its
arithmetic interpretation. Main/terminal case composition is unchanged.
No replay or resource improvement is claimed for this follow-up until the
next independent integration check.

## False-eval and witness-size correction

The next supervisor replay retained positive results for 1..14 and stutter
witness 19. It rejected witness 17 because a closed-leaf fallback emitted
literal false as an eval conclusion under an impossible concrete terminal
guard. Witnesses 16/18 exceeded the unchanged final byte cap. These are
failures, not proof credits.

The unchecked closed-leaf fallback is removed. Literal false yields no eval
request. Closed positive Boolean facts use ordinary constructed proofs;
closed natural-order leaves construct a zero-premise lin certificate with
an exact nonnegative slack (bounded decimal coefficient construction, not
a general expression evaluator). The isolated closed successor-zero equality
uses its explicit kernel eval lemma. Other unsupported closed leaves remain
unresolved. Impossible assumed guards are normalized, transported to false
with subst, and eliminated by absurd. Large concrete or/negative guards are
not skipped merely because their dead tuple fields contain maps.

Tuple projection now happens before visiting unused tuple fields. Only the
selected component is normalized. After child reductions, closed Boolean
polarity is reduced with an equality eval request justified by the existing
literal fact construction; an eval conclusion is never literal false.
This removes retained congruence work for dead map-bearing fields while
preserving the exact projected term and actual proof dependencies. It does
not change source formulas, caps or proof rules. Final size reduction is
unmeasured until independent replay.

Controls additionally require bare false without hypotheses to stay
unresolved, require a literal impossible assumption to produce an actual
contradiction derivation, and reject any literal-false eval record in those
constructed controls. The contradictory context is a regression control
only, not a claimed nonvacuous positive theorem or coverage evidence.
The current-state and terminal paths receive no new assumed conclusion or
specialized composition in this witness-first batch.

## Direct terminal-cut pilot

Supervisor replay subsequently checked all four constructive witnesses and
18/20 roots with controls. Current preservation remains unresolved; the old
terminal search exhausted its construction-node bound. This pilot changes
only the s15 construction path; s0 and the eighteen successful paths retain
their previous methods.

Three new modules implement direct terminal composition without general
search. `terminal_logic.trame` constructs guarded-ite congruence by the two
proved decision arms, plus constructive Dec-not/Dec-and transformations and
ordinary typed constructor congruence. `terminal_observation.trame` closes
a fourteen-parameter theorem over opcodes, depths, raw Word8 tags, return
and old output tokens, restored pairs and ticks. Its eight hypotheses are
opcode/depth equality, fault/halt predicate equality, old output/restored/
tick equality, and ReturningS -> token equality. Its six conclusion clauses
are returning/terminal equality and equality of the constructed exit,
conditional output, restored pair and successor tick. No resulting equality
or undecided Bool case split is a premise. Returning decidability is derived
from the actual constructed Word8 and Nat decision theorems in the same DAG.

`terminal_proofs.trame` instantiates that helper at the actual current fields,
extracts its eight premises from the original H0/H1/H11 after activating H11
with the source guard, and derives the target terminal guard by substitution.
Each Next equation is reduced by the actual done-false and terminal-true
branch proofs. Cached field projections and constructor congruence assemble
all thirteen original s15 clauses in their exact balanced order, including
separate exit bits and both successor-clock charges. The original guard is
then discharged. Helper proofs are present in the final dependency closure;
no prior verdict or filename supplies a rule.

Stages 150..157 identify helper congruence, decision assembly, guarded output,
helper closure, actual instantiation, Next reductions, field projections and
final join respectively. All existing construction/output caps are unchanged.
There is no new runtime, history-join or source-interpretation claim. The
pilot has only been statically audited by its author; fit and validity await
independent generation, replay, controls and regressions.
