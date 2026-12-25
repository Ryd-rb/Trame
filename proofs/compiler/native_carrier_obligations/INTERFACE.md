# P115: seeded native whole-slot Boolean carriers

Independent !s2 library/CLI; sole writes are this directory. No derivations,
new trusted rules, ISA execution, protected producer/checker inspection or edits
to earlier components. This is a finite compositional representation slice,
not unconditional native execution, reachability or whole-program acceptance.
All emitted status/composition/provenance gates remain OPEN.

## Commands and immutable attachment

From the ORIGINAL frozen repository root:

```text
native_carrier_obligations controls
native_carrier_obligations emit compiler.trc VERIFIED_PRODUCT_DIR OUTDIR
native_carrier_obligations check compiler.trc VERIFIED_PRODUCT_DIR OUTDIR
```

Emit requires an absent directory; check requires the exact 33-file set below
and exact regeneration/comparison of every complete member. Original compiler
manifest SHA256 must be
1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff.
Independent r_read_frozen rereads/hash-checks every original source part and
partition, reconstructing signatures, types, operands, source spans and complete
TCODE01. Compare full sources/lengths and linked.trame, code.words, sites.tsv,
origins.bin. All 11 selected files are retained/bound in P60 order:

```text
sources.bin lengths.bin linked.trame code.words sites.tsv origins.bin
map.bin program.exe build.bin input.trc manifest.trc
```

r_check_pe is mandatory: complete PE/map/body/fixed services/faults/hooks,
headers/imports/unwind/relocations/slack, including cold code. P62 nb_sites
checks every row/leading guard and both IF arms. P60 ne_uses decodes ALL EQs;
P81 cb_inventory checks ALL SELECTs and Bool EQ/AND/OR/XOR/INV writers, and
retains all Bool parameters/results/operands/edge carriers, including unknowns.
All these tables are regenerated from the same immutable snapshot, never
supplied by a candidate. No counts/verdicts or favorable expected result are
accepted as inputs. Product context build/input/manifest files are opaque
bound bytes, not authenticated provenance receipts.

P41/P44/P60/P62/P81 functions are imported read-only through the local manifest,
without any prior main/entry. No long helper is copied. The short LT/LE decoder
is new because P81 deliberately leaves those writers open. The local adapter
uses existing source, product-name, byte-reader, paired-load, canonical, binding,
reference and goal functions. P81 cb_generate/dependency-pin loaders are NOT
called: this program binds its own selected closure and does not inherit stale
expected peer packet identities. Forty selected files are bound in exact local
manifest group/path order. The local manifest has a compiled actual SHA256 pin;
there is no self-circular source hash. The running executable is additionally
read via os_arg(0), with stable logical name native_carrier_obligations.exe.
No caller-specific source/product/output directory or machine path is emitted.
The original bootstrap/host/tools.trc stays unchanged and is separately bound.
Executable/source-packet/startup correspondence remains an external gate.

## New gain and exact scope

P60/P62 alone attach local EQ/IF behavior. P81's whole-slot laws require incoming
Canon and explicitly leave integer comparison producers open. P115 adds:

* canonicalizing SETcc seeds independent of any incoming/result Canon;
* an exact source-local forward closure with explicit earlier definitions;
* actual paired-store/read bindings at producers and consumers;
* three complete, no-Canon-hypothesis goals for ONE actual nontrivial
  EQ -> EQ -> Bool OR -> IF window;
* reusable small pair-store/frame cuts, with other eligible window proof
  composition explicitly OPEN rather than claimed closed by a count.

This is finite representation induction through actual defining writes and
subsequent reads. It is not a new unbounded whole-program invariant. P73's public
framing approach motivates fixed-key frame composition; no GO/call/return payload
or PC theorem is duplicated. Interblock moves, calls and opaque entry producers
remain unresolved rather than receiving canonical parameters by type alone.

The first source-metadata proposal pass hash-checked 250 parts. Its provisional
6987 integer seeds, 1468 propagated writers, 3216/4738 IF and 1314/1735 SELECT
condition closures were NOT typed/native validation results and are not embedded
expected totals. Runtime reconstruction is authoritative; no static estimate
can waive a missing row or failed decode. No selected production output has been
run by the author.

## Compact raw flags, without arbitrary-Bool decidability

Each actual comparison occurrence has FOUR independent raw Word8 codes, in
order CF,ZF,SF,OF. A zero code means false; ANY nonzero code means true, not just
one or the low bit. All 256 possibilities for each code, including 128/255, are
admitted. Unreached or physically incompatible flag combinations are NOT filtered
out. This is a mathematical flag-input profile, not an asserted extraction from
RFLAGS and not an already-canonical result word. Raw flag extraction, architectural
bit interpretation and relation to actual flags are separately OPEN.

Actual decoded condition tags:

```text
92 SETB:  NZ(CF)
93 SETAE: not NZ(CF)
94 SETE:  NZ(ZF)
9c SETL:  XOR(NZ(SF),NZ(OF))
9d SETGE: not XOR(NZ(SF),NZ(OF))
```

LT uses SUB RAX,RCX / SBB RDX,R8 then SETL for signed or SETB for unsigned.
LE reverses the subtraction (SUB RCX,RAX / SBB R8,RDX), then SETGE or SETAE.
It is NOT silently modeled with SETLE/SETBE. Both signed operand extensions are
checked by exact type/width, including both 64-bit limbs and 128-bit cases.
EQ retains the exact P60 two-limb XOR/XOR/OR/SETE sequence. Every seed then has
MOVZX EAX,AL, XOR EDX,EDX and full low/high destination stores. All binary fields
are read bytewise LE, including unaligned immediates/rel32.

These observations do NOT prove SUB/SBB, SETcc, MOVZX or register-zero-extension
ISA semantics, or that the condition equals the original comparison predicate.
Seed canonicality is unconditional only within the explicit flag/micro-effect
profile; actual ISA/register/slot/source correspondence stays OPEN. In particular
numeric comparison correctness has not been smuggled into a Bool axiom.

## Exact source-local closure and inventory

inventory.bin is an opaque <=64 MiB stream: ASCII NCARRY01 followed by bytewise
LE u64 length + bounded canonical `!1 [row...]` for EVERY original instruction,
in original function/block/instruction order, not just selected hits. Each frame
is <=4 MiB. The aggregate is never parsed as one ordinary compact record.

Each row has exactly 14 ordered fields:

```text
[row fi bi ii opcode destination resultCount orderedRawOperands
 boolOperandParents [[targetBlock boolEdgeOperandParents] ...]
 pure modelEligible conditionTag cutsOrNull]
```

Raw operand = [type local literalLow literalHigh]; local=U64Max means literal.
Each Bool parent tuple is [operandIndex kind sourceDefinitionRowOrNull], where
kind 0=open/unknown, 1=typed literal, 2=earlier tracked full-slot writer.
All complete original row/map/source/word identities resolve through row into
bound original files. P81's separate full inventory retains every parameter and
result slot/type/edge and its original-open status. Exact raw operands, including
all eager SELECT alternatives and non-Bool data, are never dropped.

Every block starts with EMPTY known-carrier knowledge, even for Bool parameters.
The tracker visits operands BEFORE the current write. Integer typed LT/LE/EQ
(type codes 3..12) seed a Bool result after exact full decoding. Pointer EQ is
explicitly not promoted, although P60 still inventories/checks it. Bool AND/OR/
XOR/INV/EQ and Bool-result SELECT become modelEligible only if EVERY operand is
a previously tracked Bool or a checked canonical typed Bool literal. SELECT's
condition can be tracked even if its Bool result remains open due to an unknown
alternative. All three eager operand loads/validity obligations remain visible.

Pure supported syntax is opcode 8..26 or 29/30. Every other operation resets
ALL known knowledge, including calls, loads/stores/pointer operations and
terminators. Opaque result slots are unknown. Scalar arithmetic/casts within a
window may fault; pure means syntax eligible for a completed-effect bank frame,
not proof of safety or successful execution. No new input/output safety premise
is added to filter faults. Parameters, returned/loaded Bools, unknown inputs,
barrier-crossing dependencies and cold sites remain present and OPEN. Edge
parents are recorded at the source cut, but NEVER seed target block parameters.
Copies/call/entry/move composition across those cuts remains explicitly OPEN.

modelEligible is a mechanically checked profile-closure annotation, NOT a proof,
reachability fact or Canon assumption. No generic closure count is accepted as
an end-to-end derivation. All nonpilot compositions require their missing
instantiations/frames/ISA/validity/hook/caller proofs. No resource cap selects a
favorable subset: oversize/incomplete/unsupported required output refuses.

Seed cuts: integer EQ uses the unchanged 12-field P60 cut sequence. LT/LE uses
[loadA loadB extensionBegin setccBegin movzxBegin highZeroBegin lowStoreBegin
highStoreBegin commitBegin rowEnd]. Both preceding destination bounds/leading
fuel guards and all operand fields are consumed exactly; malformed polarity,
register/lane, displacement, high clearing, truncation or surplus refuses.
P81/P41/P62 tables supply the exact logical/SELECT/IF consumer cuts and both
arms. No instruction-byte pattern search or machine execution is performed.

## Exact 12-root public D/H/B

All are bare `[id [D H B]]` entries under `!1 [...]`. D oldest first; [v 0]
is newest, with one lift per binder. Define these TERM MACROS, expanded before
kernel entry (not new operators/rules):

```text
W(k)=[word 64 'k']; F(k)=[word 8 'k']; N(k)=[n 'k']
Not(p)=[imp p -]
NZ(f)=Not([eq f F(0)])
Dec(p)=[or p Not(p)]
Norm(p)=[ite p W(1) W(0)]
Same(p,q)=[and [imp p q] [imp q p]]
Xor(p,q)=[or [and p Not(q)] [and Not(p) q]]
Canon(b,L,H) =
 [or [and Not(b) [and [eq L W(0)] [eq H W(0)]]]
     [and b      [and [eq L W(1)] [eq H W(0)]]]]
PairBank=[Map Nat [Tuple [Word 64] [Word 64]]]
Read(m,k)=[read m k]; Lo(x)=[get x 0]; Hi(x)=[get x 1]
Store(m,k,L,H)=[put m k [tuple L H]]
NE(x,y)=Not([eq x y])
```

0. `carrier.code-decidable`: D=[], H=[],
   B=`[all [Word 8] Dec(NZ([v 0]))]`.
   Exactly ONE small 256-way enumeration can establish this reusable lemma.
   There is no 256-member disjunction, 256^4 enumeration, arbitrary Bool split
   or new decidability axiom. Other roots may instantiate it for each raw code.

1..5. `carrier.seed-b`, `carrier.seed-ae`, `carrier.seed-e`, `carrier.seed-l`,
`carrier.seed-ge`: same D=`[[Word 8] [Word 8] [Word 8] [Word 8]]`, H=[].
Names CF=[v3],ZF=[v2],SF=[v1],OF=[v0]. In order choose p=NZ(CF),Not(NZ(CF)),
NZ(ZF),Xor(NZ(SF),NZ(OF)),Not(Xor(NZ(SF),NZ(OF))).
Every B is EXACTLY `Canon(p,Norm(p),W(0))`. These are result constructors,
not hypotheses about an arbitrary Word64 already being canonical. Derived
single-code decidability supports the negation/xor cases; no arbitrary Bool
is treated as decidable. Comparison/source/ISA correspondence stays open.

6. `carrier.literals`: D=[], H=[],
B=`[and Canon(-,W(0),W(0)) Canon(+,W(1),W(0))]`.
Actual typed Bool literals are checked low=0/1 and high=0 before propagation.

7. `carrier.write`: D=`[Bool [Word 64] [Word 64] PairBank Nat]`, oldest b,L,H,M,k.
H=`[Canon(b,L,H)]`. Let T=Read(Store(M,k,L,H),k).
B=`Canon(b,Lo(T),Hi(T))`.
This is a reusable store induction CUT, not an actual consumer Canon assumption.
Actual pilot roots below have H=[] and derive their inputs from seeds.

8. `carrier.frame`: D=`[PairBank Nat [Word 64] [Word 64] Nat]`, oldest M,k,L,H,q.
H=`[NE(k,q)]`.
B=`[eq Read(Store(M,k,L,H),q) Read(M,q)]`.
It frames the ENTIRE ordered low/high pair. Physical byte overlap/grants/
provenance and the two real store instructions remain separate bridges.

### Actual three-writer pilot (roots 9..11)

Select the FIRST original consecutive sequence in ONE block:
integer EQ A; integer EQ B; Bool OR of precisely those two local destinations,
in that order; IF consuming precisely the OR destination. Distinct slots are
checked. No copied aliases, caller facts, arbitrary source-name match, reversed
OR, skipped intervening instruction or alternative pilot is substituted. Empty
pilot scope refuses. This selection is deterministic on exact frozen inputs,
not a resource- or proof-result-based filter. Other source scopes remain bound.

mapping.pilot = [eqARow eqBRow orRow ifRow slotA slotB slotOut]. These rows resolve
all original types, operands, low/high loads/stores, addresses/registers,
condition/polarity, commit/hooks and IF targets via original map/P60/P81/P62
artifacts. Slot keys below are emitted as exact Nat literals from that binding.

Shared D=`[PairBank [Map Nat [Word 8]]]`, oldest M=[v1], Flags=[v0]; H=[].
Flags[0..3] are the first comparison's independent CF/ZF/SF/OF codes;
Flags[4..7] are the second's. Other entries are arbitrary. Define:

```text
a=NZ(Read(Flags,N(1))); b=NZ(Read(Flags,N(5)))
k1=N(slotA); k2=N(slotB); k3=N(slotOut)
S1=Store(M,k1,Norm(a),W(0))
S2=Store(S1,k2,Norm(b),W(0))
X=Read(S2,k1); Y=Read(S2,k2)
OrWord(x,y)=[wrap 64 [sub [add [uint x] [uint y]]
                          [mul [uint x] [uint y]]]]
S3=Store(S2,k3,OrWord(Lo(X),Lo(Y)),OrWord(Hi(X),Hi(Y)))
T=Read(S3,k3); value=[or a b]
```

Do NOT replace the high expression by an assumed zero: it is computed from
BOTH prior full high-limb reads. This is the P81 Bool OR arithmetic profile,
not an assertion that the polynomial implements arbitrary Word64 bitwise OR.
Its ISA/bit-to-arithmetic bridge remains explicit. Under the proven seeds and
frames its actual modeled operands have the needed representation.

9. `carrier.pilot-canon`: B=`Canon(value,Lo(T),Hi(T))`.
10. `carrier.pilot-if`: B=`Same(value,Not([eq Lo(T) W(0)]))`.
11. `carrier.pilot-frame`: B=`all Nat q. imp(C([NE(k1,q),NE(k2,q),NE(k3,q)]),
 [eq Read(S3,q) Read(M,q)])`, where C is exact midpoint-balanced conjunction.
In that binder lift M/Flags once; q=[v0].

No incoming Canon, invariant-preservation assertion, low-byte-only restriction
or caller condition is in these H lists. M is arbitrary, so old/unrelated slots
can be noncanonical. The three explicit writes and earlier-state reads are
not postulated output equalities. These roots express a finite representation
induction plus guarded full-pair frame through a NONTRIVIAL actual multiwriter
window. The P81 conditional facts can now be composed from seeds, rather than
assumed for the IF input. Proofs/replay are owner-run and outstanding here.

This is end-to-end in that explicit abstract three-writer profile ONLY.
A physical execution also includes bounds/fuel tests and commits/hooks BETWEEN
writers. No assumption silently turns hooks off, suppresses eager input loads,
masks faults or proves private/local memory validity. Raw flags' relation to
original integer EQ results, actual register/slot state, whole paired reads,
store completion, hook framing, source control meaning and reachability remain
separate OPEN obligations. This component does not declare the actual IF
canonical unconditionally on all entries/executions.

## Output, identities, caps and open composition

Exactly 33 mandatory files:

```text
goals.trc problem.trc mapping.trc lengths.bin inventory.bin
p81-goals.trc p81-inventory.trc eq-table.trc if-table.bin
plus goals-I.trc and problem-I.trc for ALL I=0..11
```

The unchanged 31 P81 library goals are separately generated/bound. They are NOT
silently part of the 12-root root list, assumed proved, or an imported derivation.
Their actual proof assembly with new generic cuts/nonpilot windows is OPEN.
The full new array preserves all 12 roots, with exact singleton row copies;
every singleton problem shares the complete identical reference closure except
the final exact `goals` role, which binds actual singleton bytes/length/SHA256.
Full problem is written last. Check requires the exact names independent of
listing order; partial output, missing shards or extra/replaced files refuse.

Problem is a canonical bare ordered artifact array, final goals LAST:
compiler, source-0.. original order, source-parts, product-0..10, generator-exe,
tool-manifest, dep-0.. local group/path order, doc-0.. explicit source-list order,
p81-goals, p81-inventory, eq-table, if-table, carrier-inventory, mapping, goals.
Role IDs are distinct short lowercase letter/digit/hyphen IDs, not paths. All
sizes and SHA256 come from actual bytes; no supplied hash substitutes for a read.
The separately bound mapping.role-paths preserves ordered role/path assignments.
source-parts is exact original length bytes also output as lengths.bin. No
self-referential identity, derivation, verdict, protected producer art or generated
class-specific output is stored in Git. Original bytes are never normalized.

New ordinary output records use shortest legal quoting, one ASCII space,
byte-sorted named-record keys and NO final LF. Opaque IF table retains exact
P62 unframed bytes, not a relabeled ordinary compact record. Generated inventory
frames are individually canonical/bounded, with no global oversized parser.
Source/words/ordinary records <=4 MiB; source lengths/origins <=32 MiB;
map <=16 MiB; full PE <=64 MiB; retained product aggregate <=256 MiB;
new inventory/IF stream <=64 MiB; executable <=32 MiB. All original helper and
128-depth limits remain. No sample, dropped field, permissive parser, alternate
source mode or proof-result-based resource pruning. Oversize stays unresolved.

Keep distinct OPEN gates for selected-C0 check-bound/provenance, admitted
startup/executable/source packet, raw architectural flags/extraction, comparison
truth/source meaning, SETcc/MOVZX/EDX-zero/bitwise denotation, memory validity/
grants/provenance/alias/frame, eager operands and arithmetic/cast definedness,
faults/partial low-before-high stores, commits/hooks, entry/parameter/move/call/
caller/history, reachability/coverage/progress and nonpilot proof composition.
Canonicality is asserted at the modeled point AFTER both full stores, not
between them. Successful byte checking, profile proof or inventory closure is
not a release, physical observation or whole-program theorem.

## Owner reproduction and authored controls (not run)

Freeze inputs. Copy only local-manifest-selected relative sources to fresh
private scratch; copy this tools.trc to scratch bootstrap/host/tools.trc.
Never alter the original manifest or prior components. With admitted startup:

```text
start build native_carrier_obligations NEW.exe
start check native_carrier_obligations NEW.exe NATIVE_CARRIER_PROGRAM_INPUT_PIN
```

Use the updated program-specific source-packet pin, not startup/product/proof
pins. From the original root run controls, then emit/check against immutable
selected check-bound C0. Verify complete inventories, original/typed/native
bindings, eligibility and unknown resets, exact pilot/flag/operand/cut mappings,
actual references, every full/singleton goal's typing and proof replay. Preserve
input/tool identities, commands/settings/timings/exits and failure diagnostics.
No source refresh during checks.

Authored controls reconstruct a public synthetic EQ/EQ/OR/IF pilot plus cold
signed LT/LE, INV and SELECT with an unknown Bool parameter. They check complete
canonical per-row inventory, preservation of unknown parameter/SELECT state,
MOVZX/high-zero/signed-condition mutation rejection, canonical 12-root goals,
full reconstruction from all singletons, true final goal role/length/digest,
exact output membership and missing/duplicate/foreign cases. Raw-code controls
cover zero and every nonzero byte, including 128/255, and reject low=256/high=1
weak representations. Mini-images are NOT admitted production C0 packages.
Author ran no build, controls, C0 emit/check or kernel replay. Only static source,
delimiter, arity, dependency and text review is claimed at delivery.
