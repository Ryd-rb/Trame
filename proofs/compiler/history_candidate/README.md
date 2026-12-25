# Expanded history candidate — replay pending

Untrusted Trame !s2 proof constructor for the frozen P59 history family,
source base `6080ea2d874b780df47a1633ca994de011b37029`.
No checker, evaluator, inference oracle or independent obligation generator
is imported. Earlier candidate directories are reused read-only. This writer
ran no builds, tests, proof generation or verifier replay. Nothing here is
approval or evidence that any root is closed.


## P69-02 evidence and lean revision

Supervisor-reported evidence for the PREVIOUS bytes: both programs built and
reconstructed; all four singleton component shards, lifecycle controls and
separate kernel replay passed. Both ORIGINAL expanded pairs stopped in the
producer with exit5, `compact node storage exceeds input bound`, before a
candidate. The failure is the `r_node_new` arena-node check in
`bootstrap/recovery/trame/compact.trame`, with the candidate factory's
8000000-node cap; it is NOT evidence that the final4MiB transport cap was
reached or that the expanded theorem is impossible. The prior diagnostic did
not identify which construction/final-record-copy stage exhausted the arena.
That is all the execution evidence relayed to this author.

This revision is UNEXECUTED, including the four previously checked paths;
prior receipts do not validate changed bytes. The exact statements are intact.
No peer-owned active/stutter body was edited. Changes:

- The seven-way join is now derived over13 ordinary Bool variables for
  LT, relatedness, both step equations, active guard, preservation result,
  terminal guard and six actual case payloads. Its complete small proof is
  curried and closed by13 allI nodes, lifted and specialized by13 allE nodes
  with the REAL expanded formulas. The resulting eight antecedents and result
  are compared structurally to the exact expected formulas. This is a genuine
  in-record derivation, not an opaque predicate, added assumption or proof
  import. Its case tree retains the exact original ordering and association.
- Active and stutter construction uses separate temporary arenas. Each is
  curried, its reachable nodes are copied ONCE into the main arena, premise
  indices remapped, and its temporary arena is dropped. The copied records
  are ordinary earlier nodes in the SAME final derivation, with their full
  exact contexts and no new rule. They are NOT trusted because a component
  happened to pass separately. Fresh child nodes are linked only once; no
  intrusive-list subtree is shared between mutable parents.
- Storage is NOT increased: temporary capacity is8000000 minus already-live
  main compact nodes; during import main capacity is8000000 minus live
  temporary compact nodes. After temporary destruction, main capacity returns
  to its original8000000. Thus the two live arenas jointly remain within the
  original compact-node cap. Both work budgets are transferred into and out
  of the temporary context, rather than reset. The final constructed proof
  still has at most32768 nodes, and only its root closure is serialized.
- `lean.trame` streams canonical reachable records with remapped premise/root
  indices directly into the ORIGINAL4194304-byte bounded buffer. It avoids
  constructing another full retained-DAG tree, then body record, then whole
  attachment inside the proof arena. It uses the installed canonical value
  writer for term/argument subtrees and artifact writer for the real problem
  reference; field order, separators, wrapper, depth limit and no-final-LF
  convention are unchanged. No dictionary, compressed alternative syntax,
  unexpanded sequent or cross-record reference is introduced.
- Any later refusal now prefixes the original diagnostic with the construction
  phase: active lemma, stutter lemma, abstract family join, expanded late cuts,
  expanded induction, reachability marking or bounded canonical serialization.
  The original failure class and released-null behavior are preserved.

Next required evidence: rebuild/reconstruct both program-specific closures;
rerun all four singleton shards and controls; then generate/control/replay
both original expanded pairs, retaining phase diagnostics, exact final bytes
and sizes. No successful expanded candidate is claimed here. If a phase still
exhausts storage or transport, retain the exact refusal and leave that root
OPEN; the smaller components do not substitute for it.

## Selected inputs and CLI

```text
history_candidate PROBLEM GOALS NEW_DIRECTORY
history_candidate_controls PROBLEM GOALS
```

Each invocation accepts exactly one independently selected, exactly bound
root, using one of these IDs:

1. `history-component.active-update`
2. `history-component.terminal-stutter`
3. `history-component.initial`
4. `history-component.induction`
5. `simulation-history-step`
6. `simulation-history-instantiation`

The first four require separately generated single-root problems, not a local
reinterpretation of either original problem. The original expanded input
pairs read by this writer were only
`.trame-build/proof-p59-01/Selected/history-step-{goals,problem}.trc` and
`history-instantiation-{goals,problem}.trc`. No separate independent generator
or checker implementation was inspected. The CLI does not turn its own
component extraction into selected goals. Source binding and exact statement
authority remain with the independent selector and verifier.

The generator checks the problem's exact goals-byte reference before proving.
It copies received `problem.trc` and `goals.trc` unchanged; no trimming,
newline normalization, reserialization or source-goal replacement is allowed.
The output `derivation.trc` is canonical compact `trame.derivation/1`, with
its real problem reference and no final LF. The output directory must be
fresh. All construction and serialization precede directory creation.
Unsupported structure, missing actual premises, malformed/binding failures,
construction budget exhaustion or a transport overflow produce no candidate
receipt. No selected root is skipped. Failed output IO may leave unaccepted
partial files in the newly created directory.

## Exact component contract

Let D/H/B be the original independently generated history-step sequent.
D/H have lengths17/11. Event sort is `Tuple Nat Nat Int Bool Bool Nat`.
Write B as `all Nat (LT -> (Inv -> (Next and Match)))`; zero-based positions:
`LT=B[2][1]`, `Inv=B[2][2][1]`, `Next=B[2][2][2][1]`,
`Match=B[2][2][2][2]`. Under D+n:

- S and T are the full opened consequents of original H[1] and H[2].
- Dich is the full opened consequent of H[4], including both supplied
  terminal/not-terminal disjunctions.
- Rnext is `Next[1][1][1]`.
- DoneS=`read(v5,v0)`; DoneT=`read(v4,v0)`.

The separately selected component sequents are:

| ID suffix | D | H | B |
| --- | --- | --- | --- |
| active-update | D+n | Inv,S,T,(not DoneS and not DoneT),(Rnext and Match),Dich | Next and Match |
| terminal-stutter | D+n | Inv,S,T,(DoneS and DoneT) | Next and Match |
| initial | D | original H[0] only | Inv opened at n=0 |
| induction | D | original H[0] only | original Step -> original Instantiation |

`not P` is the actual kernel term `imp P -`, not a new operator.
`components.trame` retains these exact extractions and its existing helper ABI.
`active.trame` and `stutter.trame` are separately owned constructor modules;
this writer does not edit either. Their callable interfaces are respectively
`r_ha_prove q domains hypotheses conclusion` and
`r_ht_prove q domains hypotheses conclusion`, returning same-D/H proof nodes.

`initial.trame` builds the invariant from actual H[0] conjuncts, the two
zero paid-clock equations and both false-done equations. Conditional
first-terminal clauses are introduced and discharged from those false-done
equations; no false premise is added to the selected root.

`induction.trame` directly substitutes the expanded invariant into installed
Nat induction. Its temporary context is [H[0],exact Step], with Step finally
discharged by impI. It constructs every n<=h prefix invariant and every n<h
Match. The linear steps use successor-bound-to-current-bound slack1,
successor-bound-to-strict-bound slack0 and strict-to-nonstrict slack1.
There is no prefix-map comprehension or opaque predicate assumption.

## Full composition path, not an external proof import

`composition.trame` implements both full-root construction paths; they are
attempted rather than replaced by the component goals:

1. Derive active and stutter nodes in their exact smaller contexts, discharge
   all their hypotheses with impI, retaining the same D+n.
2. In a separate13-Bool context, eliminate the entire seven-leaf supplied
   coverage disjunction with orE. Each of the six active leaves constructs
   the actual guarded local-family antecedent from LT, current relatedness,
   both source/target step equations and the matching coverage case; then
   apply its corresponding H[5..10] instance. The seventh leaf supplies the
   exact paired-done condition. No branch or terminal alternative is omitted.
3. Join the resulting `(active and (Rnext and Match)) or stutter` with the
   closed small-context update derivations using ordinary weak/impE/orE.
4. Only then weaken these closed lemmas into the original lifted H, instantiate
   H[1..4] at n and apply LT, derive the necessary current relatedness and
   step equations from real conjuncts, and apply all six local family instances.
   Discharge Inv and LT; generalize n. This is the original Step root.
5. For original Instantiation, derive that same Step IN THE SAME certificate,
   derive the induction bridge under H[0] alone, weaken the bridge by exactly
   H[1]..H[10], and apply it to the derived Step. A conditional bridge is never
   reported as full Instantiation.

All rules are installed kernel rules. Helpers merely construct records.
No proof import rule, stronger H, assumed stutter preservation, whole-trace
equality, unrestricted Boolean split, identity site map or replacement root
is introduced. Event correspondence retains the supplied nonidentity site
map. The first-terminal fields, observation and clock clauses remain in the
literal expanded invariant. Closure is established only by replay of exact
output against exact independently selected roots.

## Transport and resource accounting

Measured source-term sizes: original canonical D448 bytes, H9586 bytes,
[D H]10037 bytes; Step B2972 bytes; Instantiation B1616 bytes. At418
unchanged full-context nodes, contexts alone cost4195466 bytes, already
exceeding4MiB=4194304. That is a lower bound for THAT unfactored layout,
not an impossibility claim about the theorem or this construction.

Local active context: D452,H3582 bytes; stutter: D452,H2799; each B1800.
Inv1119, Next1385, Match408, S/T816 each, Dich275 bytes. Curried local
lemmas and late cuts avoid repeating the full9586-byte H throughout their
construction. The generic sequent cache reuses DAG nodes within one record;
the streaming root-closure pass retains/reindexes only reachable nodes. No unused
nodes are serialized. Cache keys and rule/conclusion/sequent records remain
exact, not hash-only proof identities.

The entire serialized derivation INCLUDING `!1 ` and wrapper is capped at
4194304 bytes. Generic inherited construction limits are32768 nodes,
20million work ticks, syntax depth64, and the proof arena's explicit bound.
The cap is enforced by the serializer; no oversize package is emitted.
Actual generated sizes, checker budget fit and success/failure of all six
paths are UNKNOWN until supervisor replay. This author has not executed a
constructor and does not claim that a size estimate proves feasibility.
A full-root refusal cannot be converted into a checked root or a structural
impossibility claim. Independently replayable components must remain distinct.

## Supervisor integration and evidence

The quoted-path standalone manifest defines `history_candidate` and
`history_candidate_controls`. For isolated builds only, copy its exact source
closure and manifest into fresh scratch host wiring; never install it or
change protected wiring. Freeze all dependency bytes and settings before
building either program. Use START build/check separately for each program.
Record independently computed, program-specific **INPUT_PIN** and
**CONTROL_INPUT_PIN** from the corresponding build receipts. Do not substitute
branch HEAD, a product hash or one program's pin for the other. No pin value
is asserted here because no independent build receipt has been obtained.

Run the candidate then controls on each of the six exact pairs in fresh
isolated output locations. Shared IO retains simulation/guard diagnostic
labels and `trame.simulation-candidate-controls/1` receipt vocabulary; it is
not a claim that the P65 compact roots close these expanded roots. Controls
cover independent repeated ownership, mutation/drop isolation, deterministic
candidate bytes,16 pseudo-random goals-byte binding corruptions, missing and
malformed bindings, appended bytes, a bound unsupported root, subsequent
construction recovery, input identity rereads and output readback. Their
receipt always has `released ~`; no successful controls receipt exists here.

Use a separately bound verifier, never this manifest:

```text
recovery-verify derivation NEW_DIRECTORY/problem.trc NEW_DIRECTORY/goals.trc NEW_DIRECTORY/derivation.trc
```

Require exit0, `trame.derivation-result/1`, `status checked`, `released ~`;
record exact input/closure pins, commands, start/end, statuses and diagnostics.
Mandatory semantic mutation replay: omit a terminal arm; remove a source/target
side law; swap a site-map transfer; corrupt a first-terminal/clock equality;
change strict-bound slack; remove a family premise or coverage leaf. Each
changed problem/goals pair must be independently regenerated/rebound, never
silently rewritten by this candidate. Confirm it refuses or that any proposed
certificate fails separate replay. Also exercise file replacement/refusal and
host IO/resource/fuel boundaries. None has run in this authoring scope.

## Trust and OPEN gates

These are conditional history schemas, not compiler correctness, source
linkage or release. Real source/target states, family contracts, memory and
ownership, eager definedness, chronology, progress, all-path coverage, source
and emitted-code linkage, nonvacuity model and physical performance remain
independently selected OPEN dependencies. Compact-family/P65 success does
not close expanded components or full roots. The original success->fault->
stutter model remains with its independent authority and must be retained.
Startup/compiler/host/OS and installed kernel semantics are trust inputs.
Input identity rereads require private quiescent parents, not security against
privileged path replacement. Allocation/resource exhaustion is not strongly
recoverable; discard the process. No compiler-wide or source-test proof claim
is made. Final acceptance and cleanup belong to the supervisor.
