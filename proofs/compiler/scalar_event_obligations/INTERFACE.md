# Local scalar event/state bridge (P103)

Independent ordinary `!s2` library + command/cases. P33/P59 algorithmic libraries
are read-only. No proof derivations, producer implementation, kernel changes,
full-state closure or source/native certification. All outputs have open status.
The author has run no build/test, including no .trame-build process.

## Commands and exact input closure

Use local tools.trc only as scratch bootstrap/host/tools.trc, preserving the
original host manifest. All paths are single-quoted and names use underscores.

```text
start build scalar_event_obligations NEW.exe
start check scalar_event_obligations NEW.exe SCALAR_EVENT_INPUT_PIN
start build scalar_event_cases NEW_cases.exe
start check scalar_event_cases NEW_cases.exe SCALAR_EVENT_CASES_INPUT_PIN
```

Each input-packet pin is independently established for that exact program and
manifest, not an executable digest or another program's pin. Join/admit products
before executing. From the original frozen repository root:

```text
scalar_event_obligations dependencies NEW_DEPS.trc
scalar_event_obligations generate compiler.trc CODE NEW_DEPS.trc NEW_DIR
scalar_event_obligations compare compiler.trc CODE NEW_DEPS.trc DIR
scalar_event_cases
```

CODE is separately supplied complete raw TCODE01, never a fragment, native
image or substituted source reconstruction. P33 ss_walk compares every byte
against independently reconstructed source words, then independently decodes
actual signatures, destinations, operands, qualifiers, all sites and final
sentinel through exact EOF. P59 si_inventory repeats its full actual decode.
All cold sites remain present. r_read_frozen captures every original part and
checks actual module pins; original compiler.trc SHA256 must be
1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff.

Dependency generation captures the actual local host manifest, every selected
module in all groups, this guide, P33/P59 public guides, UM-S/kernel and compact
specifications. Generate/compare regenerate those exact canonical descriptor
bytes from actual files and require byte equality with DEPS. No submitted hash
is trusted without reading the file. The running generator executable is
captured separately. Startup/compiler, host, OS and kernel provenance remain
external trust inputs. No supplied dependency verdict establishes them.

Generation requires an absent directory. Compare regenerates all artifacts
from original inputs/CODE/DEPS/tool, not supplied proofs or goals; it compares
every byte and closed directory entry count. It is deterministic replay of
one generator, not two independent implementations. Preserve exact inputs,
commands/settings, tool identities, start/end/stage timings, exits and failures.

## Exact shared bridge D/H/B

For each **actually used** P33 result sort, one SUCCESS and one FAULT root are
emitted in Bool,Word8,Word16,Word32,Word64,Word128 order, skipping absent sorts.
Within a sort SUCCESS precedes FAULT. IDs are scalar-event.bool.success/fault
or scalar-event.word<W>.success/fault. Signed/unsigned classes share the same
Word result sort, with exact uint bit-pattern payload, not signed decoding.
No pointer result is admitted. No arithmetic safety fact is assumed.

D, oldest to newest, has exactly fourteen entries:

```text
[Bool Bool Value Value [Map Nat Value] [Map Nat Value]
 Nat Nat Nat Nat [Map Nat Nat] Nat Int Nat]
```

They represent Ds,Dt,Vs,Vt,Fs,Ft,destination,opcode,sourceSite,targetSite,
SiteMap,clock,faultSentinel,index respectively. Thus their newest indices are
13,12,11,10,9,8,7,6,5,4,3,2,1,0. Value is Bool or [Word w].

Define Us=put(Fs,destination,Vs), Ut=put(Ft,destination,Vt),
Ps=ite(Ds,Us,Fs), Pt=ite(Dt,Ut,Ft). H is exactly:

```text
0: eq(read(SiteMap,sourceSite),targetSite)
1: eq(Fs,Ft)
2: eq(Ds,Dt)
3: imp(and(Ds,Dt),eq(Vs,Vt))
4: imp(Ds,eq(Us,Ut))
5 SUCCESS: Ds
5 FAULT: imp(Ds,false)
```

H1 is P33's existing final frame-equality hypothesis. H2,H3,H4 are exact
components of P33's conclusion, not newly asserted safety. No event equality,
postframe equality, successful execution, history update or arbitrary P59
preservation is in H. Both no-decidability branches remain independent. There
is no third composition theorem and no hidden Ds-or-not-Ds assumption.

Each side independently constructs its outcome and payload:

```text
payload(V) = uint(V)                     for Word
payload(V) = ite(V,z('1'),z('0'))          for Bool
Es = tuple(opcode,sourceSite,ite(Ds,payload(Vs),faultSentinel),
           imp(Ds,false),false,succ(clock))
Et = tuple(opcode,targetSite,ite(Dt,payload(Vt),faultSentinel),
           imp(Dt,false),false,succ(clock))
```

The Event sort is P59's exact `[Tuple Nat Nat Int Bool Bool Nat]`.
Clock is charged once; fault and halt fields are distinct. Fault sentinel is
an explicit common arbitrary Int, not a secretly assumed successful payload.
Payload terms remain total abstract kernel expressions; this supplies no
permission to evaluate undefined source operands or execute native fault code.

B is a balanced conjunction of the following clauses, in this exact order,
using P59 si_join split floor(count/2), recursively:

SUCCESS (four clauses):
1. Match(Es,Et).
2. eq(Ps,Pt).
3. eq(read(Ps,destination),Vs).
4. eq(read(Pt,destination),Vt).

FAULT (six clauses):
1. Match(Es,Et).
2. eq(Ps,Pt).
3. eq(Ps,Fs).
4. eq(Pt,Ft).
5. eq(read(Ps,index),read(Fs,index)).
6. eq(read(Pt,index),read(Ft,index)).

Match is P59's exact six-component balanced conjunction, generated by its
read-only si_event_relation. For fields 0..5 it compares tuple projections,
except **only** field 1 is read through SiteMap before comparison. In this
bridge context the helper offset is 3, giving SiteMap v3, not v0. Flags and
successor clock are included. No field is matched by an assumed event equality.
The constructed postframe is the explicit typed value-bank STATE projection.
No larger state tuple or arbitrary relation R is silently supplied.

FAULT proves zero frame update before/at this local fault and readback at any
index, not a whole-history first-fault stutter theorem. No native instruction
fault, previous status/payload, paid history, progress or scheduler semantics
is claimed. All such interpretations remain open.

## Exact class, site and P59 application binding

P33 arithmetic (checked/wrapping), comparison and eager SELECT classes are
collected with its exact shape identity, including typed literal values,
aliasing and actual decoded target operands. Every scalar class and every
source use is retained, including cold sites. Div/rem and unsupported P33
types remain explicit excluded rows; all outside-P33 opcodes are also retained
in the complete application table with outside-p33-scope status, not omitted.
No P59 family-0 census is mistaken for a scalar execution theorem.

judgments-N.trc contains at most sixteen class records per file:

```text
[classId, exactP33Sequent, scopedSlotExpressions, exactComponents,
 resultSort, [successBridgeId,faultBridgeId]]
```

The complete original P33 D,H,B is retained, not an arithmetic fragment.
Ds/Dt/Vs/Vt/Us/Ut are literal projections from that generated sequent;
Fs/Ft/destination/index retain its exact v3/v2/v0/v1 references. H1 is copied
from the exact P33 final H entry; H2/H3/H4 are copied conclusion subterms.
No generic operand replacement or alleged simplification invents them.
Relative to the P33 sequent, component paths are [2,1], [2,2,2,1] and
[2,2,2,2,1]. Every path is zero-based compact child indexing. P33 literal,
alias, eager-candidate and frame hypotheses remain visible, unmodified.
These components must be proved before being used as bridge premises.

applications.trc rows are exactly sixteen fields:

```text
[globalSourceOrdinal,part,functionIndex,blockIndex,instructionIndex,siteName,
 originalBegin,originalEnd,sourceOpcode,firstActualCodeWord,status,
 classId,successBridgeId,faultBridgeId,destination,targetOpcode]
```

Excluded rows retain the first eleven fields and five explicit nulls. Original
spans and P33/P59 inventory roles resolve every occurrence even if names repeat.
The source SiteMap input is globalSourceOrdinal; mapped target site is the
actual first TCODE word index. These are P59's exact inventory conventions,
including terminators in the ordinal count. Destination and opcode map to
the declared/actual checked values; P33's independent decoder explicitly
requires opcode/qualifier equality, not just class counts. It also checks the
sequential target destination and typed signature. Every supported application
resolves its exact ss_shape back to the independently collected P33 class.
No site is silently treated as a proved class instance.

schema.trc pins slot order, class-context references, fresh slots and literal
row fields. Slot opcode uses rows 8/15 (decoded equal), sourceSite row0,
targetSite row9 and destination row14. Values/definedness/frames use the
class expressions. SiteMap, clock and faultSentinel are fresh typed context
parameters, not arbitrary event or poststate premises. Context lifting,
substitution and the establishment of SiteMap's semantic interpretation are
explicitly OPEN; scoped references are not masqueraded as a checked proof.

p59-step.trc retains P59's entire exact expanded step sequent. The relevant
family0 clause is H[5]; its Match subexpression path is [1,5,2,2,2]. The library
constructs the same Match with actual local event terms. It does **not** assert
that H[5] follows: arbitrary next-state relation R, actual TS/TT transitions,
prestate event positions, validity, memory/grants and progress remain open.
A bridge result is only the constructed Event/typed-bank projection.

## Exact artifact roles and gates

Every file consumed by the command is sealed in the computed dependency
closure or captured as original input, complete CODE or generator bytes.
Role IDs are lowercase/digits/internal hyphens, alphanumeric ends, <=96 bytes,
distinct, never paths. Original source bytes and part boundaries are retained
without normalization. Bindings include originals, partition, compiler-manifest,
dependencies, generator, code, p33-sites, p59-sites, applications, p59-step,
schema, all judgments-N files, roles, and finally exact goals under role goals.
problem.trc is the actual bare Artifact list, each `(bytes N name ROLE sha256
DIGEST)`, with goals LAST and no problem/manifest/derivation/verdict self-reference.
roles.trc separately maps every output role to its path. manifest.trc pins all
non-manifest artifact bytes, including problem/goals, without self-pinning.

All generated compact records have no final LF. Existing independent canonical
writers preserve shortest atoms, sorted keys where emitted named records,
one-space separation and exact decimal numbers. Maintained files are LF-only
UTF-8 without BOM. Original byte/code snapshots retain actual input bytes.
Library bundle arguments must stay live while generated records are used;
parser-owned projected data is rendered before parser teardown. Limits are
original/code/deps4MiB, tool32MiB, complete inventories/applications64MiB,
individual goals/schema/class-shard4MiB. Bounded invocation lifetime remains
required; exceeded limits fail unresolved/refuse, never truncate classes/sites.

Supplied but UNRUN cases cover all Bool/Word widths in both branches, exact
site/definedness/value guard slots, independently constructed fault/clock/halt
fields, typed actual-class collection with eager SELECT and a cold arithmetic
site, two roots for each actual sort, exact goals-last problem role and altered
complete CODE refusal. The synthetic reconstructed control code is a public
fixture only, never a generation substitute for separately supplied CODE.
Owner validation must independently kernel-sort/prove each bridge, audit every
class/use slot/component/P59 path and final binding, run generate/compare and
mutation/refusal controls with frozen actual inputs, and retain every failure.
No helper vote/count, favorable fixture or successful replay closes semantic
interpretation, actual event-position/paired-prestate mapping, machine fault,
progress, arbitrary R/TS/TT, native lowering, whole H[5] or publication authority.
