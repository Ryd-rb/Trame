# Staged native equality candidate

Untrusted !s2 constructor for P60's frozen public 19-root contract, compiler
source base 6080ea2d874b780df47a1633ca994de011b37029. The complete ordered
D/H/B contract is received, including all bit cases, banks, frame, closed
witnesses and double-negated coverage. No build, execution, checker replay
or complete 19-root acceptance is claimed. Unsupported shapes refuse the
entire package; no root, including nonvacuity, is skipped or assumed.

## Proof scope and unresolved bridges

The public model has unrestricted Word64 a0,a1,b0,b1 and nonnegative Int
residuals x0,x1. Source tests both lane equalities; target tests x0+x1<=0
and normalizes into (0/1,0). Equal, low-different and high-only-different
branches retain their explicit source and residual hypotheses. This is a
conditional staged result, not a total native EQ theorem.

Actual XOR residual/Word64 correspondence and bitwise-OR-zero iff both
residuals zero remain OPEN. Neither arithmetic bit truth tables, decoded
byte identity nor source/target result congruence discharges those bridges.
Source/target translation, actual XOR/XOR/OR/SETE semantics, lane encoding,
input establishment, eager definedness, memory rights and admitted build/
runtime/OS dependencies remain explicit trust gates. No target generator,
PE/code, independent checker or independent obligation implementation was
inspected or imported. No new proof rule or hardware interpreter is added.

## Reuse and construction

P42's data arena, symbolic congruence, branch/subst, functional lookup,
closure pruning, exact role binding and serializers are imported READ-ONLY
by the local manifest. The arithmetic helper imports only the existing
xbytes term-data, records and exact affine-witness construction modules, not its
literal evaluator or general prover. These producer modules share the
frozen arena/node/root/budget layout; changed dependency bytes need fresh
admission and replay.

The new gate layer constructs up to three unit-weight linear premises
(including the proved zero order) and exact nonnegative slack. Nonpositive
residuals prove the sum test; a positive residual plus other nonnegative
residual and the assumed sum test derive an explicit contradiction. Source
conjunctions/negations are proved logically. Derived gates are used under
local implication introductions and eliminated with their actual proofs;
none becomes an extra root hypothesis. P42 then transports whole symbolic
Word64 lanes and banks. Double-negated source-predicate coverage uses
explicit implication/or/and reasoning, with no double-negation elimination
and no assumed coverage disjunction. It is not unconditional total coverage.

Finite closed factories provide eval candidates for the four 0/1 instances
of a+b-2ab and a+b-ab, small literal lane equalities (0..4), Boolean
conjunctions and small integer orders. These are fixed mathematical
instances, not an evaluator, all-Word64 enumeration or proof of a native
bitwise bridge. Both the explicit C=1 OR factor and C=2 XOR factor from
the exact public bit terms are constructed. Reflexive/equality transport
and linear recipes handle open case statements only when their received
hypotheses suffice. Other witness values/groupings may stop unresolved.

## Exact selected families and remaining gates

Roots 0..7 are the four XOR then four OR Int bit cases with the two exact
input equalities and result/range conclusions. Roots 8..10 prove both
result equality and the expected normalized pair under the equal, low and
high-only branches. Roots 11..13 transport these to whole functional bank
updates. Root 14 is only the supplied non-destination lookup frame: its
context does not acquire Hbase, input/residual hypotheses or memory grants.
Roots 15..17 are positive closed witnesses (lo,hi)=(0,0),(1,0),(0,1), and
root 18 is exactly the double negation of the three source-input predicates.
These witnesses are mathematical nonvacuity statements, not sampled native
executions or proof that these bit patterns are admissible pointer/type
representations. There is no new wrapper variable or positive coverage
disjunction.

Mandatory open gates also include canonical limb decomposition/injectivity
and type correspondence for Bool/signed/narrow values and pointer identity/
offset. The Int sum is nonwrapping mathematics, not an emitted ADD. The
actual XOR/OR ZF effects, SETE with ZF=true, MOVZX EAX-to-RAX extension,
XOR EDX high-lane clearing and subsequent MOV preservation remain unproved.
So do bank backing, alias/origin/grants/ranges; fuel/check-bound, control,
events/continuations/hooks; compiler/C0 history and externally check-bound
product provenance; actual coverage/reachability. No machine code executes.
All 19 checked roots would still yield only a conditional mapping, unverified
provenance and null release; none silently closes these gates.

## API, ownership and budgets

r_nec_package(c,problem_raw,goals_raw) returns owned refs[3]: exact original
problem bytes, exact original goal bytes, and canonical derivation bytes
without a final LF. Drop once with imported r_nsc_package_drop; nil is
allowed. Inputs/context are borrowed, returned buffers do not borrow the
proof arena, and independent calls have independent writable state.

All ordered Artifact roles are retained, including compiler-module roles;
the complete role count is bounded by the original problem byte length,
not by the separate 128-goal cap. Both inputs and output are capped at
4 MiB. Root limits remain 32 domain entries/64 hypotheses, 32,768 nodes,
2,000,000 construction ticks, proof depth 48, structural depth 128 and
64 order facts. Host/kernel limits also apply. Resource failure is terminal;
strong recoverable-OOM cleanup is not proved for every temporary allocation.

CLI: native_equality_candidate PROBLEM GOALS NEW_DIRECTORY. It binds the
final goals Artifact, compares constructed root sequents with the received
ones, retains their entire proof closure, rechecks file identity/bytes and
refuses existing outputs. Writes/flush/close and stdout flush must succeed;
require exit 0 plus the candidate receipt. Failed outputs carry no authority.
Use frozen inputs and a privately owned parent against path replacement.
All subject, scope and role contents require separate independent admission.

## Refreeze after dependency-closure refusal

The coordinator reported P64-01 host error 55, module 21 byte 1970, at
records.trame's call r_xbc_shift(p,x,0,0). The arithmetic-helper group now
explicitly includes xbytes_candidate/terms.trame before records.trame and
linear.trame for BOTH programs. Its four-argument shift and the remaining
imported term/record/affine helper declarations and call sites were reviewed
read-only. No shared library, proof recipe, goal or scope premise changed.
This dependency refreeze has not been built or replayed by this writer;
both programs require fresh program-specific source INPUT_PIN receipts.

## Reproduction and controls (not yet run)

Copy the manifest-selected relative files to a fresh private scratch root;
put this manifest at scratch bootstrap/host/tools.trc only. Never edit a
protected manifest. Freeze every selected source and admitted startup.
Use each program's OWN INPUT_PIN from its build receipt, independently
bound to its manifest/source closure, not the product hash or the other pin.

~~~powershell
& $Start build native_equality_candidate $Candidate
& $Start check native_equality_candidate $Candidate $CandidateInputPin
& $Start build native_equality_candidate_controls $Controls
& $Start check native_equality_candidate_controls $Controls $ControlsInputPin
& $Controls $Problem $Goals
& $Candidate $Problem $Goals $NewDirectory
& $Checker derivation "$NewDirectory/problem.trc" "$NewDirectory/goals.trc" "$NewDirectory/derivation.trc"
~~~

Use a separately trusted absolute startup (not a shell alias), fresh paths
and an independently selected read-only checker, never one from this
manifest. Check each exit before dependent work. Regenerate/compare all
independent problem/goals/scope artifacts first. Replay requires exit 0,
format trame.derivation-result/1, status checked, released ~. No release
authority follows and the bridge gates remain open after successful replay.

Controls repeat complete construction and exact byte comparison; preserve
input bytes; drop/recreate packages; refuse malformed problems, missing
(empty) goals and 32 seeded stale-binding mutations; and require unresolved
for false with no hypotheses. Unexpected failure kinds do not count as
successful rejection controls. These are producer lifecycle controls, not
an independent proof verdict. Separately exercise missing CLI arguments
and an existing destination, preserving it. Checker negatives should remove
a required residual premise, change a lin slack, swap a selected output,
remove a root/witness or unlift a subst template, keeping original binding
inputs fixed. Require independent rejection, not accepted or unresolved.
