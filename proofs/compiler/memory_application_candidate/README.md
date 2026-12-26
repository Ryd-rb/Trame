# Memory application candidate (P154)

Untrusted ordinary Trame `!s2` proof producer. Compiler base
`6080ea2d874b780df47a1633ca994de011b37029`. Only this directory is authored;
P143 and every other imported producer helper are read-only. No independent
obligation generator/checker implementation, compiler/host wiring or other
worktree is imported or edited. No author build, test, project execution or
kernel replay was performed. Status is **candidate**, never checked/released.

## Commands and library

```text
memory_application_candidate PROBLEM GOALS NEW_DIRECTORY
memory_application_candidate_controls PROBLEM GOALS
```

The local quoted `manifest.trc` also exposes
`memory_application_candidate_library` (library profile).
`r_mapc_package(c,problem_raw,goals_raw)` borrows both inputs and returns owned
refs[3]: exact original problem bytes, exact original goals bytes, canonical
ordinary derivation bytes without a final LF. Drop once using
`r_mapc_package_drop` (nil allowed). Outputs do not borrow the proof arena.
Unsupported/malformed/resource cases return no partial proof package.

This is the separately approved ORDINARY4MiB singleton route, not a limit edit
to P142: original P142128KiB records, sources and validators stay untouched.
Each received problem/goals/derivation is at most4MiB; exactly ONE root is required.
Canonical received compact bytes are checked, not silently normalized. All ordered
roles are retained; duplicates, circular/misplaced roles and a stale final goals
Artifact refuse. The derivation binds the exact ORIGINAL problem bytes. Its final
root D/H/B is compared literally with the received sequent. No ID selects a
verdict or changes its assumptions. The CLI requires a fresh destination, checks
input identities/bytes again, and checks write/flush/close. Use frozen inputs and
a privately controlled parent. Concurrent adversarial path replacement and
complete recoverable-OOM cleanup of imported temporaries are not proved.

Same installed proof resources:8M proof-value arena,32,768 proof nodes,
20M proof/selector work, existing context/depth/integer/transport limits, fully
expanded4MiB wire and independent kernel replay limits. Persistent construction
sharing is not extra proof capacity or wire sharing. No cap increase, omitted
node, macro/import, new inference or evaluator is supplied. Canonical closure
pruning retains exactly the root's transitive predecessor set. Failure means
unresolved/invalid/IO as reported, never a proof of impossibility.

## Exact intended public selection

P153 independently selects the smallest actual width2 for BOTH LOAD31/STORE32,
including every classified cold use, from authenticated originals and complete
CODE. This producer consumes the resulting bare goals; it does not invent or
reconstruct a weaker selection. Read-only public references inspected here were
P142's width2 shape/cut/event residual records, wide-index and P52 references6/7.
No other scratch package or independent implementation was inspected.

Mandatory public order, in actual shape-discovery order for each operation:

1. Every original actual cut [D H B], ascending, copied byte-exact from freshly
   regenerated P142. Both operations together supply32 cut residuals.
2. Event rows0..3: an opened-premises singleton with B=balanced AND of ALL11
   simultaneously opened template H in actualD/actualPreH+SOURCE outcome, then
   the exact opened-B event singleton. Dedup is allowed only for byte-identical
   complete premise sequents within the same operation/outcome, with row-to-root
   correspondence pinned. No cross-operation/outcome dedup or assumed premise.
3. Source-success assembly: pre-state-only H; imp(Ds,AND of both lifted byte
   readbacks, aggregate, COMPLETE original P52 effects/frame consequence and
   opened eventB0/B1). Source-denial assembly analogously includes the exact
   lifted P142 denial and opened eventB2/B3.

Expected48 roots is conditional on the independently derived allowed premise
identity; this program hardcodes no census. The raw simultaneous19-slot opening,
source/target assignment and original tuple projections must remain exact.
Prior FS/FT are independent: no equality between them is introduced. No target
outcome, matching packet/guard/reason/event, desired poststate or opened factor
hypothesis is added to actual H. An event is not called applied until BOTH its
premise and conclusion obligations pass. A certificate for one singleton cannot
silently supply another. All assembled/full frame roots remain mandatory even
if construction or replay refuses them. Exact P153 selected singleton bytes are now available; the five reported
wire misses (22/23/24/45/47) were inspected read-only. No claim of48 successful
constructions/replays for this changed packet, complete application or closed
scope is made.

## Proof construction

Heavy proof/data/transport helpers from P01/P121/P143 are reused read-only,
including frozen P114 persistent_data at SHA256
`8164c4e290893ebf754e217bfe2848a7b1adc1cb93bd416070981eb0f33e88b4`.
Fresh/copied owning list headers are extended; borrowed published children are
not mutated; record maps and cross-arena input copies retain independent storage.
No previous certificate, verdict, oracle or checker is used as a proof premise.

The new thin proof dispatcher follows the RECEIVED conjunction tree exactly,
including the last of all11 opened premises. For a received implication it
appends only that literal antecedent, proves the complete consequent, and
emits impI. A proved/refuted antecedent can reuse the existing context with
ordinary single-hypothesis weak, impE/absurd and impI; no arbitrary Boolean split
or reflected eq(flag,+/-) is inferred. Each implication's new context is exact.

Map/key preparation is demand-driven at each logical leaf, after the actual
source outcome/frame antecedent has entered H. P143 proves common-base literal
key distinctions under empty H, transports their conjunction one hypothesis at
a time, explicitly projects its leaves and memoizes them ONLY in the exact D/H
lookup cache. It never feeds these negatives into speculative contradiction
search. Real read/put/guarded maps use branch, proj, lookup and subst. Aligned
packet/LE equalities use P143's map-parametric cuts with explicitly proved byte
premises, allI/allE and one discharged conjunction, not an external theorem.
First-failure reason tails remain exact and unevaluated until justified guards
select branches. Affine order bounds never become an arithmetic eq constructor.
Unavailable source/physical bridges remain unavailable.

## Generic envelope composition refreeze (-02, unrun)

Coordinator -01 admitted both commands/library, lifecycle passed with the same
randomizedBindings32 receipt, and reported43/48 successful roots. The five remaining
roots were honest4MiB wire refusals: LOAD denial-history, both LOAD assemblies,
STORE denial-history and STORE denial assembly. Wire profiles showed large
repeated andI/subst conclusions and predicates, not an arena or rule gap. These
are prior-packet results, NOT validation of this changed constructor.

This batch changes only the local manifest/proof dispatcher, adds
composition.trame/envelopes.trame and updates this guide. Main/package/controls,
all48 exact statements, source scope, lifecycle behavior and every grant remain
unchanged. No ID or ordinal dispatch was introduced.

envelopes.trame contains ONLY the four public width2 GENERIC [D H B] patterns
from P142's authorized public event-open record, not proof nodes or verdicts.
Source record SHA256:
3b3a93f677ff4bb84850bb08467dfe2b0cf1fecebd0084211d751e3c092fd196.
The data is untrusted candidate syntax, never a trusted theorem/import/axiom.
All template proofs are constructed afresh from installed kernel rules. Changing
a pattern cannot change a received root: structural reconstruction and the
independent kernel must still match its original exact bytes/terms.

Before expanding an AND, the new path tries a simultaneous structural match of
the entire public envelope conclusion. It retains all original tuple projections,
branch syntax and both independent priors. The19 parameters are recovered from
the literal term; the declared11-slot history suffix is checked by exact sorts
and binds only the corresponding free variables. Missing/inconsistent bindings
or an unproved source outcome do not choose a weaker case: this path does not
apply. Every assigned term must have the declared exact sort, and simultaneous
opening must reconstruct the received B literally.

ALL11 opened H premises are then proved in the SAME received D/H via ordinary
construction, including packet/guard/reason correlations. None is added as an
actual assumption and no other certificate is read. They are combined with an
explicit balanced andI proof preserving their complete order and membership.
The generic conclusion is separately proved in a fresh parameter context with
ONE temporary balanced conjunction of its public11 premises. impI discharges
that conjunction; allI closes every parameter. Generic body construction uses
the existing P143 proof path, avoiding recursive calls to this new factoring.

Parameters are consistently permuted by a deterministic occurrence-weighted
structural-size order
so large packet/guard/reason terms are instantiated LAST. Every occurrence and
sort is permuted, not simplified. The generic lemma is built above the original
D (unused original slots remain scoped), then transported into the original H
using the existing exact SINGLE-APPEND weak chain. Ordinary allE introduces the
actual terms in that order; one impE applies the already-proved FULL11-premise
conjunction. Both resulting antecedent and B are checked structurally before
emission. This replaces repeated direct expansion of large event/readback terms
through many conjunction and substitution nodes with an ordinary conditional
composition DAG. It never infers bytes from a packed Int or drops inactive data.

Scoped successful conjunction reuse is memoized by exact D/H/B only. Pattern
data and scratch bindings/order/position/size arrays have ordinary bounded
ownership and are dropped on failure too. Existing arena/work/node/wire/replay
limits and numeric retained-wire diagnostics are unchanged; no oversized proof
is stored. Additional sites: application.factor-match / factor-premises /
factor-lemma / factor-instantiate. No author build, test or project execution
was performed. Next owner checks: rebuild/admit all program-specific packets,
pilot the five exact misses plus previously near-limit46 and lifecycle, then
replay ALL48 exact selected roots under unchanged checking limits. A residual
wire/resource refusal remains unresolved, never normalized or omitted.

## Embedded table parsing repair (-03, unrun)

Coordinator -02 admitted builds/library but all nine pilots and lifecycle failed
early with trailing compact data. The defect was in MY embedded constant table,
not the received P153 singleton or installed parser. The previous shell assembly
sliced the public obligations array up to a later record field, accidentally
including `opening simultaneous-oldest-first` metadata after the fourth sequent.
Consequently no -02 aggregate/application proof acceptance is claimed.

The table is regenerated from the EXACT bracket-balanced obligations list and
only each row's third item (the generic D/H/B), stopping at that list's own
closing bracket. No metadata or truncation remains. The four generic sequent
lengths are2937,4997,2945,13288 characters; each has D19/H11 and three fields.
The public source record and every actual goal are unchanged. The constructor
now marks application.template-data before parsing and checks the private data
table's four rows and D/H/B arities before exposing it as patterns. These are
ordinary builder data-shape guards, not logical axioms or a proof checker.

The strategy also checks the required final Map Nat Nat history sort before
loading this optional table; original non-history cut roots continue directly
through the existing proof path. All eligible history roots still require the
complete exact suffix/match/assignment/premise proofs. This is a strategy gate,
not an ID skip or an exemption from proving any received singleton.

While inspecting constructors, the prior-retention CONTROL's two Nat literals
were corrected from unsigned compact numbers to decimal-string n operands as
chapter12 requires (same intended31/0 values, same positive/negative controls,
call counts and lifecycle stdout). No actual selected root, formula, assumption,
source scope, record/proof/replay cap, public ABI or lifecycle contract changed.
No author build/test or project execution was performed. Next owner check:
rebuild/admit, rerun the same nine exact pilots and lifecycle, then all48 exact
kernel roots and retained-wire profiles. If composition still exceeds a cap,
retain that unresolved result and profile; do not repair a goal to fit it.

## Packet argument forecast repair (-04, unrun)

Coordinator -03 reported build/check/library admission PASS, controls PASS and
exact s0/s17 PASS. The seven history/assembly pilots stopped at factor-match with
scalar step operator is unsupported. Read-only inspection identified the precise
new call: r_ssc_sort was asked to forecast the FIRST actual packet parameter,
which is the public `[tuple byte0 byte1]`. That scalar helper supports reads,
functional maps, ite, arithmetic/connectives and scalar literals/variables, but
not the tuple constructor; it rejects a width2 tuple's tag as an unknown binary
scalar operator. This was an adapter mismatch, not a missing kernel inference.

Only composition.trame and this explanation change in -04. For the two declared
packet parameters the builder now requires the EXACT two-field tuple constructor,
forecasts each unchanged byte-read component with the SAME existing r_ssc_sort,
and assembles its Tuple sort before the existing exact comparison against the
public parameter sort. All17 remaining parameter forecasts are unchanged. There
is no broad type-checker/evaluator, lowering of packet contents, normalization of
tuple projections, removal of sort checks or alteration to the kernel's allE
checks. The packet and every assigned term remain literally the original term.
Bad arity/component sorts still refuse. All11 premise proofs and exact final
reconstruction are still required before conditional composition can emit a root.

application.factor-argument now marks the actual argument term's numeric metadata
before the forecast, so a later unsupported operand is distinguishable from the
outer match. Existing diagnostics/caps, all selected formulas, source scope,
controls and lifecycle are unchanged. No author build/test or project execution
was performed. Next owner check: rebuild/admit, rerun the seven history/assembly
pilots plus s0/s17 and controls, retain wire profiles, then replay all48 exact
selected roots. No -04 construction or proof acceptance is claimed here.

## Denial pair and instantiation compression (-05, unrun)

Coordinator -04 reported builds/checks/library/lifecycle and seven of nine pilots
PASS, including both assembled successes. Only assembled denials remained above
the unchanged wire cap: LOAD4,685,677 and STORE4,278,534 bytes. Their retained
profiles showed repeated allE and andI conclusions, not exhausted construction
work or a missing inference. These results belong to -04, not this refreeze.

Only composition.trame and this explanation change. The raw four public patterns
remain byte-identical. After validating that raw table, the constructor derives
ONE additional candidate pattern: AND(denial-Match,denial-history), and only when
the original two generic D AND H lists are literally identical. Public selected
s24/s47 preserve precisely this pair as the right subtree of their three-part
consequent. No received conjunction is rebalanced or changed. The new paired
conclusion is PROVED afresh with ordinary andI inside the same generic11-premise
conditional derivation; it is not an assumed pair or a new theorem import.
Its complete actual eleven-premise conjunction is still proved once under the
unchanged actual H. This shares conditional instantiation/transport and avoids
an additional large actual andI row joining two separately expanded event roots.
Both original single-event patterns remain available and their goals unchanged.

Argument ordering now multiplies structural size by that parameter's occurrence
count in the full generic H/B, rather than considering raw size alone. The same
checked permutation applies to every sort and occurrence. This addresses repeated
expansion of frequently used guards versus larger but less-used reason terms;
larger total expansion is postponed. It changes no argument, hypothesis or
conclusion and does not normalize a term. No measured final wire saving is
claimed before owner replay/profiling.

For the denial variant's FIRST actual packet-equality premise only, ordinary
r_me_equal is tried directly before the prior map-parametric fallback. Under the
already-proved source denial, both guarded reads reduce to their original maps;
the same paired pre-state equalities justify both byte reads and their tuple
congruence. There are no stores/alias distinctions to speculate about on this
path. This still proves the exact same premise in exact D/H; failure falls back
to the existing constructor. It avoids closing/reopening a map-parameter cut for
already-denied readbacks. All other ten premises remain explicit and unchanged.
New bounded site: application.denied-packet-direct. The existing diagnostics,
API, lifecycle/control sources, all48 root formulas and every grant stay intact.

No author build/test or project execution was performed. Next owner check:
fresh admission, exact s24/s47 generation AND replay; previously near-limit46,
all earlier event/success pilots and lifecycle regressions; then ALL48 mandatory
singleton replays. If a residual wire refusal remains, retain its exact counter
breakdown without changing any cap, gate, input or application requirement.

## Controls and bounded diagnostics

Lifecycle controls reconstruct twice, compare ALL output/input bytes, drop state,
retain/recheck input identities, reject malformed/missing/stale bindings and
exercise32 seeded stale-binding mutations. Noncanonical input bytes refuse rather
than being repaired. Existing map/readback, denied-write, wrong-byte, corrupt
contribution and nonempty-H weakening controls are reused, as are hostile
persistent ownership/fork/self-append/borrowed-header/record-map controls.

New controls cover ordered first-failure with arbitrary remaining tail versus a
wrong ordinal; distinct Int slot assignments versus their swap; each side's
independent prior-first retention and mapped sites versus illicit prior equality;
and all11 conjunction leaves versus an unprovable eleventh. These are symbolic
construction controls, not actual source executions, a generator-opening proof
or independent kernel validation. Controls do not implement a proof checker.
Expected invalid/unresolved negatives are quiet only for exact expected failure
classes/reasons; unexpected/resource/IO/internal failures retain diagnostics.
Stdout remains `status candidate`, `released ~`, randomizedBindings32.

Read-only bounded diagnostics retain goal ID, stage/site, literal D/H sizes,
search depth/work/proof-node/arena counters and unresolved-leaf operator tags.
P143 wire profiling counts the exact already-pruned/remapped canonical document
and D/H/B/argument/rule totals; unexpected failures print numeric retained-wire
breakdowns, not terms/values/paths or an oversized proof. Successful serialization
must agree with that byte count. New sites include application.imp-context,
application.leaf-prepare and application.leaf-prove. No timings are invented.

## Owner replay and open gates

Use the quoted manifest only in isolated build scratch; never replace protected
host wiring. Each program/library needs its OWN independently bound INPUT_PIN
for its exact selected source packet, not an executable digest or another pin.

```powershell
& $Start build memory_application_candidate $Candidate $CandidateInputPin
& $Start check memory_application_candidate $Candidate $CandidateInputPin
& $Start build memory_application_candidate_controls $Controls $ControlsInputPin
& $Start check memory_application_candidate_controls $Controls $ControlsInputPin
& $Start pack memory_application_candidate_library $Library $LibraryInputPin
& $Controls $Problem $Goals
& $Candidate $Problem $Goals $NewDirectory
& $Checker derivation "$NewDirectory/problem.trc" "$NewDirectory/goals.trc" "$NewDirectory/derivation.trc"
```

Library profile requires separate admission, not ordinary command start-check.
Check every exit before dependencies. Independently generate/compare the COMPLETE
P153 selection and bindings, attempt every mandatory singleton including both
opened premise and event rows and all four assemblies, then replay every exact
root with the unchanged kernel. Require kernel exit0, checked, released ~.
Retain input/build provenance, hashes, commands/times/exits and every refusal;
use first failures' bounded profiles to authorize focused follow-up, not a limit
change or a weaker formula. Also exercise missing CLI args/files, existing
output preservation and invalid kernel mutations of actual bytes/slots/reasons,
last premise, prior F, mapped site, clock, guard and frame. Index/coverage and
row-correspondence mutations must fail independent bundle comparison.

Physical representation, signed/raw wide decoding and full event codec,
operational/physical fault/site/clock chronology, allocation/heap identity,
grants/permission transport, other widths/classes, opaque state R/TS/TT mapping,
real execution/history/reachability, H10 and whole-compiler correctness remain
OPEN. Independently authenticated generator translation, exact source/CODE,
build/executable admission, kernel, host/runtime/hash/OS and environment remain
trust boundaries. Candidate construction and subset replay authorize no release.
