# P124: native CompactLex.lex_scalar input relation

Author source freeze only: no builds/tests, proof derivations, producer/checker
inspection, ISA execution or release. Sole writes are this directory. Earlier
components remain frozen. No parallel TCODE pilot or P115 seeded-flag result is
an input, premise or dependency. Public independent P41/P44/P60/P81 adapters and
recovery are reused read-only; old CLI/dependency-pin loaders are not called.

## Commands and authority

Copy local tools.trc only to the owner's scratch bootstrap/host/tools.trc.
Build/check both closures with distinct independently retained program pins:

```
start build native_lex_obligations NEW.exe
start check native_lex_obligations NEW.exe NATIVE_LEX_INPUT_PIN
start build native_lex_cases NEW_cases.exe
start check native_lex_cases NEW_cases.exe NATIVE_LEX_CASES_INPUT_PIN
```

Run from the ORIGINAL repository root, not scratch:

```
NEW.exe dependencies DEPS
NEW_cases.exe compiler.trc SELECTED_PRODUCT
NEW.exe generate compiler.trc SELECTED_PRODUCT DEPS NEW_DIRECTORY
NEW.exe compare compiler.trc SELECTED_PRODUCT DEPS DIRECTORY
```

DEPS is regenerated from actual local manifest, ALL selected source groups,
this interface, public peer contracts and normative source/kernel/compact docs.
Every file is read and byte-count/SHA256 bound; supplied descriptor bytes must
match exactly. The executing binary is separately bound. No supplied coverage,
verdict, expected hash or build receipt is an authority. Startup/executable,
OS, installed kernel, original source contract and ISA/model admission remain
external obligations. Original bootstrap/host/tools.trc is not overwritten.

compiler.trc must compute SHA256
1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff.
r_read_frozen reads/hash-checks all originals and positive ordered lengths.
The selected product supplies the original 11 files in P60 order:

```
sources.bin lengths.bin linked.trame code.words sites.tsv origins.bin
map.bin program.exe build.bin input.trc manifest.trc
```

Full original bytes/parts and reconstructed linked source, COMPLETE words,
sites and origins must match. r_check_pe validates complete PE/map/body/fixed
regions/services/faults/hooks/header/import/unwind/relocation/slack, including
cold sites. P44 nf_sites additionally checks every ordered map row and leading
guard, contiguity and scalar commit. No favorable row subset can pass this gate.
The final three product files are opaque bound context, NOT authenticated C0
provenance. No selected product has been run/inspected by this author.

## Exact attached six-row native slice

Find exactly one original function named lex_scalar in original module
CompactLex, contract lex_scalar_contract, [u32]->[bool], one block and exactly
six rows. The fixed manifest binds its stdlib/bytes/lex.trame path and bytes.
Sites/order/types/literals/locals/destinations are independently checked:

```
site119 LE c,1114111 -> local1
site120 LT c,55296   -> local2
site121 LT 57343,c   -> local3
site122 OR local2,local3 -> local4
site123 AND local1,local4 -> local5
site9   RETURN local5
```

The actual native interval of each is obtained from its exact map row, never
pattern search. Paired loads consume actual R14-relative low/high offsets or
exact two literal immediates. Unsigned u32 has no signed-extension sequence.
119 loads c into RAX/RDX, max into RCX/R8, then **SUB RCX,RAX; SBB R8,RDX;
SETAE AL**. 120 loads c then55296; 121 loads57343 then c; both use **SUB RAX,RCX;
SBB RDX,R8; SETB AL**. These operand reversals/polarities are mandatory.
MOVZX EAX,AL; XOR EDX,EDX; both exact destination stores then commit follow.
Wrong order, immediate, type, local, lane, condition, displacement, high clearing,
extra/missing byte or changed commit target refuses. New bounded comparison
reader is narrow to these unsigned rows, not a second general native decoder.

P81's separate reader consumes both Bool OR/AND loads, both lane operations,
stores and commit. RETURN has a new exact bounded reader: full local5 load,
both R13 staging stores at0/8, destination extent guard, two-qword REP MOVSQ to
R14, decrement/hook call sequence and exact frame-pop/restore/indirect-jump tail.
Its commit is BEFORE that tail; no scalar-end shortcut is applied to RETURN.
All cuts retain original map fields/spans/word, global row index, exact operands
and code offsets. Source function part/index/span is independently retained.

## Terms and exact D/H/B for P125

Acyclic macros below are fully expanded into chapter-12 syntax, not rules.
W(k)=[word 64 'k']; N(k)=[n 'k']; Z(k)=[z 'k']; !p=imp(p,false).
Pair=[Tuple [Word 64] [Word 64]], Bank=[Map Nat Pair].
Pair operations are get(pair,0/1); Read(M,k)=read(M,N(k));
Put(M,k,V)=put(M,N(k),V). Norm(p)=ite(p,W(1),W(0)).

For actual ordered subtraction operands A,B, derived terms are:

```
c0=ite(lt(uint(Lo(A)),uint(Lo(B))),Z(1),Z(0))
SUB-low-residue = wrap(64,sub(uint(Lo(A)),uint(Lo(B))))
SBB-high-residue= wrap(64,sub(sub(uint(Hi(A)),uint(Hi(B))),c0))
CF(A,B)=lt(uint(Hi(A)),add(uint(Hi(B)),c0))
CmpB(A,B)=tuple(Norm(CF(A,B)),W(0))
CmpAE(A,B)=tuple(Norm(!CF(A,B)),W(0))
```

Only CF is observed by these SETcc instructions. No raw CF/ZF/SF/OF answer is
in D/H. Their actual architectural extraction and SUB/SBB semantics remain OPEN.
The residues explain the destructive registers; final model stores use SETcc,
MOVZX and high clearing. Subsequent XOR clobbers flags only AFTER SETcc.

P81 canonical-bit lane models, applied to each low AND high lane independently:

```
OR64(a,b)=wrap(64, uint(a)+uint(b)-uint(a)*uint(b))
AND64(a,b)=wrap(64, uint(a)*uint(b))
```

These are NOT general Word64 bitwise definitions. This model is usable only
when both operands are canonical bits; all five Canon results are conclusions,
not H assumptions. The comparison terms establish seeds under actual input
regions. The bridge from decoded OR/AND to these restricted models remains OPEN;
closed bit truth cases and P81 statements alone do not admit an ISA semantics.

Direct D, oldest first, is [[Word 32] [Word 64] Bank Bank], named x,l,M,T.
Its H has exactly one entry eq(uint(l),uint(x)).
Coherent D appends n:Nat and adds ONLY eq(toZ(n),uint(x)) as H[1].
Outside binders direct indices are3,2,1,0; coherent4,3,2,1,0.
These are initial numeric entry-representation premises, not comparison answers,
flags, branch decisions, canonical intermediate values or returned values.

Let X=uint(x). Let A=le(X,1114111), B=lt(X,55296), Dd=lt(57343,X),
E=or(B,Dd), P=and(A,E). Predicate comparisons are mathematical Int comparisons.
Let Cut=[Tuple Bank Bank Bank Bank Bank Bank Bank Bank], Q=(S0..S5,T1,S6).
Under a Cut binder Q=v0 and all original inputs are lifted once.
Defs(Q), balanced eight equations in this exact order, is:

```
S0=Put(M,0,tuple(l,W(0)))
S1=Put(S0,1,CmpAE(tuple(W(1114111),W(0)),Read(S0,0)))
S2=Put(S1,2,CmpB(Read(S1,0),tuple(W(55296),W(0))))
S3=Put(S2,3,CmpB(tuple(W(57343),W(0)),Read(S2,0)))
S4=Put(S3,4,tuple(OR64(Lo(Read(S3,2)),Lo(Read(S3,3))),
                 OR64(Hi(Read(S3,2)),Hi(Read(S3,3)))))
S5=Put(S4,5,tuple(AND64(Lo(Read(S4,1)),Lo(Read(S4,4))),
                 AND64(Hi(Read(S4,1)),Hi(Read(S4,4)))))
T1=Put(T,0,Read(S5,5))
S6=Put(S5,0,Read(T1,0))
```

Canon(b,L,H)=or(and(!b,and(eq(L,W0),eq(H,W0))),
                   and(b,and(eq(L,W1),eq(H,W0)))).
Same(p,q)=and(imp(p,q),imp(q,p)), NOT Boolean equality/extensionality.
Ret=Read(T1,0). Post(Q) is the balanced conjunction of thirteen ordered leaves:

1..5 Canon(A,Read(S1,1)), Canon(B,Read(S2,2)), Canon(Dd,Read(S3,3)),
     Canon(E,Read(S4,4)), Canon(P,Read(S5,5)), expanding both lanes.
6 Canon(P,Lo(Ret),Hi(Ret)).
7 eq(Lo(Ret),ite(P,W1,W0)).
8 eq(Hi(Ret),W0).
9 Same(P,!eq(Lo(Ret),W0)).
10 eq(Ret,Read(S5,5)).
11 eq(Read(S6,0),Ret).
12 all Nat q. (q!=0 AND ... AND q!=5) implies read(S6,q)=read(M,q).
13 all Nat q. q!=0 implies read(T1,q)=read(T,q).

Nat inequality is !eq, not an arithmetic comparison on Nat. Under the frame
binder Q=v1; direct M=v3,T=v2; coherent M=v4,T=v3. Frames concern complete pairs,
not just the low byte. Fresh decoded source slots and code store offsets bind
these keys; physical byte alias/grant relations are not assumed by this model.

Every result B has this exact mandatory-existence form:

```
and(some Cut Defs(Q),
    all Cut (imp(Defs(Q),Conclusion(Q))))
```

No defining equation is granted in H. The existential needs an acyclic
constructive witness; the universal part applies to EVERY satisfying Cut,
not a favorable chosen valuation. Defs split4+4; Post splits6+7, recursively
floor(length/2). No recursive expansion, hidden evaluator or new rule.

## Thirteen singleton roots and non-circular composition

In numeric file order:

```
0 native-lex.nat-nonnegative
1 native-lex.nat-totality
2 native-lex.nat-cover
3 native-lex.cover-open
4 native-lex.cover-gated
5..8 native-lex.region-0 .. native-lex.region-3
9 native-lex.assembly
10 native-lex.all-open
11 native-lex.represented
12 native-lex.word-nat-open
```

0: D=[], H=[], B=all Nat. le(Z0,toZ(v0)).
1: D=[], H=[], B=all Nat m. all Nat n. or(lt(toZ(m),toZ(n)),le(toZ(n),toZ(m))).
These are separate required kernel goals, not installed facts. Double Nat
induction plus lin/toZ successor normalization is the intended finite proof
route; there is no Word32 enumeration or unrestricted Bool split.

Define four regions on one Int X:
C0=lt(X,55296);
C1=and(le(55296,X),le(X,57343));
C2=and(lt(57343,X),le(X,1114111));
C3=lt(1114111,X).
Cover=or(or(C0,C1),or(C2,C3)).

2: D=[Nat], H=[], B=Cover(toZ(v0)); instantiate root1 at actual Nat thresholds,
   use closed toZ numeral equalities and explicit orE/lin/subst.
3: D=[Int], H=[], B=Cover(v0). ORIGINAL unrestricted coverage stays OPEN.
4: same D/H, B=imp(and(lt(X,L) OR L<=X,
                      and(X<=U OR U<X, X<=M OR M<X)),Cover(X)),
   L=55296,U=57343,M=1114111. These decisions are antecedents, NOT H facts.
5..8: Direct D/H; Conclusion=imp(Ci,Post). No region answer is seeded in H.
9: Direct D/H; Conclusion=imp(Cover,Post), composing the four region roots.
10: Direct D/H; Conclusion=Post. ORIGINAL all-input gate stays OPEN.
11: Coherent D/H; Conclusion=Post. Roots0/1/2, input numeric equalities and
    region/assembly cuts support all coherently represented inputs with NO
    comparison decision/region hypothesis. No desired input is selected.
12: D=[[Word32]], H=[], B=some Nat. eq(toZ(v0),uint(v1)). Word->Nat existence
    is separately and explicitly OPEN; root11 does not discharge it.

A proof of13 singleton files has not been supplied. All remain statements until
independent replay. Root11 does not follow from a favorable sample or from
assuming root10. No proof derivations are authored by this component.

## Physical and composition gates, never omitted

S0 is explicit mathematical input initialization, NOT a proved physical entry.
Actual local-bank entry representation including high-zero, caller argument
transport, R14/R13 grants/alignment/nonoverlap/initialized extents, paired-lane
loads/stores and REP MOVSQ interpretation remain OPEN. The return pair is at
the decoded staging/copy cut; restored caller R14, stack frame and indirect
continuation are separately OPEN. It is not a claim about a hardware return
register or a verified caller contract.

The six leading guards, bounds faults, body exhaustion, partial stores,
commit charge, hook-enable branch/call/skip and return tail are decoded, not
elided. Defs compose POSTWRITE banks across rows; establishing that each real
commit/hook preserves the corresponding next-load bank is an explicit OPEN
per-row bridge. No hook frame, successful completion, fuel sufficiency, ISA
correctness, actual allocation identity, source/native fault correspondence or
physical reachability is granted in H. Thus mathematical Post is NOT an
unconditional theorem of actual C0 execution. Byte agreement alone supplies no
ISA equivalence. Actual complete C0 provenance/build receipts remain external.

## Packaging, caps, controls and owner replay

Every goals-N.trc is exactly !1 [[id [D H B]]], one root, canonical without LF.
problem-N.trc is a bare ordered common input Artifact array ending in that
actual goals file under role goals LAST. Prefix bindings are computed once
from immutable real bytes. No problem/verdict/derivation is a problem input.
roles.trc is separately pinned with root/product/output/executing-binary bases,
not personal paths. It names planned output files, never their digests, so no
identity cycle. Original/product inputs remain in the supplied immutable
repository/product roots, not duplicated into each problem. The owner resolves
these explicit bases; there are no hidden expected files.

Thirty output files: cuts.trc, roles.trc, dependencies.trc, thirteen goals/problem
pairs, and sealing manifest.trc. The manifest binds actual output roles, not
path-shaped kernel IDs. Exact input bytes/received identities remain unchanged;
new records use minimal quoting/one spaces/byte-sorted keys/no final LF.
No generated products or large derived tables belong in Git.

Inherited caps: originals/linked/words/context4MiB; PE64MiB; map16MiB;
lengths/origins32MiB; retained product256MiB. Ordinary generated records4MiB;
existing parser/kernel depth/work caps unchanged. Cut definitions reduce
repeated terms but do not enlarge kernel proof grants. Exhaustion or an
unsupported original/body/profile refuses unresolved, never truncates or
relabels a partial proof. Bound process lifetime is required for intermediates.

Author has run NO builds/tests. Cases are designed to check all13 sequent
context counts/canonical syntax, exact full product attachment, deterministic
cut regeneration, and six native mutations: each SETcc polarity, OR/AND core
and RETURN tail. Mutations occur only in owned in-memory image copies and must
fail with invalid-input, not resource/internal errors. These controls are NOT
ISA execution, a runtime interpreter or a substitute for kernel proofs.

Owner: build/check both entries with separate updated input pins; run cases
against complete selected product; generate/compare all exact artifacts; have
P125 independently type/prove every applicable root and replay each exact
problem. Audit original sites119..123/site9, reversed LE operands and SETAE,
all low/high pairs, both return stores, frame domains, binder lifting and
mandatory cut existence. Exercise source/map/CODE/PE/literal/displacement/high
lane/condition/commit/hook/return/dependency/role/order mutations and closed
output refusal. Keep unrestricted coverage, direct all-input and Word->Nat
existence OPEN unless actually proved; all physical/composition gates remain
separate even after coherent mathematical replay. No release authority.
