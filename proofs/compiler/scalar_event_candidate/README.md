# P33 scalar judgment to P59 event candidates

Untrusted ordinary Trame `!s2` construction for compiler source pin
`6080ea2d874b780df47a1633ca994de011b37029`. Only this folder is owned.
The public P33/P59 INTERFACE documents and supplied final P103 schema are
the interfaces. Independent implementations are not inspected or linked.
No protected source, earlier package, checker/evaluator or host wiring is
changed. Source/event/history/native refinement is not inferred.

## Exact final shared bridge profile

Only the actual supplied result sorts, in Bool,Word8,Word16,Word32,Word64,
Word128 order, are admitted. Each must have an adjacent SUCCESS then FAULT
pair: `scalar-event.bool.success/fault` or
`scalar-event.word<W>.success/fault`. Absent sorts may be skipped;
pointers, a third composition root and duplicate/reordered pairs refuse.
Signed and unsigned results share a Word sort and unsigned bit-pattern
payload, not a signed decoder. Complete actually-used sort/application and
excluded-row coverage remains independently producer-bound, not inferred
from which supplied mathematical roots can be proved.

D has exactly fourteen oldest-first entries:

~~~text
Bool Bool Value Value (Map Nat Value) (Map Nat Value)
Nat Nat Nat Nat (Map Nat Nat) Nat Int Nat
~~~

They are Ds,Dt,Vs,Vt,Fs,Ft,destination,opcode,sourceSite,targetSite,
SiteMap,clock,faultSentinel,index; newest indices are 13 through 0.
With Us=put(Fs,destination,Vs), Ut similarly, Ps=ite(Ds,Us,Fs), Pt
similarly, H is exactly site correspondence, eq(Fs,Ft), eq(Ds,Dt),
`(Ds and Dt) -> eq(Vs,Vt)`, `Ds -> eq(Us,Ut)`, then Ds on
SUCCESS or `Ds -> false` on FAULT. No arithmetic safety fact is added.
The latter P33 components are supplied exact judgments, not assumed event,
postframe/history equality, safety or successful source execution.

Each side constructs its event tuple independently: common opcode; its
own site; `ite(D,payload(V),faultSentinel)`; `D -> false`; false;
succ(clock). Word payload is uint(V), Bool payload is ite(V,1,0).
The common arbitrary Int sentinel is not a successful value. These total
abstract terms grant no permission to evaluate undefined source operands.
Fault and halt remain distinct, and the Nat clock is charged once.

SUCCESS has four clauses: exact P59 Match, eq(Ps,Pt), source destination
readback to Vs, and target destination readback to Vt. FAULT has six:
Match, eq(Ps,Pt), eq(Ps,Fs), eq(Pt,Ft), and per-side old-frame readback
at arbitrary index. All outer lists and Match's six fields are balanced
at floor(count/2), recursively. Match projects actual tuple fields; only
field1 applies SiteMap, exactly v3 in this D, not v0. No event equality is
assumed. This is the typed value-bank state projection, not a larger VM
state relation. Fault is local no-write/readback, not a whole-history
first-fault stutter or native-instruction fault theorem.

`event_profile.trame` constructs this fixed published schema as a data
profile gate and compares every received D/H/B literally. It does not
select sites, evaluate formulas or validate a proof. No supplied goal is
rewritten, repaired, weakened or skipped. The exact final goals Artifact
must bind the supplied raw goal bytes; output copies problem/goals unchanged
and binds the actual problem bytes. The entire shard must construct or
refuse before output creation. No application or excluded row is fabricated.

## Structural proof construction

`event_proofs.trame` reuses P01 data factories and the compact P66
context/lift/open helpers read-only. It constructs nodes for exact
hypotheses and conjunction projection, guarded implication elimination,
equality substitution/symmetry/transitivity and constructor congruence,
tuple projection, actual guarded ite branches and actual map lookup hit
or miss. A reversed unequal-key premise requires an explicit symmetry
proof. Payload equality follows through uint or the exact Bool ite; no
bit-pattern range or codec axiom is inserted.

Success value facts come from the supplied P33 success antecedent, including
transporting Ds to Dt with definedness equality. Success readback is a real
lookup at the identical destination. On fault the negative guard transports
to the target, reducing each postframe to its own retained frame; initial
frame equality then supports matching. The fault branch needs no value
equality. Site matching uses the actual correspondence read, and flags and
successor-clock fields remain in the constructed six-field proof.

There is **no orE, enum, Bool case-split or excluded-middle construction**
in this final profile. Both no-decidability branches remain independent;
there is no third composition theorem or hidden Ds-or-not-Ds premise.
The only closed evaluations constructed are explicit true and
false-implies-false. The implementation is bounded candidate construction,
not a local evaluator, rule checker, solver verdict or acceptance oracle.
Every retained rule and exact context must pass the separate installed kernel.

`event_pack.trame` retains precisely the selected roots' backward
construction dependencies and interns structurally identical steps after
premise-index remapping. This is data compaction, not proof checking. No
retained premise is omitted or interpreted, and previous checker results
are not used as axioms. Repeated field/hypothesis construction therefore
does not intentionally duplicate a full bridge per application site.

Bounds: at most 12 roots, 512 candidate facts per local context, 64 goal
levels, 48 normalization levels, 131,072 construction nodes, 32,768 retained
nodes, 64 million exact data-interning comparisons and 4 MiB canonical
output. No measured success within these limits is claimed. Final public
artifact compatibility, application-table binding and replay are pending.

## Standalone build, candidate CLI and replay

Every source path in `manifest.trc` is single quoted. Copy the full selected
relative closure into fresh private scratch, including unchanged host
entry and read-only P01/P40/P48/P66 data/constructor modules. No P33/P59
producer or proof-checker module is linked. Place this local manifest only
at the scratch tree's `bootstrap/host/tools.trc`, not the checkout.
Freeze source bytes, startup and settings:

~~~powershell
& $Start build scalar_event_candidate $Candidate
& $Start check scalar_event_candidate $Candidate $CandidateInputPin
& $Start build scalar_event_candidate_controls $Controls
& $Start check scalar_event_candidate_controls $Controls $ControlsInputPin
& $Candidate $Problem $Goals $Out
& $Controls $Problem $Goals
~~~

Use explicit executable paths and fresh private absolute output paths;
check each exit immediately. Each check needs its own program-specific
source INPUT_PIN from its receipt, independently bound to its frozen
source closure, not HEAD, another program's pin or only a product hash.
No build, control, candidate-generation run or checker replay is claimed.

Output is a fresh directory with unchanged `problem.trc`, `goals.trc`
and canonical compact `derivation.trc` without final LF. Stdout is only
a flushed candidate receipt, `released ~`; it is not acceptance.
Separately validate the exact P33/P59/P103 role, sort/application/exclusion
and source bindings, then replay each complete selected shard:

~~~text
recovery-verify derivation OUT/problem.trc OUT/goals.trc OUT/derivation.trc
~~~

Require exit zero, `format trame.derivation-result/1`,
`status checked`, `released ~`. Join every selected shard's check;
never substitute favorable construction output for actual bridge replay.

## Controls, lifecycle and open gates

The controls entry exercises repeatability, distinct output buffers,
mutation isolation and retention after dropping another candidate. It
tries eight deterministic pseudorandom changed-goal bindings, malformed
problem, missing goal bytes, unsupported exponent and refusal to invent
`P or not P` without a premise. Its passed receipt is only a construction/
binding control, not a proof verdict or allocation measurement. None has
been run here.

Also exercise a correctly rebound unsupported sort, third root, missing
or mismatched success/fault pair, wrong D/H/B/Match nesting, missing site/
frame/definedness premise, fault sentinel mismatch, wrong SiteMap offset,
a missing application/excluded row in the independent inventory, existing
output sentinels, and file/stdout write/flush/close failures. Proof negatives
should mutate a branch guard, lookup key, substitution binder, tuple field
or retained premise index; keep exact problem/goals and require separate
checker rejection of owned temporary mutated copies. Controls do not
replace independent source and application-table coverage selection.

M1 and core diagnostic formats remain distinct; unassigned M1 input index
65536 prints null. Captured parser/arena/result/path and compaction buffers
are released on ordinary caught failures. Exceptional shared allocation,
complete diagnostic reclamation and recoverable OOM lack a proved strong
recovery guarantee; stop after resource failure. Fatal host writes can exit
without cleanup; file failures may leave partial files in the newly
created owned directory. Use a private, non-concurrently-mutated parent;
no hostile filesystem-race protection is added.

Startup/compiler, OS, hashing and shared host/data adapters remain trust
inputs. Final artifact/table/exclusion coverage, actual P33 applications,
event construction and chronology, first-fault/history joins, heterogeneous
state/ownership, Word/Int correspondence, family coverage, caller
substitution, state/trace refinement, native lowering, full compiler
correctness and release remain separate explicit open gates.
