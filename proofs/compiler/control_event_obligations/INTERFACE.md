# P108: conditional successful GO/IF event cut

Source-only freeze. No author build/test, derivations, producer/checker changes,
semantic admission or release. P25/P33/P59 libraries are selected read-only.
P103 is complementary and is not imported. Only this directory is authored.

## Commands

Copy local tools.trc only to the owner's scratch bootstrap/host/tools.trc.
Build/check both programs with independently retained distinct program pins:

```
start build control_event_obligations NEW.exe
start check control_event_obligations NEW.exe CONTROL_EVENT_INPUT_PIN
start build control_event_cases NEW_cases.exe
start check control_event_cases NEW_cases.exe CONTROL_EVENT_CASES_INPUT_PIN
```

Run from the original frozen repository root, not scratch:

```
NEW.exe dependencies DEPS
NEW_cases.exe
NEW.exe generate compiler.trc CODE DEPS NEW_DIRECTORY
NEW.exe compare compiler.trc CODE DEPS DIRECTORY
```

CODE is separately supplied COMPLETE raw TCODE01. Original compiler.trc SHA256:
1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff.
r_read_frozen authenticates every original module and positive original part
length. P59 si_inventory consumes the actual whole target through exact EOF;
P25's independent t_decode and t_pair check all original/target terminals and
ordered directed edges. No supplied coverage count or hidden reachability gate.
Dependency generation reads actual local manifest, every selected source and
public contracts/specifications. Generate/compare require exact freshly computed
byte-count/SHA256 descriptors, retain originals/partition/CODE/deps/executable,
and compare the closed output file set and every byte. This is snapshot checking,
not file locking, independent executable provenance or two audited generators.

## Exact root contract

Six singleton bare goal lists, in fixed numeric order:

```
0 control-event-go
1 control-event-if-true
2 control-event-if-false
3 control-event-arm-counterexample
4 control-event-nv-true
5 control-event-nv-false
```

Notation below is acyclic and expanded in every emitted sequent. z/n/word decimal
arguments are quoted exact decimal strings. Not(p)=imp(p,false). The Event sort
is P59's EXACT [Tuple Nat Nat Int Bool Bool Nat]: opcode, site, payload, fault,
halt, clock. It has NO arm or next-PC field. P59 states are opaque Int; no PC
projection, totalized value bank, transition function or representation is added.

IF D, oldest first (outside binders entry j is v(16-j)):

```
[[Word 128] [Word 128] Nat Nat Nat Nat Nat Nat [Map Nat Nat]
 Int Int Int Int Nat Nat Bool Bool]
gs gt sc s0 s1 tc t0 t1 M ps0 ps1 pt0 pt1 cs ct ds dt
```

Define separately on each side:

```
Ps=eq(gs,word(128,'1'))
Pt=imp(eq(gt,word(128,'0')),false)
As=ite(Ps,n('0'),n('1'))       At=ite(Pt,n('0'),n('1'))
Ns=ite(Ps,s0,s1)              Nt=ite(Pt,t0,t1)
Es=tuple(n('5'),sc,ite(Ps,ps0,ps1),false,false,succ(cs))
Et=tuple(n('5'),tc,ite(Pt,pt0,pt1),false,false,succ(ct))
ds'=or(ds,or(get(Es,3),get(Es,4)))
dt'=or(dt,or(get(Et,3),get(Et,4)))
```

IF H has exactly ten entries, in order:

```
0 eq(read(M,sc),tc)
1 eq(read(M,s0),t0)
2 eq(read(M,s1),t1)
3 eq(Ps,Pt)
4 eq(ps0,pt0)
5 eq(ps1,pt1)
6 eq(cs,ct)
7 eq(ds,false)
8 eq(dt,false)
9 Ps                         // true root
  imp(Ps,false)              // false root instead
```

H4/H5 are explicitly OPEN per-arm Int-payload bridge premises, NOT established
facts and not a selected-event equality assumption. H3 is a conditional use of
P25's guard-correspondence conclusion. H0..2 require actual state/site-map
instantiation despite structurally checked ordinal/word bindings. H6..8 require
instantiation from the active history invariant. No Ds-or-not-Ds/guard-totality
premise or whole-trace equality is inserted. Both branches are separate roots.

GO D is [Nat Nat Nat Nat [Map Nat Nat] Int Int Nat Nat Bool Bool], named
sc,s0,tc,t0,M,ps0,pt0,cs,ct,ds,dt (entry j=v(10-j)). H, in order, is current
SiteMap binding, destination SiteMap binding, eq(ps0,pt0), eq(cs,ct), eq(ds,false),
eq(dt,false). NO guard or branch premise. As=At=n('0'), Ns=s0, Nt=t0;
Es/Et use opcode4 and their own site/payload/clock, with false fault/halt fields.

All three cut B's are balanced conjunctions, split floor(length/2), of exactly:

```
0 eq(As,At)
1 eq(read(M,Ns),Nt)
2 Match_M(Es,Et)
3 eq(ds',false)
4 eq(dt',false)
5 eq(get(Es,5),succ(cs))
6 eq(get(Et,5),succ(ct))
```

Match is P59's balanced six field equalities in field order0..5; only field1
uses read(M,get(Es,1)) against get(Et,1). All other fields compare directly.
Arms, next PC and Match are distinct conclusions, never identified. Fault/halt
flags are fixed by the successful-cut construction, NOT a proof of safety or
permission to skip invalid operand/payload evaluation. Actual transitions,
fault outcomes, observation codec and heterogeneous successor state stay OPEN.

The counterexample root has D=[Nat], H=[], arbitrary common next-PC q=v0:

```
and(eq(ite(true,q,q),ite(false,q,q)),
    imp(eq(ite(true,n('0'),n('1')),ite(false,n('0'),n('1'))),false))
```

This is constructive: source chooses arm0, target arm1, both go to q. No label
inequality is assumed. P59 Match itself also cannot identify an arm without a
separate payload/transition encoding bridge, since it has no arm field.

NV roots have D=[], H=[] and B=some Word128(some Word128(balance6(L))):
inside those binders gs=v1, gt=v0, Ps/Pt have the exact above polarity.
Construct Es/Et independently with opcode5, site0, their respective
ite(Ps/Pt,z('7'),z('9')) witness payload, false fault/halt and succ(n('0')) clock.
The six ordered leaves L are:

```
eq(Ps,Pt)
eq(Ps,true-or-false)
eq(get(Es,2),get(Et,2))
not(terminal(Es))
not(terminal(Et))
and(eq(get(Es,5),n('1')),eq(get(Et,5),n('1')))
```

These witness payload constants are NOT a codec for actual events.
Choose both words1 for true, both0 for false. These exhibit the actual asymmetric
P25 guard predicates, not an inconsistent premise set. Full cut contexts also
have concrete nonvacuous valuations: use identical per-arm Int payloads, clocks0,
done flags false and SiteMap pairs sc->tc, s0->t0, s1->t1. For equal source sites
the target bindings must agree as they do in the actual decoded inventory. This
is conditional local nonvacuity, not actual execution, reachability or a new
kernel map-existence rule. No witness is credited to a literal-impossible arm.

## Exact P25 composition and site inventory

P25 Ps is eq(source Word128 guard,1); Pt is not(eq(target Word128 guard,0)).
Its actual IF .step context is H[0]=eq(sourceMap,targetMap), H[1]=source guard
canonicality (guard=0 OR guard=1). Guard correspondence is B[1], the FIRST child
of P25's outer conjunction, not a P25 H slot. classes-N.trc binds the actual
P25 .step root/sequent, both exact H entries and that exact B[1] extraction.
GO has only H[0] and no guard slot. P108 H3 must be instantiated from that
component with all P25 premises discharged; the class label supplies no proof.

sites-N.trc inventories EVERY original GO/IF, including cold, literal guards,
self/back/forward successors, arg-free edges and repeated labels. Each row
retains part/function ordinal and original function span, block identity/span,
terminal name/span, current GLOBAL SOURCE SITE ORDINAL and independently decoded
current target word, opcode, shape hash, actual source/target guard operands,
each ordered arm and original terminal syntax. It records current-SiteMap and
both destination-SiteMap pairs explicitly. Source destination ordinal is obtained
from the complete original per-block first-row table. Target first word is
independently resolved from the actual destination block header plus its decoded
parameter-signature length and terminator, then checked against the original
reconstruction. The block HEADER word is separately tagged header-only, never
used as the target first event/site word. An empty step block's first row is its
terminal. All computations and CALLs contribute to global source ordinals.

Each arm keeps its full original/actual ordered typed operand tuples and target
name/global block, original destination block span and first site name. P25's
checked alpha table is retained. The source and target scalar payload projections
are built SEPARATELY with t_payload on their respective checked pairs/maps and
stored as OPEN-Int-payload-source/target. Explicit OPEN-P108-payload-H entries
give the exact H slot and source/target D slots (GO H2/D5,D6;
IF arm0 H4/D9,D11, arm1 H5/D10,D12). P108-gs-source/gt-target
records bind the independent guard word terms to the P25 source/target maps. They remain typed tuples, NOT Int:
no invented codec converts them to P59's opaque Int payload. Their ordered
argument lists also retain every pointer occurrence. Instantiating P25 scalar
transport, P56 identity+offset components and heterogeneous simultaneous fresh
bindings remains OPEN. P108 never assumes payload safety or credits either
conditional projection as an actual Int encoding. Literal-impossible IF arms
still link to the corresponding conditional common root but explicitly omit
local-witness credit and leave global paths open.

## Package, bounds and owner validation

T25's bounded row pools and role-path format are reused. Own site/class parts
are bare lists <=128KiB, indexed with exact [ordinal first count Artifact].
Goal-shard-N.trc is exactly !1 [[ID [D H B]]], one root each. Problem-N.trc is
the actual ordered common non-problem Artifact closure followed by that shard's
actual bytes/digest under exact name goals LAST. Role paths contain only names,
including planned problems; no self/problem/verdict/derivation hash cycle.
The sealing manifest is not a problem input. All consumed files are read and
hashed; no supplied count/hash or proof is an authority. No proofs are consumed.

P59's potentially large inventory is preserved as opaque contiguous <=1MiB
paired-N.bin chunks with whole count/hash and ordered Artifact index. It is not
parsed as an oversized ordinary record or used as a kernel problem goal. Each
ordinary member <=4MiB, goal/problem and whole rows <=128KiB, output <=64MiB,
<=4096 members, <=8192 P25 classes, original type/tuple/local/depth limits unchanged.
Exhaustion is unresolved, not dropped sites or weakened goals. Outputs are
canonical compact without LF; original received bytes are unchanged. Author
sources are LF UTF8 without BOM. Failed invocations retain unaccepted evidence.

Controls are authored but UNRUN: all six sequent envelopes/canonical forms,
exact domain/premise lengths, actual cold/loop/arg-free/mixed typed P25 fixture
inventory, and whole selected target corruption refusal. Cases also call the
unchanged public P25 controls for its exact guard/edge/alias/corruption cases. Owner must build/check
both exact products with distinct input pins, run cases, generate and compare
from actual frozen originals/CODE/DEPS, and independently type/check every
singleton root with separately authored derivations. Mutate same-label arm
ordering, guard polarity, destination header versus first-row word, original
operand/alias, source ordinal, payload reference, dependency and goal/problem
fields and require exact replay refusal. Kernel success alone does not close
actual state/PC, Int codec, P25/P56/heterogeneous-state joins, alignment, fault,
caller, ownership, observations, progress or release. No author result is claimed.
