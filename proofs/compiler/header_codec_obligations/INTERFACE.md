# P171: TCODE01 header codec and structural caller protocols

Author source freeze only. No builds/tests, Trame execution, derivations, producer
or checker implementation inspection, Git actions or release. Sole new directory.
P160 INTERFACE ONLY is an input; no P160 WIP implementation/proof is imported.
P33 public typed reader, source bindings, expression and artifact helpers are
reused read-only. This is NOT UM16 and touches no reserved UM16 pack arithmetic.
All77 roots are mandatory, including hard/open roots; no expected-proof subset.

## Exact executable subject and scope boundary

Original CodeEmitter in progress/provisional/self-host/encoder-01/work/emitter.trame
is25429 bytes, SHA256 a7c8c65947d1612dc6358aad5d7e429200e3a01ad530048f9b92d79e5d5f0601.
compiler.trc SHA256 must be
1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff.
Static author inspection checked all250 original pins. CODE is not supplied to
this author: no binary-occurrence or implementation replay result is claimed.

code_pair is [u64 u64]->[u64]: s0 SHL(tag,u8(8)), s1 OR(op,shift), s2 RETURN.
UM-S !s1 shift count is u8 below width; this literal8 is valid. High bits are
DISCARDED, not checked-overflow faults. OR accepts arbitrary equal-width words.
For arbitrary op/tag the decoded low byte is op&255 and decoded upper field is
(op>>8) OR (tag mod2^56). Concatenation/addition requires opcode<256; lossless tag
recovery additionally requires tag<2^56. The helper checks neither condition.
Host !s2 tool shifts use u64 counts per host PROFILE; do not confuse the two.
The host hc_key routine packs bounded ASCII names only; it is not the subject.

Exactly four direct pair uses, original full functions and call spans captured:
code_instruction.target/s5(op,id), code_instruction.qualifier/s11(op,ty),
code_site.header/s6(2,id), code_function.start/s3(1,id). One code_instruction use
is code_step.start/s1; one code_step use is code_site.step/s13. No supplied small
compiler-ID count can establish the arbitrary-ID high56 precondition. Owner must
prove the appropriate function/block/workspace invariants separately.

Seven full selected subjects are code_pair, code_instruction, code_lookup,
code_step, code_op, code_site, code_function. Capture includes their entire
original declarations, including all IF/GO payloads, faults and cold paths.
Across the entire typed compiler every application to pair/instruction/step is
enumerated. Expected counts4/1/1 and seven subjects fail closed when changed.

## Exact codec D/H/B, singleton roots0..24

Kernel notation: Ww(k)=[word w 'k'], Z(k)=[z 'k'], N(k)=[n 'k'],
U(x)=[uint x], G(x,j)=[get x j]. E(a,b)=and(le(a,b),le(b,a));
Same(p,q)=and(imp(p,q),imp(q,p)), NOT Boolean equality.
All sums/conjunctions/disjunctions over lists split floor(count/2) recursively.
Byte=[Word8]; Bytes8=[Tuple Byte x8]; Bits8=[Tuple Bool x8]. These shorthand
sorts expand to existing Tuple/Word sorts, never new types or opaque macros.
V_k(t)=sum(j=0..k-1,256^j*U(G(t,j))).
S(b)=sum(j=0..7,2^j*ite(G(b,j),Z(1),Z(0))).
Out(o,t)=tuple(o,G(t,0),...,G(t,6)). The top tag byte is deliberately discarded.

0 header.byte.bits-exist: D=[],H=[],B=all Byte b. some Bits8 v. E(U(b),S(v)).
1 header.byte.bounds: D=[],H=[],B=all Byte b. and(0<=U(b),U(b)<=255).
2 header.byte.nat-exist: D=[],H=[],B=all Byte b. some Nat n. eq(toZ(n),U(b)).
3 header.bytes.bits-exist: D=[Bytes8 t],H=[],B=some Tuple(Bits8 x8) v.
  And(j=0..7,E(U(G(t,j)),S(G(v,j)))). This constructs all64 bits; input bits
  or a previously decomposed operand are NOT assumed. Apply it also to Out.
4 header.nat.add-exist: D=[],H=[],B=all Nat a. all Nat b. some Nat c.
  E(toZ(c),toZ(a)+toZ(b)); inside some indices a=2,b=1,c=0.
5 header.nat.order: D=[],H=[],B=all Nat a. all Nat b.
  or(lt(toZ(a),toZ(b)),le(toZ(b),toZ(a))).
6..13 header.byte-output-0,...,7: D=[Byte o,Bytes8 t],H=[],
  B=eq(G(Out(o,t),j),o for j0 else G(t,j-1)).
14 header.encode-base256: same D/H, B=E(V8(Out(o,t)),U(o)+256*V7(t)).
15 header.output-bounds: same D/H, B=and(0<=V8(Out),V8(Out)<=18446744073709551615).
16 header.tag-truncation: D=[Bytes8 t],H=[],
  B=E(V8(t),V7(t)+72057594037927936*U(G(t,7))).
17 header.tag-lossless: D=[Bytes8 t],H=[],
  B=imp(eq(G(t,7),W8(0)),E(V7(t),V8(t))). No hidden high-ID bound in H.
18 header.decoder-witnesses: D=[Byte o,Bytes8 t],H=[],
  B=some Nat q. some Nat code.
    and(E(toZ(q),V7(t)),E(toZ(code),U(o)+256*toZ(q))).
  Under both binders o,t,q,code indices are3,2,1,0.
19 header.decoder-unique: D=[Byte o,Nat q,Byte O,Nat Q],
  H=[E(U(o)+256*toZ(q),U(O)+256*toZ(Q))],
  B=and(E(U(o),U(O)),E(toZ(q),toZ(Q))). Arbitrary two valid decompositions;
  no assumed decoder answer, division primitive or Nat arithmetic equality.
20 header.word64.bytes-roundtrip-open: D=[Bytes8 t],H=[],
  B=E(U(wrap64(V8(t))),V8(t)). Mandatory OPEN symbolic conversion obligation.
21 header.word64.decomposition-open: D=[Word64 w],H=[],
  B=some Bytes8 t. E(U(w),V8(t)). Mandatory OPEN arbitrary-operand obligation.
22 header.pair.shift-count-valid: D=[],H=[],B=lt(U(W8(8)),Z(64)).
23 header.boundary.maximum: D=[],H=[],B=E(255+256*72057594037927935,18446744073709551615).
24 header.shift-or-bit-cases:
  D=[Map(Int,Bool) A,Map(Int,Bool) T,Int i], H=[0<=i,i<64].
  F=or(read(A,i),ite(i<8,false,read(T,i-8))).
  B=and(imp(i<8,Same(F,read(A,i))),
        imp(8<=i,Same(F,or(read(A,i),read(T,i-8))))).
  This is the exact generic overlapping bit-plane rule, NOT its Word64 bridge.
  It neither assumes zero upper opcode bits nor forgets discarded tag bits.

Byte enum requires all256 cases. Other roots use constructive witnesses,
induction, projections, substitution and integer order. No Word64/128 enumeration,
negative linear coefficients, arithmetic-equality antisymmetry, imported proof or
new trusted rule. Nat scaling256 can use eight small doubling/add constructions;
never create a256-successor term past depth128. Actual proof size/time remains
unmeasured; mandatory open roots are not replaced with the integer fragment.

## Callback protocol D/H/B, roots25..47

All H=[]; every guard is an implication antecedent in B. Ordinary parser flags
and callback normal completion are DIFFERENT. False completion flags represent
abrupt completed faults; divergence/suspension has no completed cut and remains
an external progress/realization obligation. Counterfactual map values are total
kernel terms, not permission to evaluate inactive source operands.

25..29 header.lookup.case-0..4 and30 header.lookup.ordinary-false-still-reads:
D oldest [Bool bn,Bool bok,Word64 pos,Word64 end,Bool gn,Word64 base,Bool rn,Word64 id].
Sum=U(base)+U(pos); Fits=and(0<=Sum,Sum<=2^64-1).
ReadAttempt=bn AND gn AND Fits; Normal=ReadAttempt AND rn.
Fault=ite(!bn,N1,ite(!gn,N2,ite(!Fits,N3,ite(!rn,N4,N0)))).
Result=ite(Normal,tuple(id,end),tuple(W64(0),W64(0))). Padding on fault is
unobservable; it is not an invented ordinary return.
For k0..4 guards are respectively !bn; bn AND !gn; bn AND gn AND !Fits;
ReadAttempt AND !rn; Normal.
B is balanced clauses Fault=N(k+1),Same(Normal,false), except case4 uses
Fault=N0,Same(Normal,true),eq(Result,tuple(id,end)).
Root30 guard=!bok AND Normal; B=and(Same(ReadAttempt,true),eq(Result,tuple(id,end))).
The actual source ignores body_lookup.ok and still reads base/adds/reads slot.
No lookup success, workspace validity or initialized read is assumed in H.

31..37 instruction core:
D=[Word64 op,Bool ln,Word64 id,Bool tn,Word128 token,
   Map(Word128,Word64) Types,Map(Tuple(Word64,Word64),Tuple(Bool,Word64)) Pairs].
Types is an arbitrary callback denotation, not an assumed correct code_type.
Call=eq(op,W64(33)); Typed=le(Z29,U(op)); ty=read(Types,token);
Known=lt(Z0,U(ty)); C=read(Pairs,tuple(op,id)); T=read(Pairs,tuple(op,ty)).
Normal=ite(Call,ln AND G(C,0),ite(Typed,tn AND G(T,0),true)).
Value=ite(Call,G(C,1),ite(Typed,ite(Known,G(T,1),W64(0)),op)).
PairAttempt=ite(Call,ln,Typed AND tn).
Ordered roots and guarded clause lists:
31 header.instruction.call: guard Call AND ln;
   [Same(PairAttempt,true),eq(Value,G(C,1)),Same(Normal,G(C,0))].
32 header.instruction.simple: guard !Call AND !Typed;
   [Same(PairAttempt,false),eq(Value,op),Same(Normal,true)].
33 header.instruction.typed-known /34 header.instruction.typed-unknown-eager-pair:
   guard !Call AND Typed AND tn AND G(T,0) AND (Known / !Known);
   [Same(PairAttempt,true),Same(Normal,true),eq(Value,G(T,1) / W64(0))].
35 header.instruction.typed-pair-fault-before-select:
   guard !Call AND Typed AND tn AND !G(T,0);
   [Same(PairAttempt,true),Same(Normal,false)].
36 header.instruction.lookup-fault: guard Call AND !ln;
37 header.instruction.type-tag-fault: guard !Call AND Typed AND !tn;
   both B lists [Same(Normal,false),Same(PairAttempt,false)].
These pair-failure branches conservatively expose the unresolved callee outcome;
well-typed SHL8/OR itself has no overflow fault. Establishing actual code_pair
completion and realization must rule out impossible callback outcomes, not
count them as measured machine faults.

38 header.instruction.identifier-fault: D=[Bool normal,Bool ordinaryOk],
B=imp(!normal,and(Same(normal,false),Same(normal AND ordinaryOk,false))).
39 header.instruction.identifier-ordinary-false-continues: same D,
B=imp(normal AND !ordinaryOk,and(Same(normal,true),Same(!ordinaryOk,true))).
These prefix facts are not by themselves a code_op call-realization proof.
The core takes the produced opcode as a parameter; the classification and
context-substitution gates connecting that parameter remain explicit.

40..47 code_step:
D=[Bool partsN,Word64 operationAt,Bool instructionN,Word64 word,
 Bool pushN,Word64 next,Bool typesN,Word8 status,Word64 j,Bool valuesN,Word64 tail].
Decide=partsN AND instructionN; Good=0<U(word).
Push=Decide AND Good; Types=Push AND pushN; TypesReturn=Types AND typesN;
Valid=eq(status,W8(0)); Values=TypesReturn AND Valid.
Normal=Decide AND ite(Good,pushN AND typesN AND ite(Valid,valuesN,true),true).
Ret=ite(Good,ite(Valid,tuple(W8(0),tail),tuple(W8(61),j)),tuple(W8(61),operationAt)).
Only observe Ret under Normal. next is retained as the output-position cut
supplied to code_types; j is the cut supplied to code_values. Their physical
state/argument realization and noninterference are NOT assumed proved.
40..42 header.step.return-0..2 guards:
  Decide AND !Good; TypesReturn AND !Valid; Values AND valuesN.
B clauses [Same(Normal,true),eq(Ret,expected),Same(Push,p),Same(Types,t),Same(Values,v)]
with expected=(61,operationAt)/(61,j)/(0,tail) and flags p=t=false/true/true,
v=false/false/true. The status61 normalization retains prior header/type writes.
43..47 header.step.fault-0..4: attempt list [true,partsN,Push,Types,Values],
normal-flag list [partsN,instructionN,pushN,typesN,valuesN]. For each k,
guard=attempt[k] AND !normalFlag[k]; B=And(Same(Normal,false),
Same(attempt[k+1],false),...,Same(attempt[4],false)). Last case has only one clause.
No callback success, final output state, desired word, lookup answer or arbitrary
state-preservation closure is in H. This is structural attempt/return composition,
NOT P160 PUSH/TYPES reimplementation or full-state memory composition.

## Exact opcode classification, roots48..75

Pack each ASCII opcode spelling little-endian into a Word128 literal. Ordered
names are add,sub,mul,div,rem,addw,subw,mulw,shl,lsr,asr,and,inv,xor,or,lt,eq,le,
select,off,pos,cast,bits,load,store,call, with codes8..33.
Op(t) is exactly the source ordered nested ite(eq(t,key),W64(code),previous),
starting at W64(0). Later comparisons retain source SELECT precedence.
48..73 header.opcode.known-8..33: D=[],H=[],B=eq(Op(actualKey),W64(code)).
74 header.opcode.unknown: D=[Word128 t],H=[],
B=imp(And(!eq(t,key) for all26 keys),eq(Op(t),W64(0))).
75 header.opcode.coverage-open: same D/H,
B=Or(eq(Op(t),W64(0)),eq(Op(t),W64(8)),...,eq(Op(t),W64(33))).
The unconditional join is MANDATORY OPEN absent an actual proof; guarded known/
unknown cases alone do not prove arbitrary Word128 equality decisions.
Known opcode/types alone do not establish instruction/type/owner legality.
Simple op0 returns0; code_step rejects it before PUSH. Call33 is prioritized over
Typed; qualifier29..32 computes encoded BEFORE checking type>0. Identifier ordinary
ok is ignored. Type classification/token realization relies on P160's public
contract only after independently proved application, not an arbitrary map fact.

76 header.low56.bounds: D=[Bytes8 t],H=[],
B=and(0<=V7(t),V7(t)<=72057594037927935). This independently exposes the
exact56-bit quotient field bound; it does not assume a checked caller ID.

## Binding, mandatory residuals and owner commands

r_read_frozen reads/hash-checks every original part and retains originals,
ordered lengths and actual manifest. ss_walk binds whole separately supplied
raw TCODE01 byte-for-byte, then independently decodes types, signatures, literals,
locals, qualifiers, destinations, edge payloads, terminals and EOF, including cold
code. The P33 scalar census is retained as typed-stream; it is data, not a proof.
Capture contains original full declarations plus exact source/application rows:
[callee caller part function block instruction site sourceBegin sourceEnd word
 actualHeader originalTypedOperands]. No prototype/candidate verdict is consumed. hc_bundle is the validation boundary;
hc_capture is called only after its complete typed-stream check by the CLI.

Mandatory gates.trc independently identifies actual four pair applications and
C residuals: arbitrary Word64 decomposition, wrap/uint normalization, executable
SHL/OR-to-bitplanes and bitplanes-to-return, physical little-endian store/load,
parser and input-mode realization, callback argument/order/state application,
lookup read/add faults, ID high56 invariants, decoder context/type/owner/count
validation, P160 code_type/PUSH/TYPES instantiation and actual code_values grammar.
No desired disjointness/representation or successful callee is an H fact. Full
opcode/tag source domains and high-ID aliases remain present, not rejected by a
fictional helper overflow check. Count8 is always valid; generic invalid counts
are not actual inputs to this fixed helper. Ill-typed and malformed words belong
to source/decoder rejection checks, not defined helper executions.

P160's normal-vs-capacity-suppressed writes, eager pos+1 and all memory faults
remain its unchanged contract. This component neither re-proves it nor assumes
its success. Full committed-memory cuts, arbitrary source-mode parsing, callback
termination, operation realization, native ABI/history/progress and release are
OPEN even if every presently feasible numerical/protocol root passes.

Nonvacuous valuations: byte opcode255 and seven tag bytes255 attain2^64-1;
zero opcode/tag yield0; tag top-byte1 versus0 with identical lower bytes aliases
in Out. For the structural step success case choose all completion flags true,
word1,status0; refusal cases choose word0 or status61. These are mathematical
witness choices, NOT reports of executed native paths or blanket admission.

Copy only the local manifest into isolated scratch as bootstrap/host/tools.trc;
original host wiring stays unchanged. All paths are quoted, names underscored.
Use separately retained program+manifest input packet pins, not product hashes:

```text
start build header_codec_obligations NEW.exe
start check header_codec_obligations NEW.exe HEADER_CODEC_INPUT_PIN
start build header_codec_cases NEW_cases.exe
start check header_codec_cases NEW_cases.exe HEADER_CODEC_CASES_INPUT_PIN
```

After exact product admission, from original source root:

```text
header_codec_obligations dependencies NEW_DEPS.trc
header_codec_obligations generate compiler.trc CODE NEW_DEPS.trc NEW_DIR
header_codec_obligations compare compiler.trc CODE NEW_DEPS.trc DIR
header_codec_cases compiler.trc CODE
```

Dependencies re-read/hash actual manifest, EVERY selected source group, this
interface, P160/P33 public interfaces, UM-S/kernel/compact and host profiles.
Rows bind each actual [path [byteCount SHA256]]. Generate/compare regenerate
and compare exact descriptor bytes before and after the operation. Generator
binary is separately bound. No supplied self-hash admits its provenance.

166 output files: eleven common roles originals,partition,compiler-manifest,
dependencies,generator,code,typed-stream,capture,gates,catalog,roles;77 singleton
goals-N/problem-N pairs; sealing manifest. Every problem binds those common roles
in that order and actual goal bytes under literal Artifact.name goals LAST.
Role IDs are unique lowercase/digits/internal hyphens, not paths; roles.trc
separately maps all planned flat files including itself. Manifest seals actual
member byte counts/SHA256 without a self/proof/verdict/problem input cycle.
No generated outputs in Git. New compact records are canonical sorted-key,
minimal quoting, one spaces, no BOM/final LF; original subjects retain bytes.

Generate requires absent directory; compare regenerates from original inputs,
actual CODE/tool/dependencies, checks every byte and closed file count. This is
one-generator replay, NOT independent proof checking. Caps unchanged:4MiB
originals/CODE/dependency/capture/goals/ordinary records,1MiB term helper,
32MiB executable,64MiB retained census/member read,512 output members,depth128
and existing kernel4MiB/8M. No capacity, rule, language or budget increase.
Allocation/proof/cap exhaustion refuses unresolved rather than omitting roots.
Snapshot binding is not locking or whole-compiler certification.

Supplied UNRUN controls inspect all77 roots and D/H arities/canonical singleton
forms/uniqueness, exact6 applications, both actual SHL/OR sites, closed166-member
package and every ordered problem byte-count/hash/final-goals binding. Mutated
call headers, SHL/OR opcodes, header magic and truncated EOF must refuse invalid
or divergent input, not resource/internal failure. Owner additionally mutates
shift count/type/OR operand/qualifier, each source branch/lookup/mode/cold row,
all high-ID/overlap boundaries, missing/reordered cases, dependency pins, role
paths and changed/missing/extra compare outputs in COPIES. Independently type and
replay every exact root/problem, retain hard failures and all external gates.
No author build/test/resource success or verification claim is made.
