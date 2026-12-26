# NativeBytes.xbytes control/memory obligations v1

## Subject, authority and acceptance boundary

Subject: `progress/provisional/self-host/compiler-01/work/bytes.trame`,
`NativeBytes.xbytes`, with unchanged subject-byte origin
`6080ea2d874b780df47a1633ca994de011b37029`. That historical revision is not
the current whole-checkout identity or proof provenance. The actual current
`compiler.trc`, SHA256
`9cc4c62a0b46d5117d639b7fbed75329addbb27064a29fe1e9f092584335cefc`,
selects this exact subject once. Only this folder is mutable for this component.
The earlier `proofs/compiler/obligations/` is read-only here. Its independent
source-reader/term/canonical adapters are reused unchanged; no producer
evaluator, compiler output, proof body or expected verdict is used.

The ordered 37 dependency rows bind the actual selected host/kernel metadata and
transport bytes. Their reviewed identity rebind changes no subject, shape,
constant, goal, context, role or scope. It creates a new problem identity, not
permission to reuse an old problem reference or infer proof-author provenance.
Changed protected transport and executable/source/bootstrap correspondence still
require independent owner admission; byte binding alone does not establish them.

The two sources of truth are the actual typed function and the independently
published UM-S operation/memory rules (`design/spec/03-systems.md`, the
static format in chapter 13, and the compact-format successor). The opaque
identifier `xbytes_contract` is checked as an identity, not assumed as a
semantic axiom. This document states the deliberately conditional public
contract for this slice; it does not invent an authenticated whole-compiler
objective or a semantic definition for other declarations.

There are **36 kernel-ready local obligations** and a mandatory generated
scope record. Exact regeneration of goals, problem AND scope, followed by
independent kernel replay, is necessary. It is not sufficient for full
function certification: the unresolved semantic gates below remain open.
No proof derivations, search, checker changes or release route are supplied.

## Precise source accounting

`shape.trc` is an installed scope grammar, not a supplied claim. Its digest
is compiled into the independent decoder. It accounts for every type,
binding, operation, ordered operand, five block signatures, transferred
argument and return at sites `s0..s17`. Six quoted literal leaves are
captured from the ACTUAL source, not copied from the shape: entry zero,
mask, decrement, loop zero, pointer advance, shift count. Values must be
canonical nonnegative u64-sized decimal strings in this narrow slice;
this also fits the actual u128 and positive i128 literal sites. The u8
shift literal additionally must fit u8. Negative/large alternate literals
and any other changed syntax are unsupported. Literal meaning/range goals
then test the captured values against the independent byte/control rules.

The whole source must parse completely with the independent compact reader,
with no duplicate decoded record keys, duplicate declaration names, missing
target or suffix. The module/entry and root fields are exact. All target
syntax matches the installed shape; no extra cold instruction, call, store,
block, exit, implicit conversion or reordered operation can be omitted.
Source byte span and all 18 site offsets are retained in scope. Non-target
declarations/imports are frozen by the whole-file identity, not executed or
proved. xbytes calls none of them. Every normal emitted claim is bound to
the exact frozen source and exact public specification bytes, as well as
the compiler-list selection.

The source ordering matters:

1. `s0` computes checked u64 `end = pos+n` BEFORE computing capacity or
   zero-length tests. If the add precondition fails there is no certified
   return, not a capacity-error return or a wrapping result.
2. `s1..s4` test `end <= cap && 0 < n`. False goes directly to `done(end)`.
   No pointer adjustment, byte cast, load or store lies on that path.
3. True constructs `off(q, cast.i128(pos))`; the first store is there.
4. Each byte block stores once, then computes `remaining = n-1`. Only when
   remaining is positive does advance offset by one and shift by eight,
   passing the advanced pointer, shifted payload, remaining and original
   end to the next byte block.
5. The final store is at relative offset `pos+n-1`; there is NO final
   one-past pointer advance or final shift. `done` returns original end.

## Explicit premises and unresolved semantics

Type translation: each source u64 input is represented by an arbitrary Int
in `[0,M]`, `M=18446744073709551615`. This representation covers every u64
value; ranges are type facts, not sampling. Pointer identity is one stable
allocation, with incoming offset `qoff`, length `length`, and allocation
target base address `base`. They are not assumed to be zero.

Caller obligations, NOT discharged by the 36 roots:

- `pos+n <= M` before entry, for EVERY normal return, including capacity
  failure and zero length. Testing capacity later cannot justify s0.
- On write paths only: allocation identity is live throughout, offsets are
  ordinary bytes, `0 <= qoff <= length <= M`, `qoff+cap <= length`,
  `0 <= base` and `base+length <= M`. The address condition is an explicit
  sufficient nonwrapping target-binding premise, not a claim for a wider
  target address model. Pointer construction/advance needs liveness too.
- Full exclusive write shares for the complete actual interval, retained
  through the call, with conflicting accesses ordered, no atomic overlap,
  and normal representation/lifetime obligations. The Bool grant map is a
  trusted projection of share-one facts; it does not prove the UM-S global
  permission ledger or fabricate grants. Rights are not consumed/transferred
  by this function. Non-writing paths require no write grant or live-buffer
  dereference premise. No input data-byte initialization is required.

Unresolved source semantic gates, NOT caller input restrictions:

- `mask-to-u8-safety`: for arbitrary actual u128 payload at every visited
  byte block, s8's `and(bits,255)` must be representable by s9's u8 cast.
  Until discharged, a completed store/normal-return/termination theorem is
  conditional on that cast being valid. A generic Word8 payload variable in
  the store goals denotes its result only after this gate; it is no proof
  that an arbitrary bitwise AND result fits u8.
- `mask-shift-payload-correspondence`: prove the actual s8/s15 semantics
  produce successive low bytes of the ORIGINAL arbitrary u128 bits, including
  zero tail bytes after 16 shifts for longer writes. In mathematical prose,
  byte i is floor(bits/256^i) modulo 256. The kernel has no direct bitwise,
  quotient, remainder or exponent expression for this statement. A future
  checked lowering needs its existence/uniqueness and correspondence proofs.
  No unknown operator or invented axiom is emitted here. The closed literal
  checks and `shift < 128` prove only constants/count safety, NOT content.

There is **no n<=16 premise**. n may be any u64 satisfying the explicit
caller/add/memory conditions. A 17-byte control witness is mandatory.
Byte contents, first/last BYTE VALUES, and zero-filled long tails remain
unresolved; first/last POSITIONS and generic typed-store effects are covered.

The audited source-to-Int/pointer model, ordinary store-to-functional-map
model, and composition of the local entry/step/exit/rank/effect obligations
along the exactly checked control graph are trusted generator translations.
In that model a false integer comparison `not(a < b)` is represented by
`b <= a`, and `not(a <= b)` by `b < a`; these have exactly the same truth
values for mathematical Int. Thus the last-edge premise `R1 <= 0` is the
actual false `0 < R1` edge, not an additional caller restriction. This is
explicit semantic normalization, not an installed arithmetic inference or
an assumed proof of arbitrary kernel order trichotomy. Ghost index counts
stores already completed; the source itself has no extra counter.
The derivation checker checks roots, not this translation. Source identities
do not prove executable correspondence. The admitted generator/kernel
executables, their independently admitted build routes, host runtime/hash,
OS/loader and these translations remain explicit trust boundaries. Closing
all roots cannot silently remove pending gates from the scope record.

## Exact term and context conventions

All generated files use canonical compact bytes: shortest legal quoting,
one-space separators, byte-sorted map keys, no trailing LF. Received/source
identities are never normalized. Goal items are `[id [D H B]]` under `!1 `.
`[v 0]` is the newest variable. No free names or implicit premises occur.
The following notation is a macro description, not new kernel operators:

```text
Z(k) = [z 'k']                     (canonical exact decimal string)
L(a,b) = [le a b]     T(a,b) = [lt a b]
A(a,b) = [add a b]    S(a,b) = [sub a b]    K(a,b) = [mul a b]
J(a,b) = [and a b]    O(a,b) = [or a b]
N(p) = [imp p -]      DN(p) = N(N(p))
Q(a,b) = J(L(a,b), L(b,a))          (exact Int equality by ordered bounds)
Read(m,x) = [read m x]             Put(m,x,v) = [put m x v]
```

The captured source constants, in marker order, are `z0, mask, dec, z1,
adv, shift`. Original values are `0,255,1,0,1,8`, but all emitted occurrences
come from the captured values. Abbreviate Z(0),Z(1),Z(128),Z(255) and Z(M)
by `0,1,128,255,M` below; these are Int terms, never unsigned record numbers.

```text
P=pos; Nn=n; C=cap; i=index
E=A(P,Nn); F=L(E,C); Some=T(Z(z0),Nn); W=J(F,Some)
R=S(Nn,i); R1=S(R,Z(dec)); More=T(Z(z1),R1)
I1=A(i,Z(adv)); U=A(P,i); U1=A(U,Z(adv))
S0=A(qoff,P); X=A(S0,i); X1=A(X,Z(adv)); End=A(S0,Nn)
```

Context families, oldest to newest; all entries are Int except noted:

| Family | Ordered names |
|---|---|
| A | `pos n cap` |
| B | `pos n cap index` |
| C | `pos n cap qoff length base index` |
| D | `pos n cap point` |
| E | `pos n cap index other` |
| F | `pos n cap qoff index init grant memory byte point` |
| closed | empty |

In F, init/grant are `[Map Int Bool]`, memory is `[Map Int [Word 8]]`,
byte is `[Word 8]`. A missing index in internal unused term slots means
literal zero, NOT a new hypothesis or variable; no emitted goal uses an
unbound name. Actual D lists contain sorts only.

Hypothesis order is fixed:

- `H0`: `L(0,P), L(P,M), L(0,Nn), L(Nn,M), L(0,C), L(C,M), L(E,M)`.
- `HW`: H0 followed by W.
- `HL`: HW followed by `L(0,i), T(i,Nn)`.
- `HM0`: HW followed by `L(0,qoff), L(0,length), L(length,M),
  L(qoff,length), L(A(qoff,C),length), L(0,base), L(A(base,length),M)`.
- `HML`: HL followed by the same seven allocation/address hypotheses.
- Additional hypotheses in the table are appended in displayed order.

## Exact 36-root order and formulas

| # | ID suffix after `xbytes-` | D | H | B |
|---:|---|---|---|---|
| 0 | literal-zero | closed | [] | J([eq Z(z0) 0],[eq Z(z1) 0]) |
| 1 | literal-step | closed | [] | J([eq Z(dec) 1],[eq Z(adv) 1]) |
| 2 | literal-payload | closed | [] | J([eq Z(mask) 255],[eq Z(shift) 8]) |
| 3 | shift-bound | closed | [] | T(Z(shift),128) |
| 4 | eager-witness | closed | [] | J(T(M,A(M,1)), N(J(L(A(M,1),0),T(Z(z0),1)))) |
| 5 | zero-control | A | H0,L(Nn,0) | J(N(W),Q(E,P)) |
| 6 | capacity-control | A | H0,T(C,E) | N(W) |
| 7 | write-control | A | HW | J(T(0,Nn),L(E,C)) |
| 8 | control-coverage | A | H0 | DN(O(W,O(J(F,N(Some)),N(F)))) |
| 9 | cast-pos | A | HW | J(L(0,P),L(P,Z(170141183460469231731687303715884105727))) |
| 10 | offset-initial | C | HM0 | J(J(L(0,S0),T(S0,length)),J(L(0,A(base,S0)),T(A(base,S0),M))) |
| 11 | loop-initial | B | HW,L(0,i),L(i,0) | J(Q(R,Nn),T(0,R)) |
| 12 | loop-bounds | B | HL | J(J(L(0,U),T(U,E)),J(J(L(1,R),L(R,Nn)),J(L(U,M),L(R,M)))) |
| 13 | store-bounds | C | HML | J(J(L(0,X),L(A(X,1),length)),J(L(0,A(base,X)),L(A(A(base,X),1),M))) |
| 14 | sub-bound | B | HL | J(L(0,R1),L(R1,M)) |
| 15 | advance-control | B | HL,More | T(I1,Nn) |
| 16 | advance-invariants | B | HL,More | J(J(Q(R1,S(Nn,I1)),Q(U1,A(P,I1))),L(1,S(Nn,I1))) |
| 17 | advance-pointer | C | HML,More | J(T(X1,length),L(Z(adv),Z(170141183460469231731687303715884105727))) |
| 18 | last-control | B | HL,L(R1,0) | J(Q(R,1),Q(A(U,1),E)) |
| 19 | first-byte | C | HM0 | Q(A(S0,0),S0) |
| 20 | last-byte | A | HW | J(J(L(0,S(E,Z(dec))),T(S(E,Z(dec)),E)),Q(A(S(E,Z(dec)),1),E)) |
| 21 | interval-complete | D | HW,L(P,point),T(point,E) | J(J(L(0,S(point,P)),T(S(point,P),Nn)),Q(A(P,S(point,P)),point)) |
| 22 | interval-unique | E | HL,L(0,other),T(other,Nn),L(U,A(P,other)),L(A(P,other),U) | Q(i,other) |
| 23 | rank | B | HL,More | J(L(0,R1),T(R1,R)) |
| 24 | ticks | A | HW | J(Q(Ticks,A(K(9,Nn),6)),T(0,Ticks)) |
| 25 | initialized-hit | F | HL | [eq Read(Put(init,X,+),X) +] |
| 26 | initialized-frame | F | HL,N([eq X point]) | [eq Read(Put(init,X,+),point) Read(init,point)] |
| 27 | memory-hit | F | HL | [eq Read(Put(memory,X,byte),X) byte] |
| 28 | memory-frame | F | HL,N([eq X point]) | [eq Read(Put(memory,X,byte),point) Read(memory,point)] |
| 29 | grant-point | F | HL,Grant | Read(grant,X) |
| 30 | first-store | F | HW | J([eq Read(Put(init,S0,+),S0) +],[eq Read(Put(memory,S0,byte),S0) byte]) |
| 31 | last-store | F | HW | J([eq Read(Put(init,Last,+),Last) +],[eq Read(Put(memory,Last,byte),Last) byte]) |
| 32 | zero-witness | closed | [] | J(L(A(0,0),M),J(N(J(L(A(0,0),0),T(Z(z0),0))),[eq 0 0])) |
| 33 | capacity-witness | closed | [] | J(L(A(0,2),M),J(N(J(L(A(0,2),1),T(Z(z0),2))),T(1,A(0,2)))) |
| 34 | write-witness | closed | [] | J(L(A(0,1),M),J(L(A(0,1),1),T(Z(z0),1))) |
| 35 | long-witness | closed | [] | J(L(A(0,17),M),J(J(L(A(0,17),17),T(Z(z0),17)),T(16,17))) |

`Last=A(S0,S(Nn,Z(dec)))`. `Grant` is precisely
`[all Int [imp J(L(S0,x),T(x,End)) Read(grant,x)]]`, with x the newest
bound variable and every outer variable lifted by one.

Block tick counts (including each terminator) come from actual parsed
instruction lists, in order entry/start/byte/advance/done. Original counts
are 5,3,6,3,1. Exact grouping is
`Ticks=A(A(A(tEntry,tStart),K(tByte,Nn)),A(K(tAdvance,S(Nn,1)),tDone))`.
Thus positive writes take 9*n+6 source ticks; the non-write path takes 6.
Ticks are mathematical Int, not a wrapping u64 clock.

Coverage alone is double-negated because the installed kernel lacks
positive arbitrary Boolean case splitting. DN has exactly the same truth
value under its two-valued Boolean semantics; no double-negation elimination
rule or Word64 enumeration is installed or claimed. Affine Q equalities
are deliberately ordered pairs suitable for installed `lin`, not an invented
arithmetic equality rule. Map effects use installed `lookup`; witnesses
are closed non-vacuity/control statements, not sampled functional proofs.
No first/last value correspondence is smuggled into their typed byte.

## Outputs and binding

CLI (run from original repository root):

```text
xbytes-obligations emit GOALS_NEW PROBLEM_NEW SCOPE_NEW
xbytes-obligations compare GOALS_FILE PROBLEM_FILE SCOPE_FILE
xbytes-obligations controls
```

There are no alternate input paths, supplied fingerprints, claims, goals,
templates or proof-body arguments. The fixed dependency pin file itself
has an installed expected digest. Every dependency is read/hash-checked.
The source-list row must match actual subject bytes. The separately pinned
shape cannot be edited alongside a changed source to evade the scope check.

`problem` is an ordered array of exact Artifact references with fields
`bytes name sha256`. Artifact.name is a unique short lowercase ASCII
alphanumeric/hyphen ROLE, never a path. All role-to-relative-source-path
associations are separately retained in scope's ordered `role-paths` list.
Input paths are not identity credentials. Problem order:

1. All 37 external rows of pins.trc in their literal order.
2. generator-manifest, generator-shape, generator-source, generator-goals,
   generator-binding, generator-controls, generator-main, generator-contract,
   generator-readme, in that exact order.
3. dependency-pins (the exact pin file).
4. scope (the exact generated conditional scope record).
5. goals (the exact generated ordered 36-root list), ALWAYS last.

There are 49 members. No problem self-reference, derivation, verdict,
claimed success or circular container is included. Generated scope records
the target byte range, every site, all six captured values, tick counts,
caller/translation premises, both unresolved semantic gates and exclusions.
It does not claim pending obligations are proved. The scope status remains
conditional even after a successful compare or kernel replay.

`compare` independently regenerates all three files and compares every byte,
not their supplied hashes. Reordering/removing roots, removing the long case,
relabeling pending gates, or jointly changing goals and their correctly
rehashed problem cannot pass. All source/shape/semantic dependencies must
remain exact. Changing the trusted generator itself is a new reviewed
implementation, not a caller option: externally freeze its source packet
and executable admission provenance. Runtime own-source identities retain
revision identity but cannot authenticate their compiled correspondence.

Everything remains development-only. Limits are inherited 4 MiB per file
and output, compact depth 128, host heap and proof work/integer bounds.
Unsupported/resource cases are refusals or unresolved, never proofs of
impossibility. No weaker source profile or content claim follows.
