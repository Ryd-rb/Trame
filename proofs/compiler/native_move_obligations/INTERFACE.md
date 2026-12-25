# P73: staged native move micro-effects

Standalone independent !s2 library/CLI; sole writes are this directory.
P44 boundary/goal helpers and P62 load/edge/goal helpers are imported read-only,
with the existing independent typed/native/PE/ownership closure. No P44/P52/P62,
producer, protected/native or checker edits. No P25/P56 tuple-only model is
copied. This layer models physical-keyed logical banks and aliased destinations,
not another PC/charge or scalar-computation theorem. No derivations/new rules.
Author builds, controls, selected C0 ingestion and kernel replay are unrun.
Static source inspection is not compilation or proof acceptance.

## Commands and immutable selected product

From the original frozen repository root:

```text
native_move_obligations controls
native_move_obligations emit compiler.trc VERIFIED_PRODUCT_DIR OUTDIR
native_move_obligations check compiler.trc VERIFIED_PRODUCT_DIR OUTDIR
```

Emit requires an absent directory; check requires a closed four-file directory
and exact regeneration/comparison. No inputs or existing artifacts are changed.
The original compiler manifest must have exact SHA256
`1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff`.
Independent r_read_frozen verifies every original part, hash, boundary, signature,
import and type. Selected complete product members, all retained and bound:
`sources.bin lengths.bin linked.trame code.words sites.tsv origins.bin map.bin
program.exe build.bin input.trc manifest.trc`.
Compare full original sources/partition and reconstructed linked source, complete
TCODE01 words, sites and origins. Independent r_check_pe then compares complete
PE/map/body/fixed services, including all cold rows and both IF arms. P62's
exhaustive map/guard/IF boundary checker is reused. No PE interpretation, machine
execution or reconstruction-only success mode. No expected totals are accepted.
The selected frozen compiler contains IFs; a GO-only synthetic/other program is
not an alternate CLI admission mode. The generator requires actual move uses.

All external check-bound/C0 selection and startup/executable/OS provenance gates
remain open. The package context files are hashed, not authenticated receipts.
Source/PE byte equality is not ISA, memory-validity or execution evidence.
Use protected quiescent paths. Inherited source/TCODE <=4 MiB, PE <=64 MiB,
map <=16 MiB, selected retained product <=256 MiB, tool <=32 MiB, generated
metadata <=64 MiB and goals/problem <=4 MiB caps remain fail-closed. No site,
limb, width or arity is truncated to fit. Resource/proof failure is unresolved.

## Actual staged-move extraction

Every original IF arm and analogous GO is retained, in original function/block/
instruction/arm order. Calls/returns and other operations remain outside this
move layer. P62 resolves exact typed target blocks from original ordinals and
actual map entries, independently decodes both IF arm segments, ordered operand
low/high loads, R13 temporary stores, destination guard, REP count, arm commit
and final JMP to exact target. Forward/self/backward or coincident targets do
not merge an arm or its arguments. The full selected body/map is checked first.

GO uses the same P62 nb_load/nb_commit and P44 bytewise/relative helpers, with a
small GO adapter because nb_edge hardwires IF event kinds 1/2. It checks ordered
R13 writes, guard/copy/count and exact end/target, using GO event kind zero.
No PE decoder or long native helper is reimplemented. All binary reads are
bytewise little endian, including unaligned fields. Unsupported/truncated/
nonunique/mismatched cuts reject rather than disappear.

Each argument has two Word64 limbs, including Bool, narrow integer, u128 and
pointer arguments. For argument i and half h=0/1, ordered limb j=2*i+h:

* A local loads OLD physical source frame displacement 16*local+8*h.
* A literal retains its exact independently checked low/high immediate Word64;
  it has NO source key or invented dummy physical access.
* Temporary displacement is 8*j, destination displacement is 8*j.
* Stage and copy prefix counts are j; tail counts are 2*argumentCount-j-1.
* Every limb is bound to local-transfer or literal-transfer below. Zero-count
  edges instead bind zero-count; no readback is fabricated for an empty edge.

Records retain original word/part/spans/opcode/arm, complete P62 IF or GO edge
cut evidence, exact ordered typed operands, and every limb's argument/half/type,
local-source displacement or literal word, temp/destination displacement and
prefix/tail counts. Actual temp base is R13 and source/destination base is R14.
Kernel model permits arbitrary source/destination overlap, including equality;
there is NO source/destination separation premise. The actual register/address
representation still needs external evidence. Staging completes before REP copy,
but bytes alone do not prove alias safety or simultaneous semantic substitution.

## Exact common kernel model

There are eight ordered roots, deduplicated across all uses, in one small bare
`!1 [[id [D H B]] ...]` array. Use Z(n)=[z 'n'], N(n)=[n 'n'], and
NE(a,b)=[imp [eq a b] -]. read/put are elementary kernel map operations.
No desired readback, frame invariant or completed-copy result is a hypothesis.
All logical transitions below are explicit abstract micro-effect profile
premises, NOT assertions that decoded ISA already implements them.

1. `native-move.put-hit`:
   D=`[[Map Int [Word 64]] Int [Word 64]]`, H=`[]`.
   B=`[eq [read [put [v 2] [v 1] [v 0]] [v 1]] [v 0]]`.
2. `native-move.put-frame`:
   D=`[[Map Int [Word 64]] Int [Word 64] Int]`,
   H=`[[imp [eq [v 2] [v 0]] -]]`.
   B=`[eq [read [put [v 3] [v 2] [v 1]] [v 0]] [read [v 3] [v 0]]]`.
3. `native-move.prefix-frame`:
   D oldest-first: Initial:Map Int Word64, Hist:Map Nat(Map Int Word64),
   Keys:Map Nat Int, Values:Map Nat Word64, N:Nat, X:Int.
   H, in order: Hist[N0]=Initial;
   all p:Nat, toZ(p)<toZ(N) implies
   Hist[succ p]=put(Hist[p],Keys[p],Values[p]);
   all p:Nat, toZ(p)<toZ(N) implies NE(Keys[p],X).
   B: all p:Nat, toZ(p)<=toZ(N) implies
   read(Hist[p],X)=read(Initial,X).
   Hist/Keys/Values reads use Nat indices; bank reads use Int keys. Each all
   binder increments old free-variable depths. This bounded prefix theorem
   permits ordinary natural induction without a split between a hit index
   and a later frame index. Values are arbitrary, not assumed old snapshots.

For roots 4/5/6, D has exactly 22 slots, oldest-to-newest. A slot s at binder
depth d is `[v (21-s+d)]`:

```text
0 OLD:Map Int Word64
1 SP:Map Nat(Map Int Word64)    2 ST:same
3 CP:same                     4 CT:same
5 VSP:Map Nat Word64           6 VST:same
7 NSP:Nat  8 NST:Nat  9 NCP:Nat  10 NCT:Nat
11 SrcKey:Int 12 TempKey:Int 13 DestKey:Int
14 TB:Int 15 SB:Int 16 DB:Int 17 FrameBytes:Int
18 aligned:Bool 19 validRegions:Bool 20 forward:Bool
21 Literal:Word64
```

SP/ST are stage prefix/tail histories; CP/CT are copy prefix/tail histories,
relative to one selected limb. This isolates a single hit between two frame
segments, avoiding an unproved j<k versus j=k case split. Previous/future stage
values VSP/VST are universally arbitrary: the theorem is stronger than assuming
those other snapshots were correct. Actual values and their origins remain
bound per use. Copy transitions below instead explicitly read CURRENT temp.

Define index p:Nat and four keys:

```text
kSP(p)=TB+8*toZ(p)
kST(p)=TB+8*(toZ(NSP)+1+toZ(p))
kCP(p)=DB+8*toZ(p)
kCT(p)=DB+8*(toZ(NCP)+1+toZ(p))
tCP(p)=TB+8*toZ(p)
tCT(p)=TB+8*(toZ(NCP)+1+toZ(p))
A=toZ(NSP)+1+toZ(NST), bytes=8*A
```

The exact H profile is ordered as follows (binary arithmetic is add/mul with
left grouping as displayed; all decimals are exact Z literals):

* aligned, validRegions, forward, as separate Bool hypotheses.
* 0<=TB, 0<=SB, 0<=DB, 0<=FrameBytes, in that order.
* bytes<=FrameBytes.
* TB+bytes<=Z(18446744073709551615), SB+FrameBytes<=that maximum,
  DB+FrameBytes<=that maximum.
* `or(TB+bytes<=SB, SB+FrameBytes<=TB)`, then
  `or(TB+bytes<=DB, DB+FrameBytes<=TB)`: explicit temporary interval separation
  from source and destination frames, NEVER source/destination separation.
* NSP=NCP, NST=NCT.
* TempKey=TB+8*toZ(NSP), DestKey=DB+8*toZ(NCP).
* LOCAL profile only: SB<=SrcKey; SrcKey+8<=SB+FrameBytes.
* SP[N0]=OLD.
* ST[N0]=put(SP[NSP],TempKey,read(SP[NSP],SrcKey)) for LOCAL;
  ST[N0]=put(SP[NSP],TempKey,Literal) for LITERAL.
* CP[N0]=ST[NST].
* CT[N0]=put(CP[NCP],DestKey,read(CP[NCP],TempKey)).
* For phase SP, ST, CP, CT in order, append its transition then protected-key
  premise. For all p<that phase's count:
  SP[succ p]=put(SP[p],kSP(p),VSP[p]);
  ST[succ p]=put(ST[p],kST(p),VST[p]);
  CP[succ p]=put(CP[p],kCP(p),read(CP[p],tCP(p)));
  CT[succ p]=put(CT[p],kCT(p),read(CT[p],tCT(p))).
  Protected keys: NE(kSP(p),SrcKey) for LOCAL only;
  NE(kST(p),TempKey); NE(kCP(p),TempKey); NE(kCT(p),DestKey).
  The LITERAL profile omits the SP/SrcKey separation premise as well as local
  source bounds: an unused SrcKey is not made into a fabricated valid key.

Every p<count test expands to lt(toZ(p),toZ(count)). All bounded transition and
NE premises are explicit `all Nat (imp guard body)`. The interval or conditions
are caller/domain preconditions, not a demanded ordering split in the proof;
the exact fixed-key NE conditions are retained explicitly. Address/stride
separation must be discharged for actual uses. Alignment, complete physical
region validity and forward-copy direction are corresponding explicit profile
conditions, not facts extracted from instruction bytes. In particular REP
MOVSQ's DF=0, valid/disjoint temp storage, frame capacity and ordinary physical
access rights remain open caller/ISA obligations.

4. `native-move.local-transfer`: D above, H LOCAL profile,
   B=`eq(read(CT[NCT],DestKey),read(OLD,SrcKey))`.
5. `native-move.literal-transfer`: same full D, H LITERAL profile,
   B=`eq(read(CT[NCT],DestKey),Literal)`.
   These compose source-prefix preservation -> current source hit -> temp tail
   frame -> current-temp copy prefix preservation -> copy hit -> dest tail
   frame. Both hits read CURRENT maps, not desired frozen values. No completed
   copy or old-source readback is inserted as an assumption. Permutations and
   duplicate source slots are unrestricted, even when destination aliases them.
6. `native-move.transfer-frame`: same D, H LITERAL profile (arbitrary hit value,
   so frame behavior does not depend on whether that value came from a local).
   B=all X:Int, if NE(TempKey,X), NE(DestKey,X), and, for all bounded phase
   indices, NE(kPhase(p),X), then read(CT[NCT],X)=read(OLD,X).
   The antecedent is a balanced conjunction: two hit NE conditions, then SP/ST/
   CP/CT guarded all-Nat NE conditions in phase order. Binder lifting is exact:
   under X use old slot depth1; under each p use old slot depth2 and X=v1.
7. `native-move.zero-count`: D=`[Map Int Word64, Map Int Word64, Map Int Word64]`
   (Initial, stage0, copy0), H=`[[eq [v 1] [v 2]] [eq [v 0] [v 1]]]`,
   B=`[eq [v 0] [v 2]]`. Only the two zero-step base identities are premises.
8. `native-move.stride-eight`: D=`[Int Int Int]` (base,i,j),
   H=`[[lt [v 1] [v 0]]]`.
   B=`and(lt(base+8*i,base+8*j),NE(base+8*i,base+8*j))`.

These are mathematical local micro-effect obligations, not assumed proofs of
machine behavior. They use only elementary kernel sorts/maps/read/put/all/imp/
eq/order/arithmetic. No new trusted iterator, simultaneous-copy axiom, arbitrary
Bool split or tuple-payload result is required. Prefix induction and lookup
proofs must still be produced and checked independently; author has run neither
proof search nor kernel checks. If current proof tooling cannot construct them,
leave roots open rather than assume readbacks, cap arities or weaken hypotheses.

## Exact binding, output and unresolved application

Output goals.trc, mapping.trc, lengths.bin, problem.trc (last). Every new compact
record is canonical, shortest atoms, sorted keys, one-space separators and no
final LF. Stdout alone uses LF framing. Original subjects are not normalized.
Problem is the bare ordered Artifact array, each with exactly
`(bytes N name ROLE sha256 DIGEST)` computed from actual bytes.
Role order: compiler-manifest, ordered original part-N, part-lengths, generator,
product-0..10, dep-0..41, move-sites, exact goals last. The installed 42-path
closure is explicit in main.trame. Every consumed file is actually bound.
The separately bound inputs table maps role IDs to stable logical paths/counts;
roles are distinct lowercase local identifiers, not paths. Actual tool bytes
are read via argv0 but labeled native_move_obligations.exe; actual selected
manifest bytes are labeled compiler.trc. No absolute/caller/machine path is
serialized. Original part/dependency paths are normalized relative paths,
products fixed basenames. File identity/digest is not executable provenance.
Mapping paths/observations have no self-hash; no problem/verdict/derivation or
container referring back to them enters problem identity.

Move rows retain [sourceRow,part,sourceBegin,sourceEnd,opcode,arm,word,limbCount,
edgeEvidence,orderedOperands,limbUses,zeroOrNonzeroProfile,openGates].
Each limbUse is [j,argumentIndex,half,type,local-or-literal-root,
sourceDisplacementOrNull,literalWordOrNull,8*j,prefixCount,tailCount].
P62 edge evidence supplies full ordered temporary/copy/target cuts; GO evidence
supplies the corresponding zero-kind counts/cuts/target. Register roles TB=R13,
SB=DB=R14 are observed encodings, not established physical-state identities.
Each query instantiates prefix/tail counts as j and limbCount-j-1 on both
phases. Generic mathematical addresses use these actual 8-byte stride fields.
Every low AND high limb, repeated operand and literal is retained. The final
root family covers every instantiated old-local or literal query; zero-count
edges have explicit zero-count links rather than fake queried readbacks.

The abstract histories and arbitrary preceding stage values must be related to
the actual decoded instructions and original typed payload representation.
These are residual semantic/representation obligations, not trusted evidence
from byte equality. All original payload, pointer/provenance, failure/safety,
ISA denotation, hook, caller/history, progress, actual feasibility/coverage and
external check-bound/provenance gates remain open. No execution, whole-compiler,
complete-function or physical alias-safety claim follows from these roots alone.

## Owner reproduction and authored controls (not run)

Freeze inputs. Copy only manifest-selected relative files to fresh private
scratch and local tools.trc to scratch bootstrap/host/tools.trc; never modify
shared/previous scopes. From scratch with admitted startup/tool provenance:

```text
start build native_move_obligations NEW.exe
start check native_move_obligations NEW.exe NATIVE_MOVE_PROGRAM_INPUT_PIN
```

Supply this program's independently established source-packet pin, not startup,
product or candidate pins. Run controls, then emit/check against the selected
immutable check-bound C0 from the original root. Preserve command/settings/
identities/start/end/exits/diagnostics and failures. Independently validate every
use-site and exact reference, kernel typing and proof replay. No source refresh
or expected totals are part of build or generation.

Authored controls use public synthetic typed source and independent body/map
reconstruction: IF swap/permutation and duplicate arguments, u128 literal low/
high limbs, GO literals and zero count. They do not execute machine bytes.
Concrete bank controls stage into a disjoint temp range before copying over
the OLD source range, check permutations/duplicates and untouched frame, expose
clobber from an unstaged overlapping swap, exercise zero-count identity and
stride distinctness, and check canonical eight-root syntax. Minimal synthetic
containers are not admitted C0 PE packages. No fixtures or generated class
outputs are stored in Git. All builds/controls/selected-C0/kernel validation are
owner-run and outstanding for this delivery.
