# P122 public invocation event / clock / stack cut interface

Author sources, UNBUILT/UNTESTED. No derivations, trusted rule, peer proof import,
execution/provenance receipt or release claim. P27/P57/P59/P72/P96/P99 stay frozen.

## Commands and mandatory execution protocol

Build invocation_event_obligations and invocation_event_cases from local tools.trc
in scratch, with separately admitted program-specific input pins. Optional library
program invocation_event_library has its own independent packet pin. Never replace
the original host manifest. Run from original root, each line a fresh process:

```
NEW_cases.exe
NEW.exe recheck-call compiler.trc COMPLETE-TCODE01 PEERS
NEW.exe recheck-pointer compiler.trc COMPLETE-TCODE01 PEERS
NEW.exe selected compiler.trc COMPLETE-TCODE01 PEERS NEWDIR
NEW.exe check_selected compiler.trc COMPLETE-TCODE01 PEERS NEWDIR
```

PEERS/call and PEERS/pointer are ORIGINAL complete selected P27/P57 outputs.
Rechecks invoke their unchanged full regeneration+exact comparison APIs, not hash
or success-flag substitutes. The supervisor must pin tools/all inputs, log every
invocation and enforce unchanged inputs across all stages, retrying ALL after any
mutation. The join/generator cannot attest external process execution: that and
regenerated-byte identity remain OPEN inside it. No invented receipt/auth parser.
P99's typed data join is reconstructed read-only, not its ledgers treated as proofs.

## Precise sorts and uniform D

V = [Tuple Nat [Word 128] [Word 64] Bool], K=[Map Int V].
Frame = [Tuple Int Int Int Int K Int], fields caller/resume/destination/expected
result count/OWN saved bank/block. M=[Map Int Frame].
Event=[Tuple Nat Nat Int Bool Bool Nat], opcode/site/payload/fault/halt/paid.
Payload(k)=[Tuple Int [Tuple Int V] ...], exactly k ordered tagged values after
arity. For k=0 it is the nonempty one-field [Tuple Int]. No empty product or
heterogeneous-tuple-to-Int cast exists. Codec=[Map Payload(k) Int].

D (oldest first), exactly52 entries for each five-cut root:

```
0 MS:M,1 MT:M,2 BS:K,3 BT:K,4 RS:K,5 RT:K,6 CS:K,7 CT:K,
8 d:Int,9 dstS:Int,10 dstT:Int,11 callerS:Int,12 callerT:Int,
13 resumeS:Int,14 resumeT:Int,15 calleeS:Int,16 calleeT:Int,
17 entryS:Int,18 entryT:Int,19 expectedS:Int,20 expectedT:Int,
21 blockS:Int,22 blockT:Int,23 siteS:Nat,24 siteT:Nat,
25 SiteMap:[Map Nat Nat],26 paidS:Nat,27 paidT:Nat,
28 clockS:Int,29 clockT:Int,30 OSS:Int,31 OST:Int,
32 doneS:Bool,33 doneT:Bool,34 firstS:Event,35 firstT:Event,
36 live:Int,37 regLimit:Int,38 frameLimit:Int,39 transferLimit:Int,
40 active:Int,41 faultOpcode:Nat,42 tags:[Map Int Int],43 Codec:Codec,
44 frameQuery:Int,45 bankQuery:Int,46 preStatusS:Int,47 preStatusT:Int,
48 currentWordS:Int,49 currentWordT:Int,50 needS:Int,51 needT:Int
```

needS/T are independently computed maximum referenced local index+1, or zero
for no locals, not a supplied evaluation-success flag. actual local indices and
literal values remain in the exact referenced typed join. Input typed-carrier /
operand evaluation and physical state embedding are separately OPEN bridges.
Shared d/live/limits/active are coordinates of the proposed INPUT cut relation,
not assertions that actual source/target counters already correspond.

## Exact constructive notation

All arithmetic is Int; all indexes below are z-string literals. P59 paid uses
Nat succ, not completed clock or integer add. Constructors are expanded before
kernel checking. Used profile arity k comes ONLY from actual CALL arguments or
RETURN operands; initially k<=16 and CALL result count<=16. Larger sites remain
in the scope index with explicit open reason, never truncated or dropped.

U(B,R,a,k) is P96 rb_update(p,k,B,R,a,false): ascending exact puts at add(a,z(j))
with read(R,z(j)), j=0..k-1. It is not a result-bank equality premise.
F(side)=tuple(caller,resume,dst,expected,B,block).
Save(side)=put(M,d,F(side)); Parent(side)=read(M,d-1).

Banks: mode0 U(C,R,0,k); mode1 U(get(Parent,4),R,get(Parent,2),k);
mode2 B; mode3 B; mode4 get(Parent,4).

Successful payload is read(Codec,tuple(k,tuple(tags[0],value0),...)).
Mode0 values are read back from its newly written argument bank at add(0,z(j));
mode1 from its updated caller bank at add(Parent.dst,z(j)); mode2 from R at
add(0,z(j)). These exact add-zero constructors are retained. Empty k still
encodes tuple(0). Modes3/4 payloads are explicit fault Int3/4, no return values.

Event(side) = tuple(op,site,payload,fault,halt,succ(paid)), where op is33 for
mode0,3 for modes1/2/4, and faultOpcode for mode3. fault is modes3/4; halt only
mode2. terminal = fault OR halt. Match is P59's six ordered field equalities,
except field1 compares SiteMap[source.site] with target.site.

Computed successor Cut is the actual tuple:
[depth function word bank rawStack status completedClock paid OS done first].

| mode | depth | function/word | bank | rawStack | status | completed clock |
|---|---|---|---|---|---|---|
|0 CALL entry|d+1|callee / entry|argument U|Save|0|clock+1|
|1 nested RET|d-1|Parent.caller / resume|caller U|M|0|clock+1|
|2 outer RET|d-1=-1|caller / currentWord|B (no caller write)|M|0|clock+1|
|3 precommit refusal|d|caller / currentWord|B|M|3|clock+0|
|4 late RET arity fault|d-1|Parent.caller / resume|Parent.bank (NO result copy)|M|4|clock+1|

The remaining Cut fields are succ(paid), Event.payload, terminal, and
ite(terminal,Event,oldFirst), respectively. Thus EVERY active fault pays a P59
event even when completed-instruction clock does not increment. Nested RET does
not terminate. Outermost halt is distinct from a fault, despite both being first
terminal observations. No unqualified future callee semantics appears.

## Ordered H and B

Actual singleton goals files are the exact D/H/B authority. H, in construction
order, contains:
- source and target not-done / preStatus=0, alternating by side;
- paired dst,caller,resume,callee,entry,expected,block,paid,clock,OS equalities;
- mapped site equality; 0<=d,0<=source completed clock;
- live,regLimit,frameLimit,transferLimit,active nonnegative, active<=live<=regLimit;
- modes0/1/2 only: read(RS,z(j))=read(RT,z(j)), ascending j. These are current
  evaluated operand correspondences, NOT a whole callee output contract;
- d+1<=frameLimit; per-side nonnegative need, and need<=active (conditional on
  k<=transferLimit for precommit refusal);
- modes0/1/2/4: k<=transferLimit and k<=regLimit-live for CALL, or
  k<=regLimit-(live-active) for RETURN;
- mode3: faultOpcode=33 OR faultOpcode=3; and the explicit resource refusal:
  k>transferLimit OR (isCall AND frameLimit<=d+1) OR
  k>regLimit-ite(isCall,live,live-active). No unrestricted Bool split;
- profile caps: regLimit<=65536,frameLimit<=256,transferLimit<=256;
- mode0: d+1<frameLimit; mode2: d=0;
- modes1/4: d>0, paired Parent fields0/1/2/3/5, 0<=Parent.dst<=live-active, and per-side
  Parent.expected=k (mode1) or its explicit negation (mode4);
- currentWordS=currentWordT (independent original-word / decoded-word binding).

B is the balanced conjunction, in source construction order, of:
1. Match of the two constructed events.
2. Equal Cut projections0/1/2/5/6/7/8/9: depth, function, next word, exact status,
   completed clock, paid, OS and done. Whole banks/stacks are NOT equated.
3. Equal event payload / paid; terminal implies first-terminal Match and its
   source payload/paid equal the corresponding current OS/paid.
4. Paired completed clocks after the actual mode-specific increment.
5. For each side: mode0 save/readback and arbitrary lower-frame preservation;
   modes0/1 exact ordered bank readback for every result/argument j; event.fault
   iff computed status is nonzero; Cut.done equals fault OR halt; modes1..4
   preserve every raw stack slot, including consumed inactive slots. Modes2/3/4
   also project the untouched own bank / restored parent bank explicitly. CALL also
   preserves its own saved caller bank; updated banks preserve all queried slots
   in [0,destination), without assuming caller banks are equal.

6. CALL proves live+k<=regLimit and d+2<=frameLimit and conditionally transports
   any already-related lower frame. Nested RETURN proves others+k<=regLimit
   and conditionally transports any already-related preserved caller prefix.

No final event, final state equality, Match, restored-state equality or peer
proof conclusion is in H. New tuple projections expose actual constructed cuts;
no expression is offered as a separately decoded target equal to itself.
Unrestricted value aliases are retained: each ordered put/readback returns the
entire V; equal inputs remain equal by substitution, with no distinct-value or
physical no-alias assumption. B/BT and C/CT may differ outside written slots.

### Sixth family: conditional codec injectivity

For each used k, D=[Payload(k),Payload(k),Map Payload(k) Int,Map Int Payload(k)],
oldest first a,b,C,Dc. H=[Dc[C[a]]=a,Dc[C[b]]=b].
B=(C[a]=C[b] -> a=b). This is only the two-roundtrip entailment, not an actual
codec/decoder construction or an assumption of equality of real observations.
No main cut uses its reverse conclusion. Realization / roundtrip existence are
separate mandatory OPEN residuals, not supplied facts or proof imports.

## Named residuals, not hidden assumptions

Each is separately named in dependencies.trc and in the scope ledger:
observation-reconstruction; codec-realization; codec-roundtrip-existence;
terminal-record-mapping; P59-state-int-embedding; P59-case-coverage;
operand-active-prefix; operand-evaluation-representation; fuel2; invalid-local4; invalid-callee1;
post-entry-call-fault; instruction-allocation-profile; ISA; authority;
reachability; termination; over16.

The concrete independent recovery interpreter commits RETURN before decrementing
frame depth, then checks expected result arity only for a nested return. The
late-fault cut preserves this partial effect, not an invented rollback. CALL
checks input evaluation, frame/ordinal/register capacity before commit, then
enters; post-entry discrepancies remain separately OPEN. This profile uses
preallocated interpreter frame/register/transfer storage: it does not establish
native physical allocation success or the effects of an allocating callee.
Host allocation failure while generating this package is unresolved, never
reinterpreted as a proved program fault. Invalid operand-local4 and fuel2 are
not concealed as impossible; outside these five cuts they remain OPEN cases.

The raw interpreter wire has a separate terminal255 record. No goal silently
identifies that record with P59 opcode3, or identifies paid with raw completed
ticks. Observation reconstruction must prove the ordered commit/terminal mapping,
first-observable boundary, and type-sensitive payload codec at the actual run.
Full P59 R over Int states, OS/done/first histories, case coverage and unreachable
claims remain OPEN. P72/P96 ledgers are not kernel proof imports. Their read-only
sort/update constructors are reused; an independent author may instantiate exact
prior lemmas only through checked derivations, never as new H facts here.

## Exact coverage and kernel handoff

All original parts, original manifest/partition and separately selected complete
CODE are retained and bound. compiler.trc SHA256 is enforced by unchanged P27:
1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff.
Actual complete CODE is byte-compared against independent source words before
separate decoding. No reconstructed-only substitute can receive producer credit.

P99 reconstructs its exact complete typed data join and original goal/problem
locations without reading proofs or accepting verdict flags. Its join.trc and
subordinate rows retain original source spans, typed locals/literals/aliases,
callee import/contract, independent destinations and exact argument/result order.
This is the reused inventory, not a second giant CALL/RETURN matrix.

coverage.trc adds thin invocation-sites-N.trc partitions. Each row is:
[global-site-index fi bi ii op k source-result-count sourceWord targetWord
 mode-goal-links scope-status call-metadata-or-null [needS needT]].
Mode links are [mode original-transport-goal-id]. CALL metadata is
[sourceResume targetResume sourceEntry targetEntry sourceDst targetDst
 sourceCallee targetCallee], taken from actual decoded boundaries, not word+1.
RETURN caller/resume/destination come from Parent at runtime, never the returning
function substituted as its caller. Every CALL/RETURN, including cold, is retained;
>16 rows have empty links and explicit open status. Other opcodes remain in P99's
complete site census, counted separately. No expected site/arity totals are used.
Counts=[all-sites calls returns over16-sites other-sites unused-zero].
Profiles are first-encounter ordered [mode k exact-goal-id], deduplicated by exact
sequent interning. Initial shape cache is bounded; exhaustion refuses, not drops.

The kernel files are ALL mandatory singleton goals-0.trc/problem-0.trc through
N derived from the exact profile set (no hardcoded root count). Goals files are
bare !1 [[transport-K [D H B]]]; problem files are bare ordered Artifact arrays.
The nine common non-goal roles are originals/partition/manifest/modules/selected
CODE/coverage/dependencies/shards/roles as the unchanged P27 helper specifies,
then exact role goals LAST. Indexes pin every subordinate actual byte count and
SHA256. Peer roles remain peer-local namespaces. roles.trc pins unique paths,
shards.trc gives exact root/pair lookup; generic max_goals16 is only an upper
ceiling while each actual shard contains ONE root. No circular problem hashes.

Run the installed kernel against EVERY exact indexed pair and independent
DERIVATION-N. No derivations are emitted here. All source/host closure, public
interfaces, own manifest/source and raw peer/input bytes are counted/hashed and
revalidated before/after output. Code snapshots do not attest running binary
provenance. No authority follows from a data join or a proven local sequent.
New generated compact records have no BOM/final LF; copied original bytes retain
all bytes. Existing4MiB records/source/CODE,64MiB package,4096 members,1024 modules
and installed kernel/host limits remain. A singleton oversized root stays whole
under the hard limit or refuses; it is never truncated. Memory is unmeasured for
this freeze; heavy peer rechecks MUST remain isolated processes.

## Exact per-use input interpretation and remaining validation

At each thin scope row, existing P99 source/target operand descriptors bind RS[j]
and RT[j] in precisely original operand order. A local descriptor selects its
own pre-cut local environment at that exact register index; repeated descriptors
select the same value, not fresh variables. A literal uses its exact original /
decoded type and raw limbs with the type-sensitive scalar interpretation before
embedding in V. Pointer literals are forbidden. tags[j] is the matched original
operand type code. This is the named operand-evaluation-representation residual,
not a theorem that arbitrary machine register contents already equal V carriers.
Input V equalities include identity, bits, offset and Bool, with type-dependent
canonical unused-field/normalization obligations visible in that embedding.

For CALL instantiate caller/block from fi/bi, source and target current words
from their actual starts; resume, entry, destination, callee and expected result
count from the separately decoded CALL/callee metadata. For RETURN use current
function/current word and k from actual returned operands; caller/resume/dst and
expected result count MUST come from suspended Parent, not from fi or unused RET
destination metadata. needS/T are computed separately from the exact operand
locals. d/live/active/resource configuration come from the input-cut embedding,
not from the static source. No static count proves reachability or callee success.

The profile bindings fail closed on changed interpreter or fault editions:
interpreter SHA256 207a706259b686b8274912d6349c07c2ece3a7c0a7571c255ae499c0e008790f;
scalar SHA256 052c7ecc83fb215ef2c39baa4f14e55cc90d939cfaa7eebbda19eab7c895dbcb.
Actual bytes/digests are computed and reused, not supplied unchecked claims.
Any profile change requires review, not a cap or silent semantic refresh.

Authored UNRUN controls cover every five-cut/codec profile at k0..16, exact D/H
and event typing, quoted literal and repeated pointer result/cold CALL+RETURN,
actual whole site census and singleton roots, missing mandatory root, mutated
actual cold CALL destination, invalid/truncated CODE, over16
refusal, negative assertion, ordered alias readback and preserved caller prefix,
normal/nested depth distinction, paid-vs-completed clocks, and no fabricated late
fault result copy. The unsigned -1 witness is only a concrete test token for
halted depth, not a machine Int-state or pointer encoding theorem.

Owner must additionally run all controls and the complete fixed-input protocol,
mutate both peer claims and same-count literal/destination/order/cold-site data
in private copies and require recheck/refinement refusal, check changed output
roles/shards/goals/profile/code refusal, deterministic byte identity and all
singleton pair pins. Source syntax review is not a build or kernel derivation.
No author build/test/Git/network execution was performed. No proof results are
claimed. Independent proof author must replay EVERY exact singleton root.

Build/check commands (distinct actual input pins, not product digests):

```
start build invocation_event_obligations NEW.exe
start check invocation_event_obligations NEW.exe INVOCATION_INPUT_PIN
start build invocation_event_cases NEW_cases.exe
start check invocation_event_cases NEW_cases.exe INVOCATION_CASES_INPUT_PIN
```

## Diagnostic-only profile freeze after P122-02

No D/H/B, cut, scope, codec assumption, budget or hard cap is changed. The original
ie_model(p,mode,k) library API remains an unprofiled wrapper with identical result;
owned CLI/cases use ie_model_profiled(p,mode,k,trace). No new executable, runtime
or peer edit. No profiling build/test was run by this writer.

A fixed144-byte tally and9-reference trace replace the5-reference P99 trace for
P122 callers only. A probe updates fixed counters/pointers: it does not allocate
proof nodes, serialize/hash expressions or print progress. Error reporting reads
still-live active/model and owner-bank arenas, never a destroyed model. The active
pointer is cleared BEFORE r_p_drop; charged-byte fields remain explicitly unavailable.
Numeric records use existing fixed-buffer text/Nat writers without a new builder.
Stdout success/result records remain unchanged; stderr on failure adds exactly
one !1 trame.invocation-profile/1 record BEFORE existing P99 context/detail.
There is no growing trace log or output artifact added by profiling.

Checkpoints cover profile-context allocation, H, event Match, cut projections,
first-terminal clauses, both sides' effects, conjunction, sequent typing, extra
control-event typing, interning and cleanup. Fields include mode,k, checkpoint,
checkpoint_count, domains,hypotheses,nodes,work_remaining,bank_nodes,bank_roots,
charged_now,before_drop_charged,after_drop_charged,max_sampled_nodes and
max_sampled_charged. Mode5 is the conditional codec root. Null mode/k means no
profile entered. With active_proof=false, nodes/work are the last completed
sample (or zero before a fresh context), NOT a dereference of freed memory.
max_sampled_nodes is the observed checkpoint maximum across this invocation,
NOT an OS peak or per-allocation maximum. All charged-byte fields are null (~),
with charged_metrics=unavailable-source-boundary. Source modules cannot call
host-private rt_context under bootstrap/host/PROFILE.md. No host adapter or
private call is added. Use external memory sampling; the1610612736-byte cap is
unchanged. The proof work budget remains100000000; context4096 counts D/H,
not all arena nodes. Node chunks remain65536 bytes plus8192 reference bytes per
1024 nodes, with string payload and host descriptors additional.

Fresh ie_scope diagnostics now report that walk's actual calls/returns/sites and
current bank root count, rather than stale counters left by the completed P99
walk. This changes only diagnostic trace fields, not scope statistics or goals.

Reproduce with fresh separate build/check pins for BOTH existing programs (and a
fresh library packet pin if packing it), then run the same controls and four-stage
fixed-input protocol above. Capture stderr intact and retain external timestamps,
CPU and working-set sampling. On the reproduced failure expect exact mode/k and
checkpoint, refreshed active arena nodes/work and persistent bank tallies.
Charged bytes are not observable through the permitted source interface; use the
external memory samples to distinguish expansion from accumulation. Cleanup
checkpoints retain last node/work samples without dereferencing freed storage. If the failure occurs before model entry or outside a live model, the
active_proof flag and checkpoint identify that limitation without inventing a
failing profile. Do not interpret a diagnostic or successful recheck as a proof.

Profiler compilation boundary correction: host error56 at the attempted
rt_context source call identified a forbidden private-host/source crossing.
All such calls are removed. Charged metrics now serialize ~, never invented zero
or estimated host totals; mode/k/checkpoint, live node/work and persistent-bank
counters remain. Both existing program closures keep their original host/source
groups. No D/H/B, semantic, cap, peer, runtime adapter or manifest change follows.
Author has not executed a build or test for this correction.

## Storage-only revision following measured P122-04 exhaustion

Retained supervisor evidence: controls reached mode1/k10 before-conjoin with
5582847 live nodes,55 hypotheses,52 domains and100000000 work remaining. The
observed checkpoint maximum was7111703 nodes. Selected reached mode0/k12 at the
same checkpoint with4752383 live model nodes plus2357948 bank nodes/50 roots,
48 hypotheses,52 domains and100000000 work remaining; source part10/function105/
block6/site0/word22655,423 calls/219 returns/2039 sites in the new scope walk.
The allocator refused65536 bytes; selected sampled peak WS1690107904. These are
prior-freeze observations, NOT new test results or admission counts.

The narrow change preserves exact D/H/B, root/profile IDs and order, arities,
class/cold coverage, constructors, balanced conjunction split/association,
remaining checks and every installed cap. No statement is simplified or dropped.
P72/P96 bodies remain read-only, including the exact rb_update expression.

P122-local constructors copy only an occurrence's root header, sharing completed
immutable child lists INSIDE one proof arena. Each occurrence gets its OWN sibling
link: field56 is never shared between parent attachments. A closed list marks
its nonserialized proof-node end-metadata field16 as1; ie_push refuses any later
child-list mutation of that published original or clone. Self attachment is
rejected before publication; an indirect back-edge would require mutating an
already published ancestor and is likewise rejected. Fresh parents remain
mutable only until publication. Strings receive distinct owned payload bytes
when their headers are cloned, avoiding double free. Records use the existing
deep-copy fallback and are not shared by the term constructors. Input/source
parser nodes are not modified; this applies only to owned proof-arena terms.
The installed readers/typing/equality/serializer do not treat field16 as a logical
field. No extra term form or back-reference appears in serialized goals.

ie_conjoin keeps the original exact floor(count/2) recursive tree and original
leaf order, but attaches immutable closed subtrees instead of repeatedly copying
whole clauses/partial conjunctions. D,H,B materialization similarly preserves
bytes without another expanded copy. The original source expressions and all
explicit add-zero, Z/N, tuple, ite and Map operations remain present.

The persistent selected bank now uses a compact closed-copy adapter instead of
expanding each shared subtree again. Its per-root memo owns only temporary binary
node-ID keys; source and bank arenas share NO storage. Every memo hit clones a
private sibling header over already closed destination children. Memo height
checks retain the original256 copying limit even on reuse. The existing100000000
proof-node ceiling bounds memo entries; no higher resource grant or proof-work
reset is introduced. The copied sequent is canonically serialized and compared
byte-for-byte with the original independently typed sequent BEFORE registration.
Deduplication still uses those exact canonical bytes in first-encounter order.
Each root's temporary arena is retired as before, and the same aggregate ordered
goal/type validation remains mandatory. Diagnostics distinguish intern phases
and final bank validation if a later resource limit is encountered. The error
record also reports bank_work_remaining from the same existing owner budget;
this is read-only and distinguishes aggregate validation from active-root work.

After the complete P99 typed join has been serialized, its now-unused goal lookup
maps/keys, location/used buffers and part descriptors are retired. Borrowed output
members, paired artifacts, original/peer raw bytes and input graphs remain owned
and retained for the unchanged revalidation. No reference is followed for cleanup
outside that known ownership list. No peer source or raw attachment is deleted.

Unrun added controls compare compact operators with original P72 constructors,
all balanced conjunction sizes0..12 with the original P27 implementation, sibling
isolation, rejection of published-list mutation, exact cross-arena copy and
survival after source arena destruction. Existing exhaustive profile, alias,
corruption, cold-site, missing-root and singleton controls remain mandatory.
No author build/test or kernel/proof access was performed. Reproduce with new
program-specific build/check pins and the SAME controls/four-stage protocol.
Expected improvement is lower live construction/bank nodes at the same mode/k;
this is unmeasured until owner reproduction. Serialization still expands exact
original syntax under the unchanged4MiB record/64MiB package limits. If any exact
root cannot fit, it stays unresolved: all cuts remain present, and mandatory
segmentation requires owner coordination rather than truncation or weakening.
