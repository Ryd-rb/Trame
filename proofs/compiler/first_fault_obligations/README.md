# P105: actual local checked first-fault obligations

P105 revision 2 author delivery, not built or tested by its author. Sole write scope is
this directory. Prior components, checker, compiler/host inputs and design remain
unchanged. No proofs, candidate trees, generated class products or verdicts are
included. No new whole-function count or re-credit for P37/P51/P67/P84/P93.

Owner P105-01 evidence: both executable build/check pairs, fresh dependencies and
independent library pack passed; cases and selected full-image generation stopped
with `scalar trace expansion capacity` before emitting goals. This does not identify
which of the shared depth/node/work caps was reached. Revision 2 removes repeated
recursive expansion by acyclic **logical** sharing, with mandatory constructive
existence, and adds bound/stage/site counters. It changes no shared cap, source
subject, structural selection, event, fault, state or root-input hypothesis.
Fresh program-specific pins and dependency bytes are required; old pins/packages
must not be reused. The current follow-up awaits owner validation.

Owner P105-02 evidence: exact executable build/check pins, library pack and
synthetic controls passed. Selected C0 generation then stopped after 3017 ms at
part 0, offset 2212: `first-fault capacity work function=3 block=2 stage=2307
instruction=3 work=500000 nodes=1164`. This identifies the cumulative work cap
while wrapping the second closed witness's nested existence chain. The current
follow-up removes repeated walks of those already-checked immutable tails. It
does not change the nine sequents, their mandatory pairing, or any cap. These
follow-up sources and regressions are unbuilt/unrun by their author.

## Public commands and exact inputs

Owner builds with this directory's quoted `tools.trc`, copied only into the
owner's isolated scratch host input. All commands below run from the original
source root. Paths are caller-selected relative paths; output directories must
be fresh. Never overwrite the original host manifest.

```text
start.exe build first_faults OUT/first_faults.exe INPUT_PIN_FIRST_FAULTS
start.exe check first_faults OUT/first_faults.exe INPUT_PIN_FIRST_FAULTS
start.exe build first_faults_cases OUT/first_faults_cases.exe INPUT_PIN_CASES
start.exe check first_faults_cases OUT/first_faults_cases.exe INPUT_PIN_CASES
start.exe pack first_faults_library OUT/first_faults_library.bin INPUT_PIN_LIBRARY
OUT/first_faults_cases.exe
OUT/first_faults.exe dependencies OUT/dependencies.trc
OUT/first_faults.exe generate compiler.trc CODE OUT/dependencies.trc OUT/package
OUT/first_faults.exe compare compiler.trc CODE OUT/dependencies.trc OUT/package
```

Each pin is the independently reviewed lowercase SHA256 of that exact program's
ordered input packet, not its executable hash or the compiler manifest pin.
Both commands select profile 0; the library selects profile 2 and therefore
requires its own distinct pin. No extra profile flag. A packed library is not an
executable `start check` subject; independently validate its retained packet bytes
and profile with the installed packet-validation procedure.

Explicit reconstruction-only pilot, with a different fresh package directory:

```text
OUT/first_faults.exe pilot-generate compiler.trc OUT/dependencies.trc OUT/pilot
OUT/first_faults.exe pilot-compare compiler.trc OUT/dependencies.trc OUT/pilot
```

`CODE` is the separately selected complete raw TCODE01 image, not a fragment,
machine executable, proof tree or producer-supplied result. Every byte must equal
the independent `r_source_words` reconstruction. P51's independent `cg_decode`
then decodes actual function/block signatures, instructions, ordered operands,
literal words, local identities, qualifiers/destinations, branch targets/polarity,
simultaneous edge payloads, returns and exact EOF, including cold code. Original
typed `!s1` decoding and original part boundaries are retained. The original
`compiler.trc` SHA256 must be
`1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff`.
Pilot mode binds independently reconstructed exact words and labels inventory
`reconstructed-only`; it leaves producer match OPEN. A successful selected-image
comparison alone is not machine execution or compiler correctness.

## Deterministic nonempty structural pilot

No routine-name or ordinal allowlist. Select the first eligible block in original
function/block order, without any reachability filter. Eligibility is:

- 1..32 typed block registers and at most 12 body instructions, append-only
  single-result destinations; nonempty entry signature;
- entry values are Bool, integers or untouched opaque pointer identities; all
  body operands/results must be supported pure **scalar** P51 operations;
- no control, memory, CALL, pointer operation, division, shift or integer bitwise
  operation in the body; terminal is RETURN/GO/IF;
- the first failure-capable operation is checked unsigned multiply `x*k`, where
  `x` is an actual block input, width <=64, and the actual second operand is a
  literal `2 <= k <= 65535`;
- next is unsigned widening/identity cast of a different actual block input `y`,
  then checked add of the multiply result followed by the cast result, in that
  operand order. The cast's result type and qualifier equal multiply's type;
- `max(width)%k+1` must fit y's actual type; at least one further body instruction
  must follow the add. **All** remaining body instructions and terminal edge/
  return payloads are retained, even unused or cold. Later checked operations
  are modeled with their true conditional definedness, not assumed safe.

The public source shows the first fit as `decimal16.append` in
`stdlib/bytes/scan.trame`: preceding `zero,prefix`, then checked `shift`, widening
`extend`, checked `sum`, and remaining `limit,invalid,next` plus IF/edge payloads.
This is a source-reading prediction, not a generated census or a checked result.
The actual selection and complete checked add/sub/mul/**cast** population are
regenerated on every run. `inventory.trc` includes every such site in source
order with function/block/instruction IDs, original part/span, actual word
offset, opcode, qualifier, destination and all typed operand identity words.
Rows distinguish selected-local-block, open-unselected-eligible-block and
specific static-capacity/entry-type/operation/result/template exclusions.
The final template reason covers the exact remaining conjunction above, not a
claim of mathematical impossibility. No absent row is evidence of reachability.
All unselected sites remain OPEN. Capacity on the first eligible pilot refuses
the run; it never silently searches for a favorable smaller subject.

## Two genuinely different local state constructions

Source independently uses original opcode spelling, qualifier, operands and
destination. At every body step its environment stores the **padded** result:
`ite(success,V,typed-zero)`. Later operands read these stored values. Target uses
its separately decoded opcode, qualifier, actual ordered operands and destination;
its environment stores **raw unguarded SSA** values. Target observations and
local-bank snapshots apply the original definition's success mask at the use
boundary. Thus d2 on the source consumes padded prior results, while target d2
consumes raw prior results. No result or intermediate equality is assumed.
Both forms preserve the actual data hazards. Locals are never replaced with free
desired values. Revision 2 shares each exact step expression through an acyclic
typed definition and requires its existence in every root, as specified below.
Every literal keeps its exact typed width/value; repeated locals
read the same substituted node, and distinct entry inputs remain distinct.

Allowed simplifications, exhaustively:

1. Bool literal identities for and/or/not/ite, from the read-only P93 helper;
   no simplification of nonconstant masks, desired results or input predicates.
2. Unsigned widening/identity cast has unconditional definedness exactly when
   both actual types are unsigned and destination width >= source width. Its
   exact wrap/uint value remains. No narrowing or signed-cast simplification.

All other definedness uses P51's admitted arithmetic/range terms, including the
actual multiply/add operands on each side. Checked arithmetic d is inclusive
range membership of its exact Int expression; V is wrap(width,expression).
Masks are `success=active and d`, `failure=active and not d`; next active is
success. No safety premise, favorable-input restriction or implicit totality.

Every tuple begins `tuple +` with a fixed Bool carrier so empty payloads remain
nonempty kernel products. Each trace event is:

```text
[tuple + Word32_event_id active success failure charged [tuple + payload...]]
```

`charged=active` is an **abstract local attempt observation**, not concrete ticks,
cost or machine charging. Ordered events include all body sites, the terminal,
then every declared terminal edge in original order. Body payload is its padded
typed result; terminal payload is the padded return tuple or Bool IF condition;
GO has only the carrier. Each edge payload retains the original target block ID
and every simultaneous ordered typed argument, padded under the branch guard.
The fixed target ID is layout identity, not an activated data value. Branch
polarity is true-edge first. There is no execution of successor blocks.

The local state is a heterogeneous flat typed bank with zero-initialized future
destination slots. Prefix banks include every earlier actual effect. An aborted
first checked operation preserves the **pair-entry bank**, not an invented rollback
of earlier Boolean effects. A late failure preserves the bank immediately before
the second checked operation, including the multiply and widening write. The
failed destination stays zero and no later event/write/abstract charge occurs.
Typed padding is fixed independently of inputs and branch favorability.

Pointer inputs are untouched **opaque Nat identity tokens**, never arithmetic,
compared, dereferenced or used by a body operation; their identity can be retained
in the bank and terminal payload only. Mapping records retain original ptr type
code separately. This full typed block-entry **abstract local domain** includes
arbitrary tokens and all scalar values, not just reachable parser states or valid
machine pointers. Pointer representation/interpretation remains a separate OPEN
bridge. No claim about pointer semantics follows from a Nat equality.

## Exact public sequents and witness binding

Six logical case groups retain their original role-local `f0.*` IDs, with actual
selected function/block IDs in bound mapping. Revision 2 uses nine mandatory
single-root shards, listed below. For n entry values:

```text
D = [S0 T0 S1 T1 ...]  (exact sorts, interleaved)
H = [eq S0 T0, eq S1 T1, ...] only
```

Let L/R be complete source/target traces, F their final local banks, P1/P2 banks
before the first/second selected checked operation, Q2 bank just after the second
operation, g2 its entry guard, d1/d2 actual definedness and V2 its raw value.
Let Agree = `and(eq(Ls,Lt),eq(Fs,Ft))`; Suppress(side,j) is the conjunction of
negated active/success/failure/charge flags of **every** later event, including
terminal/edges, and negated completion. Define:

```text
Abort(j) = Agree and Suppress(s,j) and Suppress(t,j)
           and eq(Fs,Psj) and eq(Ft,Ptj)
First(s) = not d1s
Late(s)  = g2s and not d2s
Case(A,C)= and(imp(At,As), imp(As,and(At,C)))
Success(s)=g2s and d2s
```

Each displayed conjunction is binary, associated as implemented. Exact generated
trees, not this notation, are the immutable checker input:

| ID | B |
| --- | --- |
| `f0.prefix` | `eq(d1s,d1t) and eq(g2s,g2t) and eq(P1s,P1t) and imp(g2s and g2t,eq(d2s,d2t)) and imp(g2s,eq(P2s,P2t))` |
| `f0.first` | `Case(First,Abort(first))` |
| `f0.late` | `Case(Late,Abort(second))` |
| `f0.success` | `Case(Success,eq(V2s,V2t) and eq(Q2s,Q2t) and Agree)` |

These are separate guarded implications with no Boolean-case-split axiom and no
assumed matching events, resulting state, safe operations or successful prefix.
Later checks and first faults are retained in L/R even in the success-of-pair
root. These are the unchanged six **inner conclusions** over all actual step
expressions and observations. Revision 2 expresses repeated subterms with bound
acyclic definitions, not external names, free register hypotheses, recursive
equations, assumed safety or assumed result correspondence. Kernel sequent/type
validation is required during generation.

Witness roots have **D=[] and H=[]**, using actual d1/d2, effects, traces and
Abort expressions after substituting every entry input with a closed value:

| ID | Assignment and B |
| --- | --- |
| `f0.first-witness` | x=max(width), y=0, all other scalar inputs zero/false, opaque pointers token 0; `First(s) and First(t) and Abort(first)` |
| `f0.late-witness` | x=floor(max(width)/k), y=max(width)%k+1, other inputs as above; `Late(s) and Late(t) and Abort(second)` |

For the predicted original block, x/y are u32/u16. First assignment is
x=4294967295,y=0; late is x=429496729,y=6. Late multiply writes 4294967290,
widening writes 6, and the actual sum is outside u32; these are explanatory
mathematical values, not hardcoded generator facts or proof credit. Witness
records explicitly label `full-typed-block-entry` and bind all original type
codes/input positions. They do **not** show feasibility from parser/function
entry; enclosing reachability and path constraints stay unresolved. No proof
derivations are generated; closed witness roots require external kernel replay.

### Revision-2 exact sharing and constructive witness schema

This uses only existing Tuple/get/all/some/and/eq/imp terms. There is no new kernel
rule or term-DAG transport. Let m be the actual number of body instructions. For
side s and instruction j, define type and exact right-hand side:

```text
A(s,j) = [Tuple Bool resultSort(s,j) Bool Bool]
R(s,j) = [tuple d(s,j) V(s,j) success(s,j) failure(s,j)]
T = [Tuple A(0,0) ... A(0,m-1) A(1,0) ... A(1,m-1)]
slot(s,j) = s*m+j
```

All R are independently built from their side's actual decoded operands and prior
definitions. Fields 0..3 mean defined/value/success/failure. Source later uses
`ite(prior.success,prior.value,zero)`; target later uses `prior.value`, applying
the success mask only for observations/readback. Masks refer to the prior
success field, not a repeatedly expanded prefix tree. Body registers, branch
payloads, traces and banks remain exactly the same observations as before.

Under one extra binder `[v 0]:T`, Q(s,j) is
`[get [get [v 0] slot(s,j)] field]`. Let `Defs` be the balanced ordered conjunction
of **every** equation:

```text
[eq [get [v 0] slot(s,j)] R(s,j)]
```

Order is all source instructions, then all target instructions. Each R may read
only earlier instructions of the **same side**, with original paired input
variables lifted by one. A structural reader rejects self/forward/out-of-range
references, other-side references, naked tuple variables, wrong-side/free input
variables, unexpected binders, missing steps, reordered sides and additions after
closure. The complete ordered slot/side/instruction/result-type mapping is in
`mapping.trc`'s mandatory `sharing` field. Every RHS and complete wrapper is typed.

For each unchanged inner conclusion B from the six rows above, the exact logical
case requirement is:

```text
[and ConstructSteps [all T [imp Defs B]]]
```

Original D and H stay at root level unchanged. B and Defs are under exactly one
extra binder; literal witnesses have no root inputs, only these discharged local
definitions. This is not a vacuous conditional theorem: ConstructSteps explicitly
requires all definitions to be constructible and the actual flat T to exist.

The two conjuncts are **mandatory separate single-root shards**, not one large
serialized formula. This avoids adding both complete trees to the same per-root
node bound. The four input-parametric cases use exactly the same definitions,
so their ConstructSteps root is shared without any added hypothesis. Each closed
failure witness has its own independent construction/conclusion pair:

| Problem / goals index | Exact root ID | Root B |
| --- | --- | --- |
| 0 | `f0.construct-primary` | ConstructSteps with original paired D/H |
| 1 | `f0.prefix` | `all T (imp Defs Bprefix)` |
| 2 | `f0.first` | `all T (imp Defs Bfirst)` |
| 3 | `f0.late` | `all T (imp Defs Blate)` |
| 4 | `f0.success` | `all T (imp Defs Bsuccess)` |
| 5 | `f0.first-witness-construct` | ConstructSteps with first closed assignment |
| 6 | `f0.first-witness` | `all T (imp Defs BfirstWitness)` |
| 7 | `f0.late-witness-construct` | ConstructSteps with late closed assignment |
| 8 | `f0.late-witness` | `all T (imp Defs BlateWitness)` |

`mapping.trc`'s mandatory `requirements` list binds each of the six case IDs to
both exact problem IDs: (0,1), (0,2), (0,3), (0,4), (5,6), (7,8), respectively.
All nine problems must be independently replayed. A conclusion alone is not a
case theorem; a construction alone establishes no first-fault correspondence.
The directory closure and fresh comparison require every shard and the exact
requirement table. Missing, changed or independently substituted definitions do
not satisfy a case. No file or input is omitted through this segmentation.

To avoid recreating the original expansion in a candidate's someI witness,
ConstructSteps introduces one **paired** step tuple per instruction:

```text
Pj : [Tuple A(0,j) A(1,j)]
some P0Sort (and (eq P0 PairR0)
  (some P1Sort (and (eq P1 PairR1)
    ...
      (some P(m-1)Sort (and (eq P(m-1) PairR(m-1))
        (some T (and (eq T AssembledPairs) DefsLifted))))...)))
```

PairRj is `[tuple R(0,j)' R(1,j)']`; the prime changes **only** variable/projection
addresses, never an operator, operand or condition. At the equation for Pj,
Pj is `[v 0]`; prior Pi is `[v (j-i)]`. Replace a prior reference
`get(get(v0,slot(s,i)),field)` with `get(get(v(j-i),s),field)`, requiring i<j.
An original root-input index k>=1 becomes k+j. No current/future step may appear
in a witness. This means each someI witness contains only its actual two local
RHS trees plus **references to earlier bound pairs**, not their expansion.

Inside the final some T, Pi is `[v (m-i)]`; AssembledPairs is the flat tuple of
`get(Pi,0)` for all i followed by `get(Pi,1)` for all i, in exact slot order.
`DefsLifted` is capture-avoidant lift of Defs by m at cutoff 1: the flat T variable
stays at 0, and only root inputs move past the m paired binders. The final someI
witness is this projection tuple, again not a fully expanded calculation.
This bounds the witness descriptions, not an external proof author's someI
instantiation/search cost. Those instantiated candidate terms and all kernel
transport limits still require independent measurement/replay; no candidate
constructibility result is claimed by this source-only delivery.
The existential chain is built in reverse syntactic order but semantically binds
P0,P1,... in original instruction order. There is no cyclic syntax or circular
logical definition. Normal roots use the original paired inputs; the two local
failure witnesses use their original closed assignments independently.

Each required existence shard explicitly entails a flat T satisfying exactly the same
Defs used by the universal conjunct. Same-side acyclic definitions determine
every field, so the wrapper preserves the original unfolded B intent without
assuming any safety, matching event or intermediate result. It also makes
constructivity mandatory in the checked conclusion. Only the external kernel
candidate can establish these roots; this generator emits no proof nodes.
Package/scope/mapping/result identifiers are version 2 to distinguish this
representation. Inventory, role mapping and kernel sequent syntax are unchanged.

## Package, dependencies and controls

Common ordered problem roles:

```text
originals partition compiler-manifest code dependencies generator
runtime runtime-parts inventory scope mapping roles
```

Then the exact final role `goals`. Each of nine `problem-N.trc` files binds those
actual bytes and its single-root `goals-N.trc` by count/SHA256. `roles.trc` maps
distinct lowercase/digit/hyphen IDs <=96bytes to separate flat source paths;
role IDs are never file paths. `manifest.trc` binds all retained artifacts except
itself. The roles record's separate `shards` list maps each problem's role-local
`goals` to its exact goals-N.trc path; common roles use the ordered common table.
No problem/proof/verdict self-reference. Original source bytes and part
boundaries, selected CODE, exact generator executable, actual local tools.trc,
every selected/reused module, P33 interface, P51/P93 public contracts, relevant
specs, compact rules and this README are retained and hashed. Dependencies must
equal the fresh source closure, not caller assertions. Changing any bound byte
requires fresh packages/proofs. Runtime source binding is not binary provenance.

Ordinary outputs are canonical compact without a final LF. Original bytes are
never normalized. Generate requires fresh output; both generate and compare
read back every exact member and reject missing/changed/surplus/renamed entries.
Input binding errors refuse the run. A partial output directory is invalid.

Fixed limits, no raised cap: 12 body steps/32 typed bank slots, 8192 nodes per
term, depth <48, 500000 cumulative construction-check work units across both
forms/all roots and witnesses (existing charged visits plus the new builder's
scans and checked-summary operations), 4MiB per
ordinary record/CODE/input file, 16MiB retained runtime,
32MiB executable, 64 retained artifact slots. Constructor checks occur before
allocating compound expressions; final traces and root bodies are checked again.
All nine roots must fit; no root/site sampling. Process lifetime bounds temporary
model allocations. Insufficient capacity leaves the pilot unresolved, not smaller
or weakened. There is no fallback to another eligible block after capacity.
Suppression conjunctions are balanced structurally, without removing any flag.
The standalone library exposes the package pipeline (`ff_bundle`) and its source
helpers, not a new trusted checker API or promised C ABI. Exact typed profile
metadata is regenerated and compared before goal construction; CLI callers never
supply decoded models, intermediate terms or goal trees.

The nested existence-chain builder now retains checked size/depth summaries for
**immutable completed children only**. A full measurement charges one unit to
the existing work counter for every actual ordered AST occurrence visited. For
a raw binary application, the exact occurrence count is `2+left_count+right_count`
(list plus tag plus both complete children), and maximum depth is
`1+max(left_depth,right_depth)`. Both original bounds are checked before allocating
the parent. Shared child handles are counted at each occurrence, never merely
once by identity. Combining summaries charges four work units: two summary reads
and the new list/tag nodes. The same cumulative 500000 counter is monotonically
charged; no work counter is reset, discounted or multiplied per root. The node
diagnostic continues to describe the current term, as in the original checker.

This is a local checked-builder path, not a mutable/global node cache. A summary
is made only after the sort/equality/tail is complete, and those children are
never appended to afterward. It is composed for the new `and` and `some` wrappers
and discarded with that construction. In this path `and` has an equality and
existential child, so the former literal-identity helper cannot fold it; the
serialized term is identical. Every complete ConstructSteps still receives its
original full `cg_check`, and every final root still receives full bound and
kernel sequent/type validation and complete canonical serialization. Only redundant
prefix walks during allocation are eliminated. Other builders, actual RHS terms,
event/state observations, artifact closure and all final checks are unchanged.

Expansion errors are rethrown with `depth`, `nodes` or `work`, actual function/
block ordinals, stage, instruction index and both current counters. The ordinary
error part/offset identify the original source part and selected block start.
The node/work labels report counters at their unchanged shared cap; if neither
counter is at its cap, the shared depth guard is the failing condition. Stages:

| Stage | Meaning |
| --- | --- |
| 0 | root context/profile |
| 100/101 | parametric source/target body step |
| 110/111 | parametric terminal/edges/final bank |
| 120/121,130/131 | first-witness body, then terminal/edges |
| 140/141,150/151 | late-witness body, then terminal/edges |
| 200 | closed shared definitions and trace types |
| 300..308 | inner expression for problem index 0..8 |
| 1300..1308 | exact definition closure for that shard |
| 2300..2308 | sequential construction, with current instruction index |
| 3300..3308 | universal conclusion construction |
| 4300..4308 | final universal-root bound/type/serialization |

Construction-root final checks retain their 2300-series stage. There is no
success/fallback from a diagnostic. All independent changes must be revalidated
by the owner before treating the capacity issue as resolved.

`first_faults_cases` supplies independently decoded synthetic controls (unrun):
literal and alias constraints, unused prefix/intervening widening, tail checked
operation, cold IF edge/event count, distinct padded and raw second definedness,
separate paired entry variables, no safety/result H, closed witness contexts,
unchecked-op/narrow-cast/operand-order/alias mutation refusal, complete CODE
operator/operand mutation refusal and constructor work cap. New controls cover
all nine contexts, mandatory existence/conclusion membership for six cases,
every sequential paired witness and final flat definition, separate-side input
indices, self/forward/cross-side/free/missing/reordered definition refusals, and
diagnostic field retention. They test only
non-image contracts. No proof verdict is fabricated by these controls.

Follow-up regressions compare the optimized complete construction against the
previous uncached builder on the real synthetic decoded fixture, require exact
canonical term equality and lower counted work, check the valid depth-47 and
6142-occurrence boundaries against complete traversal, refuse depth 48 and 12286
occurrences before allocation, and refuse a cached-summary operation with an
already-exhausted 500000 budget. The repeated-child control checks both occurrence
counts and the exact work charged by a full measurement. These regressions are
source additions, not an author-executed success report.

Owner validation: build/check both executables and library with the actual
standalone profile; run controls; create fresh dependencies; generate/compare
pilot and independently selected CODE packages; inspect the exact census,
selection, events and witness mapping; externally author/check all nine single-root
problems. No tests were run by this author. Exact interpretation, enclosing
function reachability, operational first faults, costs/charge correspondence,
production coverage and release remain OPEN even if all mathematical roots pass.
