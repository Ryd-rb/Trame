# PC preservation component candidates

Untrusted Trame proof construction for source base
`6080ea2d874b780df47a1633ca994de011b37029`. This folder is the only
owned resource. No dependency on the uncommitted P151 packet is used;
earlier committed untrusted producer libraries are reused read-only.
No checker, evaluator, inference rule or cap is added.

## Exact public interface

The quoted-path local `manifest.trc` selects two standalone programs:

- `pc_components_candidate PROBLEM GOALS NEW_DIRECTORY`
- `pc_components_candidate_controls PROBLEM GOALS`

Each invocation consumes one exact independent singleton. All thirteen are
mandatory, in this order:

0. `pc-components-guard-transfer`.
1. `pc-components-invnext-0` through `pc-components-invnext-10`, in order.
12. `pc-components-invnext-compose`.

The transfer context has two Bool, four Nat and four Word8 variables. Its
four premises are done, opcode and depth equalities, and the original
active-current conditional fault/halt/IF-decision coupling. The conclusion
is the balanced conjunction of eight source-guard-to-target-guard
implications, using the original Returning/Terminal formulas. There is no
State, map, Next, arbitrary Bool decidability or outcome premise.

The eleven component contexts retain the original P138 s0 D/H without
adding any premise. Each conclusion is exactly one positive leaf of its
next invariant, in original order: source legality; mapped PC; equal depth,
done, exit, output, restored fields and tick; source done decidability;
target done decidability; and the entire quantified live-stack relation.
The last singleton is only the ordered implication chain from those eleven
exact leaves to the exact original balanced conjunction, under unchanged
D/H. It imports no separate proof. The producer refuses the unchanged
whole-parent goal rather than crediting these packets as that theorem.

The received raw goals must match the final problem Artifact. Output copies
`problem.trc` and `goals.trc` unchanged and binds the real raw problem digest
in canonical `derivation.trc`, without a final LF. IDs select supported
construction paths, not verdicts or source interpretations. Independent
regeneration and kernel replay of complete D/H/B and bindings are required.

## Direct constructions

`model.trame` retains balanced leaf paths, binder-safe stack/frame terms,
actual tuple cases and prioritized guard paths. `guard_transfer.trame`
derives Returning and Terminal equality from opcode/depth and both flag
equalities, then transfers each exact guard by substitution; the two IF
polarities remain separate. Tag 3 keeps both fault and halt flags.

`cover.trame` constructs a small parametric eight-way cover from Dec(done),
Nat equality decisions proved by induction/trichotomy, and exhaustive
Word8 decisions. A separate nine-Bool dispatch proof uses only supplied
cover/implications, not unrestricted Boolean case analysis. All helper
nodes are ordinary same-DAG derivations, specialized through allE/impE.
No external replay, filename or certificate is treated as a premise.

`components.trame` constructs each selected leaf directly, not by extracting
it from an oversized attempted whole proof. Guarded operational equations
are reduced one priority choice at a time using actual guard proofs.
`case_math.trame` handles the requested field: terminal flags and conditional
output; successor tick; mapped live return frame; CALL resume/caller/result
frame; or unchanged fields. CALL fall/resume facts apply also to opcode 33.
Internal return derives nonzero depth from nonterminal/opcode guards, then
uses separate pop laws and proved Nat successor injectivity. Push/pop reuse
the actual general map lookup/frame derivations in the same DAG. No pop
equality, successor relation or unproved saved-frame law is assumed.

The whole stack leaf keeps total maps unconstrained outside the live prefix.
Its CALL case transports the target update index through current depth
equality; its RETURN case restricts the old live relation at the derived
pop depth. The stutter case retains the entire current state, including
tick and stack. Field facts are restored to the named successors through
actual tuple projections and equality substitution, including lifting
through the stack quantifier.

## Bounds, diagnostics and controls

Existing limits remain unchanged: 131072 construction nodes, 32768 retained
nodes, 4 MiB canonical derivation and the existing compact/work limits.
The inherited serializer marks the exact root transitive closure and remaps
all retained references; no live premise is removed. Oversized or unresolved
construction fails before creating the output directory. Failed I/O after
publication starts can leave a partial directory and is not a candidate.

Failure diagnostics use a preallocated eight-entry ring:
`[stage proofNodes arenaValues proofWorkConsumed depth serializedBytes]`.
Top phases are 1 binding, 2 selection, 100+rank construction, 20 closure,
21 canonical serialization; 110 prepares helpers, 200+kind constructs a
case, 230+kind reduces its priority path, 250 joins the cases. Reports include
rank, constructed/retained counts, premise wires, arena values and partial
serialized bytes where known; unavailable counts are `~`. These are
construction measurements, not proof acceptance. No host-private context
is read. M1 diagnostics preserve their own status/exit fields and print
unassigned input 65536 as `~`.

Controls repeat candidate generation with independent owned buffers,
mutate/drop sibling buffers while retaining the original, reject eight
reproducible changed-goal bindings, malformed problem and missing goals,
and rebuild valid bindings around unsupported formula/ID and whole-parent
goals. They retain regression controls against unrestricted Bool excluded
middle and bare-false eval, while requiring an actual contradiction path
for an impossible literal guard. These are producer controls, not a checker.

## Cache-range follow-up

Supervisor -01 replay reported the scalar transfer and implication-composition
singletons checked. All eleven leaf constructions stopped after helper
preparation with `transport.range`, before case construction. Static diagnosis
identified a shared cache defect: the unset u64 sentinel was decoded through
`r_p_index`, whose normal unsigned field bound is 4294967295, before testing
for a cache miss. That bound and every wire/reference bound remain unchanged.

The leaf cache now uses explicit null entries; only a populated unsigned
reference reaches `r_p_index`, with an additional construction-range check.
These mutable scratch entries are never embedded in proof D/H/B or serialized.
The regression control exercises misses and stable hits for all eleven
ordered balanced leaves, and a valid reference-zero hit without new nodes.
No execution or replay of this correction has been performed by this author.

## Size-attribution pilot

Supervisor -02 reported exact kernel checks for singletons 0,1,9,10,12 and
successful lifecycle. The other eight reached the unchanged 4 MiB writer
bound, so their proof validity and complete size remain unverified. Their
retained counts of 1533..1938 alone do not measure total wire or establish
an unavoidable lower bound.

This -03 pilot is diagnostic-only: proof construction, supplied statements,
all thirteen bodies, rules and grants are unchanged. `accounting.trame`
counts the complete retained document after the existing closure/remapping,
even when the normal writer stopped at its grant. It reuses the established
canonical formatter on one field at a time in a bounded 64 KiB scratch
buffer; the complete oversized wire is never materialized. Exact remapped
premise/root decimal widths, node separators and the real problem/digest
envelope are included. Accounting failure is labelled incomplete and cannot
be mistaken for a complete measurement or replace the original failure.

The profile adds complete/incomplete status, total/envelope bytes, counted
nodes, active node/field, bounded scratch usage and maximum node size/index.
Vectors are `[nodes,total,rule,premises,arguments,D,H,B,syntax]`. Rule and
construction-phase rows sum the identical retained records. Phase attribution
uses a fixed node-cap-sized byte table, never extra proof nodes or ASTs:
110 helpers; 120 guard transfer preparation; 125 cover preparation;
200+kind guard preparation; 210+kind field mathematics; 230+kind prioritized
reduction; 240+kind field restoration; 250 dispatch. Each stage accounts for
nodes constructed since its preceding boundary. The eight-entry live ring
and previous failure statuses remain intact. Controls require complete
accounting to agree with the actual completed candidate byte length.

No new size fit or tactical improvement is claimed in this pilot. The next
optimization should target measured retained H/B repetition and its specific
rules/phases, not merely construction-node count. No execution of the new
accounting path has been performed by this author.

## Thin-context construction follow-up

Supervisor -03 measured the remaining eight candidates at 5.31..6.94 MB;
the worst retained H contribution was 5.07 MB. These measurements justify
changing context construction, not a proof-size lower bound or new goals.
The -04 paths are implemented, but no new fit or replay claim is made here.

The five passing routes (transfer, legality, both done decisions, composition)
keep their existing construction paths. The other eight use `thin_proofs.trame`:

1. Each side independently proves all eight guarded relevant-field laws under
   only its own original operational equation. Guard projections, literal
   opcode exclusions, priority reductions and field projections occur there,
   not repeatedly under all twelve original hypotheses. The resulting
   conjunction is closed and applied to the real original equation.
2. Each case constructs a compact packet of only needed current invariant
   leaves, original cell/data/pop premises, guards and derived field laws.
   There are no added root premises. Ordinary conjunction rules derive the
   packet in the original context. Each packet fact retains its actual formula;
   no undefined selector, omitted guard, placeholder proposition or assumed
   frame theorem stands for a needed fact.
3. Field, terminal and saved-frame mathematics runs under that one explicit
   packet assumption. The old push/pop and Nat helpers are replayed in the
   same DAG, with only ordinary specialization and one-hypothesis weakening.
   The whole quantified stack relation remains one exact root conclusion.
4. The packet assumption is discharged by impI. Weak/impE restore the original
   case context, and impI closes the actual source guard before the unchanged
   cover/dispatch construction. Final D/H/B are still compared to the supplied
   singleton, and the unchanged serializer retains the full root dependency DAG.

`thin_views.trame` is producer bookkeeping, not a rule: the optional third
context-descriptor entry maps logical fact slots to actual conjunction paths.
Only D and the single literal packet H enter each proof sequent. Missing slots
are explicit null and refuse construction. Current-leaf caches are separate
per packet; no proof from a different H is reused. Controls exercise ordered
packet projection, slot zero and missing-fact refusal in addition to the prior
cache, binding, ownership and no-unrestricted-Bool regressions.

Additional accounting phases: 130/131 independent operational field-law
preparation; 140+kind actual packet preparation; 150+kind thin mathematics;
160+kind bridge back into the original H. Repeated prioritized reductions
still appear under 230+kind. Counts and field/rule/phase byte attribution are
preserved. No author-side build, execution or replay was performed.

## Done-field profile pilot

The -05 change is limited to the exact done-equality leaf (singleton 4,
`pc-components-invnext-3`). Every other construction route remains in place.
It derives, rather than assumes:

~~~text
get(Next(s,c,b,r,q,j),3) =
  ite(get(s,3), get(s,3), ite(Terminal(s,c,r), +, -))
~~~

Both actual supplied Next expressions are simultaneously and capture-freely
parameterized by their six corresponding inputs; unexpected free inputs or
a structural disagreement refuse this profile route. The entire typed Next
syntax remains in the proof, including every ordinary/GO/IF/CALL/RETURN tuple.
The constructor projects each actual tuple's done field, then composes proved
conditional-projection and equal-arm-collapse lemmas. Each ite requires an
exact constructed decision: current done has the original Dec premise; opcode
and depth comparisons use Nat induction/trichotomy; terminal profiles use the
exhaustive Word8 decisions and guarded connective proofs. There is no arbitrary
Bool split or inference from a proposition P to equality P=+.

One universal six-argument profile derivation is replayed in the same DAG and
specialized independently for both sides. Its done-Dec premise is discharged
from each original current invariant. A small paired-profile theorem uses
source done decidability, current done equality, and a conditional terminal
equality. That terminal equality is derived only under not source.done from
original opcode/depth equality and the fault/halt components activated from
H11. Stutter keeps the old done value, not an asserted true constant. Original
H11, other original hypotheses, root D/H/B and all mandatory goals are unchanged;
this projection proves nothing about the unused fields or the whole parent.

Accounting phases 170/171 prepare the profile/decisions, 172 reduces the typed
field tree, 173 specializes both sides, 174 constructs conditional flag coupling,
and 175 combines the profiles. Controls additionally require explicit refusal
of a missing Bool decision and an extra free input. No author-side execution,
size fit or kernel acceptance of this pilot is claimed; measure singleton 4
first, then regress all thirteen exact pairs and lifecycle.

## Exit/output/tick profile batch

Supervisor -05 reported singleton 4 checked at 1,156,550 bytes. The -06 batch
leaves that done route unchanged and adds the closest three exact leaves:
exit (5), output (6) and tick (8). No new fit or replay claim is made here.
With D=current done, T=Terminal and R=Returning, their derived profiles are:

~~~text
tick   = ite(D, oldTick, succ(oldTick))
exit   = ite(D, oldExit, ite(T, (Fault,Halt or R,R), (-,-,-)))
output = ite(D, oldOutput, ite(T, ite(R,q,oldOutput), oldOutput))
~~~

`field_terms.trame` supplies typed conditional projection, equal-arm collapse
and guarded outer-ite congruence for the actual Nat/exit-tuple result sorts.
The six-input abstraction, exact domain-decision bank and lookup refusal are
reused from the checked done constructor. Every profile is derived from the
entire actual Next tree; no profile is a root premise or trusted definition.

Tick needs only current done/tick equalities after projection. Exit retains
both fault/halt flags, Returning and old stutter flags. Output uses the existing
Nat conditional-value helper, independently proved Returning decidability,
original Returning-guarded token equality and old output equality; token
agreement is never assumed unconditionally. Active flag/value coupling is
derived only under not source.done by activating the unchanged original H11.
Original H, including branch and output coupling, remains byte-for-byte intact.

All thirteen goals and prior controls remain mandatory. Accounting phases
180/181 prepare these profiles and decisions, 182 projects the actual tree,
183 specializes both sides, 184 derives active coupling and 185 joins it.
Mapped PC, depth, restored fields and the whole live-stack relation retain
their previous complete construction paths; no difficult route is replaced
by an omitted or weaker statement. They need a separate control/continuation
plan rather than silently extending this shared-field argument. No author-side
build, control run or replay was performed. Regress all thirteen and lifecycle.

## Guarded-pop depth/restored batch

The -07 batch changes only the depth (3) and restored-pair (7) routes. They
remain separate problem/goal invocations and separate complete DAG replays.
The nine previously passing routes and the existing PC/stack paths are not
changed. No new size fit or kernel result is claimed by this author.

The exact derived depth profile is:

~~~text
ite(done, depth, ite(Terminal, depth,
  ite(op=3, popDepth, ite(op=33, succ(depth), depth))))
~~~

The restored profile is:

~~~text
ite(done, oldRestored, ite(Terminal, oldRestored,
  ite(op=3, (stack[popDepth].caller,stack[popDepth].destination),oldRestored)))
~~~

Both come from typed projections through the actual complete Next tree,
using the existing Nat/Word decision bank and conditional field lemmas.
CALL/GO/IF/ordinary arms are collapsed only where the actual selected field
is equal. No collapsed profile, pop equality or updated invariant is assumed.

`pop_profiles.trame` replays the profile, unconditional domain decisions,
Nat successor injectivity and the constructive nonzero-depth helper in this
same DAG. `pop_profile_proofs.trame` activates the original H9 and H10
independently under not source.done, not source.Terminal and source RET.
Target guards follow from current done/depth/opcode and derived terminal
equalities. Nonzero depth is proved from nonterminal RET. The two successor
equations and current depth equality then yield pop-depth equality through
the actual injectivity derivation, never cancellation by lin or imported
replay evidence. CALL's depth increment is matched by congruence.

For restored values, source popDepth < current depth follows by exact
successor arithmetic and substitution. The old quantified live-stack
relation is opened at that index. Its caller/destination clauses produce
pair equality, and derived pop-depth equality transports the target read
index. No full map equality, post-stack relation or physical read permission
is assumed; deeper unused cells remain unconstrained.

The RET/other conditional, Terminal conditional and done conditional are
closed separately with explicit proved decisions. Ordinary implication
introduction/elimination restores the unchanged original D/H at each cut.
The common pop constructor is source reuse only: neither root imports the
other root's derivation or verdict. All thirteen roots, original contexts,
refusal/ownership controls, bounds and accounting remain mandatory.

Phases 190/191 prepare profiles/decisions, 182 performs the shared typed
projection reduction, 192 specializes both sides, 193 handles the internal
RET alternative, 194 activates both pop laws and injectivity, 195 joins the
Terminal cases and 196 joins done/stutter. No author-side execution occurred.
In a scratch new candidate, changing the target-pop hypothesis selection
from [10] to [9] while leaving its sequent unchanged must reject on replay.
For restored, changing the zero slack on the popDepth < succ(popDepth) lin
node to one must also reject. Keep positive artifacts unchanged and regress
all thirteen exact pairs plus lifecycle. Original parent/history/physical
interpretation gates remain OPEN.

## Mapped-PC pilot

The -08 change is limited to singleton 2 (`pc-components-invnext-1`). The eleven
passing construction routes and the existing stack route remain unchanged.
No author-side execution, size fit or kernel result is claimed for this pilot.

The full PC field profile is derived from the actual Next syntax. RET, CALL,
GO, IF true, IF false, ordinary fallthrough, terminal retention and done/stutter
remain separate. No equal-label IF exemption or changed branch polarity exists.

`pc_profiles.trame` proves a mapped-selection theorem using an explicit source
decision, source/target condition equality and two conditional branch mappings.
It selects each source/target arm by the installed branch rule and transports
the source-key equality through read by ordinary congruence. Map distributivity
is not an axiom or premise. The six-input Next abstraction and all Nat/Word
proof constructors are replayed in the same dependency DAG.

`pc_flat_flow.trame` proves operational-flow mapping under a small flat context
of Nat choices and two Bool predicates, without whole State or Next hypotheses.
Its opcode decisions are derived from Nat induction; its branch predicate has
an explicit Dec premise, discharged by the original source Word8 domain proof.
Both original IF edge mappings and the exact guarded IF predicate agreement
are consumed independently. Ordinary fallthrough derives the original Other
predicate from the accumulated RET/GO/IF negative arms; CALL priority is retained.

`pc_profile_proofs.trame` derives every actual premise before applying this cut.
The original edge clauses yield conditional mappings by implication elimination
and conjunction projections. RET replays both pop laws and Nat injectivity,
proves the live source index bound, opens the old live-stack relation and selects
its resume-mapping clause. Pop equality transports the target read to its own
pop index. No next-PC alignment, pop equality, full map equality, saved-frame
mapping or previous replay verdict is assumed.

Terminal mapping is derived only after activating original H11 under not
source.done, preserving both fault/halt profiles. Stutter uses only the current
PC mapping. Final source/target profile equalities are transported back to the
named successors, and the exact original mapped-PC D/H/B is compared unchanged.
No private-source, history, physical-PC or native control interpretation follows.

Additional phases: 197 constructs the actual PC profile; 198 constructs the flat
flow cut; 199/194 construct RET resume mapping and both-pop unification;
201 applies the complete flow cut; 202 joins terminal retention; 203 specializes
both profile sides; 204 joins done/stutter. Existing exact byte accounting and
all limits remain unchanged.

The producer explicitly refuses missing or reversed guarded IF agreement.
Controls rebuild valid problem/goals bindings around both mutants and require
an unsupported-profile refusal, not a stale-binding failure. The original
flags and return-token clauses remain present in those negative inputs. The
condition controls are skipped only for the separate scalar-transfer context,
which is not an operational State sequent. Existing binding, ownership,
missing-decision and no-unrestricted-Bool controls remain mandatory. In a scratch
PC derivation, swapping an IF true/false mapping premise while retaining its
claimed sequent must reject. Regress all thirteen exact pairs and lifecycle.
The stack root and original whole parent remain OPEN pending their own replay.

## Isolated stack pilot

The -09 pilot is enabled only for singleton 11 when its supplied conclusion
exactly matches the original source-depth-bounded StackRel over both named
successor maps. Other forms keep the old fallback. The twelve passing routes
are not changed. No preflight, profiling result or author-side static audit
counts as acceptance; fit and validity require the owner's exact replay.

`stack_support.trame` proves a closed selector lemma for two independent map
choices and the corresponding source-depth choice. It requires an explicit
source decision, guard equality and both conditional branch relations. Each
case uses actual branch equalities, then capture-avoiding substitution through
the entire quantified StackRel. No map extensionality, Boolean split axiom or
postrelation is assumed. A separate generic prefix-restriction proof opens the
old relation at an arbitrary Nat index and derives its old bound by lin.

A shared profile construction projects stack and depth from the actual full
Next trees. It preserves done, terminal, RET and CALL priorities; GO/IF/ordinary
are collapsed only after proving their selected fields agree. Both source and
target profiles are instantiated independently. `stack_pilot.trame` discharges
all branch relations from the original hypotheses:

- Done/terminal retain the original maps and live bound.
- RET replays both pop laws and genuine Nat successor injectivity. It restricts
  the old prefix at the actual target pop depth, then transports that bound to
  the derived-equal source pop depth. No checked depth/root verdict is imported.
- CALL derives the saved resume legality/mapping from original H2 (which also
  applies to CALL), and caller/destination agreement from H6. The existing
  constructor replays both put-hit/miss cases and successor-bound proof. Current
  depth equality transports the independently formed target put index.
- The remaining non-CALL case retains the old live relation. Deeper unused map
  cells stay unconstrained.

The branch relations are discharged by implication introduction before each
selector application. Final source-map, target-map and source-depth equalities
rebind the relation to the unchanged original quantified D/H/B. The old s11
construction remains available as fallback; removing only the guarded pilot
block in components.trame restores its prior dispatch. No grant is increased,
no theorem weakened and no partial certificate is published on exhaustion.

Attribution separates support and joins: 205/182 joint profiles; 215 selector
support; 216 prefix-restriction support; 217 push support; 207 operational
specialization; 209/194 RET support; 214 CALL support; 210..213 branch preparation;
220..223 relational joins; 208 final three-field rebinding. The existing exact
rule/D/H/B/phase counters include every retained ancestor and factor. This is
an isolated measurement pilot, not an assurance of a sub-4-MiB result.

The binding-valid condition controls additionally construct a target-depth-
bounded StackRel variant with unchanged D/H and the actual stack goal ID. It
must receive unsupported-profile refusal, not stale-binding rejection; this
does not claim that alternative theorem is false. Existing IF correlation,
ownership and decision refusals remain intact. Kernel negatives on scratch
candidates: replace target-pop hypothesis selection [10] by [9], or change
prefix restriction's zero lin slack to one; preserve the claimed sequents and
require rejection. Regress all thirteen exact pairs plus lifecycle. All original
whole-parent, history, physical-state and release gates remain OPEN.

## Saved-frame thin-context follow-up

Supervisor -09 measured s11 at 4,267,607 bytes, 73,303 over the unchanged grant.
CALL support alone occupied 746,721 bytes. The -10 change is stack-only:
`r_cmc_st_saved_compact` derives the same four real saved-frame inputs from
original H2/H6, then performs tuple projections and relational substitutions
under just those four facts. All four are discharged by impI and supplied
again from the actual original CALL context by ordinary weak/impE. The target
resume-map equality is reversed inside the thin proof rather than under all
original hypotheses. The already-established non-RET prefix guard is reused
with an exact-form assertion; GO/IF exclusions are still genuinely derived.

The push lookup/bound proof, saved resume legality/mapping, caller/destination
facts, target put-index transport, both pop laws, relational joins and final
rebinding are retained. The other twelve routes, fallback, input statements,
controls and all limits are unchanged. Extra phases 218 and 219 isolate thin
saved-frame construction and its application back to the full CALL context;
214 again isolates the underlying push. Estimated savings exceed 80 KB, but
this is not a measurement or acceptance claim. No author-side execution was
performed. Replay all thirteen and lifecycle. In a scratch s11 candidate,
changing the original CALL caller/destination clause selection while retaining
its claimed sequent must reject; preserve the positive artifact.

## Independent replay

In an isolated integration subject, place this manifest at scratch
`bootstrap/host/tools.trc`, not in the protected checkout. With independently
trusted startup and verifier binaries:

~~~powershell
& $Start build pc_components_candidate $Candidate
& $Start check pc_components_candidate $Candidate $CandidateInputPin
& $Start build pc_components_candidate_controls $Controls
& $Start check pc_components_candidate_controls $Controls $ControlsInputPin
& $Candidate $Problem $Goals $Out
& $Controls $Problem $Goals
& $Verify derivation "$Out/problem.trc" "$Out/goals.trc" "$Out/derivation.trc"
~~~

Use each program's own independently bound INPUT_PIN from its frozen build
receipt, never HEAD, the source-base pin, another program's INPUT_PIN or a
product hash. Check every exit. Repeat for all thirteen singleton pairs,
including the whole quantified stack leaf and the composition singleton.
For kernel negatives, mutate a retained lin coefficient or enum eval literal
in a scratch candidate and require rejection. Append LF to scratch goals
without updating the problem and require binding rejection. Keep the
positive artifacts unchanged. Verify exact final artifacts independently.

No build, execution, control run or kernel replay was performed by this
author. Static source audits are not validation evidence, and no fit or
acceptance is claimed before integration.

## OPEN boundary

The original P138 s0 remains OPEN until its own exact full DAG replays.
Thirteen separate candidates, even if checked, are not that replay and
supply no cross-file import authority. Local-to-history composition, P126
s4/s5, finite-table/actual-PC interpretation, source/CODE application,
physical state/stack/pointer/alias representation, actual branch/status/
payload encoding, event observation, ownership/validity, exhaustion/fault,
charge/commit and progress remain independently OPEN. This component grants
no runtime, release or whole-compiler correctness authority.
