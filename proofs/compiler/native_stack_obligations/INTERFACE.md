# P89: native CALL/RETURN private-frame obligations

Independent !s2 library and CLI. Only this folder is authored. No derivations,
new trusted rules, machine interpreter, execution, producer inspection, shared
checker changes or release authority. P44 boundaries/terms, P62 independent
loads/map/IF/commit checks and P73 elementary Map/term constructors are imported
read-only. Complete independent recovery remains the PE/source/TCODE authority.
No long PE or staged-move decoder is copied. The short CALL/RETURN adapters have
new exact cut-point checks. No P72 logical TCODE stack or P73 payload theorem is
duplicated. Every result is conditional/open, not an execution certificate.

## Commands and admission

Run from the original frozen repository root, not the scratch build root:

```text
native_stack_obligations controls
native_stack_obligations emit compiler.trc VERIFIED_PRODUCT_DIR OUTDIR
native_stack_obligations check compiler.trc VERIFIED_PRODUCT_DIR OUTDIR
```

Emit requires an absent directory. Check requires a closed 23-file directory
and regenerates all bytes from inputs, then compares every file exactly. The
original manifest must have SHA256
`1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff`.
No caller-supplied digest substitutes for reading and hashing actual bytes.
Independent r_read_frozen validates every original module, part boundary,
import, signature and type. Selected complete product members, all retained
and exactly bound in this order:

```text
sources.bin lengths.bin linked.trame code.words sites.tsv origins.bin
map.bin program.exe build.bin input.trc manifest.trc
```

Compare complete original source bytes/partition, reconstructed linked source,
complete TCODE01, original sites and origins. r_check_pe reconstructs and compares
complete PE, native map/body, fixed startup/services/faults/hooks, imports,
headers, unwind and slack, including cold code. P62 validates every mapped
source row, guard and both IF arms. New decoding traverses every CALL (op33)
and RETURN (op3), without reachability filtering or expected total constants.
There must be at least one CALL and RETURN; the frozen compiler also contains
IFs required by the imported checker. An all-GO synthetic program is not an
alternate CLI admission mode. No row is sampled, merged, truncated or dropped.

External C0 selection/check-bound provenance and generator/startup/OS provenance
remain open. build.bin, input.trc and manifest.trc are opaque package context,
not authenticated receipts or parsed authority. Byte equality is neither ISA
truth nor permission to execute. The executable is read via os_arg(0), but its
serialized logical path is always native_stack_obligations.exe. No command-line
manifest/product/output directory or machine-specific executable path is emitted.
Original manifest-relative module paths are preserved exactly.

## Ordered output and bindings

Output: goals.trc, sites.bin, mapping.trc, problem.trc, lengths.bin, plus all nine
mandatory goals-I.trc and problem-I.trc pairs (I=0..8). The complete problem is
written last. Text outputs are canonical compact bytes: minimal legal quoting,
one ASCII space, byte-sorted map keys, no trailing LF. Human-authored source and
local host manifest may end in LF. Original input bytes are never normalized.

Kernel roles are unique lowercase local IDs, not paths. problem.trc is the bare
`!1 [(bytes ... name ... sha256 ...) ...]` reference array, in this order:
compiler-manifest, part-0.. in original order, part-lengths, generator,
product-0..10, dep-0.. in ns_paths order, stack-sites, mapping, **goals last**.
Lengths and SHA256 are computed over exact actual bytes. part-lengths and the
output lengths.bin are the original computed partition, already compared to
selected lengths.bin. mapping.trc has the ordered role/path/byte-count table;
part/product/dep roles are distinct even if bytes coincide. It does not contain
its own hash or problem hash. There is no circular binding. Its keys, in order,
are format, gates, inputs, roots, sentinels, status, stream. Status stays open.
The output goals and mapping are bound by problem rather than self-pinned.

The local quoted-path tools.trc selects 33 source/host files; ns_paths binds
those files in exactly the same order, then this tools.trc, this guide, P44/P62/
P73 public guides, original bootstrap/host/tools.trc, host profile, normative
02/03/12/13 and compact rules. Source packet/provenance checks must establish
that the executed generator came from this selected closure; computing source
hashes at runtime alone does not establish that fact. No stale static peer pins
are embedded. The original host manifest remains untouched.

### Mandatory exact singleton packages

The full goals.trc still contains ALL nine exact roots in the original order,
with the frozen D/H/B trees unchanged. No root, hypothesis, equality, premise,
conclusion or failure gate is altered or pruned for derivability. In addition,
all nine single-root goals-0.trc .. goals-8.trc and their problem-0.trc ..
problem-8.trc are mandatory on BOTH emit and check. These are additional proof
transport packages, not an optional pilot, alternate full contract or release
policy. No new roots or trusted rules are introduced. A shard success never
silently discharges an unproved root in the full nine-root problem.

Each goals-I.trc is the bare canonical `!1 [[id [D H B]]]` singleton wrapping
an EXACT byte copy of row I from the canonical full array, not regeneration
of an alternative goal or a projection justified by an unproved theorem.
Each problem-I.trc uses the full problem's identical ordered reference closure,
including mapping and stack-sites; only the final `goals` reference is replaced
with the true byte count and freshly computed SHA256 of goals-I.trc. The role
remains exactly goals and remains last. The full problem retains its original
full-goals reference and reference shape. Regeneration after a source/generator
change naturally rebinds those actual input bytes; old executable/source hashes
are never retained as stale pins. No singleton has a self-reference or new
mapping authority. The shared mapping retains all nine root IDs and all uses.

Emit writes the original non-problem files, then goal/problem pairs in index
order, then the full problem.trc last. Check requires exactly these 23 names,
with no duplicates, unknown replacements, missing pair, extra file or legacy
five-file-only package, independently of directory enumeration order. It then
compares every complete file. There is no flag for omitting an unresolved root.
Each ordinary singleton/problem remains bounded by 4 MiB and has no final LF;
the site stream's separate framing and existing caps remain unchanged.

Authored controls compare each singleton's exact raw row to the corresponding
full-array row, rebuild the full canonical array from all nine singleton rows,
and compare every preceding problem reference byte-for-byte, requiring the true
final goals role/length/digest. Canonical encoding is checked for every singleton
and problem. Wrong-root substitution, same-ID/domain/hypotheses with a changed body and
correctly rebound hash, a problem bound to another singleton,
a changed same-length reference closure and a missing pair must reject. Exact
directory membership controls cover the valid set and reversed enumeration,
duplicates/missing names, out-of-range and foreign replacements, extra files,
missing files, absent lists and the old five-file package. These controls are
authored but unrun, as are all builds/tests in this delivery.

### Bounded evidence stream, not an oversized compact parser

sites.bin is bounded opaque evidence. Its first 32 bytes are ASCII NSTACK01,
then three bytewise little-endian u64 values: total original mapped rows,
CALL count, RETURN count. Each selected site follows in original function/block/
instruction order, framed by an unsigned little-endian u64 byte length and that
many canonical `!1 [site-fields...]` bytes. Each individual frame is <=4 MiB;
the whole byte stream is <=64 MiB. No global compact parse is attempted or
permitted when the aggregate exceeds 4 MiB. Check regenerates and compares the
entire stream, with exact EOF; it does not trust incoming frame lengths/counts.
This framing grants no parsing or proof authority. Controls parse bounded
synthetic frames only. mapping.stream is:

```text
[NSTACK01 32 67108864 4194304 TOTAL_ROWS CALL_COUNT RETURN_COUNT]
```

Caps fail closed: original source/TCODE <=4 MiB, source partition per inherited
reader, PE <=64 MiB, native map <=16 MiB, all 11 retained selected files <=256 MiB
together, each retained file <=64 MiB, generator <=32 MiB, each dependency and
ordinary generated record <=4 MiB, site stream <=64 MiB. No larger parser limit
or special accepted suffix is introduced. Resource exhaustion stays unresolved.

## Exact actual observations

All binary reads use P44 bytewise LE, including unaligned rel32/immediates and
framed lengths. Every row starts at its unique mapped boundary after its exact
14-byte EBP source-word/fuel-zero guard. Nonzero alternate arm fields on CALL/
RETURN reject. Full body and original mappings are checked before observations.

Common site fields, positions 0..10:

```text
[row fi bi ii functionName blockName siteName
 [word part sourceBegin sourceEnd opcode nativeBegin nativeEnd alternate]
 [destinationSlot resultCount argumentCount [orderedResultTypeCodes...]]
 [[argumentType localSlotOrU64Max literalLow literalHigh]...]
 [[loadBegin loadEnd stageEnd]...]]
```

The final bracket above closes only this explanatory prefix. Each real site
continues with the operation-specific fields below. A local operand is decoded
as both actual R14 low/high loads at 16*slot and 16*slot+8; a literal as both
actual 64-bit immediates, including zero/sign extensions and u128 high limbs.
Each argument is then stored to R13 at 16*i and 16*i+8. No literal is recast as
an invented source access. Complete original operand types/order and output
types/counts are checked independently against the callee/function signatures.

CALL has 15 total fields. Positions 11..14:

```text
[capacityBegin 16384 12336 saveBegin 0 8 16
 leaNextRVA rawContinuationRel32 continuationRVA nextSourceWord
 destinationSlot destinationBytes]
[argumentCount guardBegin guardEnd copyBegin copyEnd 2*argumentCount 12336]
[commitBegin 0 1 16384 jumpBegin rawTargetRel32 targetRVA
 calleeOrdinal calleeName calleeContract importedAcrossPart serviceClass]
[0 1 2 3 4 6 7]
```

The capacity sequence is exactly LEA R11,[R15+0x4000], CMP R12,R11, JAE 0x3030.
It follows staging but precedes private saves. At saveBegin, the old R14 is
stored at [R12+0], LEA computes the continuation at saveBegin+11+signedRel32,
then [R12+8] is saved, R12 advances by 16, R14 advances by 16*destinationSlot.
Continuation must equal nativeEnd and the exact NEXT typed instruction's mapped
entry in the same block, not merely an address within this row. It is not the
callee entry or native hardware call return. No result-register load is assumed.

When argumentCount>0, the frame guard compares R14+16*count with [R15+8], using
unsigned JA to 0x3030. It is followed by R13->R14 REP MOVSQ with count 2*count.
When count=0 BOTH guard and copy are absent and all four copy cut points equal.
Terminal commit is decrement RBX, conditional optional hook with event kind 0
at 0x4000, then exact rel32 JMP to the original typed callee's first mapped
block. Imported earlier-part functions, including WinFilesV1-qualified service
bodies, are retained and labeled. serviceClass is typed-service-body only for
that checked contract; otherwise typed-callee. A contract name does not invent
a fixed 0x2400 transfer: all JMPs must match complete independent reconstruction
and the exact typed entry. Unsupported alternate service dispatch rejects.

RETURN has 14 total fields. Positions 11..13:

```text
[resultCount guardBegin guardEnd copyBegin copyEnd 2*resultCount 12336]
[commitBegin 0 1 16384 restoreBegin 16 0 8]
[1 2 5 6]
```

Stage all output low/high limbs, guard/copy to CURRENT R14 (before restoring
caller R14), commit once/event0/optional hook, then exact 13-byte suffix:
SUB R12,16; MOV R14,[R12+0]; JMP [R12+8]. There is NO local empty/private-stack
underflow guard. Correct result placement depends on the earlier CALL frame
movement, callee/caller relation and staging bridges, still open. RETURN has a
runtime indirect target; no observed static return address is invented.

Root indices are the mapping.roots order below. They bind common conditional
schemas, not proofs or verified executions. P73 remains the open staged OLD
payload/temp-copy bridge; byte equality alone does not derive it here. Every
actual selected CALL/RETURN is included, including zero arity and cold bodies.
All other opcodes remain outside this private-stack layer but are retained in
the complete source/word/map/PE binding, never silently reclassified as safe.

### Sentinel distinctions

mapping.sentinels retains exact fixed-root observations. Each row is:

```text
[kind rootBegin rootEnd 12304 12288 12296 leaNextRVA
 rawContinuationRel32 continuationRVA entryRVA 100000000000]
```

The exact 39-byte root prefix sets R12=R15+0x3010, writes old R14 at R12-16
(R15+0x3000), continuation at R12-8 (R15+0x3008), initializes fuel and JMPs to
its independently mapped entry. Ordinary console root is anchored at 0x203f
and continuation 0x2f00. With the independently qualified file-service profile,
reuse r_fixed_file_start to obtain its exact final root cut (no pattern search),
with service continuation 0x2600; reuse r_fixed_pure's independently constructed
occupied contiguous segment at 0x2c00 to obtain its final root before the known
gap at 0x2e00, with task continuation 0x2e00 and compiler root entry. All root
bytes/targets are separately decoded from the actual checked PE. No interpreter
is added; the full independent fixed-services comparison is still mandatory.

Thus one mathematical slot base is B=R15+0x3000, limit B+4096. Startup uses
slot zero and initial top B+16. The 256 slots INCLUDE the sentinel; at most 255
ordinary nested records fit above it. A depth-one RETURN reads the outer/task/
service sentinel, not an ordinary caller. A depth-zero RETURN would retreat
below B; it is NOT admitted by retreat and has no invented guard. Depth>256,
invalid or nonaligned pointers, sentinel ownership/validity, exceptional service
restarts and recovery histories remain explicit unresolved state gates.

## Exact public kernel goals

One modest bare array: `!1 [[id [D H B]] ...]`; nine roots in the order below.
D is oldest first; variable slot s among t entries is `[v (t-1-s)]`, lifted by
one per enclosing binder. W=[Word 64], Z(n)=[z 'n'], Q(n)=[n 'n'],
NZ(a,b)=[imp [eq a b] -], TZ(n)=[toZ n]. All other operators below expand to
the elementary same-named kernel terms: add/sub/mul/read/put/eq/le/lt/and/imp/all.
Symbolic Int EQ(a,b), used in roots 3..7 only, is exactly
[and [le a b] [le b a]] via imported nf_equal. It asserts both orders, not a
new inference rule or an assumed symbolic equality. Map/closed eq remains eq.
No opaque predicate, desired invariant hypothesis or arbitrary Bool split is
used. C(L) is the EXACT balanced conjunction: empty -> +, singleton -> element;
otherwise split at floor(length/2), form [and C(left) C(right)]. Ordered lists
below fix exact tree shape, including hypotheses. Z(negative) is not emitted:
-2147483648 is [sub Z(0) Z(2147483648)].

### 0. native-stack.save-pair

D=`[[Map Int W] Int W W Int]`, oldest names M,P,FP,RIP,X. H=[].
S=put(put(M,P,FP),add(P,Z(8)),RIP).
B=C of these three leaves in order:

1. eq(read(S,P),FP)
2. eq(read(S,add(P,Z(8))),RIP)
3. imp(and(NZ(P,X),NZ(add(P,Z(8)),X)),eq(read(S,X),read(M,X)))

The differing adjacent keys must be proved, not assumed as a readback. FP and
RIP are arbitrary Word64 saved values, not assumed denotations of valid pointers.

### 1. native-stack.nested-pair

D=`[[Map Int W] [Map Nat [Map Int W]] [Map Nat Int] [Map Nat W]
Nat Int W W]`, oldest names M,Hist,Keys,Values,N,P,FP,RIP.
S as above. H, exact order:

1. eq(read(Hist,Q(0)),S)
2. all Nat k. imp(lt(TZ(k),TZ(N)),
   eq(read(Hist,succ(k)),put(read(Hist,k),read(Keys,k),read(Values,k))))
3. all Nat k. imp(lt(TZ(k),TZ(N)),le(add(P,Z(16)),read(Keys,k)))
4. le(Z(0),P)
5. le(add(P,Z(16)),Z(18446744073709551615))

B=`all Nat n. imp(le(TZ(n),TZ(N)), and(
eq(read(read(Hist,n),P),FP),
eq(read(read(Hist,n),add(P,Z(8))),RIP)))`.
These are exact save and put RECURRENCES for arbitrary finite well-scoped
intervening writes above the saved pair, not assumed preservation invariants.
No assumptions that saved-slot loads already equal FP/RIP occur in H.
The proof requires Nat induction, including arbitrary horizon N and prefix n.

### 2. native-stack.nested-frame

D is previous D followed by Int X. H is the same five lifted hypotheses, then:

6. NZ(P,X)
7. NZ(add(P,Z(8)),X)
8. all Nat k. imp(lt(TZ(k),TZ(N)),NZ(read(Keys,k),X))

B=`all Nat n. imp(le(TZ(n),TZ(N)),
eq(read(read(Hist,n),X),read(M,X)))`.
This frame is guarded by exact key disequalities, not an order-based excluded
middle. X is otherwise arbitrary; no implicit nonaliasing of banks is assumed.
Actual effects below the saved frontier, or at X, are outside this microprofile.

### 3. native-stack.capacity-room

D=[Int Nat], oldest B,d. P=add(B,mul(Z(16),TZ(d))), E=add(B,Z(4096)),
A=add(P,Z(16)). H in order:
le(Z(0),B); le(E,MAX); le(Z(0),TZ(d)); lt(TZ(d),Z(256)).
MAX=Z(18446744073709551615). B=C of:

1. lt(P,E)
2. le(A,E)
3. le(Z(0),P)
4. le(A,MAX)
5. EQ(sub(A,Z(16)),P)
6. lt(add(P,Z(8)),A)

The explicit TZ(d)>=0 is the legitimate Nat-to-Int domain premise, not the
range conclusion. Relative 16-byte alignment is built into P. Absolute
alignment/valid writable storage is not a kernel assertion here.

### 4. native-stack.capacity-full

Same D, P, E. H: le(Z(0),B); le(E,MAX); EQ(TZ(d),Z(256)).
B=C of EQ(P,E); imp(lt(P,E),-); le(P,MAX).
This proves the full boundary fails the observed unsigned strict-room test,
not that the physical fault handler preserves arbitrary state. No save/charge
is observed before this capacity branch, but operand staging already occurred.

### 5. native-stack.retreat

Same D, P, E. H: le(Z(0),B); le(E,MAX); le(Z(1),TZ(d)); le(TZ(d),Z(256)).
R=sub(P,Z(16)). B=C of:

1. EQ(R,add(B,mul(Z(16),sub(TZ(d),Z(1)))))
2. EQ(add(R,Z(16)),P)
3. le(B,R)
4. le(Z(0),R)
5. le(add(R,Z(8)),MAX)

Combine the exact final saved-pair readback at P_saved with this retreat,
where current top=P_saved+16, to restore both original values. No additional
saved-load equality premise is supplied. Depth zero is deliberately excluded;
the concrete examples show its below-base retreat separately.

### 6. native-stack.destination-index

D=[Int Int Int Int Int], oldest F,slot,count,index,L.
G=add(F,mul(Z(16),slot)); E=add(G,mul(Z(16),count));
K=add(G,mul(Z(8),index)). H exact order:
le(Z(0),index); le(Z(0),count); le(Z(0),slot); le(Z(0),F);
lt(index,mul(Z(2),count)); le(E,L); le(L,MAX).
B=C of:

1. le(G,K)
2. le(add(K,Z(8)),E)
3. le(Z(0),K)
4. le(add(K,Z(8)),MAX)
5. EQ(E,add(F,mul(Z(16),add(slot,count))))
6. EQ(sub(G,mul(Z(16),slot)),F)

CALL instantiates slot=actual destination; RETURN copy uses slot=0 relative
to current frame. The final leaf relates caller base recovery arithmetically;
it is not a claim that the saved Word64 denotes F. For count=0 there is NO
admitted limb index, and the actual decoder requires no guard/copy; the closed
zero-count example does not pretend this empty indexed domain executed a copy.
No source/destination/temp alias or forward-copy fact is inferred from bounds.

### 7. native-stack.relative

D=[Int Int Int], oldest U,delta,imageBase. T=add(U,delta).
H exact order: le(sub(Z(0),Z(2147483648)),delta);
le(delta,Z(2147483647)); le(Z(0),T); le(Z(0),imageBase);
le(add(imageBase,T),MAX).
B=C of EQ(sub(T,U),delta); EQ(sub(T,delta),U);
EQ(sub(add(imageBase,T),imageBase),T); le(Z(0),add(imageBase,T)).
Each actual observed raw rel32 is independently signed/decoded with P44, with
U=leaNextRVA and T=the exact continuation (also roots' fixed sentinel returns),
or U=nativeEnd and T=callee entry for JMP. Target equality is checked on actual
bytes/maps, not inserted as an axiom. Physical loaded-base and Word64 address
representation/nonwrap remain external correspondence conditions.

### 8. native-stack.examples

D=`[[Map Int W]]` oldest M, H=[].
A=put(put(M,Z(0),word(64,'11')),Z(8),word(64,'22'));
N=put(A,Z(16),word(64,'33'));
R=put(put(N,Z(0),word(64,'44')),Z(8),word(64,'55')).
B=C of these twelve leaves in order:

1. eq(read(N,Z(0)),word(64,'11'))
2. eq(read(N,Z(8)),word(64,'22'))
3. eq(read(R,Z(0)),word(64,'44'))
4. eq(read(R,Z(8)),word(64,'55'))
5. eq(read(R,Z(16)),word(64,'33'))
6. eq(read(R,Z(24)),read(M,Z(24)))
7. lt(Z(4080),Z(4096))
8. eq(add(Z(4080),Z(16)),Z(4096))
9. imp(lt(Z(4096),Z(4096)),-)
10. eq(mul(Z(0),Z(16)),Z(0))
11. eq(sub(Z(16),Z(16)),Z(0))
12. lt(sub(Z(0),Z(16)),Z(0))

Concrete adjacent/nested/reused records, old outside frame, last legal/full
slot, zero copy extent, sentinel pop and invalid empty retreat are nonvacuous
math examples over arbitrary initial memory, not sampled production executions.

## Remaining gates and claims not made

The microprofile models only exact saves and explicit finite put histories.
It does not derive their occurrence from the ISA, a supplied hash, byte equality
or a successful operation assumption. Closing these goals alone establishes
neither a native CALL, RETURN, callee contract, complete function, compiler,
validity, permission, coverage nor progress theorem. All decoded byte vectors,
ordered operands, offsets, saved fields and events need the physical/source
representation bridge. Keep live private stack/temp/frame allocations,
permissions, provenance, initialization, alignment, canonical representations,
valid grants, direction flag, REP state/effects, nonwrapping register arithmetic,
faults and precommit-body effects, hook observations/clobbers, caller/recursive
history, sentinel/outer/task/service recovery, reachability, actual feasible
branch coverage and external check-bound/provenance unresolved until separately
proved. The arbitrary finite Keys/Values history covers only well-scoped writes
above the pair; no assertion says all real callee effects satisfy that premise.
Staging can fault or modify temporary storage before a later capacity failure;
frame failure follows private saves and R12/R14 movement on CALL. Neither is
misreported as an unchanged whole-machine failure. Exceptional task/service
restarts may replace the sentinel and must not be composed as ordinary returns.

## Owner reproduction and authored controls (not run)

Freeze the exact selected closure and immutable product. Copy only local
manifest-selected relative paths into fresh private scratch; copy this local
tools.trc to scratch bootstrap/host/tools.trc. Do not edit the original host
manifest or any prior proof component. With independently admitted startup:

```text
start build native_stack_obligations NEW.exe
start check native_stack_obligations NEW.exe NATIVE_STACK_PROGRAM_INPUT_PIN
```

The check pin is this program's independently established source-packet pin,
not a startup/product/candidate pin. From the original source root run controls,
then emit and check above against selected check-bound C0. Independently validate
complete site counts/cuts/reference identity, kernel typing and all nine exact
root replays. Preserve input identities, commands/settings, start/end/durations,
exit codes and diagnostics. Do not refresh sources during verification.

Authored controls: two-part public synthetic import/call source, nested zero-
argument call, nonempty/literal/u128 low+high call, two-arm IF and zero/nonzero
RETURN; exact stream framing and canonical per-frame/goals arity and mandatory singleton/reference/membership
controls above; changed high
literal, capacity condition/target, old-frame save, continuation, stack advance,
frame movement, copy count, event, hook, callee jump, return retreat/jump slot
and source map must reject. Independent fixed-root helper supplies a positive
console sentinel and malformed save/continuation/fuel/entry controls. Abstract
bank controls retain saved cells under above-frontier writes, reuse a record
and expose clobber when the frontier premise is violated; capacity zero/last/
full and nested retreat arithmetic are covered. These mini-images are not
accepted as real C0 packages. No fixtures or generated class output are checked
in. Author performed static delimiter/call-arity/dependency/text inspection
only. Build, controls, selected-product generation/comparison, goal typing and
kernel proof replay remain owner-run and outstanding at delivery.
