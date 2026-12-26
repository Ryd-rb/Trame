# P160: structural TCODE01 type-word emission

Author sources only, unbuilt/untested/unreplayed by this author. No derivations,
trusted rules, proof imports or release authority. This directory alone changes.
P33 recovery/term/artifact helpers, P51 whole-code decoder and P52 memory-condition
constructors are reused read-only. No checker implementation or candidate proof
is imported. The actual source subjects are CodeEmitter.code_types, code_type,
code_push and hash_map.set_word/slot, selected from the exact frozen compiler.trc.
Their full original declarations and separately decoded actual CODE are bound.
The caller/driver are documentary context, not newly proved subjects.

## Commands

The owner copies the quoted local manifest and its closure to isolated scratch;
only that COPY becomes scratch bootstrap/host/tools.trc. The original is unchanged.
Use separately admitted tools and program-specific check pins:

```text
START build word_emission_obligations NEW_TOOL
START check word_emission_obligations NEW_TOOL INPUT_PIN_TOOL
START build word_emission_cases NEW_CASES
START check word_emission_cases NEW_CASES INPUT_PIN_CASES
START pack word_emission_library NEW_PACKET INPUT_PIN_LIBRARY
NEW_TOOL generate compiler.trc CODE NEW_DIRECTORY
NEW_TOOL compare compiler.trc CODE DIRECTORY
NEW_CASES compiler.trc CODE
```

Commands use profile0; the entry-free library uses profile2 and its own input pin.
No dependencies FILE is needed: every invocation reconstructs, reads, hashes and
retains its exact ordered closure as dependencies.trc. Run from the original source
root. CODE is complete separately supplied raw TCODE01, not a fragment/native image
or source-only fallback. Recovery authenticates every original module and retains
original bytes/part lengths. Manifest SHA256 must be
1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff.
Every CODE byte is compared to independent reconstruction; P51 separately decodes
all headers/signatures/instructions/literals/locals/qualifiers/destinations/ordered
edges/simultaneous payloads/returns and EOF, including cold code. This binding of
the IMPLEMENTATION is not a theorem about its 41906-row self-image. All judgments
below quantify arbitrary helper inputs and arbitrary callback/value/state maps.

## Important source behavior

code_push checks pos+1 BEFORE capacity. When pos>=cap it does not dereference q,
but returns the incremented position if that eager add is defined. On room it
calls set_word, which calls slot: checked pos*8, cast.i128, OFF, then STORE.u64.
All failures remain present; no operation's definedness is inserted into H.
code_types normally returns status0 even if writes were capacity-suppressed.
Unknown type returns status61 and the actual type position, retaining prior writes.
Only emit_core's later final check returns status63 for insufficient capacity; this
package does not invent an immediate code_types/code_push capacity refusal.

## PUSH subgroup: exact public D/H/B

All terms are chapter12 terms. Word64 means [Word 64], Word128 means [Word 128].
D is oldest-to-newest. A slot s of total d is [v (d-1-s)]; under b binders add b.
And is ms_all's balanced conjunction; Not(p)=[imp p -]. Eq is kernel eq, NOT
paired le. No Int antisymmetry, Word enumeration or arbitrary Boolean axiom.

Each PUSH root has D slots0..14 and H=[]:

```text
Word64 Word64 Word64 Nat Word64 Word64 Int Bool Bool Bool
[Map Int Int] Nat [Map Int Bool] [Map Int Word64] Int
```

Meanings: pos,cap,payload,allocation identity,q offset,allocation length,target
base,live,aligned,ordinary,scaled per-byte grants,qscale,initialization I,word-cell
projection M,arbitrary other key. Q=toZ(qscale)+1, a positive scale representation,
not an assumed grant. Actual grant checks remain predicates. M is arbitrary and
stores Word64 CELLS keyed by the exact logical byte offset; its connection to
physical bytes/overlapping reads/endianness is an explicit OPEN projection gate.
There is no assumed emitted byte, readback, comparison decision or success in H.

Actual decoded expressions, preserving each literal/type/operand/edge:

```text
P=uint(pos); A=range.u64(P+actual1); next=wrap64(P+actual1)
C=uint(pos)<uint(cap)
b=wrap64(P*actual8); B=range.u64(P*actual8)
d=wrap128(uint(b)); D=range.i128(uint(b))
SUM=uint(qoff)+sint(d); O=wrap64(SUM)
F=live and 0<=SUM<=uint(length)
K=uint(O)+0; address=base+uint(O)
S=actual STORE.u64 conditions at O/length/address with Q, I and grants
N=A and ite(C,And(B,D,F,S),+)
T=A and C and B and D and F                 -- STORE attempted
W=T and S                                  -- STORE committed
Mpost=ite(W,put(M,K,actual store payload),M)
Ipost=ite(W,eight ordered put(I,uint(O)+j,+),I) -- j=0..7
R=ite(N,actual RETURN next,word64(0))
```

Range endpoints come from the actual typed operations using P51's range spelling.
S reuses P52's STORE conditions with capture-free substitution and positive Q.
Source and target use their own decoded ops/qualifiers/operands; the independent
reference uses the public word-append/word-stride semantics, not source outputs.
FirstFault is the ordered ite over eager ADD, selected MUL, CAST, OFF and STORE;
its identities are original source-site word offsets, not native trap numbers.
StoreReason retains P52's ordered first-failed-condition ordinal. Retain the
actual ite in all post-state/read formulas, including on failing paths.

For each source/target side the ten ordered root suffixes are:

1. push-inc-fault: Not(A) implies no normal return, no set_word/STORE attempt,
   unchanged I/M and firstFault=actual eager ADD site.
2. push-no-room: A and Not(C) implies normal return next, no pointer/store
   attempt, unchanged I/M and firstFault=0, with no live/grant premise.
3. push-store: And(A,C,B,D,F,S) implies N and W, R=next,
   read(Mpost,K)=incoming payload, and all eight actual initialization reads true.
4. push-mul-fault: A and C and Not(B) implies first MUL fault, no STORE,
   no normal return and unchanged I/M.
5. push-cast-fault: And(A,C,B,Not(D)) gives the analogous CAST first fault.
6. push-off-fault: And(A,C,B,D,Not(F)) gives the analogous OFF first fault.
7. push-store-fault: And(A,C,B,D,F,Not(S)) implies STORE attempted but not
   committed, actual STORE first fault/reason, unchanged I/M and no return.
8. push-frame-guarded: Not(Eq(K,other)) implies BOTH
   (W implies Eq(read(Mpost,other),read(M,other))) AND
   (Not(W) implies that same equality). No extra H, no dropped fault arm.
9. push-frame-join-open: original unconditional other-key preservation under
   Not(Eq(K,other)), retaining Mpost's actual ite. Explicit OPEN kernel join.
10. push-normalization-open: guarded exact uint(next)=P+1, uint(b)=P*8,
   sint(d)=P*8 and exact pointer/key equality to qoff+P*8. These are direct
   original bridge judgments, never premises in other roots and never silently
   replaced with an Int surrogate or assumed readbacks.

For the ordered STORE-failure root only, use explicit bounded sharing in B:
all m:PushModel, Eq(m,ActualPushModel) implies Cases(m). PushModel contains actual
fields0..22 above, b:Word64, raw branch RETURN:Word64, then a Tuple of every ordered
STORE condition Bool. Exact component order/types are:

```text
0..9 Bool: A,C,B,D,F,S,N,set_wordAttempt,T,W
10 Word64 raw next;11 Word64 R;12 Map(Int,Bool) Ipost;13 Map(Int,Word64) Mpost
14 Int FirstFault;15 Int StoreReason;16 Int K;17 Word64 actual store payload
18 Int actual ADD math;19 Int actual MUL math;20 Word128 d;21 Int SUM;22 Word64 O
23 Word64 b;24 Word64 ite(C,actual true RETURN,actual false RETURN)
25 [Tuple Bool ...] all33 STORE predicates in their exact P52 order
```

The33 predicates are live,ordinary,O>=0,L>=0,L<=M64,O+8<=L,address>=0,
address+8<=M64,aligned, then for each byte0..7: grant>=0,grant<=Q,grant=Q.
Q's positivity is represented by Nat+1, not an extra shifted diagnostic condition.
The actual tuple is built with all outer D variables lifted
by1. Cases uses get(m,i); no value, guard or readback is supplied in H. This is
universally definitional: allE at the actual computed tuple and refl recover the
unshared original cases. It adds no axiom/existence premise and does not replace
any case. The two-step field/close witness binds BOTH complete computed States as
specified below; no N-fold expansion, assumed success or guessed intermediate
state. All other PUSH cases retain their direct judgments. The STORE root
additionally keeps a separate
implication for EVERY first-failed STORE condition with all earlier conditions
true and the exact one-based reason; no Boolean completeness premise is inserted.
STORE predicates allow memory failures independently of scalar failures. The
first-fault reductions and frames do not certify grants, lifetime, alignment,
ledger interpretation, physical byte representation or native fault codes.

## Type-word interpretation and chronological schema

code_type is lowered from its complete actual ordered SSA graph, including every
comparison/select and actual return. The independent grammar uses the public
bool,ptr,u8,u16,u32,u64,u128,i8,i16,i32,i64,i128 vocabulary and recovery's type tags,
with independently packed little-endian ASCII keys. Twelve known-key roots and
one all-other-keys root have D=[Word128],H=[] and compare BOTH source/actual target
returns with that independent vocabulary. These are helper facts, not a claim that
identifier/type_tag correctly realizes those words from arbitrary source bytes.

Use the following existing kernel Tuple sorts (no new term or recursive type):

```text
Ptr = [Tuple Nat Word64]
Env = [Tuple Nat Word64 Word64 Int Bool Bool Bool [Map Int Int] Nat
             Word64 Ptr Word64 Bool]
```
Env fields: output id,offset,length,base,live,aligned,ordinary,grants,qscale,capacity,
source pointer token/offset,source byte length,named flag. Pointer/byte ownership
and parser noninterference remain separate OPEN admission gates.

```text
Call = [Tuple Bool Bool Word64 Bool Word64 Word64 Bool Word128]
```
Call fields: punctuation normal,close,j; sig_field normal,ty,end; type_tag normal,
name. All are arbitrary. No positive callback result or classification is in H.
Actual call inputs (including named, cursor, ty and delimiter2) and all results,
including unused j, remain in an ordered per-iteration event record.

State contains phase Nat (0 running,1 normal completion,2 status61,3 first fault),
cursor Word64,position Word64,status Word8,value Word64,firstFault Int,I,M,
attempt-word map [Map Nat Word64],attempt and committed maps [Map Nat Bool],
exact STORE-key map [Map Nat Int],and ordered call-event map. The latter maps
are observations, not extra source memory effects. At each iteration observation
presence is explicitly written, including false on absorbed terminal states;
absent word payloads have no observation meaning. An attempted push records the
actual payload even if its eager ADD later faults; a committed write is separate.

For exact Tuple construction, Event has fifteen fields, in this order:

```text
Bool PunctArgs Bool SigArgs Bool TagArgs Bool TypeArgs Bool PushArgs
[Tuple Bool Bool Word64] [Tuple Bool Word64 Word64] [Tuple Bool Word128]
Word64 [Tuple Bool Word64 Int Int]
```

PunctArgs=[Tuple Ptr Word64 Word64 Word8]; SigArgs=[Tuple Ptr Word64 Word64 Bool];
TagArgs=[Tuple Ptr Word64 Word64]; TypeArgs=[Tuple Word128];
PushArgs=[Tuple Ptr Word64 Word64 Word64]. The five Bool fields are ordered CALL
presence flags. The return records retain normal flags and every callback result,
including unused j. The final tuple is PUSH normal,padded return,firstFault,
StoreReason, preserving the ordered STORE diagnostic in the chronological record.
Raw arguments/results of an absent event have NO observation meaning; flags, not
counterfactual values, determine presence. No inactive callback is actually called.

State is exactly:
```text
[Tuple Nat Word64 Word64 Word8 Word64 Int [Map Int Bool] [Map Int Word64]
 [Map Nat Word64] [Map Nat Bool] [Map Nat Bool] [Map Nat Int] [Map Nat Event]]
```

A false callback-normal flag denotes an explicitly recorded abrupt callback fault,
not ordinary punctuation=false or type rejection. Divergence/suspension has no
completed iteration and is NOT recast as a fault. Callee termination and transition
coverage for physical histories stay OPEN. M/I are the emitter-owned output
projection; callback noninterference with it is a separate OPEN contract/admission
gate, not a secretly proved parser frame or a new caller permission.
The source Step follows actual code_types GO/IF/calls/payloads and inlines actual
code_type/PUSH. The reference Step independently implements the signature grammar
and checked append semantics. Each is a finite expanded term, NEVER recursion
expanded N times. Callback failure, closing list, known field, unknown field,
all PUSH failure stages and capacity suppression are retained. Completed/faulted
phases absorb subsequent source effects; observation absence is explicit.

Local iteration roots: D=[Env State Call Nat],H=[]. Per side retain full Step
refinement, field-word grammar, closing-zero grammar, status61 refusal, known-field
no-room continuation and closing-list no-room status0. Guards are implications
in B derived from actual operations, not H assumptions. These are separate case
reductions without a general Bool split. An empty list still attempts its zero.

Finite prefix roots: D=[Env State Nat [Map Nat Call] [Map Nat State]
[Map Nat State]], naming E,S0,N,C,L,R. H contains ONLY:

```text
Eq(L[0],S0), Eq(R[0],S0),
all k:Nat,k<N implies Eq(L[succ(k)],Step_side(E,L[k],C[k],k)),
all k:Nat,k<N implies Eq(R[succ(k)],Step_reference(E,R[k],C[k],k))
```

Here k<N and k<=N mean comparisons of toZ. B is
all k:Nat,k<=N implies Eq(L[k],R[k]). S0 is arbitrary: no successful initialization,
parsed list, desired words, guard, numeric readback or per-prefix safety is assumed.
A separate finite-history existence root (arbitrary base state map supplied as a
witness seed) must construct a history from S0 for EVERY finite N using actual
Step; its recurrence is a conclusion, not an unexplained existence premise.
Nat nonnegativity and Nat trichotomy (including actual Nat equality) are mandatory
roots available only through proofs in the SAME checked DAG, not file imports.
No partial replay can replace those dependencies or certify the open projection.

## Root55: checked common definitions, both ordered conclusions

Only root55 (witness-field-close) changes its B representation in revision06.
D remains [[Map Int Int] State Word64], H remains []. Let G,S,ty be those three
original inputs, and G16(G) the exact ordered puts of Int value1 at Int keys0..15
over the arbitrary map G. B is exactly:

```text
all g:[Map Int Int]. eq(g,G16(G)) implies
  all s1:State. eq(s1,T1(g,S,ty)) implies
    all s2:State. eq(s2,T2(g,s1,ty)) implies
      And(F_SOURCE(s2), F_TARGET(s2))

F_SIDE(s2) = And(eq(get(s2,0),n(1)), eq(get(s2,3),word8(0)),
                 eq(get(s2,4),word64(2)),
                 eq(read(get(s2,7),z(0)),word64(3)),
                 eq(read(get(s2,7),z(8)),word64(0)))
```

Both SOURCE then TARGET five-observation conjunctions occur explicitly, even
when their bytes match; neither the conjunction nor a repeated conclusion is
simplified away. The exact grant recipe and two complete computed States are
named once. There is no assumed equivalence or selection of a preferred side.

BEFORE factoring, generation independently builds both complete prior SIDE(g)
statements from the actual SOURCE and separately decoded TARGET operations,
with their own full T1 and T2 definitions and five observations. Each SIDE has
the two original State universal binders and eq(name,actualStep) implications.
The factor gate requires the exact State sorts, binder names [v0], original five
facts, and BYTE-FOR-BYTE equal full T1 and T2 equality terms in the SAME sorted
contexts. It compares all bytes, not lengths, hashes alone, projected outcomes or
an assumed semantic/alpha equivalence. There is no renaming or fallback. Any
unequal definition/context or changed body refuses before a goal package exists,
with the existing recovery comparison's first differing byte or length and the
factor-stage label. Only after every comparison succeeds are the common binder
bytes emitted once, around BOTH original ordered fact conjunctions.

This is constructive factorization of identical universal/implication prefixes
over conjunction, not a new trusted proof rule. Both full origins are still
bound by the original declarations, SOURCE/TARGET site records and whole-CODE
authentication; the gate does not drop either decoding or source linkage. A
nonidentical future lowering is OPEN/refused here, never silently identified.

The grant definition names the same exact map previously repeated in memory
checks. It adds no grant to H, no arbitrary caller permission and no successful
outcome premise. T1 and T2 are the COMPLETE actual thirteen-field computed States,
not just the five desired projections. They retain all callback events,
attempt/commit maps, exact keys, faults, status and unchanged incoming components.
They use the compact g variable, not repeated concrete sixteen-put recipes. No
scalar, Boolean, wrap, comparison or memory-read formula is simplified.

T1 uses the actual u8 field callback at cursor1 and the original constructed
initial State (phase/cursor/position/status/value/fault zero, remaining components
from S). T2 uses the actual closing-list callback at cursor2 with the same arbitrary
ty and whole s1. Both environments retain length16, capacity2 and the original
explicitly constructed valid pointer/grant witness parameters. The observations
remain conclusions. They do not claim that arbitrary compiler callers supply
the same grant, data or callback history. The initial-State constructor is already
projected syntactically where used; no guessed state replaces it.

Exact de Bruijn scopes, unchanged by prefix factorization:

```text
scope                      G  S  ty  g  s1 s2
under grant definition     v3 v2 v1  v0
under first State          v4 v3 v2  v1 v0
under second State         v5 v4 v3  v2 v1 v0
```

T1 uses grant=v1, initial S=v3, ty=v2 under its binder. T2 uses grant=v2,s1=v1,
ty=v3 under its binder; it NEVER reads its own named s2=v0. Both fact conjunctions
read only s2=v0. G16's definition reads original G=v3, never its own g=v0.
All definitions are equalities to independently constructed actual terms, not
assumptions of a desired state, permission decision, byte or successful result.

Replay/unsharing: at arbitrary g, s1 and s2 with the three defining eq antecedents,
use andE to recover each five-fact conjunction separately. Each prior SIDE(g)
can be reconstructed by allI/impI around its ordered projection. Conversely,
the prior two SIDEs yield the common-prefix conjunction by allE/impE and andI;
identical definitions are checked before emission, not supplied as new H.
To unshare any name use allE with its exact defining term and refl. The grant
witness at original D scope is G16(v2). With g still in scope, opening the first
State uses T1 at grant=v0,S=v2,ty=v1; opening the second with s1 in scope uses T2
at grant=v1,s1=v0,ty=v2. Removing the grant level separately in each definition
and opening s2 at the old T2 with G16(v3),s1=v0,ty=v1 recovers the original direct
five observations, including conditional reads. The outer T1 definition recovers
the original lift1 form. Both sides must be retained for credit.

All such derivations and all used helper theorems must still occur in the SAME
checked DAG within the original profile limits; no proof is supplied or imported.
The root55 id/order and D/H are unchanged, but B and its problem bindings change:
old s55 candidate bytes cannot replay as the new judgment without regeneration.
A factored-root replay alone is not evidence that an unsharing chain was checked,
or that physical/operational/coverage bridges were discharged. Whole expanded
intermediates that exceed the grant are not emitted, admitted or separately
credited. The original per-side first-State-shared statement stays reproducible
separately, without constructing its oversized combined pair.

Controls independently restore BOTH complete prior SIDEs from the factored
binder prefix and each ordered conclusion, compare each with its separately
constructed actual SOURCE/TARGET SIDE byte-for-byte, and run all prior definition
and opening checks on each restored SIDE. The grant opening inside T1 substitutes
G16(v3) at level1; inside T2 it substitutes G16(v4) at level2. Lower State indices
stay unchanged and higher indices decrement. Nonrecursive grant/first/second
names, State openings with symbolic grant, altered substitution and capture
controls remain. Each old direct side is recovered separately. Additional real
SIDE mutations must refuse: unequal T1, unequal T2, wrong binder index/alpha
capture, facts read from s1 instead of s2, and unequal first binder sort. The
positive factor reconstruction must equal the generated common body exactly.
Recursive names and unsupported traversal through nested binders still refuse;
the bounded opener handles explicitly selected binder-free fragments, NOT arbitrary
quantified proofs, and is not a trusted substitution rule or evidence of replay.

The57 constructions other than root55, including root54, are unchanged. All58 mandatory ordered
memberships, role bindings and OPEN gates remain. Root55 eq/imp/all/and writes
preflight exact serialized byte size before the unchanged1MiB expression writer:
len(op)+len(a)+3, plus len(b)+1 when b is present. Refusal reports operator, operand
lengths, required-bytes and grant; its offset is required bytes, not recovery's
used-buffer offset. No writer grant is raised. No runtime/final-size/replay claim
is made by this author.

## Mandatory order and package

0 nat-nonnegative;1 nat-trichotomy;2..13 type-key-0..11;14 type-other.
15..24 the ten PUSH roots above, source;25..34 the same target.
35..40 the six local iteration roots above, source;41..46 the same target.
47 prefix-source;48 prefix-target;49 history-exists-source;50 history-exists-target.
51..56 constructive witnesses: store arbitrary payload; no room with invalid
pointer state; eager pos=max fault; unknown type; one field then closing list;
permission failure. Witnesses are supplementary; general roots are not examples.
57 type-coverage-open: D=[Word128],H=[], B conjoins each side's actual positive
result guard implying the ordered disjunction of its twelve (input key equality
and exact returned type-word equality) alternatives, with final false arm.
This original coverage/decoder-membership entailment remains OPEN; the thirteen
guarded classifier facts do NOT silently discharge it.
All58 singleton goals-N.trc/problem-N.trc pairs are mandatory, status OPEN even
for partial replay. The exact ordered root list is closed and regenerated.

Problem common roles: originals,partition,compiler-manifest,dependencies,generator,
code,sites,shapes,roles; final role goals. Names are unique lowercase role ids,
not paths. roles.trc pins ordered role/path rows before problem hashing. Manifest
pins all125 members;126 files including manifest, within a128-member package
bound. No derivation/verdict input, circular self-hash or generated output in Git.
New compact records have no BOM/final LF; original input bytes are retained.

## Controls, limits and OPEN gates

Controls cover complete deterministic artifacts, mandatory order/D/H signatures,
closed roles/manifest/common-subject/final-goals bindings, canonical emission,
actual selected CODE word mutations, source operand/polarity/literal/payload
changes, missing cold cases, eager ADD/MUL placement, suppressed-vs-committed
writes, status61/0 distinctions and retained original joins/normalizations.
No author builds/tests/replay or resource-success claim. The owner validates
both executable closures, library profile2 packet, controls, generated typing,
actual full CODE bindings and all proofs against final bytes.

Bounded-construction diagnostics retain the underlying status/part/offset and add
its goal-family stage and next mandatory root ordinal (the already emitted root
count). That ordinal identifies a construction boundary, not a proof verdict.
For equality and balanced conjunction failures, operand/member byte lengths and
the unchanged1MiB term grant are included. Recovery's buffer offset is the used output-byte count, NOT
an original source span or a claim about a kernel rule. These diagnostics do not
alter any D/H/B expression or admit a partial package.

Original source/CODE/descriptor inputs<=4 MiB; tool<=32 MiB; terms<=1 MiB;
ordinary generated records<=4 MiB; no shared checker cap changes, including8M
budget. Bound flat shards rather than expanding N or enumerating Word64/128.
Capacity/allocation/malformed/stale/omitted/extra inputs refuse, never skip roots.
Source/interface/tool inputs are reread before and after generation/comparison.
Only syntactic get(tuple(...),i) projections are reduced during construction,
using the existing proj rule shape. No Boolean/order/wrap/readback simplification.
Shared recovery/parser/term allocations are not all reclaimed; invocation lifetime
is bounded. Generation and controls memory/time are unmeasured, not success claims.

Always OPEN: original type-classification coverage, frame joins and symbolic uint/sint/wrap/key normalization;
word-cell-to-byte/endianness/overlap interpretation; parser/token/type-name
realization, callback frame/termination and arbitrary admitted source realization;
physical allocation/grants/caller/ABI; operational/history/coverage bridges;
whole-program framing and instruction/native/compiler correctness. The structural
attempt/commit-word grammar is not any of these claims. The caller must discard
failed loans; this package never grants publication or execution permission.
