# Source-bound core memory obligations (P21)

Development library and isolated command, ordinary `!s2` Trame. No proofs,
producer implementation, interpreter, caller census, encoding implementation,
checker changes or release verdict. All goals and all semantic bridges start
**open**. Exact function matching is structural evidence, not source proof.

## Snapshot authority

P21's original `6080ea2d874b780df47a1633ca994de011b37029` snapshot is historical.
The generator has no fixed compiler-manifest SHA256 or full-compiler census.
It checks the two selected modules against the manifest supplied by the current
source root and retains the actual manifest and listed dependency bytes.

The P253 static byte audit found current `compiler.trc` is 33242 bytes, SHA256
`d2ee4b6c172ed333afaa41e7fc5d9e0fd550749c73cbf964fdca4fcc646ce487`.
All 250 listed positive-length parts match their listed SHA256 digests and
total 3,335,868 bytes. The two selected modules still match the identities in
the historical P193 table below. This is a byte-identity audit only, not a
new structural match, typed census, control run, build, proof or semantic result.
No fixed pin or other memory code is changed; regenerate bindings against the
current compiler and dependency bytes before independent owner validation.

The P238 byte audit used manifest SHA256
`88d0bf88f7d8abefd6af469ab0a6b22aeb84bb7d7d8e13be493b437dd1381f18`
and 3,290,127 source bytes; that identity and any results remain historical.

The P220 byte audit used manifest SHA256
`7bd298c8aa8db62cbf556b53e48826bdd7ae3f4b8ff0d9bbe5241383db84adf7`
and 3,221,299 source bytes; that identity and any results remain historical.

The P193 static integration audit observed these historical inputs:

| Input | Bytes | SHA256 |
|---|---:|---|
| `compiler.trc` | 33242 | `9cc4c62a0b46d5117d639b7fbed75329addbb27064a29fe1e9f092584335cefc` |
| `stdlib/hash/hash_map.trame` | 5922 | `6264f41da1b6a5ec634f524ab5cc2defa0fc0b581265866238fa04d59d4d4ea5` |
| `progress/provisional/self-host/compiler-01/work/paths.trame` | 36613 | `d32c19b4b6b3ea6155e0a7671f8173c451259e1f941f6bbf68804a198e792844` |

At P193 the manifest had 250 module rows; that count was not a checked census.
Both selected rows matched the actual module hashes. Static inspection then
found the four selected declarations consistent with the maintained structural
patterns; no controls, generator, build, kernel proof or installed executable
was run. That historical inspection does not validate current inputs. No claim
that the current manifest or all current sources equal a historical
snapshot follows. All memory preconditions and semantic/open gates below remain.

Regenerate and independently validate a package for each intended input snapshot;
do not reuse historical problem bindings or proof results merely because a
selected declaration still matches. The README itself is a bound input, so this
metadata clarification also changes the problem binding. Source snapshots bind
neither a running executable's bytes nor its provenance automatically; the owner
must separately retain/admit the exact tool and its program/manifest input pin.

## Build and use

The owner builds and validates; this author has run no build or test. In an
isolated build source closure select the sources in the local `tools.trc` and
copy that manifest to the scratch `bootstrap/host/tools.trc`. Do not replace
the original host manifest. With the independently bound startup builder
reading that scratch closure:

```text
start build memory_obligations PRIVATE/memory_obligations.exe
start check memory_obligations PRIVATE/memory_obligations.exe <MemoryInputPin>
```

`<MemoryInputPin>` is the independently established input pin for this exact
`memory_obligations` program and selected local manifest, not another program's
pin or the executable digest. Every relative source path in the host manifest
is single-quoted as required by the host reader. Group and program identifiers
use letters/underscores; Artifact role identifiers are a separate grammar.

Run the admitted tool **from the intended source root supplying the actual
manifest and selected modules** (the owner-selected integration root for a
current package, not the historical snapshot by default):

```text
PRIVATE/memory_obligations.exe controls
PRIVATE/memory_obligations.exe emit NEW_OUTDIR
```

`NEW_OUTDIR` must not exist. No command refreshes any source binding. Exit zero
means the selected development operation completed, never that a proof passed.
Caught invalid inputs have the existing independent recovery diagnostic; bad
CLI usage returns 2, resource/model limits remain unresolved. Preserve partial
outputs after an I/O failure for diagnosis, and use another fresh destination.
Keep startup identity, toolchain/build receipt, frozen input identity, command,
settings, start/end, stage timings, exit and diagnostics in owner evidence.
The host/OS and actual executable provenance remain explicit trust inputs.

For integration, regenerate twice into distinct fresh directories and compare
all exact records and snapshots. Independently validate kernel sorts, contexts,
IDs and intended sequents. Replay against the retained original bytes; verify
every Artifact reference, including final `goals`. Do not supply a derivation or
positive source verdict merely because controls or regeneration completed.

## Inputs and selection

Reads `compiler.trc`, `stdlib/hash/hash_map.trame` and
`progress/provisional/self-host/compiler-01/work/paths.trame`. Reads no other
compiler producer implementation. The reusable manifest reader checks the
format, row shape, safe unique paths, digest spelling and exact actual digests
of both selected modules. Other manifest members are inert rows, not checked
sources or a compiler-site census. No expected verdict is consumed.

The existing independent recovery compact parser and canonical writer are
reused. The selector checks module envelope/name/entry and locates exactly one
definition for each selected name. The *entire* selected definition must match
an independently written typed structural pattern: exact signature, contract
identifier, entry/block parameters, all sites, result types, op qualifiers,
operand order, call target and input tuple, return tuple and absence of extra
blocks/instructions. There is no opcode-only or arithmetic-fragment success.
Legal alternate whitespace or string escapes can match; exact original source
bytes are nevertheless bound and retained. These routines do not type-check
unselected declarations or validate an entire linked module.

| Function | Full selected sequence | Local source ticks, entry at tick 0 |
|---|---|---|
| slot | offset: mul.u64 i,8; widen: cast.i128 b; locate: off p,d; done: ret q | 1,2,3,4 |
| byte_ptr | s0: cast.i128 i; s1: off p,d; s2: ret q | 1,2,3 |
| get_word | locate: call slot p,i; read: load.u64 q; done: ret v | call 1; slot 2..5; load 6; return 7 |
| set_word | locate: call slot p,i; write: store.u64 q,v; done: ret empty | call 1; slot 2..5; store 6; return 7 |

Ticks are the independently specified target contract, **not discharged trace
or transition facts**. There are no explicit guards or source error returns in
these four functions. Arithmetic failure and invalid dereference are UM-S
certification failures, not permission for arbitrary behavior.

## Parametric caller contract

Let U=18446744073709551615, I=2305843009213693951 and
S=170141183460469231731687303715884105727. Pointer (A,p) refers to a live
ordinary allocation of identity A and byte length N; 0<=p<=N<=U. No atomic,
volatile/device or foreign mapping is silently admitted. All ranges and
arithmetic below are mathematical integers. Actual input i has sort Word64 and
unsigned denotation x in [0,U]. The explicit denotation premise is justified
only by the still-open typed-denotation bridge; the arithmetic checker is not
asked to infer it from the variable sort.

- **slot:** x<=I and 8*x<=N-p. Exact checked b=8*x fits **u64**; then d=b
  fits i128, q=(A,p+8*x), including equality to N. No byte load/store, no
  initialization or read/write share required. No grants are created or lost.
- **byte_ptr:** x<=N-p. d=x fits i128, q=(A,p+x); no cell alignment required.
  This is a byte displacement, **not** an eight-byte stride. One-past is legal.
- **get_word:** 8*x+8<=N-p and p=8*a for some integer a. Exactly the eight
  ordinary bytes at 8*(a+x)+j, 0<=j<8, are initialized and have positive read
  shares n_j/d_j (0<n_j<=d_j, d_j>0). The complete UM-S ledger must additionally
  justify their normalized dyadic form, conservation and conflicting-access
  ordering. Load exactly eight bytes, little-endian, return their u64; no writes
  or grants changed. Do not require the entire allocation initialized/readable.
- **set_word:** same capacity and alignment, with n_j=d_j>0 for all eight
  bytes and complete exclusive rights under the actual UM-S ledger. Prior
  initialization is **not** required. Store exactly eight little-endian bytes
  of v: byte j has coefficient 256^j. Initialize exactly this interval; preserve
  all other bytes/initialization and every grant and allocation identity.

These are reusable sufficient legitimate-input domains, not permission to
restrict a larger caller contract. Pointer formation admits zero-length
objects where the broader UM-S object model permits them, p=N and i=0, and
unaligned byte spans. A memory cell does not admit a one-past dereference;
base alignment is not inferred just because i is a word index. No extra
allocation-length multiple-of-eight assumption is made. Physical address
addition, target alignment and representation are additional open obligations.

Nonvacuity goals exhibit x=0 with N=16 and p=0, including room for an eight-byte
cell. Such arithmetic witnesses do not construct a complete live/granted UM-S
state: `full-nonvacuity` remains open. Ordinary fully owned initialized bytes
are the intended read witness; uninitialized fully owned bytes are a valid
write witness, pending the state/ledger construction.

## Kernel output and exact order

`goals.trc` is an ordinary compact ordered list of pairs `[id,[D,H,B]]` under
chapter 12. D is oldest-to-newest and `[v 0]` denotes its newest variable.
No unknown operators, div/rem, exponentiation, Word64 wrapping lemma or
interpreter transition is added to the kernel. Every goal is **unproved**.
The exact ordered 30 IDs are also checked literally by `mo_goal_controls`:

```text
memory.slot.offset.u64
memory.slot.widen.i128
memory.slot.off.bounds
memory.slot.off.identity
memory.slot.nonvacuity
memory.slot.overflow.excluded
memory.slot.onepast
memory.byte-ptr.widen.i128
memory.byte-ptr.off.bounds
memory.byte-ptr.off.identity
memory.byte-ptr.nonvacuity
memory.byte-ptr.onepast
memory.get-word.call-slot
memory.get-word.interval
memory.get-word.alignment
memory.get-word.initialized
memory.get-word.read-rights
memory.get-word.value-range
memory.get-word.nonvacuity
memory.get-word.onepast.rejected
memory.set-word.call-slot
memory.set-word.interval
memory.set-word.alignment
memory.set-word.write-rights
memory.set-word.byte-effects
memory.set-word.byte-frame
memory.set-word.init-effects
memory.set-word.init-frame
memory.set-word.nonvacuity
memory.set-word.onepast.rejected
```

Representative exact sequent (expanded denotation premise):

```text
[memory.slot.offset.u64
 [[[Word 64]]
  [[and [le [z '0'] [uint [v 0]]]
        [le [uint [v 0]] [z '18446744073709551615']]]
   [le [uint [v 0]] [z '2305843009213693951']]]
  [and [le [z '0'] [mul [uint [v 0]] [z '8']]]
       [le [mul [uint [v 0]] [z '8']] [z '18446744073709551615']]]]]
```

The generator is the exact executable public schema, not a proof producer:

- Pointer goals use D=`[Nat Int Int [Word 64]]` = [A,p,N,i]. H is valid
  bounded N and p, explicit type range of i, and `scale*x+access<=N-p`.
  `off.bounds` proves the closed interval and u64 bound; `off.identity` proves
  tuple projections for (A,p+scale*x), not source execution or provenance.
  `onepast` uses both order directions of `scale*x=N-p` and concludes both
  order directions of `p+scale*x=N`. `widen.i128` independently
  covers every u64 input to cast, not only the multiplication's index.
- Memory `call-slot` and `interval` use the same D with scale=8, access=8.
  They derive arithmetic call preconditions and eight-byte bounds. **Neither
  assumes slot's postcondition nor closes the call contract.** Slot's whole
  source/state/frame/return summary remains a dependency.
- `alignment` has D=`[Int [Word 64] Int]` = [p,i,a], H: type range and p=8*a;
  B: `(p+8*x<=8*(a+x)) and (8*(a+x)<=p+8*x)`, exactly the equality
  p+8*x=8*(a+x). This proves the logical aligned-cell offset only.
- Access goals have D=`[Nat Int [Word 64] Int [Map [Tuple Nat Int] Bool]
  [Map [Tuple Nat Int] Int] [Map [Tuple Nat Int] Int]]` = [A,p,i,a,init,n,d].
  H supplies type range, p=8*a and the eight caller byte facts at
  (8*a+8*x)+j, the distributed denotation of 8*(a+x)+j;
  B transfers those facts to p+8*x+j. They do not assume computed results or
  manufacture grants. Actual share-ledger interpretation remains open.
- `value-range` quantifies one eight-element Tuple of Word8. Explicit bounds
  0<=uint(byte_j)<=255 imply 0<=sum_j uint(byte_j)*256^j<=U. This mathematical
  range does not certify Word64 decoding, source return or store encoding.
- `byte-effects` and `byte-frame` use D=`[Nat Int [Map [Tuple Nat Int]
  [Word 8]] [Tuple [Word 8] [Word 8] [Word 8] [Word 8] [Word 8] [Word 8]
  [Word 8] [Word 8]]]` = [A,q,M,bytes]. M' is eight ordered functional `put`s
  at (A,q+j), j=0..7, of `get(bytes,j)`. B checks all eight reads or universally
  frames every key distinct from those eight keys, including other allocation
  identities. H is empty. The payload is arbitrary, **not presumed related to
  v**. The store codec is preserved as an uncovered obligation, not a premise.
- `init-effects` and `init-frame` similarly use D=`[Nat Int [Map [Tuple Nat
  Int] Bool]]` = [A,q,init] and put true at exactly eight keys. H is empty.
- `onepast.rejected` has D=`[Int]`, H: 0<=N<=U, B: `(N+8<=N) -> false`.
  It is arithmetic exclusion, not a source diagnostic/trace theorem.

### Equivalent integer-order encoding

This interface revision changes ten sequents' expression shapes, not their
mathematical properties, domains or strength. IDs, profile, order, the explicit
Word range premises, effects, controls and all open gates remain unchanged.
The definitions of `Int`, `add`, `sub`, `mul`, `lt`, `le` and same-sort `eq` in
design/spec/12-proof-kernel.md and the mathematical integer operations in
design/spec/03-systems.md determine these denotations independently of any
proof producer. No new kernel rule, lemma assumption or machine law is used.

| Goals/position | Prior expression | Current equivalent expression |
|---|---|---|
| slot.onepast and byte-ptr.onepast, third H entry | `eq(scale*x,N-p)` | `and(le(scale*x,N-p),le(N-p,scale*x))` |
| same goals, B | `eq(p+scale*x,N)` | `and(le(p+scale*x,N),le(N,p+scale*x))` |
| get-word.alignment and set-word.alignment, B | `eq(p+8*x,8*(a+x))` | `and(le(p+8*x,8*(a+x)),le(8*(a+x),p+8*x))` |
| slot.overflow.excluded, second H entry | `imp(le(x,I),false)` | `lt(I,x)` |
| get-word.call-slot and set-word.call-slot, first conjunct of B | `le(x,2305843009213693951)` | `le(8*x,18446744073709551608)` |
| get-word.initialized, get-word.read-rights, set-word.write-rights, each caller grant/init key | `(A,8*(a+x)+j)` | `(A,(8*a+8*x)+j)` |

For mathematical integers u,v, antisymmetry and reflexivity give
`u=v` iff `u<=v and v<=u`; total order gives `not(x<=I)` iff `I<x`.
Since 8 is strictly positive and
`8*2305843009213693951=18446744073709551608`, multiplying both sides by 8
gives `x<=2305843009213693951` iff `8*x<=18446744073709551608` over
mathematical integers. The call-slot conclusion uses this positive multiple;
its input domain and both original capacity/range premises are unchanged.
Integer distributivity gives `8*(a+x)=8*a+8*x`, so the last two address
denotations identify the same map key for every A,a,x,j. This last equivalence
does not require p=8*a; that genuine equality remains an unchanged caller
premise relating the independently described aligned base to the machine
offset. The actual operation key remains `(A,(p+8*x)+j)`, not the caller key.
Thus the new premises do not assume computed access results or add rights.

Only arithmetic equalities requiring normalization at those positions use
`mo_order_eq`. Literal witness, structural tuple/projection, pointer-identity,
share equality and byte/map effect equalities remain literal kernel `eq`.
The negative conclusion for one-past dereference remains an implication to
false. None of these equivalent encodings establishes a checked source,
representation or execution bridge. Regenerate problems after this generator
change; no prior problem bytes or proof attachment may be reused unchanged.

All relevant instructions/returns have exact structural coverage, but **no
selected function has complete source semantics proof**. `open.trc` names every
remaining bridge: typed denotation; checked arithmetic/casts; pointer state
and frame; slot summary; load Word64 codec/result; store Word64 codec/payload;
ledger/dyadic/concurrency; source transitions, calls, returns and exact ticks;
full state nonvacuity; fault diagnostics; caller substitution; physical
lowering; tooling provenance; and proofs. There is deliberately no automatically
verified caller, physical lowering, arithmetic-fragment source verdict or
implicit unproved callee fact.

## Bindings and compact emission

Problem role order is 26 original inputs (enumerated in `mo_dep_path` and
`mo_dep_role`), then `bindings`, `coverage`, `open`, and **last** `goals`.
Each reference is `(bytes COUNT name ROLE sha256 DIGEST)`. ROLE is a unique
short lowercase role-local identifier, never a path. `bindings.trc` separately
maps each original input role to its relative source path and retained
`input-N.bin` snapshot. Derived roles map to the correspondingly named `.trc`
files. `problem.trc` is the exact ordered Artifact list; it excludes itself and
any derivation/verdict to avoid circular identities. A proof attachment would
refer to the immutable problem artifact externally; this tool does not make
or verify one.

Coverage records retain each complete selected site's form and half-open byte
span in its original source, including every return. They report
`selected-open`/`structural-match`, never proved. Both source files, manifest,
model description, normative specifications, generator, local manifest and
listed independent parser/host source closure are copied byte-for-byte, not
normalized. Generated compact records use the existing canonical emitter:
sorted map keys, shortest bare atoms, one-space separation and **no final LF**.
New maintained sources use UTF-8 without BOM and LF; source snapshots retain
whatever original bytes they had. No generated outputs belong in Git.

## Controls and exclusions

`controls` supplies small positive selector/manifest inputs plus substantive
negative mutations: wrapping instead of checked multiply, wrong stride,
narrow cast/load/store/signature, wrong read/write operand, extra instruction,
wrong return, wrong off/call target, duplicate selected definition, trailing
source data, duplicate manifest path, stale exact source digest, missing module
and changed manifest format. These are selector fixtures, not runnable linked
applications. A changed selected source with a refreshed digest still fails
its structural pattern. Any unselected source change changes its binding;
it does not silently acquire a verification claim.

Goal controls check deterministic bytes, exact 30-ID order and sequent arity,
an exact independently written u64 multiplication sequent with the explicit
denotation premise, universally quantified whole-memory frames, and absence
of a generated final LF. They do not assert kernel provability. Owner validation
must additionally type-check the complete generated terms and inspect all
model/reduction obligations, fault/capacity boundaries (0, one-past, last full
cell, first overflow), initialization and rights distinctions. No automated
image checks, network, configuration changes, provider calls, builds or tests
were performed by this author.
