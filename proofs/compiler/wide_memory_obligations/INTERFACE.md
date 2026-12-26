# P142: wide memory payloads and unapplied event/cut joins

Author delivery only: no builds, tests, program runs, proofs, commits or release.
Only this directory is authored. P33/P52 and P120 adapters are reused READ-ONLY.
No peer verdict or candidate is read. All generated judgments start OPEN.

## Build and use

Owner selects this local quoted tools.trc in isolated build scratch, copying it
only as scratch bootstrap/host/tools.trc. Never replace the original manifest.
Use separately admitted startup tools and fresh destinations:

```text
start build wide_memory_obligations OUT/wide_memory_obligations.exe INPUT_PIN
start check wide_memory_obligations OUT/wide_memory_obligations.exe INPUT_PIN
start build wide_memory_cases OUT/wide_memory_cases.exe CASES_INPUT_PIN
start check wide_memory_cases OUT/wide_memory_cases.exe CASES_INPUT_PIN
start pack wide_memory_library OUT/wide_memory_library.bin LIBRARY_INPUT_PIN
```

Each pin binds that specific ordered input packet, not an executable digest or
another program. Library is profile2 and needs separate admission, not start
check. Run from the ORIGINAL frozen source root:

```text
OUT/wide_memory_cases.exe
OUT/wide_memory_obligations.exe cases
OUT/wide_memory_obligations.exe generate compiler.trc CODE NEW_DIRECTORY
OUT/wide_memory_obligations.exe compare compiler.trc CODE DIRECTORY
```

CODE is separately supplied COMPLETE raw TCODE01. No reconstruction-success mode,
proof, verdict, supplied selector or dependency digest is consumed. r_read_frozen
authenticates the original modules/part boundaries and the exact manifest SHA256:
1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff.
P52 ms_walk first compares all CODE bytes to independent r_source_words, then
independently decodes the complete stream through EOF, including cold sites.
Source/actual memory opcodes, qualifiers, destinations, ordered local/literal
operands and literal byte expansions are independently paired and retained.
This is structural agreement, not authenticated producer provenance or execution.

## Scope and deduplication

Select ALL discovered LOAD31/STORE32 classes with byte width2/4/8, including signed
integer classes if present. No expected site/function/class census is a selector.
Every other class is retained with residual-width-open status. P52 sites contain
all memory sites; chunked instruction inventory contains all original instructions,
not only memory. Original typed sources and complete CODE remain bound globally.

One model per operation/width, NOT one P120 event forest per exact type. A repeated
class must match its shape artifact BYTE-FOR-BYTE: full D/H, both ordered condition
vectors, all three current-memory updates on both sides, every actual byte goal,
aggregate and denial. Otherwise fail closed. Typed class identities and separate
P52 references are still retained. No Bool/integer, signed/unsigned machine-value
or physical interpretation is inferred from this logical byte-model equality.

## Public exact actual-memory D/H/B

All terms are expanded installed kernel syntax. No new rule/import. AND splits at
floor(k/2) recursively, preserving order. not(p)=imp(p,-). Int constants z use
quoted exact decimal strings; byte indices/tuple projections are ascending.

D and pre-H are EXACT P52 contexts recovered from ms_sequents, without new
assumptions. D lists source11 components, target11 components, j:Int,d:Int; STORE
then w source Word8 inputs followed by w separate target Word8 inputs. The11
components are O,L,A:Int; live,aligned,ordinary:Bool; M:Map Int Word8;
I:Map Int Bool; P:Map Int Int; Q:Int; K:Map Int Word8.
Pre-H is11 paired equalities, STORE's w paired input-byte equalities, then 0<Qs.
A slot s is v(total-1-s). No target outcome, successful access, allocation safety,
alias exclusion, byte validity, chosen reason, event match or effect is assumed.

For each side separately, C,Dside,rho,U come from the actual P52 operation/type:
C begins live,ordinary,0<=O,0<=L,L<=MAX,O+w<=L,0<=A,A+w<=MAX,aligned, then each
ascending byte's 0<=permission,permission<=Q, LOAD 0<permission plus initialized,
or STORE exact eq(permission,Q). MAX=18446744073709551615. Dside=AND(C).
rho is P52's ordered ite chain with first failing index+1 and success0. This is
an abstract derived guard order, NOT normative physical failure priority.

```text
postMap = ite(Dside,Umap,oldMap)   for M,I,K
LOAD input[i]  = read(M,O+i); U writes K ascending at d+i
STORE input[i] = that side's ith Word8 input; U writes M/I ascending at O+i
obs[i] = LOAD read(postK,d+i), STORE read(postM,O+i)
packet = tuple(obs[0],...,obs[w-1])
contribution(i,b) = mul(z(256^i),uint(b))
LE(inputs) = add(...add(add(z0,contribution(0,input0)),contribution(1,input1)),...)
payload = ite(Dside,LE(obs),sub(z0,rho))
```

Original source/actual target assignments and STORE literal expansions stay in
p52-sites; mapping local typed operands to abstract byte-bank inputs is OPEN.
There is no assumed disjointness: all later writes in each actual U chain are
present in the observations. Byte readback roots require proving the actual
BASE+i versus BASE+j distinctions, not accepting NE hypotheses from callers.

For each first-discovered operation/width shape, mandatory roots in order:

* `wide.load-W.byte-I` or `wide.store-W.byte-I`, I=0..w-1. H=pre-H,Ds.
  B=AND, source then target: eq(get(packet,I),input[I]); equality of their two
  corresponding 256^I*uint contributions; STORE then adds eq(read(postI,O+I),+). Source and target bytes are carried
  separately, including their separate guarded current-memory transforms.
* `.aggregate`, H=pre-H,Ds. B=AND: Dt; source LE(obs)=LE(input); target same;
  source packet=target packet; source payload=target payload. The sums use
  direct ordered observations, avoiding repeated whole-tuple expansions.
* `.denial`, H=pre-H,not Ds. B=AND: not Dt; then source followed by target,
  postM=M,postI=I,postK=K,payload=sub(0,rho). Target denial is a conclusion,
  never an added premise. STORE equality remains exactly P52's eq gate.

These are new guarded memory-to-packet/contribution judgments, not renamed P52
poststate judgments. They do NOT derive packet equality from packed Int equality.
They do not yet apply the event/history factors below.

## Shared event factors: exact small context

Once per discovered width emit four roots `wide.envelope-W.K`, K=0..3.
D in exact oldest-first order (19 slots):

```text
packetS packetT : Tuple(Word8 repeated W)
gS gT : Bool
rhoS rhoT : Int
paidS paidT : Nat
osS osT : Int
doneS doneT : Bool
firstS firstT : Event
siteS siteT : Nat
SiteMap : Map Nat Nat
opS opT : Nat
Event = Tuple Nat Nat Int Bool Bool Nat
```

H: eq of each of the six pairs packet,g,rho,paid,os,done; not doneS; not doneT;
eq(read(SiteMap,siteS),siteT); eq(opS,opT); then gS for K0/1 or not gS for K2/3.
These are GENERIC factor input premises, NOT added to an actual memory root.
In particular actual guard/reason agreement and post-readback packet agreement
are not assumed at an original instruction. Their application gates stay open.
Prior firstS and firstT are independent, with NO paired equality.

Per-side construction, separately using its own inputs:

```text
payload=ite(g,LE(packet),sub(0,rho))
clock=ite(done,paid,succ(paid))
event=tuple(op,site,payload,not g,-,clock)
terminal=or(get(event,3),get(event,4))
osNext=ite(done,os,get(event,2))
doneNext=or(done,terminal)
firstNext=ite(done,first,ite(terminal,event,first))
```

Match is P59's exact balanced six field equalities; field1 maps the source site
through SiteMap, all others compare source/target projections. Nat comparisons
are equality only; no ill-typed Int order on Nat.

K0 success-Match and K2 denial-Match have B=Match(eventS,eventT).
K1 success-history and K3 denial-history B=AND in order:
paired clock equality; paired osNext equality; paired doneNext equality;
then for source and target separately clock=succ(paid),osNext=get(event,2),
not doneNext (success) or doneNext (denial), firstNext=own old first (success)
or own event (denial). Denial finally adds Match(firstNextS,firstNextT).
No Boolean reflection or implicit extensionality, no success FS=FT assertion.
This small envelope is a wide-byte projection, not full P59 Inv or H10.

## Shared cuts and exact unapplied residuals

After all classes, emit `wide.cut-K`, K ascending through the largest DISCOVERED
condition-list length minus1. D=[Bool repeated K+1,Int tail]. H=C0,...,C(K-1),
not CK. B says the nested ite prefix with failure constants1..K+1 and arbitrary
remaining tail equals Int(K+1). The tail has no assumption; no silent Boolean
split or premise about a desired reason is introduced.

Each operation/width has a separately bound `*-cuts-open.trc`:

```text
applications = [[K source-opening target-opening [D H B]] ...]
opening = [C0 ... CK tail-after-K]
```

The complete actual conditions, correctly ABSOLUTELY numbered reason tail and
original P52 contexts are retained. The actual residual H is P52 pre-H followed
by every earlier SOURCE condition individually and not the current source
condition. Its B, source then target, is not Dside,rho=K+1,payload=0-(K+1).
All these exact actual sequents are **UNAPPLIED OPEN residuals**, not kernel
roots claimed discharged by the generic cut. Transporting target premises and
composing the cut factor still require checked derivations.

Each shape also has `*-event-open.trc`: actual P52 D extended by11 history slots
in P120 order (paidS/T,osS/T,doneS/T,firstS/T,siteS/T,SiteMap). Original hypotheses
are lifted by11, then paired paid/os/done equalities, both active and mapped site.
No prior-first equality or guard/reason agreement is added. Each of four rows
retains its SOURCE outcome term and the COMPLETE corresponding generic envelope
sequent. A simultaneous oldest-first substitution supplies, in order, actual
source/target observed packets, guards, reasons, the11 history terms and the two
separately decoded-but-matched opcode literals. Applying it means proving ALL
opened factor premises and the opened conclusion in that actual context with
that source outcome appended. The package does not perform that proof or claim
closure. This is an exact unapplied application, not a trusted macro/import.

Further open: actual raw typed Word16/32/64 decoding/encoding, signed meaning,
wide codec roundtrip/injectivity, full normative event codec, physical fault/
clock/site chronology, pointers and allocation identity, grants/ownership and
actual in-flight/calling history, opaque state R/TS/TT interpretation and H10.
All width1/16 and other instruction families remain outside this new slice.

## Inventory, closed registration and caps

P52 sites and exact regenerated reference sequents/conditions for EVERY discovered
memory class are retained, even unselected widths. Complete original manifest,
concatenated original bytes and positive ordered lengths preserve part boundaries.
Instruction inventory chunks contain [part fi bi ii begin end word op qualifier]
for every original instruction; headers are checked against actual CODE again.
Chunks have at most256 rows and128KiB, indexed by contiguous half-open ordinal
ranges with computed counts/SHA256. Cold instructions are not filtered.

wide-index.trc binds every class, both source/actual op/type fields, reference,
checked width shape or explicit residual, and the complete ordered goal pins.
All kernel shards are mandatory ONE-root bare goals. Root order: class discovery;
new shape bytes ascending, aggregate, denial; when its width is first encountered,
that width's four envelope roots; finally ascending shared cuts. Exact compare
regenerates this entire closed selection; no path-supplied proof is read.

Reuse P120's read-only me_capture, me_add_goal, me_reference and me_finalize
registration helpers, NOT its u8 selection or goal forest. Consequently the
outer roles/manifest retain the generic `trame.memory-event-roles/1` and
`trame.memory-event-package/1` wire containers. Their role/path/pin/problem
semantics are unchanged; **they confer no P120 or P142 theorem credit**. P142's
scope and wide-index give the new obligation profile. No prior goals are copied.
Each kernel problem binds every finalized common artifact, including unapplied
residuals and separately pinned roles, then its exact goals bytes under name
`goals` LAST. Problems/manifest are not common inputs, avoiding circular hashes.

Every selected helper, local manifest, both entry sources, public interfaces,
scope, normative references and actual executable are read and retained with
computed sizes/SHA256. dependencies.trc maps actual helper roles to original
safe relative paths; no external personal executable/CODE path is emitted.
Inputs and originals are reread before output. This requires protected quiescent
paths and admitted startup/executable/OS; it is not adversarial filesystem defense.

Existing limits unchanged: ordinary/original/CODE4MiB; executable32MiB;
goals/problems128KiB; <=32 discovered classes; <=256 singleton registrations;
<=1024 total files via P120/P91 registry. Exhaustion refuses, not truncates.
Canonical compact generated records have no final LF. Source snapshots retain
original bytes. New sources are LF UTF8 without BOM. No generated class outputs
belong in Git. Inputs, build receipts, commands/settings/times/exits/diagnostics
and every kernel/application result are owner evidence, not author claims.

## Controls and unrun validation

Cases cover independent literal first-cut D/H/B; actual source-only guards and
unchanged P52 H; all byte positions, signed/unsigned exact shape comparisons;
wrong byte-position rejection; positive and denied mutable byte writes and
little-endian order witnesses; cold source/actual selection; complete CODE
corruption refusal; all active cut counts/openings; envelope context arity;
and integrated P52 controls. Canonical singleton uniqueness and immutable index
pins/order/count are checked during generation. These are controls, not proofs,
and have NOT been run by the author.

Owner must build/check each exact input packet, admit library separately, run
cases, generate and compare with the separately selected complete CODE, audit
all closure/type/site/opening bindings, replay exact kernel roots and separately
resolve or retain every application residual. A checked subset or matching
regeneration never proves the remaining sites, physical semantics or H10.
