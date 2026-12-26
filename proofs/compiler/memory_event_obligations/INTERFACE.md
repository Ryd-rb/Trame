# P120: guarded u8 memory-event projection obligations

Frozen author sources, **unbuilt and untested by this author**. Ordinary !s2
Trame standalone library, CLI and controls. No derivations, candidate proofs,
checker/producer changes, new trusted rules, physical execution or release claim.
All goals start OPEN. Only this directory is authored. P52/P33 independent
adapters are selected read-only; P59/P91 public contracts are bound, not imported
as proofs. No P91 ledger duplication or implication from permission inequalities
to STORE equality. This is a byte-observable local Case5 bridge, not global H10.

## Build and commands

Owner copies the selected sources and this local tools.trc into isolated scratch,
using that manifest as scratch bootstrap/host/tools.trc. Never replace the
original host manifest. Program/group names use underscores; every host path is
single-quoted. With independently admitted startup tools and fresh destinations:

```text
start build memory_event_obligations OUT/memory_event_obligations.exe INPUT_PIN
start check memory_event_obligations OUT/memory_event_obligations.exe INPUT_PIN
start build memory_event_cases OUT/memory_event_cases.exe CASES_INPUT_PIN
start check memory_event_cases OUT/memory_event_cases.exe CASES_INPUT_PIN
start pack memory_event_library OUT/memory_event_library.bin LIBRARY_INPUT_PIN
```

Each input pin is that program's exact independently established ordered packet
pin, not a product digest or another program's pin. Library uses profile2 and its
own admission, not executable start check. Run products from the **original
frozen source root**, not the build scratch root:

```text
OUT/memory_event_cases.exe
OUT/memory_event_obligations.exe cases
OUT/memory_event_obligations.exe generate compiler.trc CODE NEW_DIRECTORY
OUT/memory_event_obligations.exe compare compiler.trc CODE DIRECTORY
```

CODE is separately supplied COMPLETE raw TCODE01 (e.g. code.words). No source-only
success mode or proof/verdict input. Exact byte equality with independent
r_source_words is required before full independent P33 decoding through EOF.
Actual memory opcode, type, ordered operands, literals and destinations remain
separately decoded by P52. r_read_frozen authenticates all originals and their
ordered positive part lengths. compiler.trc SHA256 must be exactly
`1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff`.
Every original is retained byte-for-byte, not normalized. Agreement with an
independent reconstruction is structural product-byte evidence, not execution,
authenticated producer provenance, semantics or whole-compiler verification.

No dependency-file input is supplied by name: dependencies.trc is constructed
from all actually read helper/contract bytes and retained snapshots on every run.
Protected quiescent paths, actual executable/startup admission and OS provenance
remain external obligations. Inputs are reread before any output. Generation
requires an absent directory; compare regenerates everything, checks each exact
file and a closed directory count. Changed/missing/extra files fail; caps fail
unsupported, never truncate. Preserve partial I/O failures and use fresh output.

## Public D/H/B revision 2 (kernel-ready, no hidden definitions)

The following notation is acyclic shorthand for expanded installed kernel terms.
Every generated goals-N.trc is `!1 [[ID [D H B]]]`, exactly ONE root. No macro,
recursive definition or prior proof import is required by the kernel. A balanced
conjunction of k terms splits at floor(k/2), recursively, preserving order.
`not p` is `[imp p -]`; Nat literals are `[n 'N']`, Int literals `[z 'N']`.
`get(e,i)` is `[get e i]` with an unsigned static index.

### Domain

Start with P52's exact u8 D, in its original order, then append eleven sorts.
P52 D is two copies (source first, target second) of:

```text
O:Int L:Int A:Int live:Bool aligned:Bool ordinary:Bool
M:[Map Int [Word 8]] I:[Map Int Bool] P:[Map Int Int] Q:Int
K:[Map Int [Word 8]]
```

Then j:Int and d:Int. STORE additionally has one source byte bS:Word8 and one
separate target byte bT:Word8. LOAD P52 arity24; STORE26. Append:

```text
PS:Nat PT:Nat OS:Int OT:Int DS:Bool DT:Bool
FS:Event FT:Event siteS:Nat siteT:Nat SiteMap:[Map Nat Nat]
Event = [Tuple Nat Nat Int Bool Bool Nat]
         opcode site payload fault halt clock
```

Total D arities35/37. A D slot s is v(total-1-s). Thus the appended terms are
PS=v10, PT=v9, OS=v8, OT=v7, DS=v6, DT=v5, FS=v4, FT=v3, siteS=v2, siteT=v1,
SiteMap=v0 in both classes. j and d retain their P52 roles. No alias, allocation
identity, effective-address equation, valid permission or machine-value bridge
is added to the domain. O and A are independent logical quantities.

### Pre-H, exact order

1. Exact P52 H: eleven paired state equalities in slot order0..10; STORE only,
   eq(bS,bT); then 0<Qs. These are recovered from the actual P52 sequent, with all
   free variables lifted by eleven, not a separately weakened permission model.
2. eq(PS,PT).
3. eq(OS,OT).
4. **eq(DS,DT)**, the explicit pre-Inv(n) clause from P59.
5. not DS.
6. not DT.
7. eq(read(SiteMap,siteS),siteT).

Pre-H counts18/19. No FS=FT is assumed, even on active steps. No desired Match,
post-effect, safety, successful guard or target guard agreement is assumed.
Revision1 omitted item4. The owner approved this explicit P59-pre-invariant
relation before freeze; the stronger no-item4 question is retained below as
mandatory named OPEN residuals. The kernel has no implicit Boolean reflection
or extensionality rule. Do not silently infer eq(DS,DT) from two negations.

### Actual side-specific conditions and guarded updates

For each side separately, C is exactly P52 ms_conditions(op,type,side,total).
For u8 it is, in this order (Z=18446744073709551615, p=read(P,O+0)):

```text
live; ordinary; 0<=O; 0<=L; L<=Z; O+1<=L;
0<=A; A+1<=Z; aligned; 0<=p; p<=Q;
LOAD: 0<p; read(I,O+0)
STORE: eq(p,Q)
```

STORE equality is exactly eq(p,Q), not an order surrogate. LOAD has13 conditions,
STORE12. `Dside=balanced_and(C)` and `rho=ite(C0,ite(C1,...ite(C_last,0,last+1)),1)`.
This is the exact P52 abstract ordered reason, **not an established physical
fault priority**. Actual type3/u8 is distinguished from Bool and i8.

P52 U is separately constructed for each actual side. For u8:

```text
LOAD:  UM=M, UI=I, UK=put(K,d+0,read(M,O+0))
STORE: UM=put(M,O+0,b), UI=put(I,O+0,+), UK=K
M'=ite(Dside,UM,M); I'=ite(Dside,UI,I); K'=ite(Dside,UK,K)
P'=P; all other P52 components unchanged
observed = LOAD read(K',d+0), STORE read(M',O+0)
payload  = ite(Dside,uint(observed),sub(0,rho))
paid'    = ite(done,paid,succ(paid))
event    = tuple(actual-opcode,actual-side-site,payload,not Dside,-,paid')
terminal = or(get(event,3),get(event,4))
OS'      = ite(done,OS,get(event,2))
done'    = or(done,terminal)
F'       = ite(done,F,ite(terminal,event,F))
```

The tuple opcode is driven separately by source/actual target class fields.
The event site is not silently equated: Match maps the source site. Memory and
local-bank observations are real readbacks of guarded writes, not U's input
payload repeated as an output. Active steps pay once; denial freezes all three
maps. Success retains each side's own prior F independently.

### Concrete relation and exact P59-shaped invariant

Rmem' is the balanced conjunction of eleven paired state equalities, P52 slot
order0..10, replacing only M/I/K by their guarded posts. It does not interpret
P59's opaque Int state or arbitrary relation R.

Match(x,y) is balanced conjunction of six equalities in field order0..5. For
field1 compare read(SiteMap,get(x,1)) with get(y,1), NOT equal site numbers. All
other fields compare their separately constructed source/target projections.

The ten invariant components, exact P59 order, are:

```text
0 Rmem'
1 eq(OSs',OSt')
2 eq(PS',PT')
3 eq(DS',DT')
4 imp(DS',Match(FS',FT'))
5 imp(DS',and(terminal(FS'),terminal(FT')))
6 imp(DS',eq(get(FS',5),PS'))
7 imp(DS',eq(get(FS',2),OSs'))
8 imp(DT',eq(get(FT',5),PT'))
9 imp(DT',eq(get(FT',2),OSt'))
```

### Mandatory root order and B

Root0 globally is `memory-event.byte-codec`:
D=`[[Word 8]]`, H=`[]`, B=balanced conjunction
`0<=uint(v0)`, `uint(v0)<=255`, `eq(wrap(8,uint(v0)),v0)`.

Then classes in exact **first-discovered P52 class order**. All classes,
including unsupported types, remain in index/coverage. For each type3 class,
use ID prefix `memory-event.load-3.` or `memory-event.store-3.` and emit:

1. `success-step-k`, k in derived component order. H=Pre-H, Ds. B is ONE
   component from the following ordered list: invariant0..9; Match(eventS,eventT);
   then for source and target respectively, eq(paid',succ(paid)),
   eq(OS',get(event,2)), **not done'**, eq(F',that side's old F).
   This gives19 singleton roots, not an assumed joint successor relation.
2. `denied-step-k`, H=Pre-H, not Ds. Same component order but **done'** (a
   proposition, not eq(done',+)) and eq(F',event); immediately after each side's
   four facts append eq(M',M), eq(I',I), eq(K',K). This gives25 components.
3. `success-observable`, H=Pre-H, Ds. B is balanced conjunction, source then
   target, of eq(observed,original input byte), eq(payload,uint(observed)),
   eq(wrap(8,payload),observed), 0<=payload, payload<=255; STORE adds
   eq(read(I',O+0),+) after that side's five facts. Finally append equality of
   independently constructed expanded witnesses
   tuple(O,A,1,observed,rho). LOAD input byte is read(M,O+0); STORE is its own b.
4. `cut-k`, k=0..len(Csource)-1. H=Pre-H followed by Csource[0..k) individually,
   in order, and not Csource[k]. B is balanced conjunction, source then target,
   of not Dside, eq(rho,k+1), eq(payload,sub(0,k+1)), eq(M',M), eq(I',I),
   eq(K',K), eq(F',event). There is no implicit Bool split, skipped earlier
   guard, assumed target failure, or assumption of the desired reason.
5. `success-independent-done-open`, then `denied-independent-done-open`.
   Same D. H=Pre-H **with only eq(DS,DT) removed**, followed by Ds or not Ds
   respectively. B=eq(DS',DT'). These named stronger residuals retain the
   earlier independent-flags question; revised roots do NOT close them.

Every component is mandatory in the immutable selection; no subset is a whole
step proof. Counts are derived, never used to select sites/classes. Cases with
one class have different counts; a full two-class package would have120 roots
including the four stronger residuals. Actual discovery, cap compliance and
kernel constructibility are unrun, not claimed results.

## Full inventory, joins and binding

P52 sites are regenerated verbatim for ALL LOAD/STORE types, including cold
uses. Each actual class has a retained p52-reference-N.trc with both ordered
condition vectors and every exact original P52 sequent, explicitly OPEN. These
are bound references, not trusted imports or newly duplicated proof goals.

inventory-part-N.trc covers every typed instruction in function/block/instruction
order, bounded at256 instructions and128KiB per chunk. Row shape is:

```text
[part function-begin fi bi ii source-begin source-end target-word
 source-op target-op source-qualifier target-qualifier
 class-or-family p52-reference-or-null status success-root denied-root observer-root]
```

Selected site root links refer to component0 and the observer; the class index
binds every remaining component, cut and residual. For non-memory families the
reference/root columns are null and status is residual-family-open. Non-u8
memory types are residual-type-open, never pruned. Header fields are reread
from actual CODE independently of typed originals; P52 already decodes the
complete stream and exact operands. inventory.trc pins contiguous half-open
instruction ranges, every chunk's actual byte count/SHA256, module count from
partition, and derived instruction/memory/selected counts. Its memory count must
match the full independent P52 inventory. It is not a reachability census.

index.trc binds every discovered class, exact source/target operation/type,
original P52 reference, every ordered singleton ID/ordinal and exact goal pins.
Cuts retain the full prefix-index list and separate source/target condition
terms. Production validates complete membership and each singleton's exact
D/H/B and canonical bytes before registration. No stale binding, missing root,
operand permutation, equal-width type substitution or invalid target is accepted.

All selected source helpers, local manifest, both CLI sources, this interface,
scope, public P33/P52/P59/P91 interfaces, original host manifest/profile and
normative references are actually read, byte-counted, SHA256-pinned and retained
once. dependencies.trc maps roles to original safe relative paths. No personal
path is emitted. Original compiler manifest, original concatenated bytes and
ordered binary lengths retain all source part boundaries. Actual complete CODE
and running executable bytes are also retained. Re-reading snapshots and the
original closure before output protects quiescent inputs, not an adversarial
concurrent filesystem or dishonest build/OS.

Every problem-N.trc is a bare ordered Artifact list: all finalized common roles
in registration order, including index and separately pinned roles table, then
that singleton's exact bytes under role **goals LAST**. No problem/manifest or
proof container is in common inputs, so there is no circular self-hash. Goals
may be pinned by the common selection index without importing any derivation.
roles.trc maps common roles and anticipated flat goal/problem/manifest paths;
scoped rows map each problem's goals alias. manifest.trc seals all other files
and the exact ordered problem membership. Compare checks the entire closed set.

Registration uses P91's existing larger flat route, **1024 total files**, not
P52's256-artifact bundle API. No shared cap is raised: originals/CODE/ordinary
records4MiB, tool32MiB, singleton goals/problems128KiB; <=32 discovered classes,
<=512 inventory chunks, <=256 singleton registrations, and host allocation/depth
limits. Exhaustion refuses unsupported. New compact records have no final LF;
new maintained sources use LF UTF8 without BOM. Retained inputs are unmodified.

## Controls, evidence and residual gates

Owner-run cases include complete cold-site P52 selection; exact D/H prefixes,
mapped-site and source-only outcome/cut premises; canonical singleton and global
pin/order/closure checks; missing/reordered/stale roots and corrupted complete
CODE; separate field mutations for opcode/site/payload/fault/halt/count;
incorrect denial writes and first reason; same-width Bool substitution; positive
LOAD/STORE and permission-denial states with actual guarded writes; independent
prior-F retention, paid advance and first-fault capture; all256 byte codec
witnesses and out-of-range collision control; and P52's existing controls.
Ordered-Boolean prefix witnesses test the reason constructor, not physical
feasibility of every guard combination. Controls are not proofs and are UNRUN.

Owner must build/check each exact input packet, admit the library independently,
run cases, generate/compare from the actual complete selected CODE, audit all
reference/coverage/index/role bindings and submit exact mandatory roots to the
installed kernel. Retain every command, tool/input pin, setting, start/end,
phase duration, exit and failure diagnostics. No author timing or successful
kernel replay is asserted. No generated class artifacts belong in Git.

**OPEN, even if revised local roots eventually replay:** stronger independent-
done residuals; exact normative memory-event codec (the Int is explicitly only a
byte-or-reason projection, not an injective encoding of the full event); physical
fault priority and clock/site chronology; allocation/heap identity, freshness and
disposal; address/local-bank byte representation and initialized/valid memory;
actual permissions and scale instantiation; all other memory element types and
step families; outcome completeness (an explicit Ds-or-not-Ds caller choice, not an unrestricted Bool split); invocation/in-flight history; interpretation of opaque Int state,
arbitrary P59 R and actual TS/TT; establishing the concrete pre-relation at every
site; composition into original P59 H10; whole-program/loop/return correctness.
No arbitrary linear Int equality is used to hide ordered byte injectivity.
