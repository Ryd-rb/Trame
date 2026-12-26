# Concrete lex_scalar invocation profile (P113)

## Subject and meaning

Only CompactLex.lex_scalar in stdlib/bytes/lex.trame receives proof credit.
Original compiler.trc SHA256 is
1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff;
lex.trame is e5931b723ca50d7564e42cae9f70297bde5584f089750413e7023dd8c198ba9c.
All original module bytes and positive part boundaries are independently read,
hashed and decoded. Complete separately selected TCODE01 must byte-equal the
independent reconstruction BEFORE selection. Its separate decoder consumes every
function, signature, block, instruction, local/literal/edge and final EOF. All
function/block/local-prefix/site matches are checked, including cold sites.
No expected whole-program census is embedded. Only this six-site pilot is modeled;
all other code is byte-bound/decoded but receives NO execution proof credit.

The pilot is exactly one block, input u32 c, result Bool, five total operations
and RETURN. Exact site names, opcode/qualifier, types, sequential destinations,
operand origins and all literal bits must match this public profile:

| i | Site | Opcode | Definition from current typed locals |
|---|---|---|---|
|0|site119|25 le|a(slot1) = c(slot0) <= u32(1114111)|
|1|site120|23 lt|b(slot2) = c(slot0) < u32(55296)|
|2|site121|23 lt|d(slot3) = u32(57343) < c(slot0)|
|3|site122|22 or|e(slot4) = b(slot2) OR d(slot3)|
|4|site123|19 and|v(slot5) = a(slot1) AND e(slot4)|
|5|site9|3 ret|ordered singleton result v(slot5)|

Its source contract is the independently stated numeric Unicode-scalar predicate:

```text
P(x) = [and [le [uint x] [z '1114111']]
            [or [lt [uint x] [z '55296']]
                [lt [z '57343'] [uint x]]]]
```

This specifies all Word32 inputs, not samples, bit lanes or a restricted alphabet.
The contract theorem concerns the RETURN read from the actual current bank after
five updates. No desired intermediate values, successful output, matching event
history, equal older banks or assumed safety facts are inputs.

## Exact typed state, initialization and event codec

Expand these sorts in emitted terms:

```text
Value = [Tuple Nat [Word 32] Bool]
Bank = [Map Nat Value]
Event = [Tuple Nat Nat Int Bool Bool Nat]
History = [Map Nat Event]
State = [Tuple Nat Bank History Nat Int Bool Bool Bool Bool Bool]
```

Value fields: tag, Word32 field, Bool field. Tag0=uninitialized, tag1=Word32,
tag2=Bool. Constructors are literal tuples:
U=`[tuple [n '0'] [word 32 '0'] -]`,
W(x)=`[tuple [n '1'] x -]`, B(b)=`[tuple [n '2'] [word 32 '0'] b]`.
Uninitialized is NOT canonical false; readiness inspects the tag first.
No raw-machine encoding, arbitrary physical Boolean canonicality, memory validity
or pointer/grant claim is supplied. This is a typed selected-TCODE denotation.

State fields0..9 are IP, bank, history, completed count, remaining fuel,
profile-fault, invocation-returned, fuel-stopped, output Bool, output-defined.
The Event fields0..5 are opcode, site, payload:Int, fault, invocation-returned,
clock. Field4 deliberately denotes RETURN FROM THIS INVOCATION. It is not a
whole-program halt bit or an assertion about an arbitrary caller/stack. P59's
six-field shape and mapped-site relation are reused, NOT its uninstantiated
whole-run TS/TT/R or terminal interpretation.

Notation:
- n(j) is `[n 'j']`, z(j) is `[z 'j']`, w(j) is `[word 32 'j']`.
- C0=`[n '0']`, C(i+1)=`[succ Ci]`, exact nested constructors.
- Phi0(f)=f, Phi(i+1)(f)=`[sub Phii(f) [z '1']]`.
  No equality of Phi6(f) with a normalized f-6 is silently assumed.
- G(s,k)=`[get s k]`; cell(s,j)=`[read G(s,1) n(j)]`.
- Source PC_i is the actual global original instruction ordinal; target PC_i
  is the actual first CODE word. These are independently derived, never hints.

Init-side(B,H,x,f) sets bank = ascending puts to B: slot0 gets W(x), then slots1..5
get U. It is the tuple `(PC0,bank,H,C0,f,false,false,false,false,false)`.
Older banks and histories on the two sides are arbitrary and UNPAIRED. Entry
initialization is a definition, not an unexplained valid-state premise.

Source and target operands are separately generated from their own typed decoded
descriptors. A literal uses its exact typed bits; a local uses its actual index.
u32 local reads select cell field1; Bool local reads select cell field2.
Readiness is a RIGHT-associated AND, in operand order, of tag equalities for all
local operands (tag1 for u32, tag2 for Bool), ending with +. Literal readiness is
already validated structurally and adds no premise. Input-dependent comparisons
use uint of the actual operand reads; OR/AND use the actual Bool reads.

Bool payload is `[ite result [z '1'] [z '0']]`. No shared/free payload variable
is supplied. Word32's carrier field is a Word32; its numeric interpretation is
uint when used in the comparison. Every completed pilot instruction, including
RETURN, appends an Event at the prior count key. Tick is succ(prior count).

## Deterministic specialized Step_i

This is a fixed-PC six-stage invocation model, NOT a general arbitrary-PC
interpreter. For source and target separately, Step_i(s) has this exact priority:

1. If `or(fault,or(returned,stopped))`, return s unchanged.
2. If NOT `[lt z(0) fuel]`, preserve all fields except stopped=true. No event,
   tick, fuel charge, bank write, output or PC advance occurs.
3. If current IP equals actual PC_i AND every actual local operand tag is ready,
   take the successful instruction arm below.
4. Otherwise take an explicit local PROFILE diagnostic arm. Bad IP has payload
   z(-1), otherwise bad tag has z(-2); append a fault=true, returned=false Event
   at the current IP, charge one tick/fuel, retain bank/IP/output, set fault=true.
   These diagnostic arms do not assert TCODE runtime/hardware fault semantics.
   Successful-run roots must prove activation, so neither arm is taken there.

The successful arm computes result from actual current-bank operands. For i<5,
put B(result) in the exact independently decoded destination, advance IP to
PC_(i+1), preserve prior output/output-defined, and set returned=false.
For RETURN, leave the bank unchanged, hold PC_5, set output to read slot5 and
output-defined/returned=true. The return is an ordered singleton `[tuple output]`.
Both cases append exactly
`[tuple n(opcode) PC_i [ite result z(1) z(0)] - returned [succ count]]`,
set count=succ(count), fuel=sub(fuel,z(1)), fault=false, stopped=false.

Activation A_i(s) is exactly
`and(not Terminal(s),and(lt(z(0),fuel),and(eq(IP,PC_i),Ready(s,args_i))))`.
It is derived in ready/completion roots from initialization and preceding actual
updates, not assumed in definitions or safety hypotheses. Terminal/fuel guards
are ordinary typed ite terms with explicit branches. Nothing chooses an arbitrary
Bool truth case or treats an ordered inequality as an integer equality.

## Definitions, existence and final theorem

Base D0, oldest to newest, is exactly:

```text
[[Word 32] Bank Bank History History [Map Nat Nat] Int]
```

Slots are x, old source bank, old target bank, old source history, old target
history, SiteMap base M, initial fuel f. Main D adds fourteen State sorts in order
S0..S6,T0..T6. Thus total21; each old slot q is `[v (20-q)]`. The definitions are
ONE balanced conjunction of these fourteen equations, in order:

```text
eq(S0,Init-source(Bs,Hs,x,f))
eq(S1,Step-source-0(S0)) ... eq(S6,Step-source-5(S5))
eq(T0,Init-target(Bt,Ht,x,f))
eq(T1,Step-target-0(T0)) ... eq(T6,Step-target-5(T5))
```

Balanced conjunction means split floor(count/2), recursively, singleton unchanged.
No intermediate value/desired result appears as an extra hypothesis. State
equalities abbreviate explicit total typed terms, including actual reads and
branch guards. They do NOT assume a successful trace.

`run-exists` has D0,H=[], B=`some State ... some State Def`, fourteen nested
existentials in S0..S6,T0..T6 order. Its construction is mandatory, not a model
admission. Installed someI/someE/refl/subst support typed finite definitions;
there are no proof bodies or new inference rules in this component.

`run-unique` has D0 plus two consecutive copies of fourteen State variables;
H=[Def(first),Def(second)]. B is the balanced conjunction of fourteen pairwise
state equalities. This makes the background-map/input-dependent run unique.

MOST IMPORTANT: `run-complete` has ONLY D0 and H=`[[le [z '6'] f]]`.
Its B is fourteen nested `some State`, binding the actual state sequence, with
balanced conjunction of Def and the following proved facts, not hypotheses:
- on S6/T6: not fault, returned, not stopped, output-defined, exact RETURN IP,
  count C6, remaining Phi6(f);
- all six source and target activations;
- all six final-history events related by Match below;
- equal ordered singleton outputs;
- source output logically equivalent to P(x), as
  `and(imp(output,P(x)),imp(P(x),output))`.
This final claim is an existential deterministic run theorem, NOT an implication
that simply assumes its desired trace. Existence/uniqueness, supporting lemmas,
completion roots, frames and witnesses are ALL mandatory for this slice.

For m=0..5, `fuel-complete-m` similarly has D0, H=`[eq(f,z(m))]` ONLY, and
fourteen existential states. B contains Def and, for each final side: not fault,
not returned, stopped, not output-defined, IP=PC_m, count=Cm, fuel=z(0), bank and
history equal to that side's state at prefix m; plus activation of all i<m and
matched emitted events i<m. No event for the attempted exhausted instruction is
invented. No unrestricted partition of arbitrary integer fuel is claimed.

## Exact root order (56; every root mandatory)

1. `run-exists`.
2. `run-unique`.
3. `prefix-0`..`prefix-6`.
4. `ready-0`..`ready-5`.
5. `event-0`..`event-5`.
6. `ordered-output`, `unicode-contract`.
7. `bank-initial`, `bank-older`, `history-initial`.
8. `fuel-0`..`fuel-5`.
9. `returned-freeze`.
10. `witness-predicate-0`..`witness-predicate-7`.
11. `witness-run-0`..`witness-run-7`.
12. `run-complete`.
13. `fuel-complete-0`..`fuel-complete-5`.

All ordinary main supporting roots use D=D0+S0..S6+T0..T6, H=[Def,le(z(6),f)]
unless qualified below. Conclusions are balanced conjunctions in written order:

- prefix-i: for SOURCE then TARGET: IP=PC_i (PC5 at i6), count=Ci,
  fuel=Phii(f), then fields5,6,7,9 equal false except returned/output-defined
  true at i6. Output field8 is NOT constrained by these flag facts.
- ready-i: source A_i(Si), target A_i(Ti).
- event-i: Match(read(S6.history,Ci),read(T6.history,Ci)), then source and target
  event equalities to the exact successful event built from their OWN prestate
  operands and count Ci. RETURN flag is true only at i5.
- ordered-output: eq(tuple(S6.output),tuple(T6.output)), S6.output-defined,
  T6.output-defined.
- unicode-contract: Same(S6.output,P(x)), where Same is both positive implications.
- frame roots append a fresh Nat key j to D. bank-initial H additionally has
  right-associated AND of NE(j,n(1))..NE(j,n(5)), ending +. B compares source
  final-bank[j] to S0.bank[j], then target to T0.bank[j]. It includes preserved
  input slot0. bank-older additionally excludes n(0)..n(5), comparing to the
  respective older bank. This accounts explicitly for ALL initialization writes.
  history-initial excludes C0..C5, comparing final histories with initial histories
  (which equal the respective arbitrary older histories). NE(a,b)=imp(eq(a,b),-).
- fuel-m replaces the sufficient-fuel H entry by eq(f,z(m)). It concludes the
  same final stop/IP/count/fuel/bank/history/flags facts described in fuel-complete,
  source then target. It has no assumed readback or successful output.
- returned-freeze: eq(Step-source-5(S6),S6), then target analogously; returned
  terminal priority prevents a zero-fuel RETURN state being relabeled stopped.
- witness-predicate-i: D=[], H=[], B=P(w(input_i)) for expected true, otherwise
  imp(P(w(input_i)),-). These are CLOSED quantifier-free mathematics.
- witness-run-i: normal D/H plus eq(x,w(input_i)), then eq(f,z(6)); B is
  eq(S6.output,expectedBool), then eq(T6.output,expectedBool). Background maps
  remain arbitrary; these are not falsely called closed map-execution witnesses.

Witness order/expected results:
0 true; D7FF true; D800 false; DFFF false; E000 true; 10FFFF true;
110000 false; FFFFFFFF false. Decimal literal serialization is exact.


### Completion-body construction order for exact replay

For run-complete/fuel-complete-m, the existential body is the balanced
conjunction of a rows list in this EXACT order (Def remains one grouped row):
1. Def.
2. For source, then target, append not fault; returned (not returned for low);
   not stopped (stopped for low); output-defined (not output-defined for low);
   IP equality; count equality; fuel equality. For low, append bank equality
   to prefix-m, then history equality to prefix-m. Then append that SIDE's
   activations i=0..horizon-1 BEFORE beginning the next side.
3. Event Match clauses i=0..horizon-1 from final histories.
4. Full run only: ordered singleton output equality, then Same(source output,P(x)).
Horizon=6 for full, m for low. The existential wrapping order is S0..S6,T0..T6.
No Def entry is present in the surrounding H of these completion sequents.

For fuel-m supporting roots, B rows are source then target: IP equality,
count equality, fuel equality, bank equality to prefix-m, history equality to
prefix-m, not fault, not returned, stopped, not output-defined. This fixes the
same facts as the low completion root but preserves its own stated row order.
## Events and histories are constructed, not assumed

SiteMap = six ascending puts onto M at actual source global ordinals, with actual
TCODE first-word PCs as values. Match is P59's balanced conjunction of six field
equalities; field1 alone reads SiteMap[get(sourceEvent,1)] before comparison.
Opcode/payload/fault/return/clock compare directly. Both old histories are arbitrary;
only the emitted prefix is matched. Ordered history puts use the actual previous
count Ci, not an unrelated event-position variable or supplied equal event map.

State and event tuples, codes and indices are all explicit chapter12 terms.
There is no recursive evaluator/operator admitted to the kernel and no sample
or padded SSA equality substituted for the current-bank run. Typed definitions
keep the symbolic text bounded; mandatory existential composition eliminates
those assumptions from the principal sufficient/low-fuel claims.

## Binding, CLI, controls and limits

CLI: `concrete_run_obligations emit|check compiler.trc CODE DIR`, or `controls`.
Library groups have no OS entry. `cr_pick` validates complete program/target and
returns source instructions, target instructions, six raw mapping rows and pilot
metadata. `cr_goal_set` returns the aggregate, mandatory parts and actual count.
`cr_package` does complete binding, output/regeneration and before/after input
identity revalidation. There is no reconstruction-only success mode, selector,
supplied fingerprint, claimed trace or proof body input.

P27/P57/P96 independent infrastructure is linked read-only. Complete source/CODE,
original individual modules/part lengths, selected helper/specification bytes,
local manifest, generator sources/docs, executable and pilot mapping are byte-
count/SHA256 bound. No prior proof, verdict or producer implementation is read.
`inputs.trc` and local host manifest have compiled pins. Stable logical names are
used, never the executing path in metadata. Actual startup/source/executable
correspondence remains an external gate, not established by self-capture.

Package order is input-list, dep-N, generator-N (terms/pilot/package/main/tools/
CONTRACT/README), generator-exe, code-index, original-manifest, original-sources,
original-parts, source-part-N, modules-parts-N, modules, target-selected, pilot,
dependencies, roles, exact goals LAST. Problem is bare !1 Artifact array.
roles.trc is the ordered role/path table; roles are lowercase/digits/hyphens,
alphanumeric ends, <=96 bytes, NOT file paths. Every reference counts/hashes the
actual bytes. Own source identity changes require fresh generator references.

P96's mandatory four-root protocol is reused without modification: goals.trc and
problem.trc remain aggregates, plus goals-0..13.trc, problem-0..13.trc and
shards.trc. Every shard is required; no omission/selection. Per-shard problems
retain the same ordered closure except their own last exact goals reference.
Contiguous counts/unique IDs and exact reconstruction of aggregate bytes are
validated without parsing the large aggregate. Catalog goal/problem roles are
goals-shard-N/problem-shard-N; each kernel problem ends with role goals.
Additional files are described/bound in the regenerated catalog, not inserted
into the shared closure with a hash cycle. Retain the checked catalog identity
and ALL per-shard exact replay receipts; a subset is never this run proof.

Limits unchanged: source aggregate/CODE/file/ordinary record4MiB, compact/term
depth128, context4096, package64MiB and4096 total output files. Installed node,
proof-operation and host limits also apply. No cap increase, truncation or
alternative fallback encoding. Fresh output directory only; problem written last;
check rereads/recomputes all named artifacts. Unknown extra files have no authority.
New records canonical compact/no final LF; original bytes remain unnormalized.
All owned sources LF UTF8/no BOM. No generated class artifacts belong in Git.

Controls are authored, not acceptance results. They exercise typed pilot decoding,
current-bank tag/value reads, existence binder and root/shard shape, all eight
closed predicates, uninitialized-vs-false distinction, opcode/dependency/cold-row
mutation, complete CODE alteration/truncation and mandatory partition/binding.
Owner validation additionally mutates source/CODE together (manifest pin must
reject), exact PC/destination/operand/literal/RETURN mapping, payload polarity,
initialization, output flag, event ordering, fuel cutoff and catalog/raw artifacts.
All supported roots require independent derivations against the frozen bytes.

Open scope: admitted typed/model correspondence, actual caller continuation,
whole-state memory/ownership/scheduling validity, native lowering, physical/ISA/
loader behavior, compiler history/provenance and release. Profile diagnostic
fault branches are not physical fault claims. Other compiler sites, IF/GO/CALL
and generic-history coverage receive no credit from this pilot.
