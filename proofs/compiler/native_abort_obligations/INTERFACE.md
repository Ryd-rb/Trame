# P106: native CALL precommit abort prefixes

Independent !s2 library/CLI; only this folder is authored. No proof derivations,
new trusted rules, machine interpreter, execution, protected producer/checker
inspection, edits to earlier components or release authority. All outputs stay
open. Static source inspection is not build, kernel typing or replay evidence.

## Commands and immutable inputs

From the original frozen repository root:

```text
native_abort_obligations controls
native_abort_obligations emit compiler.trc VERIFIED_PRODUCT_DIR OUTDIR
native_abort_obligations check compiler.trc VERIFIED_PRODUCT_DIR OUTDIR
```

Emit requires an absent directory. Check requires exactly the 20 names below,
without extra/missing/duplicate/replaced names, then compares every byte. Source
manifest SHA256 must be exactly
1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff.
Actual original files are read and hashed by r_read_frozen; original source
parts, boundaries, signatures, imports and typed instructions are reconstructed.
Retain/bind the complete selected product, in order:

```text
sources.bin lengths.bin linked.trame code.words sites.tsv origins.bin
map.bin program.exe build.bin input.trc manifest.trc
```

Compare full original source closure/partition and independently reconstructed
linked source, complete TCODE01, sites and origins. Mandatory r_check_pe checks
all headers/imports/fixed services/faults/hooks/body/map/slack and cold code.
P89 ns_sites then checks the exhaustive original mapping, leading guards, IFs,
ordered CALL/RET staging, saves/restore, guards/copy, commit and transfers using
P44/P62/recovery helpers. No expected production counts or supplied verdicts
are accepted. P89's full unmodified evidence stream is retained as stack.bin.
P89 ns_sentinels separately checks the actual console or service/task sentinel
entries and records them in mapping; they are NOT individual CALL rows and get
no invented CALL scenario. No standalone capacity, nested-stack, saved-slot
arithmetic, GO/IF payload or full-copy theorem is replicated here.

The local manifest imports 34 selected files, including P89 decode.trame only,
not its CLI/main or controls. Short local binding/CLI adapters are necessary
because P89's main owns its entry point; no long PE/producer decoder is copied.
At runtime the exact local manifest and every ordered group path it selects
are read and bound, followed by the explicit public-guide/normative document
list in main.trame. The original bootstrap/host/tools.trc is bound unchanged,
not replaced. Startup/executable/source-packet correspondence remains external.

## New actual cut and fault-prefix evidence

calls.bin is a <=64 MiB opaque stream: ASCII NABORT01 followed by bytewise LE
u64 length + canonical bounded `!1 [row...]` for EVERY CALL in original order.
Each frame is <=4 MiB; the aggregate is never fed to a compact parser. Original
P89 stack.bin is likewise bounded, and its individual frames are parsed only
within the existing <=4 MiB/depth-128 bounds. There is no oversized parsing
exception. Check regenerates the entire stream and exact EOF, not supplied
counts or digests. Source/words <=4 MiB, map <=16 MiB, PE/retained file <=64 MiB,
11 retained files together <=256 MiB, generator <=32 MiB, dependency/ordinary
record <=4 MiB. Exhaustion rejects/unresolves; no truncation or sampling.

Each calls.bin frame has 17 fields, in order:

```text
[sourceRow originalStackFrameOrdinal argumentCount destinationSlot
 capacityBegin saveBegin advanceR12Begin advanceR14Begin
 argumentGuardBegin copyBegin chargeBegin
 12320 2 12336 3 12544 [orderedApplicableRootIndices...]]
```

The original frame ordinal links the COMPLETE original typed operands/types,
low/high local loads or literal immediates, source spans/words, destinations,
continuation and target to stack.bin; no payload is reduced to an arbitrary
already-correct result. New checks enforce save=capacity+16, R12 advance at
save+16, R14 advance at save+20, argument cut at save+27; positive arity has a
17-byte argument guard then a 14-byte copy before charge. Zero arity omits both
argument guard and copy. No late-frame-failure class is assigned to zero arity.

Applicable indices are exhausted(0), early-zero(1) or early-staged(2), late(3)
only for positive arity, frontier-zero(4) or frontier-staged(5). Root 6 is the
separate first-positive-CALL cut-state witness, not a claimed execution.

Both actual fixed fault stubs are separately decoded: at 0x3020 MOV EAX,2;
at 0x3030 MOV EAX,3; each followed by rel32 JMP 0x3100. Full independent fixed
reconstruction remains mandatory. The modeled abort endpoint is AFTER those
MOV/JMP prefixes and BEFORE the handler at 0x3100. Thus RAX changes even on
exhaustion; no claim that all registers stutter. A later fault handler, service
restart, hook, caller or scheduler may have further effects, all outside scope.

## Exact public sequent contract

Seven ordered roots, full bare `!1 [[id [D H B]] ...]`, plus all seven mandatory
singletons. No goal is omitted for proof size or derivability. Define W=[Word 64],
Z(k)=[z 'k'], n(k)=[n 'k'], TZ=[toZ ...], U=[uint ...],
NE(a,b)=[imp [eq a b] -]. Ordinary function notation below expands to the
same-named elementary kernel term. No new function symbol enters a goal.
C(list) is EXACT midpoint-balanced conjunction (empty +, singleton itself,
otherwise [and C(first floor(n/2)) C(rest)]). All lists below fix ordering.

Roots 0..5 share this EXACT oldest-first D (23 entries):

```text
[[Map Int W] [Map Nat [Map Int W]] [Map Nat W] Nat
 [Map Int Int] [Map Int W] [Map Int W] [Map Nat Int] Nat
 Int Int Int Int Int Int Int Int W W W W Nat Int]
```

Names in that order:
M,Hist,Values,N,R,Q,L,Events,Tick,Fuel,Site,Temp,P,F,Destination,Capacity,
Bound,SavedFP,Continuation,LastLow,LastHigh,A,NextPC.
Slot s at binder depth d is [v (22-s+d)]. Quantified variables append to D.
R is the address/control lane bank (interpreted keys 5=RBP/EBP,11=R11,
12=R12,13=R13,14=R14,15=R15). Q is the payload lane bank (0=RAX,2=RDX).
Other keys are abstract lanes, NOT additional unchanged physical registers.
A joint, nonduplicating physical-register interpretation remains open. L is a
separate abstract local bank; physical separation/representation is not assumed.

### Common definitions (term macros, not assumptions)

G=add(F,mul(Z(16),Destination)); End=add(G,mul(Z(8),TZ(N))).
Rword=put(R,Z(5),Site); Rcap=put(Rword,Z(11),Capacity).
Qstage=put(put(Q,Z(0),LastLow),Z(2),LastHigh).
S=read(Hist,N).
Save(X)=put(put(X,P,SavedFP),add(P,Z(8)),Continuation).
Advance(X)=put(put(X,Z(12),add(P,Z(16))),Z(14),G).
Each profile below defines concrete Mem,Reg,Payload,PC,Cond,phase,fault:

| mode/root | Mem | Reg | Payload | PC | Cond | fault |
|---|---|---|---|---|---|---|
| 0 native-abort.exhausted | M | Rword | put(Q,Z(0),word(64,'2')) | Z(12544) | tuple(Z(0),Fuel,Z(0),eq(Fuel,Z(0))) | 2 |
| 1 native-abort.early-zero | M | Rcap | put(Q,Z(0),word(64,'3')) | Z(12544) | tuple(Z(1),P,Capacity,le(Capacity,P)) | 3 |
| 2 native-abort.early-staged | S | Rcap | put(Qstage,Z(0),word(64,'3')) | Z(12544) | same capacity Cond | 3 |
| 3 native-abort.late | Save(S) | put(Advance(Rcap),Z(11),End) | put(Qstage,Z(0),word(64,'3')) | Z(12544) | tuple(Z(2),End,Bound,lt(Bound,End)) | 3 |
| 4 native-abort.frontier-zero | Save(M) | put(Advance(Rcap),Z(11),U(Continuation)) | Q | NextPC | same capacity Cond | 0 |
| 5 native-abort.frontier-staged | Save(S) | put(Advance(Rcap),Z(11),End) | Qstage | NextPC | same frame Cond as mode 3 | 0 |

Private=tuple(Mem,Reg,Payload,PC,Cond,Z(mode)).
Public=tuple(Z(fault),L,Events,Tick,Fuel).
State=tuple(Private,Public); Pi(State)=get(State,1).

These are EXPLICIT micro-effect constructors. There is no hypothesis saying
that the output state already has the desired readbacks, frame or projection.
In particular S is not postulated equal to M. Saving overwrites S at P/P+8 even
if staging aliases those keys. Source/temp/private physical alias facts remain
open; frames below guard every mathematical key actually written.

Frontier-zero preserves Q because no operand is loaded. Its R11 is the saved
continuation from LEA, NOT the earlier capacity scratch. Frontier-staged is
BEFORE REP copy, not a completed-copy theorem. NextPC is instantiated from the
actual copy cut; for zero arity that cut coincides with chargeBegin. No copy or
charge is silently assumed to have happened. The path between positive copy
entry and commit, and any copy fault, remains unresolved here.

### H, exact order

All six roots start with these seven entries:

1. eq(read(R,Z(12)),P)
2. eq(read(R,Z(14)),F)
3. eq(read(R,Z(13)),Temp)
4. eq(U(SavedFP),F)
5. eq(Capacity,add(read(R,Z(15)),Z(16384)))
6. le(Z(0),Site)
7. le(Site,Z(4294967295))

Then append entry 8: eq(Z(0),Fuel) for mode 0, otherwise lt(Z(0),Fuel).
Mode 0 ends H here: it does NOT assume staging happened.

Modes 1/4 next append eq(N,n(0)). No staging assumptions are made.
Modes 2/3/5 instead append, in order:

9. eq(N,succ(succ(A)))
10. eq(read(Hist,n(0)),M)
11. all Nat k. imp(lt(TZ(k),TZ(N)),
    eq(read(Hist,succ(k)),
       put(read(Hist,k),add(Temp,mul(Z(8),TZ(k))),read(Values,k))))
12. eq(LastLow,read(Values,A))
13. eq(LastHigh,read(Values,succ(A)))

All modes except 0 next append le(Capacity,P) for 1/2, or lt(P,Capacity) for
3/4/5. Finally mode 3 appends lt(Bound,End); mode 5 appends le(End,Bound).
Mode 4 has NO argument-guard premise. Capacity/extent conditions are abstract
integer cut domains. No nonwrap/alignment/validity claim follows: the bridge
from machine unsigned addresses/register arithmetic to these Int domains stays
open. No needless arithmetic range conclusions are inserted in H. Values are
input loaded words; their source/literal/memory correlation must be established
separately. The recurrence specifies actual abstract put steps, not an invariant.

### B, exact ordered leaves

For each mode, B=C of the following leaves. Positive means mode 2/3/5; saves
means mode 3/4/5. Empty frame-antecedent conjunction is +.

1. all Int x. imp(C(memory exclusions),eq(read(Mem,x),read(M,x))).
   Exclusions in order: if positive,
   `all Nat k. imp(lt(TZ(k),TZ(N)),NE(add(Temp,mul(Z(8),TZ(k))),x))`;
   if saves, NE(P,x), then NE(add(P,Z(8)),x).
2. all Int x. imp(C(register exclusions),eq(read(Reg,x),read(R,x))).
   Exclusions: NE(Z(5),x); if mode !=0 NE(Z(11),x); if saves NE(Z(12),x),
   then NE(Z(14),x).
3. all Int x. imp(C(payload exclusions),eq(read(Payload,x),read(Q,x))).
   Exclusions: NE(Z(0),x); if positive then NE(Z(2),x).
4. eq(read(Reg,Z(5)),Site)
5. eq(read(Reg,Z(12)), add(P,Z(16)) if saves else P)
6. eq(read(Reg,Z(14)), G if saves else F)
7. eq(read(Reg,Z(11)), read(R,Z(11)) for 0; Capacity for 1/2;
   U(Continuation) for 4; End for 3/5)
8. eq(get(get(State,0),3),PC)
9. eq(read(Payload,Z(0)), word(64,'2') for 0; word(64,'3') for 1/2/3;
   read(Q,Z(0)) for 4; LastLow for 5)
10. eq(read(Payload,Z(2)), LastHigh if positive else read(Q,Z(2)))
11/12. If saves ONLY, append eq(read(Mem,P),SavedFP), then
   eq(read(Mem,add(P,Z(8))),Continuation).
Last. eq(get(State,1),Public).

The frame leaf requires arbitrary-prefix induction through the exact staging
recurrence; it is not just a generic tuple projection. Saved hits use elementary
Map semantics tied to the actual save sequence. There is no repeated independent
capacity or nested saved-slot arithmetic package. State's private construction
also retains condition provenance, cut PC and phase, even though Pi drops them.
The last leaf proves a mathematical projection equation, NOT admissibility of
Pi, private-state deadness, failure masking or whole-machine failure equivalence.
Fault codes remain distinct: exhaustion=2, capacity/frame=3. Preservation of L,
events, tick and fuel is explicit in the public tuple; physical interpretations
and completeness of that observation must still be proved, not assumed.

### Root 6: native-abort.distinguishable-late

D=`[[Map Int W] [Map Int Int]]`, oldest M,R; H=[].
Take actual n,d,c from the first positive-arity CALL: original argument count,
destination slot and checked continuation RVA. Let p=Z(12288), a=Z(12304),
X=put(put(M,p,word(64,'0')),Z(12296),word(64,'c')).
B=C of these five leaves, in order:

1. NE(read(put(R,Z(12),p),Z(12)),read(put(R,Z(12),a),Z(12)))
2. lt(p,Z(16384))
3. lt(Z(0),Z(16*d+16*n))
4. eq(read(X,p),word(64,'0'))
5. eq(read(X,Z(12296)),word(64,'c'))

The RHS arithmetic 16*d+16*n is emitted as its computed exact integer literal.
All words/integers are exact closed values except arbitrary initial M/R.
This constructs a distinguishable R12/saved-bank late-abort cut, with F=0,
Bound=0, positive arity, Capacity=16384 and a 16-byte pointer advance. It does
NOT assume any reachable failing execution. Continuation here is the observed
RVA used as an unconstrained mathematical payload; loaded-image/address/ISA
interpretation is explicitly not claimed. Neither an allocation, permission,
private-dead fact nor a physically feasible error is fabricated. mapping.witness
contains exact [sourceRow n d c], binding this root to the observed site.

## Transport, references and gates

Outputs: goals.trc, stack.bin, calls.bin, mapping.trc, lengths.bin, problem.trc,
and all goals-I.trc/problem-I.trc pairs I=0..6. Original full array retains all
seven exact roots. Each singleton copies the exact full-array row byte-for-byte;
its problem shares the identical reference closure, changing only the final
`goals` reference to the true singleton length/SHA256. Full problem is written
last. Every generated ordinary record is canonical compact, minimal quoting,
one ASCII space, byte-sorted map keys, no trailing LF. Human source/manifest
files use LF UTF8 without BOM. Original source bytes are never normalized.

Problem is bare `!1 [(bytes ... name ... sha256 ...) ...]`, ordered:
compiler-manifest, original part-0.., part-lengths, generator, product-0..10,
tool-manifest, dep-0.. in selected group/path order, doc-0.. in source list order,
stack-evidence, abort-evidence, mapping, goals LAST. Role IDs are distinct short
lowercase letters/digits/hyphens, not paths. All counts/digests come from actual
bytes. mapping.inputs separately retains the ordered role/path/byte-count table.
Part-lengths is the exact original generated partition also output as lengths.bin.
No circular identity, goal-supplied hash, stale peer pin, generated proof data,
derivation, candidate or verdict is consumed. The running executable is read via
os_arg(0) but its serialized logical path is native_abort_obligations.exe; caller
manifest/product/output directory and machine/user paths never enter outputs.

The selected build/input/manifest context files are opaque bound bytes, not
validated signatures or authority. Keep external selected-C0 check-bound and
provenance gates open. Keep payload/staging, address/allocation/nonwrap, register
interpretation, actual ISA, unmodeled flags/other registers, memory faults,
partial staging, copy-to-commit, handler/hook, sentinel/caller/history,
reachability/coverage/progress and observational-projection gates DISTINCT.
In particular L is a separate abstract bank: a physical-memory model must prove
its correspondence and separation, not infer public stutter from a type name.
No claim that modeled private effects are unobservable or can be discarded.
Neither successful parsing, byte equality nor these conditional proofs authorizes
execution or release. Late failure has already saved memory and advanced BOTH
pointers; staging can change memory before capacity failure; even exhaustion
writes EBP and the fault prefix overwrites RAX. No all-state-stutter assertion.

## Owner reproduction and authored controls (not run)

Freeze inputs. Copy only local-manifest-selected relative sources to fresh
private scratch, copying this tools.trc to scratch bootstrap/host/tools.trc.
From scratch, with separately admitted startup/provenance:

```text
start build native_abort_obligations NEW.exe
start check native_abort_obligations NEW.exe NATIVE_ABORT_PROGRAM_INPUT_PIN
```

Use this program's independently established updated source-packet pin, not a
startup/product/candidate pin. From the original root run controls, then emit
and check against the immutable selected check-bound C0. Verify complete original
and CALL streams, sentinel/fault/cut/operand bindings, actual references, all
seven roots' typing and replay, full/singleton equivalence and exact directory
closure. Preserve identities, commands/settings/timings/exits/diagnostics and
all failures. No input refresh during validation.

Authored controls reconstruct a public synthetic native body/map with positive
and zero CALL, two-arm IF and RETURN. They check canonical per-frame evidence,
positive witness, altered fault code and rel32 target rejection, canonical full
and singleton goals, exact full-array reconstruction, true singleton final
role/length/digest, valid output membership and foreign/duplicate/missing cases.
Concrete memory controls expose staging changes and distinguish late pointer/
saved-bank effects. Mini-images are NOT admitted production C0 PE packages.
No generated class outputs or fixtures are checked in. Author performed static
source/delimiter/arity/text review only; builds, controls, C0 emit/check, typing
and proof replay are owner-run and outstanding at this delivery.
