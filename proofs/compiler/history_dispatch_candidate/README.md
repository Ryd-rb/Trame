# Conditional history dispatch candidate

Untrusted P112 producer, owned only in this directory of
private/proof-certificates-6080. Frozen compiler reference:
6080ea2d874b780df47a1633ca994de011b37029. Only the five public
.trame-build/proof-p111-01/Selected/goals-0..4.trc were inspected there;
no independent generator/checker implementation was inspected or modified.
No author builds, tests, program execution or kernel replay were run.

Supervisor evidence on preceding P112-07: s0..2 pass including lifecycle controls;
s3/s4 remain OPEN. The experimental clock factor exceeded its boundary budget and
grew complete derivations to8246580/9148599 bytes. Earlier production without the
pilot measured7670609/8572628, already over the unchanged4MiB limit. Current
P112-08 removes that experiment and its production ceilings, restores the original
complete step/prefix construction and retains accurate retained-wire buckets.
No current build, replay or new wire total is claimed by this author. The three
small roots retain their exact targets/constructors; both expanded targets remain
unchanged and explicitly refuse over-budget wire rather than returning a partial
or weakened proof.

## Interface and mandatory roots

The quoted-path local manifest defines separately built programs:

```text
history_dispatch_candidate PROBLEM GOALS NEW_DIRECTORY
history_dispatch_candidate_controls PROBLEM GOALS
```

Each invocation accepts ONE independently selected singleton and its real exact
problem-to-goals binding. All five are mandatory for the P111 package:

0. history-dispatch-lookup-guards
1. history-dispatch-paired-family
2. history-flag-tag-decidability (unchanged P101 statement; no duplicate credit)
3. history-dispatch-strengthened-step
4. history-dispatch-prefix

Output is candidate-only problem.trc,goals.trc,derivation.trc. The first two are
independent owned copies of received bytes, not normalized or rewritten. The
canonical derivation has one exact selected root, a real problem reference,
all reachable dependencies and no final LF. Standard receipts bind role/length/
digest, retain released ~ and do not approve a proof. Shared P65/P69 IO retains
simulation/history diagnostic vocabulary. Unsupported, malformed, missing,
mixed-family or over-budget inputs refuse; no selected root is skipped.

The expanded D20/H15/B is unchanged. Original H3/H4 are NOT premises. There is
no class membership, assumed coverage, assumed done decidability, arbitrary
Boolean split, new root hypothesis or receipt-based theorem import. The independent
P111 input gate must still authenticate the actual original source/CODE evidence;
proving a different rebound theorem cannot authenticate frozen source linkage.

## Pinned persistent-data opt-in and compatibility boundary

The supervisor authorized read-only reuse of the frozen producer-owned module:

```text
proofs/compiler/concrete_run_candidate/persistent_data.trame
sha256 8164c4e290893ebf754e217bfe2848a7b1adc1cb93bd416070981eb0f33e88b4
```

Its bytes were hashed and matched that exact pin. Only this manifest switches
from bootstrap/recovery/trame/proof_values.trame to that module; no shared source
was edited. All30 original public function names, result types and parameter
signatures match; the replacement adds only its two private sharing helpers.
The proof-context/arena layout, node stride, scalar fields, structural equality,
canonical interface and deep cross-arena copy contract match the existing callers.
This is untrusted producer data storage, not an installed kernel rule or checker.

The mutation audit covered the exact manifest closure and reachable P112 path:
list mutations use r_p_push on fresh/owned roots, or r_tc_append/r_p_append copies;
borrowed r_p_at children are read-only inputs. These APIs use copy-on-write for
same-arena shared record-free lists and REFUSE direct mutation of a published
borrowed child. Lists containing records take the non-sharing/deep-copy fallback.
Direct r_node_add uses in both reachable-transfer paths target fresh row/premise
nodes and the mutable UNPUBLISHED proof-node accumulator. That accumulator is
never copied/published during appends: marking and wire streaming only read it.
Record builders mutate unique record instances; record copies are not shared.
Scalar payload writes target fresh nodes. No caller treats proof-node field16
as a source span or mutates a published scalar; parser source spans remain in
separate parser arenas. Arena teardown frees each allocated node/payload once,
not recursively through shared list edges. Cross-arena transfers still copy
headers/payloads, so temporary source arenas can be dropped safely.

This supports the opt-in for these audited callers, NOT arbitrary raw-node mutation
or a blanket replacement guarantee. Future caller changes require re-audit. The
module's live immutability guards are not bypassed or weakened. A guard refusal,
work limit, cap or output difference remains a failure, never an exception to
proof checking. The exact8M/32768/4MiB and work limits are unchanged; sharing walks
may consume the same bounded operation budget rather than resetting it.

Added mandatory controls exercise both-direction root forks, refusal of direct
borrowed-child append with unchanged snapshots, legal owned child-fork append,
mutable record-containing deep-copy isolation, and cross-arena copy followed by
source-arena destruction and later mutation of a destination fork. The previous
six dedicated negatives and all shared lifecycle/binding/replay controls remain
intact. These controls are IMPLEMENTED but were not executed by this author.
Supervisor must run them and all five exact kernel replays before runtime
compatibility or size improvement is claimed. Exact hdwire and hdprof diagnostics
are unchanged; reduced arena allocation must not be confused with smaller wire.

## Construction and the reduced-variable step

Read-only dependencies supply factories, compact serialization, binders/equality,
P69 active-update/stutter/induction, P95 direct connectives and P101 tag enumeration.
No old candidate callback/CLI, independent generator, checker or oracle is imported.

ordinal/lookup construct the closed Word8-to-Nat ordinal witness with all256
ascending Eval/SomeI cases and enum, then a genuine Nat-inductive finite-point/
unbounded-last-interval partition. Both balanced literal lookup columns are read
separately. Their derived1..256 leaf count/partition/families are checked; overflow
or actual mixed-family literals refuse. Unused tags alias the actual last paired
class, without asserting that such tags identify legal runtime rows. Existential
Nat witnesses and exact substitution prove the paired family. No identity
translation, finite sampling or tag-range premise is assumed.

witnesses derives flag dichotomy from the real constructed P101 tag enum and
four supplied representation equations, retaining simultaneous fault/halt tag3
and all other tags. It derives guarded dispatch family from BOTH actual lookup
equalities. shapes lowers three unused tag domains for P69's exact local update,
curries its actual local premises, generalizes n and binder-safely lifts back.
Synthetic old coverage/dichotomy terms are signature data, never root assumptions.

**P112-05:** connective reasoning now lives in a CLOSED22-Bool helper, not under
copies of the large map/history hypotheses. Its variables, in declaration order,
are LT,Inv,NextInv,S,T,DS,DT,TermS,TermT,NextDS,NextDT,RelatedNow,Sstep,Tstep,
RelatedNext,Match,F0..F5. S/T denote the FULL per-side law conjunctions. Define
Active=not DS and not DT, Stutter=DS and DT, six active cases Active and Fk,
original balanced coverage, Dich=Dec(TermS) and Dec(TermT),
Star=Inv and (Dec DS and Dec DT), NextStar analogously, and
Outcome=(Active and (RelatedNext and Match)) or Stutter.

The helper's sixteen temporary premises, in exact order, are:

```text
0  Inv -> S -> T -> Dich -> Outcome -> (NextInv and Match)
1  Star
2  LT
3  S and T
4  Dich
5  DS = DT
6  RelatedNow and (Sstep and Tstep)
7  NextDS = (DS or TermS)
8  NextDT = (DT or TermT)
9  Active -> balanced-or(F0..F5)
10..15  the six original local family implications, with exact Common/case shape
```

Its result is NextStar and Match. It uses ONLY supplied done decidability from
Star, guarded orE, the exact family join, the proven update contract, actual
Boolean recurrences and constructive decidability composition. All sixteen
premises are discharged; all22 variables generalized. No arbitrary Bool enum or
excluded-middle rule is introduced.

The actual history terms instantiate these22 binders. The REAL P69 update
contract is applied first in EMPTY H. Only the remaining fifteen premises are
then cut under original H15 plus LT/Star: each is projected from the actual Inv
and ordered side laws, derived from flag/dispatch support, or instantiated from
the six retained family laws. Every temporary premise has a constructed proof;
none becomes additional final H. This avoids transporting actual large history
terms through the interior connective proof and avoids the old engine curry/cuts.
The original exact successor result is structurally checked before closing LT/n.

prefix proves Star(0) from retained H0 (including false done), applies real Nat
induction directly to expanded Star, and projects original Inv/Match. No map
comprehension, new prefix-map premise, trace equality or active-only restriction
replaces the exact original finite-prefix B.

## Reachable transfer, ownership and budgets

transfer constructs flag support, paired lookup and the closed Boolean skeleton
in temporary contexts (kinds0/1/2), marks actual dependencies with P69 marking,
and copies ONLY reachable nodes into the main DAG with topological premise
renumbering and exact rule/argument/D/H/B copies. It then frees the entire
temporary arena AND its sequent-key cache. These are fresh owned copies, NOT a
borrowed/zero-copy emitter adapter. All actual proof nodes stay in the same
final record; no helper filename, proof file or acceptance receipt supplies a rule.
Initial Star is now constructed directly, not transfer kind2.

The main+temporary compact-record total shares the unchanged8000000 bound:
temporary capacity=8000000-mainUsed while constructing; main capacity=
8000000-tempUsed while copying. Work budgets carry through construction, marking
and copying without reset. Main proof-node limit32768, transport4194304, and
installed parser/work/fuel limits are unchanged. Cleanup restores main-only
capacity after dropping the temporary context, on success OR refusal. The old
update helper is deliberately not wrapped because its read-only nested P69 imports
have their own shared-bound restoration; no nested outer-arena accounting is assumed.

## Exact retained-wire sizing and refusal evidence

wire.trame sizes the completed reachable DAG before final serialization. It uses
the EXISTING canonical formatter with one bounded per-node buffer, the actual
renumbered premises, exact received root ID and REAL problem-reference bytes.
It counts separately D,H,B,arguments,node syntax,inter-node spaces and complete
outer framing/binding. No alternate proof checker/evaluator or larger output
buffer is introduced. Proof data is neither printed nor retained as diagnostics.
After sizing, the existing P69 bounded stream writes the canonical derivation;
its final byte length must equal the exact count or construction refuses.
This adds bounded sizing work, without resetting/increasing either work budget.

The additional conservative full-package gate remains:

```text
len(exact problem) + len(exact goals) + len(complete derivation) + 4096 <=4194304
```

4096 reserves the full binding receipt; generation receipts already have that
buffer bound and the fixed three-reference controls receipt is smaller. Normal
receipts contain role/length/hash references, not embedded copies. The raw
problem/goals are separate output files; their FULL bytes are counted as well.
No unspecified outer embedding format is invented or claimed sized. A reserve
refusal is not an impossibility proof: conservative unused receipt bytes can remain.

A sizing refusal appends **hdwire/1** NUMBERS ONLY: complete flag, retained-node
count, node bytes, D/H/B/argument/syntax sums, largest node, framing/separators,
complete derivation bytes and full raw-package-plus-receipt bound. complete=1
means the entire actual wire was counted; complete=0 means only completed rows
were counted before another bounded formatter/resource refusal. Such partial
numbers are lower bounds, never a successful full-size estimate. Each per-node
buffer still has the same4MiB cap: an oversized single node already cannot fit.
The sizing report formatter is bounded4096 bytes and best-effort. No new retained
wire total is asserted until the supervisor executes this revision.

Existing **hdprof/1** retains9472 fixed counter bytes,93 span rows and3 transfer
summary rows; its failure-only formatter is bounded32768 bytes. Successful
profiling uses only counter/snapshot reads/writes. Counter headers include actual
main arena/node pressure, budget remaining, failure-only cache key byte lengths
(not contents), D/H sizes and annotated binder/expansion/emit/cut requests.
They are not timings, reachable-node/liveness counts or proof acceptance evidence.
Span rows are inclusive; do not sum overlapping parent/child deltas:

```text
[point entries completions last_arena_entry completed_arena_delta_sum max_completed_arena_delta last_nodes_entry completed_node_delta_sum max_completed_node_delta last_qwork_remaining completed_qwork_used_sum last_pwork_remaining completed_pwork_used_sum]
```

For an unfinished span, use failure-header counters minus its last entry counters;
subtract remaining budgets in the opposite direction. Wrapped-call arguments are
constructed before the inner call span; surrounding regions include that cost.
Imported helper internals remain read-only; surrounding deltas include their cost.
Request counters cover annotated P112 operations, not all imported recursion.
Transfer summaries are:

```text
[kind calls status temp_arena_used temp_arena_cap temp_nodes marked_nodes imported_nodes main_before main_after temp_phase temp_point temp_point_ended]
```

Status0=in progress,1=completed,2=refused. Transfer point78=flags,79=lookup,
80=Boolean skeleton. Main phases230=witness elimination,550=final reduced cut,
560=closed Boolean construction,565=closed instantiation,570=exact wire sizing,
600=initial,620=induction,640=prefix projection. Original granular phase230 points
20..39 and numeric helper counters remain in source. Neither diagnostic emits
terms, values, names, source bytes, digests, cache contents or memory addresses.

## Retained H/B partition and measured limitation

buckets.trame assigns a provenance byte to every constructed proof-node ID.
Metadata is33112 fixed bytes per main producer context and is explicitly freed;
it is not proof arena storage and increases no proof, node, work or wire cap.
Only marked RETAINED nodes contribute. A cached node keeps its creation bucket.
The buckets are a DISJOINT exhaustive partition:

```text
0 unclassified
1 update: old active/stutter/update closure construction
2 flags: tag/representation support (or the finite flag root)
3 lookup: complete paired lookup support, including its local Nat partition
4 composition: the closed22-Bool helper
5 applications: history specialization, primitive fact projections, boundary cuts
6 induction: initial/history-prefix induction and projection
```

This is construction provenance, not rule classification: a local ind inside a
lookup remains lookup. Transfers use destination creation ranges; no borrowed
metadata or source values are used. Unknown ranges remain explicitly unclassified.

hdwire/1 reports partition_verified and partition_totals, plus seven rows:

```text
partition_totals = [nodes node_bytes H_bytes B_bytes D_bytes argument_bytes]
buckets = [[bucket nodes node_bytes H_bytes B_bytes D_bytes argument_bytes] ...]
```

All SIX partition sums must equal the unchanged global retained-node totals or
construction refuses. Framing/separators remain separately counted exactly;
full derivation/package totals are not replaced by bucket estimates. Partial
sizing leaves partition_verified=0. Bookkeeping emits NO proof nodes and changes
no retained wire. Numeric diagnostics remain bounded and print no proof data.

**Removed pilot limitation:** the conditional paid-clock equality factor itself
used21 retained nodes/4617 bytes, but its specialization and exact boundary graft
used90 new retained nodes/575881 bytes, including512848 H bytes, exceeding its
experimental512KiB ceiling. Its full original update proof was still required
for other fields, so this was growth, not compression. The experimental module,
production call, uncached boundary emitter, metadata subsets and pilot budget
checks are removed. Findings do not count as a separately checked factor or either
expanded theorem. All original controls and the ordinary4MiB refusal remain.
Further context reduction requires a separately approved change and fresh replay.

## Supervisor replay and controls

Freeze the complete manifest/source closure, startup, settings and exact input
bytes. Build/reconstruct BOTH program IDs independently in isolated scratch host
wiring; never install or edit protected wiring. Independently record program-specific
INPUT_PIN and CONTROL_INPUT_PIN from each OWN build receipt. No pin value is
asserted without those receipts; branch HEAD, a product hash and the other program's
pin do not substitute. Run candidate and lifecycle controls on EACH singleton,
using fresh directories, then separately replay every exact artifact:

```text
recovery-verify derivation NEW_DIRECTORY/problem.trc NEW_DIRECTORY/goals.trc NEW_DIRECTORY/derivation.trc
```

Require exit0,trame.derivation-result/1,status checked,released ~; record exact pins,
commands, start/end, statuses, actual artifact lengths, wire counters and failures.
No such current evidence exists from this author. Helper success alone cannot close
either expanded root; all five exact replays remain mandatory.

Existing dedicated controls retain refusals for mixed opcode family, changed P101
terminal statement, unsupported guard predicate, absent/incomplete final premises
and empty selection. Shared mandatory controls cover16 pseudo-random binding
corruptions, malformed/missing/appended input, unsupported bound root, repeated
ownership, mutation/drop isolation, determinism, post-refusal recovery, identity
rereads and output readback. Their passed/released~ receipt is not kernel acceptance.
Independent rebound negatives must also change opcode/side/partition, tag3/flag
field, interval/dispatch guards, side/family clauses, saved terminal/clock data,
induction bounds or B. Require refusal or independent kernel rejection. Even a
logically valid same-family mutation must fail the ORIGINAL P111 source/CODE gate.

## Conditional factorization and OPEN application gates

If exact full replay still exceeds a cap, report hdwire/arena evidence unresolved;
never weaken H/B or count separately checked components as the parent. A useful
independently selected, noncircular fallback would expose: (a) the exact local
update contract Inv,S,T,Dich,Outcome |- NextInv and Match; (b) guarded flag support
from the four representation equations; (c) guarded dispatch family from BOTH
lookup equations; and (d) retained H0 |- (exact strengthened step -> exact original
prefix), with initial done decidability derived, not assumed. D is the actual
original D20 (plus n for the local component); all bodies are the exact subterms.
These are proposals for an INDEPENDENT obligation author, not new accepted roots,
not CLI additions and not a proof import mechanism. The present producer still
aims to compose actual nodes and replay the unchanged complete five-root package.

Any logical replay closes ONLY conditional sequents. Actual active PC/event-to-row
and K-to-class correspondence, separate source/target sites and SiteMap meaning,
real flag representation, ordered transition equations, local preservation,
real states, source/emitted-code linkage, memory/ownership, eager definedness,
chronology and progress remain OPEN application dependencies. Complete/cold-site
inventory and use bindings remain the independent generator's obligation; this
producer assumes no reported site/class count. No compiler-wide, execution,
performance or release claim follows. Startup/compiler/host/OS and kernel semantics
remain trust inputs. Identity rereads require private quiescent parents, not
privileged path defense. Resource exhaustion is not strongly recoverable; discard
that process. Supervisor owns final acceptance, retention and cleanup.
