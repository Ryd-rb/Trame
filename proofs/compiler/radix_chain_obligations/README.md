# Successive radix-chain chunks (P61)

Independent `!s2` library + command. P39/P47 helpers, typed census and bindings
are selected read-only, without imported proofs or changes to their files.
This implements scalable **small compositional obligations**, not a monolithic
128-bit witness-vector proof. All roots and aggregate/source/machine gates
remain open. No build/test has been executed by this author.

## Build and run

Use local `tools.trc` only as the scratch build closure's
`bootstrap/host/tools.trc`; preserve the original host manifest. Paths are
single-quoted, and group/program names use underscores.

```text
start build radix_chain_obligations PRIVATE/radix_chain_obligations.exe
start check radix_chain_obligations PRIVATE/radix_chain_obligations.exe <RadixChainInputPin>
PRIVATE/radix_chain_obligations.exe controls REPO
PRIVATE/radix_chain_obligations.exe emit REPO NEWDIR
```

The first two commands use the independently bound startup reading the selected
scratch closure. `<RadixChainInputPin>` is specific to this program, manifest
and source packet, not P39/P47's pin or a product hash. Run the resulting tool
from the original source root; REPO may be `.`. NEWDIR must not exist. Source
preparation precedes output creation. Keep partial output after I/O failure
and use another fresh destination. Zero exit means development completion,
not proof checking or source admission. Usage returns 2; recovery diagnostics
retain input, I/O and unresolved-resource distinctions.

Preserve frozen input/tool/executable identities, commands/settings, start/end,
stage durations, exits, diagnostics and final artifacts. No source refresh,
commit, build, test, provider call or configuration change is performed here.

## Exact bounded-size public kernel schema

`goals.trc` is the bare ordinary compact list `!1 [[id [D H B]] ...]`.
Every arithmetic variable is Nat, projected through `toZ`. Define notation:

```text
N_i = [toZ [v i]]
J(t) = [z 't']
E(x,y) = [and [le x y] [le y x]]
R(n,q,b) = [and E(n,[add [mul J(2) q] b]) [lt b J(2)]]
Bit(b) = [or E(b,J(0)) E(b,J(1))]
Pair(n,h,b,a) = [and E(n,[add [add [mul J(4) h] [mul J(2) b]] a])
                       [and [lt b J(2)] [lt a J(2)]]]
```

All notation expands into existing chapter-12 terms, with exact integer
strings. No symbolic Word facts, equality-from-order rule, quotient primitive
or trusted bit axiom is added. Define the following *closed formulas*:

```text
Exists2 = [all Nat [some Nat [some Nat R(N_2,N_1,N_0)]]]
Unique2 = [all Nat [all Nat [all Nat [all Nat [all Nat
           [imp R(N_4,N_3,N_2)
            [imp R(N_4,N_1,N_0)
             [and E(N_3,N_1) E(N_2,N_0)]]]]]]]]
Leaf = [all Nat [imp [lt N_0 J(2)] Bit(N_0)]]
```

The first three independent roots have D=[], H=[] and conclusions Exists2,
Unique2, Leaf respectively, IDs `chain.div2.exist`, `chain.div2.unique`,
`chain.bit`. Their mathematical contracts come from public P39/P47 interfaces;
**no derivation or prior success is imported**. Unique2 is a full universal
closure of the two-decomposition implication, not an assumption that input
already has a unique decomposition. All three are independently emitted for
checking in this problem.

Remaining roots, in the order below:

| ID | D oldest to newest | H in exact order | B |
|---|---|---|---|
| chain.peel | [Nat Nat] = n,C | [Exists2,Leaf,n<2*C] | some q:Nat, some b:Nat: R(n,q,b) and (q<C and Bit(b)) |
| chain.seed | [Nat] = n | [] | E(n,1*n+0) and 0<1 |
| chain.zero | [Nat] = q | [q<1] | E(q,0) |
| chain.pair.unique | [Nat Nat Nat Nat Nat Nat Nat] = n,h,b,a,H,B,A | [Unique2,Leaf,Pair(n,h,b,a),Pair(n,H,B,A)] | E(h,H) and (E(b,B) and E(a,A)) |
| chain.neighbor | [Nat Nat Nat Nat Nat Nat Nat Nat Nat] = n,q,h,b,a,H,B,A,r | [Unique2,Leaf,Pair(n,h,b,a) and (Pair(q,H,B,A) and R(n,q,r))] | E(a,r) and (E(h,2*H+B) and E(b,A)) |

For peel, before the existential binders n,C have indices 1,0. Inside them
n,C,q,b have indices 3,2,1,0. The output is constructed from arbitrary n,C
satisfying the bound; neither bit nor quotient is supplied as an input fact.
When C=0 the bound has no natural n; no false source-admission claim follows.
Pair uniqueness concerns **arbitrary two valid windows**, not only windows
returned by a chosen algorithm. Neighbor concerns arbitrary adjacent windows
connected by a valid one-bit peel. Their high quotients need no artificial
bound, and both low digits have explicit <2 conditions.

For each i=0..M-1, in increasing order, emit `chain.link.i<I>`. M is the maximum
width in P47's actual recursive width set, not a hardcoded site count. Let
A=2^i and T=2^(i+1), each a single exact decimal integer string:

```text
D = [Nat Nat Nat Nat Nat]  (n,q,h,b,l; indices 4,3,2,1,0)
H = [Leaf,
     E(n,[add [mul J(A) q] l]),
     [and R(q,h,b) [lt l J(A)]]]
B = [and E(n,[add [mul J(T) h] [add [mul J(A) b] l]])
         [lt [add [mul J(A) b] l] J(T)]]
```

This is the weighted telescoping **link**, with both reconstruction and next
low-prefix bound. It applies to arbitrary model values, not assumed source
bits. All hypotheses are exposed. A source input is not admitted simply by
assuming the link's input relation. The seed establishes the initial zero
prefix; successive peel outputs feed links; zero is an independent terminal
leaf. Exact powers use read-only P47 digit arithmetic, including 2^128 =
340282366920938463463374607431768211456, never host truncation.

Each sequent has a fixed small number of variables/quantifiers, independent
of width. There are eight fixed roots plus M weighted links (136 when M=128),
not a copy of every vector projection in every proof node. Canonical parsing
and each output remain capped at 4 MiB; resource refusal does not omit roots.
A single problem/goal pair is produced. No proof-size or runtime result is
claimed without owner validation of actual final bytes and derivations.

## Exact named premises, without silent assumptions

`dependencies.trc` is a named record with ordered `roots` entries:
`[goalId, [[hypIndex,dependencyId] ...], [localHypIndex ...]]`.

- peel: H0 -> chain.div2.exist, H1 -> chain.bit; H2 local;
- pair.unique: H0 -> chain.div2.unique, H1 -> chain.bit; H2,H3 local;
- neighbor: H0 -> chain.div2.unique, H1 -> chain.bit; H2 local;
- each weighted link: H0 -> chain.bit; H1,H2 local;
- zero: H0 local; other independent roots and seed have no hypotheses.

Named hypotheses are exactly the decoded closed conclusion of the referenced
root (D=[], H=[]), at the declared position, with strict earlier-root order.
Local hypotheses are scoped theorem inputs, **not independently certified
source facts**. Every H entry has exactly one classification. No dependency
cycles, forward references, missing roots, assumption substitution, import of
proof terms or implicit trusted leaf is permitted. The supplied audit checks
these exact properties but is not a proof/admission checker. Closing a root
with a named H alone does not close that dependency or aggregate composition.

## Complete source and instantiation graph

Reuse P47's entire independent original typed census, including Bool and all
cold sites, operand/result types, literal/variable low/high limbs, original
part/function/block/site IDs and byte spans. `inventory.trc` and `widths.trc`
retain their public P47 schemas. AND low masks and actual integer operand,
result and shift-count widths all contribute; signed and unsupported behavior
remains exactly as documented by P47, never implicitly certified.

`chains.trc` contains:

- `prerequisites`: ordered `[goalId,[[hypIndex,dependencyId] ...]]` entries
  for peel, pair.unique, neighbor, then every weighted link in numeric order.
  Peel explicitly names `[0 chain.div2.exist]` and `[1 chain.bit]`;
  pair.unique and neighbor each name `[0 chain.div2.unique]` and
  `[1 chain.bit]`; every link names `[0 chain.bit]`. This required canonical
  field uses the same direct names and positions as `dependencies.trc`,
  within the existing `trame.radix-chain-graph/1` record. Independent roots,
  seed and zero have no named prerequisites; their local inputs remain in
  the complete dependency manifest. No application/substitution proof is
  inferred from these descriptions, and `status` remains `aggregate-open`.
- `uses`: `[inventoryOrdinal,kind,operandIndex,width]`, kind operand/result/mask.
  These connect each exact original integer operand/result and every literal
  low-mask use to its universal width chain. Bool/unsupported sites remain in
  inventory with explicit open status, not falsely converted to Nat bits.
- `widths`: `[w,exactEntryBound,nodes,chain.zero]`, where entry bound is the
  decimal string 2^w and nodes enumerate **every i=0..w-1**, without omissions.
- each node is `[i,remainingWidth,capacity,A,T,predecessor,chain.peel,linkId,
  chain.div2.unique,chain.bit,neighborRoots]`. remainingWidth=w-i,
  capacity=2^(w-i-1), A=2^i, T=2^(i+1); predecessor is chain.seed at i=0,
  otherwise chain.link.i<i-1>. neighborRoots is [chain.pair.unique,
  chain.neighbor] except at the last position, where it is empty.

Compositional interpretation is exact and source-bound: for a given width use,
model symbols are n,Q_0..Q_w,B_0..B_(w-1),L_0..L_w, with initial Q_0=n,L_0=0
and n<2^w. Node i instantiates peel at n=Q_i,C=capacity, constructing
Q_(i+1),B_i. It instantiates link i at n=n,q=Q_i,h=Q_(i+1),b=B_i,l=L_i;
its low result defines L_(i+1)=A*B_i+L_i. The previous output supplies the
current prefix bound and reassembly relation. The peel's q<C supplies the
next quotient capacity. Its bit alternative is not assumed beforehand.
At i=w-1 the quotient is <1; chain.zero identifies it with zero.

At **every** bit position i, the link and peel outputs specify the projection
n = 2^(i+1)*Q_(i+1) + 2^i*B_i + L_i, with high quotient below
2^(w-i-1), B_i<2 and binary, and L_i<2^i. For neighboring positions, the exact
two-bit windows are (Q_i,Q_(i+2),B_(i+1),B_i) and
(Q_(i+1),Q_(i+3),B_(i+2),B_(i+1)), with the recorded peel connecting them.
No missing 2^i split summaries or slices are assumed; one generic peel is
reused. The w=1 and final two-bit-window boundaries have no nonexistent next
window. Odd widths follow the same complete successive levels, not rounded
or midpoint-only coverage. P47's balanced trees remain available separately.

This graph is an explicit **aggregate-open composition plan**, not a joined
kernel derivation. No full unique decomposition is assumed. The actual joined
existential chain, full weighted sum/reassembly, arbitrary global point-
projection uniqueness and composition of all overlapping windows must still
be checked. Chunk roots provide the small statements needed for that work;
they do not silently promote graph rows into proved states.

## Bindings and controls

Read-only P39/P47 enforce compiler.trc SHA256
1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff, all original
module digests and exactly 250 original part boundaries. They retain exact
manifest, concatenated part bytes and original lengths. `bindings.trc` reuses
the public generic P39 mapping schema `trame.division-bindings/1`, intentionally
unchanged. Source snapshots retain original bytes, not normalized text.

Input roles first contain P47's exact input closure (including its public
manifest/guide, P39 guide, specifications and declared helper-source files),
then P61's local manifest and guide and every source selected by the P61 local
manifest, in group/file order. Some read-only helper paths are captured twice;
these are distinct role-local snapshots of the same frozen files, not aliases
for a proof or a substituted authority. Every consumed byte is actually bound.
The local manifest is parsed from its retained snapshot, not an unbound reread.
Owned path copies survive asset/tool parser teardown; frozen byte owners stay
live throughout emission.

`problem.trc` is the actual bare Artifact list, each reference containing exact
computed bytes/name/SHA256. Unique lowercase input-N role IDs map separately
to paths and snapshots; names begin/end letter/digit, internal hyphens and
length <=96. Derived roles follow inputs: bindings, inventory, widths,
dependencies, chains, open, and **goals last**. No circular problem/derivation
or verdict reference is included. Generated records are canonical compact,
sorted map keys, shortest atoms, one-space separators and **no final LF**.
New maintained files are LF-only UTF-8 without BOM. No generated class files
or proof artifacts are committed.

Supplied controls (not executed here) check the small fixed root order, exact
named-H/closed-B matching, complete local-H classification, no missing/forward/
cyclic dependencies, real path/role survival after parser drop, every graph
level/capacity/link and terminal leaf, deterministic actual roots/graph,
the graph's exact peel/pair/neighbor/link prerequisite descriptions and their
agreement with named H positions and closed dependency conclusions,
no generated final LF and the exact high-limb terminal weight. The reused
frozen reader independently verifies all 250 original bytes/digests. Owner
must additionally check graph instantiations and every result artifact,
regenerate twice in fresh destinations, sort-check exact kernel sequents,
run negative source/pin/manifest cases and prove each root before crediting it.

`open.trc` preserves every kernel proof and named-premise discharge, exact
instantiation validation, full joined existence/uniqueness/reassembly,
arbitrary global projection uniqueness, aggregate neighbor composition,
Word/uint/sint and signed bit bridges, eager validity, actual execution/safety,
reachability, native lowering and host executable provenance. Nothing here
marks callers, real source states, original operations or physical artifacts
verified. No new trusted rules, imported derivations or fabricated results.
