# P130: chronological decimal scanner reachability cuts

Author sources only, not built, tested or replayed by this author. No derivations,
new trusted rules, expected verdicts or release authority. Only this directory
changes. P105 is consulted through its public README only; its implementation and
proof candidates are not dependencies. Existing P14/P68/P87/P105 claims are neither
replaced nor re-credited. All generated roots, including the direct/open ones, are
mandatory; package status remains open irrespective of partial replay.

## Commands and binding

The owner copies the selected closure and this quoted local tools.trc to isolated
scratch, installing that copy as scratch bootstrap/host/tools.trc. The original
host manifest is unchanged. Use independently reviewed program-specific packet
SHA256 pins, not executable hashes or the compiler-manifest hash:

```text
START build decimal_reach NEW_TOOL
START check decimal_reach NEW_TOOL INPUT_PIN_TOOL
START build decimal_reach_cases NEW_CASES
START check decimal_reach_cases NEW_CASES INPUT_PIN_CASES
START pack decimal_reach_library NEW_PACKET INPUT_PIN_LIBRARY
NEW_TOOL dependencies NEW_DEPENDENCIES.trc
NEW_TOOL emit compiler.trc CODE NEW_DEPENDENCIES.trc NEW_DIRECTORY
NEW_TOOL check compiler.trc CODE NEW_DEPENDENCIES.trc DIRECTORY
NEW_CASES compiler.trc CODE NEW_DEPENDENCIES.trc
```

Commands/checks select profile0; the entry-free library selects profile2 with its
own pin. It is not an executable build/check subject. All runtime commands run
from the original source root. CODE is separately supplied complete raw TCODE01,
not a fragment or reconstruction-only substitute. Every byte must match independent
recovery reconstruction. P51 cg_decode separately consumes every function/block,
all instructions, operands, literal words, qualifiers, destinations, ordered edges,
simultaneous payloads, returns and exact EOF, including cold code. Recovery
r_read_frozen/r_source_decode authenticates and types all original manifest parts.
The exact compiler.trc SHA256 is
1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff.

The selected original part0 byte_at (function0) and decimal16 (function3) canonical
typed declarations are checked in full, including names. A source alteration
refuses, even an equivalent rename. Selected target operations are separately
read, not inferred from a proposed site list. Every selected instruction/edge has
original part/span, word/destination, typed local/literal and polarity metadata.
All other functions remain unproved. Bind original source bytes/part lengths,
manifest, actual CODE, generator image, exact ordered dependency bytes, inventory,
scope and role/path table. Every consumed file is actually read and SHA256/length
bound; no caller hash blesses it. Compact generated files have no final LF/BOM.

## Public terms and model

Notation here expands into chapter12 terms; no named definitions enter the kernel.
D lists oldest to newest; slot j in a D of size d is [v (d-1-j)]. Under t binders
add t to each free depth. And(p0,...,pn) is right-associated with no trailing +;
And()=+, And(p)=p. Not(p)=[imp p -]. U(w)=[uint w]. Eq is kernel eq, never inferred
from paired le by antisymmetry. R_w is the CLOSED formula:

```text
all e:Int, (0<=e and e<=2^w-1) implies Eq(U(wrap(w,e)),e)
```

This explicit numeric interpretation is a representation input, not a proved
physical wrap law, comparison decision, bound on a result, or safety premise.
R16/R32/R64 remain unproved interpretation gates. Source/target instantiate the
same following construction from their OWN decoded operand/opcode/qualifier/edge
records. All actual literal words and actual range endpoints remain in the terms.

With x:Word32,i/n:Word64,seen:Bool,b:Word8,a:Bool:

```text
C       = U(i)<U(n)                         -- actual byte_at start comparison
byte    = wrap16(U(b))                      -- actual byte_at extension
ch      = ite(C,byte,actualEOF)
d       = wrap16(U(ch)-48)
valid   = U(d)<10
leading = (x=word32(0)) and seen
t       = wrap32(U(x)*10)
k       = wrap32(U(d))
v       = wrap32(U(t)+U(k))
large   = 65535<U(v)
bad     = leading or large
j       = wrap64(U(i)+1)
```

Model construction resolves every earlier local and both branch payloads; the
constants above are explanatory values of the frozen selected literal operands,
not replacement inputs. Actual byte_at cast.i128 and cast.u16 predicates W/E and
append checked multiply/cast/add/cursor predicates dt/dk/dv/dj are retained.
A_w(e) is actual typed checked-range predicate, as in P51 (minimum and maximum
from the exact integer type; maximum is interpreted actual maximal word literal).
Define Cut=And(W,E,dt,dk,dv,dj,U(j)<=U(n),appendFirstFault=0). appendFirstFault is
the ordered ite of dt,dk,dv,dj using the actual selected source word offsets as
stage identifiers, not native fault codes. Bad does NOT guard the eager j check.
Small(x)=0<=U(x)<=65535; Domain(i)=0<=U(i)<=2^64-1.

The memory-stage flag a is unconstrained. Byte call normal is
Call=ite(C,And(W,a,E),+). a represents the unresolved OFF/LOAD memory contract;
it does not grant permission, assume pointer validity, or supply a scalar range.
Raw ch is counterfactual when Call is false; all classifier/append/finish events
are masked by Call. Both call outcomes are retained. The call-fault root uses
this CALL boundary identity, not an asserted physical callee first-fault code.
Actual memory/read provenance and P68/P87 bridges stay OPEN.

## Exact root schemas and mandatory single-root order

Each goals-N.trc is !1 [[ID [D H B]]]. Each problem-N.trc has the same full subject
set and exact final role goals. All27 pairs are mandatory, ordered below; IDs
begin decimal-reach. followed by the suffix shown. No proof input or count-based
source-site acceptance. The definitive exact trees are regenerated from inputs.

0 nat-nonnegative: D=[], H=[], B=all q:Nat, 0<=toZ(q).
1 nat-totality: D=[], H=[], B=all m:Nat,all n:Nat,
  (toZ(m)<toZ(n) or toZ(n)<=toZ(m)). Nested Nat induction, not a Boolean axiom.
2 int-complement-open: D=[Int],H=[], B=Not(limit<z) implies z<=limit,
  with the actual selected limit literal. Explicit original plain-Int OPEN gate.
3 word32-nat-open and4 word64-nat-open: D=[],H=[],
  B=all w:Word(width),some q:Nat,Eq(toZ(q),U(w)). Independent OPEN existence gates;
  they do not establish coherent representation-map existence or physical ABI.

5 digit-byte-source,6 digit-eof-source,7 digit-byte-target,8 digit-eof-target:
  byte D=[],H=[], B=all b:Word8, valid(byte) implies
  And(0<=U(d),U(d)<=9,Eq(U(k),U(d))). This includes the actual append cast operand.
  EOF D=[],H=[],B=Not(valid(actualEOF)). These connected helper facts are not
  re-credit for the old standalone P14 classifier.

9 digit-inside-source,10 digit-inside-target:
  D=[Word64 Word64 Nat Nat] = i,n,ni,nn.
  H=[Eq(toZ(ni),U(i)),Eq(toZ(nn),U(n))].
  B=all b:Word8,valid(ch) implies C.
  No inside guard, comparison result or byte-read success is supplied in H.

11 append-source,12 append-target:
  D=[Word32 Word64 Word64 Bool Nat Nat] = x,i,n,seen,ni,nn.
  H=[R32,R64,Small(x),Domain(i),Domain(n),
     Eq(toZ(ni),U(i)),Eq(toZ(nn),U(n))].
  B=all b:Word8,valid(ch) implies Cut. The Small premise is the local induction
  premise, not a premise of the initialized finite-prefix invariant.

13 backedge-source,14 backedge-target:
  D=[Word32 Word64 Word64 Bool Word8 Nat Nat Nat] = x,i,n,seen,b,ni,nn,nv.
  H=[R32,R64,Small(x),Domain(i),Domain(n),
     Eq(toZ(ni),U(i)),Eq(toZ(nn),U(n)),Eq(toZ(nv),U(v))].
  B=(valid(ch) and Not(bad)) implies And(Small(v),Domain(j),Cut).
  nv is only an unsigned numeric witness of the actual raw sum word; it is not
  a bound, comparison decision or successful-classification hypothesis.

15 finish-source,16 finish-target:
  D=[Word32 Bool Word64] = x,seen,i; H=[R16,Small(x)].
  B=And(actual finish cast defined,Eq(U(actual returned value),U(x))). Actual
  RETURN seen/cursor/result linkage is validated and retained in inventory.

17 prefix-direct-source,18 prefix-direct-target,19 prefix-coherent-source,
20 prefix-coherent-target use the following exact chronological schema.

Direct D slots0..8:
```text
Nat Nat Word64 Word64 Map(Nat,Word32) Map(Nat,Word64)
Map(Nat,Bool) Map(Nat,Word8) Map(Nat,Bool)
```
Names N,p,i0,n,X,I,S,B,A: N is finite scan-backedge prefix length; p is an opaque
pointer transport token, NOT a pointer permission/representation. n/p are retained
by exact decoded payloads. At k define x=X[k],i=I[k],seen=S[k],b=B[k],a=A[k] and
build the complete model above. Edge(k) is:

```text
And(Call(k),valid(k),Not(bad(k)),
    Eq(X[succ(k)],actual backedge accumulator payload),
    Eq(I[succ(k)],actual backedge cursor payload),
    Eq(S[succ(k)],actual backedge seen payload))
```

NO append scalar-definedness predicates are inserted into Edge. Faulting checked
append inputs cannot be silently removed from this optimistic edge relation.
Actual byte call completion is explicit; it does not license a memory access.

Direct H, in order:
```text
R16,R32,R64,Domain(i0),Domain(n),
Eq(X[0],actual start accumulator literal),Eq(I[0],i0),
Eq(S[0],actual start seen literal),
all k:Nat, toZ(k)<toZ(N) implies Edge(k)
```

Both direct/coherent B are EXACTLY:
```text
all k:Nat, toZ(k)<=toZ(N) implies
 And(Small(X[k]),Domain(I[k]),
     (valid(k) implies Cut(k)),actual finish cast defined at X[k])
```
Direct roots are explicitly OPEN: neither the plain-Int complement nor symbolic
Word order exhaustiveness nor numeric interpretation is silently added.

Coherent D appends slots9..11: Nat,Map(Nat,Nat),Map(Nat,Nat), named nn,NI,NV.
Its first9 H entries are exactly direct H lifted into the larger context; append:
```text
Eq(toZ(nn),U(n)),
all k:Nat,toZ(k)<=toZ(N) implies Eq(toZ(NI[k]),U(I[k])),
all k:Nat,toZ(k)<toZ(N) implies Eq(toZ(NV[k]),U(actual raw v(k)))
```
There is NO per-prefix Small assumption, no assumed branch decision, and no plain
Int complement premise. Nat totality at NI[k]/nn derives inside-or-EOF. At the
actual raw sum witness NV[k] and Nat65535 it derives the backedge bound. Initial
x=0,seen=false and all simultaneous actual edge payloads drive Nat induction.
Represented values are otherwise arbitrary. Word-to-Nat/map existence and physical
readback interpretation remain separate OPEN admission gates, not full-original
proof evidence. The coherent theorem is an additional theorem, never a substitute
for either original direct root.

21 call-fault-source,22 call-fault-target:
  D=[Word32 Word64 Word64 Bool Word8 Bool] = x,i,n,seen,b,a;H=[].
  B=Not(Call) implies And(Not(classifierActive),Not(appendActive),
  Not(finishActive),Not(errorReturnActive),Not(backedgeActive),
  Eq(firstFault,actual caller CALL word offset)). Actual first-fault/callback
  interpretation inside byte_at remains OPEN; later events may not occur early.

23 witness-digit,24 witness-large,25 witness-leading,26 witness-read-fault:
  D=[],H=[]; instantiate actual start and actual chronological models on both
  sides. Digit input is one '1' then EOF; large is decimal(limit+1), generated
  from the selected threshold; leading is '0','1'; failed read is inside with
  a=false. Require the actual successive backedges/intentional return/fault flags
  and every attempted eager scalar check. These witness roots are supplementary,
  not example-only general claims or physical coverage evidence.

## Package, controls and residual gates

Common problem roles in order: originals,partition,compiler-manifest,dependencies,
generator,code,sites,shapes,roles; final role goals. Artifact names are lowercase
role IDs, never paths; distinct safe ids <=96 bytes. roles.trc pins all63 role/path
rows before problem hashes. manifest.trc pins all63 members, status open; including
itself there are64 files. Every goals-N/problem-N pair remains present for partial
replay. No derivations or generated class-specific output belongs in Git.

Controls enforce deterministic closed artifacts, mandatory root/order/signatures,
full subject/final-goals binding, role/manifest closure, capture-avoiding exact
original-H/B lifting into the coherent context, every selected CODE word
mutation refusal, typed source changes refusal or changed conclusions, exact
chronology and counterfactual eager/fault distinctions. They do not execute here.
Owner runs builds, controls, kernel typing/replay and resource measurements.

Always OPEN: original direct prefix roots and plain-Int complement; physical
Word/Int/Nat/readback and coherent-map admission; actual pointer/allocation/grants,
byte read/EOF invocation and data provenance; ABI/bit normalization; source-target
operational/history/coverage bridges; canonical parse/termination/full compiler.
R_w and numeric witnesses do not assume any of those results. No trusted rule,
source scope, checker cap or previous obligation is changed.

Capacity: original source/CODE/dependency input4 MiB each, tool32 MiB, individual
term1 MiB, goal16 MiB,64 artifacts. Finite invocations only; shared recovery graph
allocations are not all reclaimed. Overflow, unsupported structure, stale inputs,
malformation and capacity exhaustion refuse without skipping a site or root.
