# Adjacent projections and finite prefix reconstruction (P85)

Independent `!s2` library + command. P79/P61/P47/P39 input, typed census,
projection relation, formatting and binding helpers are reused read-only.
No derivations, producer internals, new trusted rules, named-lemma hypotheses,
Word correspondence or execution claim. All roots and instantiation gates
remain open. No build/test has been executed by this author.

## Build and run

Use this directory's quoted-path `tools.trc` only as scratch
`bootstrap/host/tools.trc`, preserving the original host manifest. With an
independently bound startup reading the selected scratch source closure:

```text
start build projection_chain_obligations PRIVATE/projection_chain_obligations.exe
start check projection_chain_obligations PRIVATE/projection_chain_obligations.exe <ProjectionChainInputPin>
```

The input pin belongs to this exact program/manifest/source packet, not P79's
pin or an executable hash. Run the resulting tool from the original frozen
source root; REPO may be `.`:

```text
PRIVATE/projection_chain_obligations.exe controls REPO
PRIVATE/projection_chain_obligations.exe emit REPO DIR
```

DIR must not exist. Source/goal preparation precedes output creation. Retain
partial output after I/O failure and retry in a fresh destination. Zero exit
means development completion, never proof checking/admission. Usage returns 2;
recovery diagnostics retain input, I/O and unresolved resource distinctions.
Keep exact commands/settings, frozen inputs and tool/product identities,
start/end/stage durations, exits, diagnostics and final artifact evidence.

## Exact adjacent-projection contract

Let `N_j=[toZ [v j]]`, `J(t)=[z 't']`, and
`E(x,y)=[and [le x y] [le y x]]`. For every position i use exact single
integer literals A=2^i and T=2^(i+1). P79's relation is reused exactly:

```text
R_i(n,q,b,l) =
 [and E(n,[add [mul J(T) q] [add [mul J(A) b] l]])
      [and [lt b J(2)] [lt l J(A)]]]
```

For every i=0..M-2, where M is the maximum discovered integer/mask width:

```text
id = projection.adj.i<I>
D = [Nat Nat Nat Nat Nat Nat Nat]  (oldest-first n,q,b,l,Q,B,L)
H = [R_i(N_6,N_5,N_4,N_3) R_(i+1)(N_6,N_2,N_1,N_0)]
B = [and E(N_5,[add [mul J(2) N_2] N_1])
         E(N_0,[add [mul J(A) N_4] N_3])]
```

This relates **arbitrary actual mathematical decompositions of the same n**
at successive positions. It does not assume a link theorem, named uniqueness
lemma, chosen algorithm, supplied bit bound beyond the exact R hypotheses,
or a Word-to-Nat interpretation. There is no unproved 'link theorem' in H.
The high and low compatibility conclusions are both present. Position zero
and the final pair (126,127) at width 128 are retained. The highest threshold
is exact 2^128, not a truncated host/Word128 quantity.

## Exact full finite telescoping contract

For each distinct actual unsigned/signed integer operand/result width or
nonzero literal low-mask width w (union of P47's raw integer-width and
low-mask-width sets), emit two mandatory singleton roots. This includes 1 and odd actual mask
widths; unused midpoint-only widths are not silently substituted for them.

```text
ids = projection.prefix.w<W>.forward, projection.prefix.w<W>.reverse
D = [Nat [Map Nat Nat] [Map Nat Nat]]  (oldest-first n,r,b)
```

Write `r_j=[toZ [read [v 1] [n 'j']]]` and
`b_j=[toZ [read [v 0] [n 'j']]]`. Indices j are exact Nat literals,
not machine indices or free program variables. H is the following ordered
**flat list**, without omitted digits or hidden induction:

```text
Forward:
H[0]   = [le r_0 J(0)]
H[i+1] = [le r_(i+1) [add [mul J(2^i) b_i] r_i]]  for every i=0..w-1
H[w+1] = [le N_2 r_w]
B      = [le N_2 Sum(0,w)]

Reverse:
H[0]   = [le J(0) r_0]
H[i+1] = [le [add [mul J(2^i) b_i] r_i] r_(i+1)]  for every i=0..w-1
H[w+1] = [le r_w N_2]
B      = [le Sum(0,w) N_2]
```

Forward takes exactly the LEFT inequality of every former E hypothesis and
conclusion. Reverse takes exactly the RIGHT inequality, with the original
hypothesis order unchanged. These are stronger implications than simply
splitting the conclusion under the full former E context. Both directions are
mandatory: under the original E premises, their two conclusions combine into
the original complete equality with no new premise. No digit or endpoint is
omitted. Each direction is designed for one `lin` over all w+2 direct `hyp`
premises, coefficients all 1 and slack zero, with no equality projections.
This describes a proof route, not a generated or accepted derivation.

Sum(a,z) has exactly the leaves `[mul J(2^i) b_i]` for a<=i<z.
A singleton is its leaf, not a zero-padded expression. Otherwise split at
mid=a+floor((z-a)/2) and emit `[add Sum(a,mid) Sum(mid,z)]` recursively.
The sum tree is balanced, including odd widths, so expression depth is
logarithmic. H is flat (constant container nesting), not a 128-deep conjunction.
The context remains three variables even at width 128, rather than 257
individual accumulator/digit variables.

The update order `2^i*b_i+r_i` deliberately matches the adjacent theorem's
low-prefix conclusion exactly; no unchecked commutativity rewrite is hidden
in the interface. All maps and digits are Nat-valued. Bit bounds are neither
needed nor assumed for this **algebraic reconstruction**. Every update is a
premise about consecutive accumulators; the target balanced sum is never
assumed as a premise. The zero base and the connection of the final accumulator
to the same n are explicitly pinned. With w=1 there is one digit, three H
entries and a singleton sum; w=3 has all three updates and an unequal balanced
split; w=128 has all 128 updates and 130 H entries.

This does not prove that coherent maps exist for real source values. Applying
all point witnesses to these maps, obtaining the zero base/final n from the
P79 relations/endpoints, deriving bit bounds and transferring actual source
operands remain explicit instantiation/correspondence gates. It is not a
hypothesis that n already equals the desired weighted sum. Every root must be
proved independently; no P79/P61 derivation is imported.

The authorities are design/spec/12-proof-kernel.md for typed Nat/Map/read/toZ,
Int arithmetic and paired order, and design/spec/03-systems.md for source
bitwise/shift validity. No quotient primitive, equality inference extension,
normalization oracle or new trusted rule is introduced.

## Shards, finite source coverage and package

Adjacent roots come first in increasing i, at most eight roots per shard.
For M=128 the last adjacency shard is [120,127), not [120,128).
Then prefix roots appear in increasing **actual** width, with forward and
reverse in two separate mandatory singleton shards, immediately consecutive
for each width. Each shard is an unwrapped `!1 [[id [D H B]] ...]` goals file and its
own exact bare Artifact-list problem. Goals role is always last. Keeping the
larger prefix contexts separate avoids unrelated roots bloating that problem.
Actual proof byte/arena cost, especially the 130-H width-128 root, remains an
unvalidated budget gate: no claim that a derivation fits follows from its goal
file fitting. The source contract is not weakened to hide that risk.

Shared artifacts are stored once. Flat filenames are shard-S-goals.trc and
shard-S-problem.trc. `manifest.trc` (trame.projection-chain-package/1) rows are
`[shard,kind,first,past,problemPath,problemArtifact,goalsPath,goalsArtifact]`.
For adjacent, first/past are the exact half-open i range. Prefix kind is
`prefix-forward` then `prefix-reverse`; both numeric fields are the exact width
w, and each goals file contains its sole direction-specific root.
The index is unresolved and excluded from shard problems to avoid cycles.

P47's complete original typed inventory and widths are retained. No cold site,
Boolean/open case, exact original part/function/block/site ID or byte span,
operand/result type, literal/local linkage or high limb is discarded. P79's
exact use extraction feeds `coverage.trc` (trame.projection-chain-coverage/1).
Its rows are `[inventoryOrdinal,kind,operandIndex,width,adjFirst,adjPast,[forwardId,reverseId]]`,
kind operand/result/mask; adjFirst=0, adjPast=width-1. Thus every consecutive
pair inside each precise use is linked, and its complete width points to the
matching pair of mandatory prefix roots, forward first. Width 1 correctly has
an empty adjacency interval [0,0) but both nonempty prefix-direction theorems. This is a finite exact range link, not proof by
an aggregate count. Bool/unsupported cases retain explicit original statuses,
without an invented integer interpretation or silently dropped source row.

## Actual inputs and canonical bindings

Read-only frozen helpers require compiler.trc SHA256
1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff, all original
module digests and exactly 250 original part boundaries. They capture the
entire original source/typed partition, not optimized or generated producer
outputs. No source binding refresh is performed.

Inputs reuse P79's exact helper closure, then append this local manifest,
guide and every local-manifest-selected source. All consumed files are bound
with computed sizes/SHA256 and retained exact input-N.bin snapshots. Some
read-only helper files occur under several role-local snapshots, intentionally
preserved. The local manifest is parsed from its retained snapshot. Owned path
copies survive parser teardown; frozen byte owners stay live throughout.
A capacity limit refuses the run rather than omitting a dependency.

Shared bindings reuse trame.division-bindings/1 and shared role/path tables
reuse trame.point-roles/1, both public generic helper schemas. The former pins
all 250 `[part,path,begin,end,sha256]` entries plus original role/path/snapshot
mapping; the latter maps all input/shared/shard roles to actual package paths.
Those schema names import no old mathematical verdict. All previous scopes
remain unchanged. Each problem orders input Artifacts, then bindings,
inventory, widths, coverage, open, roles, and this shard's exact goals last.
No problem/derivation/verdict identity is circularly included. Artifact names
are distinct role-local lowercase/digit/hyphen IDs, begin/end letter/digit,
<=96 bytes; never file paths. Package problem roles are problem-S.

New files use LF-only UTF-8 without BOM. Original snapshots preserve exact
bytes and line endings. Generated records use independent canonical emission:
sorted map keys, shortest atoms, one-space separators and **no final LF**.
Bare arrays use r_parse_data; named mappings/manifests use r_parse_record.
No generated class/proof outputs belong in Git. Startup/executable, hashing,
OS and host-adapter provenance remain explicit trust inputs.

## Supplied controls and remaining work

Controls (not executed here) cover exact adjacent H from P79 and an independent
position-zero B shape, first/final adjacency ranges, map sorts and all prefix
base/update/endpoint entries in both directions, widths 1/3/128, balanced-sum conclusion, zero and
out-of-range widths, missing roots, high-limb threshold, real helper-path
survival, complete raw/mask width selection, gap/overlap/duplicate and missing-direction rejection,
deterministic goal bytes and goals-last actual Artifacts. Direction checks
compare every H/B entry directly against the corresponding LEFT or RIGHT
component of the former E, independently of the direction formatter. Controls
also require immediate forward/reverse adjacency and both exact use-link IDs. Frozen-source reader
controls retain original-part integrity; owner must still reconcile the full
coverage ranges, verify all role/path/Artifact/index bytes and all final roots.

Owner replay should build/check with this program's input pin, run controls,
emit twice to fresh destinations, compare exact bytes and independently check
sorts, every scoped hypothesis and all derivations within unchanged budgets.
Preserve failures; no successful generator run is a proof or admission result.
`open.trc` keeps all kernel proofs, coherent map existence, base/endpoint/digit
facts from actual projections, exact use instantiation, Word/Nat/Int bridges,
single-vector assembly, eager validity, state validity/reachability, execution,
native lowering, proof budgets and host executable provenance unresolved.
