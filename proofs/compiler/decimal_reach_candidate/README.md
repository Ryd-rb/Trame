# Untrusted decimal chronological reach candidate foundations

Standalone Trame !s2 library/CLI; frozen compiler source base
6080ea2d874b780df47a1633ca994de011b37029. ONLY this directory is owned.
All previous proof-construction modules are read-only imports. No independent
P130 generator/checker implementation, evaluator or ISA interpreter is read
or imported. No builds/tests, proof replay or generated artifacts run here.

## Exact-byte entry points

```text
decimal_reach_candidate PROBLEM GOALS NEW_DIRECTORY
decimal_reach_candidate_controls PROBLEM GOALS
r_drc_package(c, problemRaw, goalsRaw)
    -> owned refs[exactProblemCopy, exactGoalsCopy, canonicalDerivation]
r_drc_package_drop(package)
```

Inputs are borrowed, immutable, nonnil. Outputs own separate writable buffers;
drop once, nil-drop allowed. Final problem Artifact binds EXACT received
goal bytes/count/digest under goals. Complete problem/order and original
problem/goals spellings stay unchanged; derivation binds that complete
problem and uses canonical compact bytes WITHOUT final LF. IDs, D, ordered
H, B and root order are never replaced, filtered or selected by ID/count.

Missing/empty/duplicate/unsupported goals refuse the ENTIRE input pair before
creating a directory. No weaker assumptions, substituted goals, automatic
resharding or partial output. A well-bound omitted root cannot be detected
here: independently validate the complete mandatory inventory, including OPEN
original roots. Referenced source/evidence bytes need independent validation.

Fresh directory only, output readback and original-input reread precede the
candidate receipt. Require exit 0 AND trame.proof-generation/1 status candidate
released ~ and stdout flush. Private quiescent parents are required; snapshots
do not protect privileged concurrent path replacement. Failed I/O may leave
unaccepted partial files. Invalid/I/O exit 2, unsupported 3; M1 failures keep
original 4/5 tag/code/kind. Dispose process/output after resource failure;
no strong recoverable-resource exception guarantee is proved. Goal ID/ordinal
and prepare/prove phase are reported on retained construction failure.

## Constructive Nat foundation

All 27 mandatory selected public goal records are available and were consulted
read-only in the permitted package. Exact classifier, casts, R16/R32/R64,
ordered first-fault trees, source/target payloads and root order are consumed
as received. No P130 generator/checker was accessed. The implementation now
has constructive source-only paths for the coherent chronology and its cuts;
this is NOT a checked derivation or a claim that every path fits resource caps.
Original mandatory OPEN roots are kept as unchanged attempts, not dropped.

r_drc_totality_formula(q) is exactly the CLOSED expression:

```text
all Nat m. all Nat n. or(lt(toZ(m),toZ(n)),le(toZ(n),toZ(m)))
```

r_drc_totality(q) constructs that theorem with outer induction on m and inner
induction on n. At m=0, n=0 uses order reflexivity; n's successor uses the
existing independently constructed Nat nonnegativity theorem, then lin/orL.
At m's successor, n=0 uses Nat nonnegativity and lin/orR. The n-successor
case instantiates the OUTER induction hypothesis at n, uses orE, and lifts
both order branches by adding one on each side with lin coefficient 1/slack
0. Each fresh variable lifts old hypotheses. Every ind has explicit zero and
successor nodes; each local hypothesis is discharged. The inner successor
hypothesis is present as required by ind, but is not a circular proof premise.
No order-totality assumption, excluded middle, decision oracle or new rule.
The closed theorem is cached and lifted/instantiated rather than duplicated.

r_drc_complement(q,D,H,value,witness,limitNat,limitInt,repr,negative) uses:
* ACTUAL equality evidence toZ(witness)=value, not a bound/safety decision;
* ACTUAL negative branch evidence Not(lt(limitInt,value));
* closed eval equality toZ(limitNat)=limitInt.

It instantiates proved Nat totality at limitNat/witness, transports the two
orders through both exact equalities using subst, then eliminates the large
branch by impE/absurd and retains the <= branch by hyp/orE. At 65535 this is
the desired represented-threshold complement. No equality is manufactured
from linear antisymmetry. The helper adds NO root assumptions. The received-
goal adapter recognizes an actually derived pointwise toZ witness equality in
either orientation. It can obtain Not(large) from actual Not(leading OR large)
by introducing large, constructing the disjunction and deriving false; this
is not an order-complement assumption. The same representation equality and
the proved Nat nonnegativity theorem yield the result's lower zero bound.

Representation existence is a DISTINCT independent OPEN gate. The bridge
cannot infer a Nat witness from an arbitrary Word/Int merely because the
candidate wants one. A Map of Nat witnesses is a representation input, not a
per-prefix bound, parser success, flag decision or completed invariant. No
coherent-input proof can be re-credited as proof of the original direct root.

r_drc_order_decision(q,D,H,left,right,leftNat,rightNat,leftRepr,rightRepr)
provides the constructive inside-or-EOF decision without either path being
supplied. Instantiate Nat totality at both actual input witnesses; subst
through the two actual representation equalities; obtain left<right OR
right<=left. Under the second arm, introducing left<right and applying lin
with coefficients 1,1 and slack 0 yields false. impI/orR/orE then produce
(left<right) OR Not(left<right). No plain Int exhaustiveness is assumed.
This helper accepts real proof indices in the exact caller D/H; caller-side
witness extraction and exact source/target model linkage still need binding.

## Chronological construction

Nat universal goals use ind with exact opening at zero/successor and lifted H
followed by the actual predicate as induction hypothesis. Int and symbolic
Word8 universals use allI; CLOSED single-Word8 helpers use complete enum, never
256 copies of the symbolic scanner context. Closed witnesses are emitted as
whole eval candidates before attempting expensive symbolic decomposition.

Conjunctions are connected cuts: derive the first component in original H,
prove the remaining components under that PROVED component, discharge the
local addition with impI, reapply its real proof with impE, then andI. Thus a
coherent step establishes Small of the new accumulator, then cursor Domain,
then new eager Cut and finish safety. No bound is appended without its proof,
and the final root has exactly original H. This is not a per-prefix invariant
assumption. The usual Nat IH is the only recursive invariant premise.

semantics.trame constructs explicit equations for selected constant
interpretations, guarded ite reduction, conditional wrap readbacks and exact
initial/successor history payloads, using eval/branch/subst/transitivity.
Unsigned literal interpretation copies the actual word's decimal payload;
the actual 128-bit signed range endpoints have explicit closed eval equations.
No host-sized interpretation of the large integers or new evaluator is used.
All returned proofs must still be checked by the separate kernel.

facts.trame is a bounded proof-construction pass, NOT a trusted saturation or
checker. It keeps existing <=256 fact, <=17 witness/term and depth/work caps;
four passes are fixed. It instantiates actual Nat edge/coherence hypotheses
only with typed-context Nat witnesses/indices, and only eliminates an imp
when its actual guard has a proof. Unavailable conditional bodies are never
assumed. It normalizes proof facts by proved Boolean equalities. Wrap-law
instantiation is restricted to widths/operands actually present in the current
goal; there is no cross-width blanket interpretation rule.

A closed, cached 256-byte lemma is constructed from the ACTUAL normalized
classifier predicate and its actual raw-byte witness. Under its digit guard
it proves byte range, 0<=U(d)<=9 and the widening append-cast equality. Every
case is kernel eval; no sampled classifier or memory-read admission. An EOF
branch derives its closed classifier contradiction, not a byte safety premise.
The raw read witness may be a Word8 variable or the actual B[k] map read.

Scalar guards use positive-order lin certificates, exact equality transport,
and sharp factor 10: a<b becomes 10*a+10<=10*b with slack ZERO. At most sixteen
relevant orders are expanded, retaining <=32 linear premises. Closed arithmetic
bridges (655359<=MAX32, MAX64<=MAX128 and MIN128<=0) are eval proof nodes, not
root assumptions or verdicts. They link small decimal envelopes to the actual
wide checked type bounds without treating wide strings as host integers.

For each actual wrap in the current goal, its matching supplied R_w is opened
at its exact operand ONLY AFTER both domain inequalities have real proofs.
impE yields the readback equation. Multiplication and digit cast readbacks
feed sum safety; cursor addition derives from inside plus the unsigned domain.
All four eager dt/dk/dv/dj predicates remain present, including dj when bad
selects intentional error. Only then can branch prove the original ordered
first-fault ite returns zero, preserving all actual stage-offset literals.

paths.trame obtains inside-or-EOF from the two actual Nat representation
equalities via r_drc_order_decision. Each orE branch retains its original
context: inside normalizes ch to the actual byte, outside normalizes ch to the
actual EOF and refutes the digit guard. No input branch decision is assumed.
Not(bad) yields Not(large) by ordinary disjunction introduction/contradiction;
Nat totality at NV[k] and threshold 65535 then yields the backedge bound.
The same actual representation and Nat nonnegativity yield its lower bound.

The coherent prefix path preserves N, opaque p, n, seen, initialization and all
simultaneous backedge equations. No scalar-definedness predicate is inserted
into Edge. Conditional NI[k] is instantiated at actual needed prefixes,
including successor indices, and NV[k] only where the supplied guard permits.
There is no assumed machine termination or permission on p. Current scalar
checks are mathematical facts even when ch is counterfactual due to a failed
Call; activity masking and physical read admission remain distinct roots/gates.

Expected strategy matrix, NOT validation outcomes:

| Mandatory roots | Strategy |
|---|---|
| 0/1 | Nat nonnegative and nested-induction totality |
| 2/3/4 | Original OPEN Int complement and Word-to-Nat existence attempts |
| 5..8 | Actual complete Word8 classifier and closed EOF |
| 9/10 | Represented inside-or-EOF split, no supplied inside result |
| 11/12 | Byte lemma + supplied conditional R32/R64 + eager scalar guards |
| 13/14 | Represented threshold complement + full Cut, preserving bad branches |
| 15/16 | Actual R16 finish readback and checked cast |
| 17/18 | Original direct prefix remains OPEN, never replaced by coherent root |
| 19/20 | Nat initialization/chronological coherent induction and connected cuts |
| 21/22 | Actual Call boundary negation masks every later event/fault selection |
| 23..26 | Complete closed original witnesses, not example-only general evidence |

Every supplied pair is attempted as a complete record. No ID or ordinal selects
acceptance or an unsupported result. Some/unrestricted wider-Word quantification
has explicit unsupported strategy diagnostics rather than misclassifying the
well-typed existence gates as malformed. Any additional unconstructed case
refuses without changing its root. Actual owner replay and performance remain
required before claiming even the non-OPEN entries in this matrix succeeded.

The plain Int complement and original unrestricted direct-prefix theorem
remain mandatory OPEN roots. This implementation supplies neither a plain-
Int comparison-complement premise nor fresh decision/canonical/safety flags.
If the supplied original roots exceed available rules, refuse unchanged and
retain them in inventory. Word->Nat existence, machine byte-memory admission,
read/history/control correspondence, physical validity, termination, complete
canonical-number parsing and source/executed-generator provenance remain OPEN.
P105 arbitrary-entry overflow witnesses must not become reachable-entry evidence.

Known initial/successor history-read equations may be applied to a leaf only
when present as actual proof facts in the exact current context. subst plus
Boolean equality transport restores the original leaf afterward. No arbitrary
map read is rewritten to a desired payload, no expression containing its own
left side is expanded, and no unsigned witness equation is invented.

## Local persistent-data opt-in and reduced contexts

Owner replay of the preceding revision checked roots 0,1,5,6,7,8,9,10,15,16,
23,25,26 and lifecycle; roots 11/13/19/21 (and target counterparts) exhausted
the 8M compact arena during construction. Root 24 refused depth in prepare.
These are owner-relayed PRIOR-revision observations, not new replay results.

The local manifest NOW replaces recovery proof_values.trame with the explicitly
authorized READ-ONLY sibling data factory:

```text
proofs/compiler/concrete_run_candidate/persistent_data.trame
SHA256 8164c4e290893ebf754e217bfe2848a7b1adc1cb93bd416070981eb0f33e88b4
```

Its hash was read and matched before opt-in. This is a data-construction API,
not a checker or evaluator. Only these two local programs opt in; no dependency,
protected host/default manifest or sibling source is changed. The same names,
node layout, arena/context and canonical serializers remain. The existing
r_sel_context still selects 8M arena nodes and the two 20M work budgets.
Copy-depth 256 is unchanged from the replaced factory; strategy depth <64 is
unchanged. No additional arena, extra capacity or reference encoding is added.

Record-free published child chains share immutably within ONE construction
arena. Each copy owns a fresh root/sibling header; append to an owned root
copies immediate child headers before mutation, including self-append. Borrowed
published child mutation explicitly refuses. Cross-arena goal input copies
stay deep and original parser metadata is untouched. Records/record-containing
paths rebuild maps/field chains; string payloads retain distinct ownership.
Output serialization still expands full ordinary trees and may hit four MiB.
Sharing does NOT prove final wire fit or improve mathematical authority.

The imported construction callers were reviewed for this contract: list builders
are fresh or copy-before-append; read-through r_p_at children are not mutated.
The two direct data writes in the shared byte factory initialize fresh record
or scalar headers. No raw writes are made to borrowed children. Added local
controls exercise owned-root forking, nested/snapshot preservation, borrowed-
child refusal with exact error family/kind/code matching, self-append and
independent record field maps. These are unrun data regressions, not inference
checks. Existing package controls and their receipt/counts stay unchanged;
72 denotes the existing package refusal cases, apart from the additional tiny
local data/false-strategy guard checks. Expected package-refusal stderr remains visible;
no unexpected diagnostic is silenced or converted into an expected result.

reduced_context.trame isolates a symbolic valid-byte -> full eager-Cut proof
ONLY when actual proved local Small/current cursor Domain/end Domain are
already present. It retains actual R_w inputs, exact cursor/end representation
equalities, the required NI map coherence and actual Nat prefix bounds. It
drops unrelated initialization/edge/sum-history premises for this inner scalar
lemma, never replaces them by a result or safety assumption. Direct append
roots whose contexts are already minimal are unchanged by this tactic.

The inner proof has a STRICT SUBSET of the caller H. Every retained premise is
then discharged by impI, the resulting curried lemma is weakened into the full
original H, and actual hyp proofs reapply every premise via impE in order.
The final D/H/B is exact. In a prefix proof, parent conjunction cuts have
already proved local Small/Domain; their local hypotheses are discharged with
their real proofs, so no current-entry invariant is added to the original root.
The scalar helper need not expand old histories or carry their large recurrence
through every instruction. This targets ordinary wire size as well as scratch
sharing; its final byte/resource fit remains unmeasured and must be replayed.

Root 24's observed depth refusal is RETAINED explicitly; no closed-eval shortcut
bypasses input admission, no depth cap is raised, and the original witness is
not pruned or replaced. If ordinary wire still overflows after sharing/context
reduction, retain exact refusal evidence; only the independent author/owner may
coordinate additional claim-preserving statements while retaining all originals.

## P131-03 correctness and resource batch (source-only)

Owner P131-02 replay checked the same thirteen roots and lifecycle, but found
proof.eval rejection for call-fault roots 21/22. Read-only inspection of BOTH
authorized candidate records confirms FOUR eval nodes per record whose actual
conclusion is literal false. This was the producer's closed-goal fast path in
local contradiction branches, NOT evidence that immutable sharing changed a
formula. Those invalid candidates remain prior failure evidence, not proof credit.

The fast path now excludes literal false and is restricted to empty H. False
under P and Not(P) uses actual hyp/and projection and impE. Unresolved false
refuses before calling the inherited generic closed-eval dispatcher. No new
truth evaluator/checker is added. Closed literal interpretation, true arithmetic
bridges, complete byte enumeration and original closed witnesses remain eval
candidates for independent kernel replay. Local controls now regress both the
logical contradiction rule and refusal of false in empty H; the existing
package calls/mutations and counts are retained. The borrowed-write and empty-
false guards are two separate tiny internal checks, not package-refusal counts.

The backedge bound tactic preserves the actual RAW NV witness and Not(bad)
until Nat complement is applied. The actual threshold's uint(word32) spelling
is transported to the same Z literal by an explicit closed equality. A bound
on the raw v is then transported through its PROVED readback/normalization
rather than searching for a syntactically lost witness on an expanded sum.
If the target is expanded, subst of an order reflexivity yields target<=raw;
lin with coefficients 1,1 and slack 0 combines it with raw<=65535. No attempt
is made to infer 10*x+d<=65535 from Small(x) alone, and no paired order becomes
an equality. The original source/target expressions and all guards stay exact.

memo.trame avoids repeatedly rebuilding identical shifts and normalization
proofs. Shift keys include the complete term, cutoff AND depth. Shallow normal
keys include exact D/H, the complete immutable fact-proof-index snapshot,
term AND depth; growing facts cannot reuse an obsolete normal form. Results
are ordinary AST values or real equality-proof nodes, not trusted verdicts.
Mutable builders are never returned as borrowed children. The keys occupy the
EXISTING q[2]/q[3] map/vector alongside proof keys, with their SAME joint 32768
entry bounds; no second/unmetered cache is added. Marker-string keys cannot
collide with the list-headed sequent keys. Work/depth/node/arena/output caps
are unchanged; a hit is reusable only at the same bounded depth.

prelude.trame works only at the actual eager Cut beginning with its i128
checked-range predicate. It obtains the represented inside split once, then
constructs the byte/digit bundle and actual 32/64 readbacks once. The rest of
the Cut uses these PROVED local cuts. Each is discharged by impI and reapplied
with its original proof via impE; nothing is added to the root H. It does not
retain gratuitous 16-bit readbacks that would unnecessarily change digit
normal forms. Unrelated predicates/conditional bodies are not saturated.

The leaf path now tries actual entry facts, representation and cheap exact
normalization BEFORE the conditional-wrap closure. Full closure has the same
four-pass maximum and stops early at a fixed point. This avoids repeating
classification/R_w proofs separately for every simple checked-range leaf.
The earlier reduced-context cut is retained. Refusal diagnostics now also
report arena-node and shared-cache counts. All these are unmeasured tactics,
not a claim that final ordinary wire output fits or any new root replays.

Root 24 retains its exact depth refusal and no cap is relaxed. Mandatory
original OPEN and resource-refused roots remain whole, attempted and visible.
No P131-03 builds/tests/checker runs were performed. Rebuild both program pins,
rerun all thirteen prior passes and lifecycle, independently check 21/22 first,
then replay 11..14/19/20 and every mandatory remaining attempt. Keep exact
failures if any construction or ordinary four-MiB serialization still refuses.

## P131-05 focused coherent-prefix batch (source-only)

Owner P131-04 replay reports nineteen checked roots and passing lifecycle;
only coherent-prefix 19/20 still hit the unchanged eight-million-node arena.
Original 2/3/4/17/18 and depth-refused 24 remain explicit unresolved attempts.
That is owner-supplied evidence for the prior bytes, not validation of this batch.

This batch changes only the coherent-context path. `coherent_entry.trame`
recognizes an active Nat-induction context with actual quantified read-map
representation equations. It gathers the exact indices appearing in the
requested leaf (plus the predecessor of an actual `succ`), rather than trying
every unrelated Nat parameter against every large chronological premise.
Each universal's SMALL guard is opened first; its full body is opened/emitted
only after the guard has a real proof. The actual induction hypothesis and
edge/NI/NV premises remain exact; `hyp`, `allE`, `impE` and `andL`/`andR`
produce facts. Three bounded passes permit dependencies between those facts.
No bound, comparison decision, recurrence or safety fact is manufactured.
Cursor-order transport uses a real equality proof and `subst`, not assumed
numeric identity. Guard/body opening memo keys include exact term, witness
and binder depth; entry memo keys include exact D/H and requested conclusion.

The coherent closure retains the original conjunction parents, read equations
and numeric-witness equations as facts but does not normalize each wholesale:
conjunction children already have real projection proofs; step/read equations
are needed in their ORIGINAL form by demand-driven normalization; NV's raw
word correspondence must survive until represented complement is applied.
This avoids gratuitous proofs of giant normalized parent formulas/reflexive
step equations. Scalar readback/range closure, actual conditional `R_w`
applications, strict guards, complement and eager fault checks remain active.
Nothing changes in noncoherent dispatch, exact received goals, mandatory root
attempts, existing controls, data factory or any budget.

All cached term/fact values are immutable snapshots. A reused entry returns a
fresh persistent list wrapper, never a borrowed published child; caller
extension therefore uses the imported factory's existing copy-on-write path.
Memo entries share the existing joint cache/arena/work/output budgets, not a
new reserve. Failure adds bounded coherent-entry counters: requested witnesses,
guard attempts, admitted instances and accumulated facts. No profiler,
execution, build, test or kernel replay was run by this writer. These are
source-guided reductions at the reported repeated expansion, not a measured
fit or a promise of proof/ordinary-wire success.

Rebuild/check BOTH program-specific pins from the updated local manifest.
Replay 19/20 first, preserving any coherent-entry diagnostics, then all nineteen
prior passes, lifecycle and the six mandatory original/depth refusals. Exact
input/derivation readback, final four-MiB wire admission and independent kernel
checking are still required. If 19/20 still refuse, retain them honestly OPEN
with exact resource evidence; no mathematical impossibility or finite proof-size
lower bound is asserted, and no claim-preserving author split is presumed.
## Bounds, trust and supervisor replay

Existing limits unchanged: <=4 MiB each record, 1..4096 roots, <=1024 D and
<=2048 H entries, depth <64, <=32768 construction/cache nodes, 8,000,000 compact
arena nodes and separate 20,000,000 work budgets. Existing P90 bounded linear
and protection caps remain. Final root closure prunes construction scratch
and renumbers references. No new trusted rule, solver, evaluator or checker.
Opaque larger evidence references do not validate stream bounds/content.
Actual memory/time/size fit is unmeasured; stop rather than raise caps or omit.
The largest selected closed witness input is 160202 bytes, below four MiB.
That alone does NOT establish syntax-depth, construction/work or derivation
fit. The existing strict depth <64 and every other cap remain unchanged.
Mandatory small shards are never quietly filtered on a resource refusal.
Mandatory small shards are owned by the independent obligation author.

Copy this quoted-path manifest ONLY into isolated scratch host/tools.trc,
retaining relative sources. Never modify protected wiring. Independently
select trusted startup and bind each program's ordered source/tool closure:

```text
START build decimal_reach_candidate NEW_EXECUTABLE
START check decimal_reach_candidate NEW_EXECUTABLE INPUT_PIN
START build decimal_reach_candidate_controls NEW_CONTROLS
START check decimal_reach_candidate_controls NEW_CONTROLS CONTROL_INPUT_PIN
NEW_CONTROLS PROBLEM GOALS
NEW_EXECUTABLE PROBLEM GOALS NEW_DIRECTORY
recovery-verify derivation NEW_DIRECTORY/problem.trc NEW_DIRECTORY/goals.trc NEW_DIRECTORY/derivation.trc
```

INPUT_PIN and CONTROL_INPUT_PIN are distinct independent PROGRAM-SPECIFIC
receipt input pins, not Git HEAD or executable digest. Keep exact sources,
inputs, products, commands/settings/timings and failures. Rebuild and independently check BOTH new program-specific INPUT_PINs after
the data-factory/manifest change; rerun all previously passed roots and controls
as well as the four failed families and all mandatory OPEN attempts. Require checker
exit 0 AND trame.derivation-result/1 status checked released ~. Independently
validate ALL original goals, role bytes, inventory, nonvacuity, actual linkage
and selected-source/executed-tool provenance. Startup/compiler/host/OS are
trust inputs. No validation outcome is claimed by this writer. Prepare/prove/copy-sequent
refusals report the actual goal ID/ordinal, construction-node count, completed
root count and remaining work. Supported-leaf fallback additionally reports
bounded fact count; the original failure code/kind/tag/exit is rethrown.

Controls first run the local immutable-data regressions, then construct four
supplied packages, compare deterministic bytes and
independent writable ownership/lifetimes, retain originals, test nil-drop.
Eight strict negatives cover stale binding, missing/empty/duplicate/mixed
roots, unsupported division and malformed inputs; 64 reproducible pseudo-
random byte mutations keep stale binding. These are stress controls, not
secret randomness or cryptographic tests. Require exit 0 AND complete
trame.proof-generation-test/1 bindingMutations 64 packages 4 refusals 72
status passed released ~. Wrong failure family/code/tag/exit never counts.
Expected proof refusals may report actual goal ID/ordinal/prepare-prove phase
on stderr. Diagnostic I/O failure is not an accepted proof/refusal.

Owner replay must include nested Nat totality, represented 65535 complement,
all coherent-prefix and eager/error/finish cuts, 256 classifier bytes and EOF,
actual initialized append/finish/error witnesses and all mandatory OPEN roots
as unchanged refusals. Kernel negatives: change an outer-IH witness, lift,
ind successor, representation-equality direction, classifier literal/EOF,
back-edge payload or eager cursor expression, retaining exact goal/problem;
require separate rejection. CLI negatives: extra/malformed args, stale inputs,
late unsupported goal (no destination), existing sentinel paths, missing/
denied/unsafe parents, changed originals/readbacks and write/flush/close faults.
