# Masked narrowing obligations — P29

Independent source-bound scalar component. No proof derivations, producer
implementation, new kernel rule, release authority or execution claim.
All builds, controls and kernel replay of this delivery are **unrun by this
worker**. The supervising owner validates the frozen source batch.

P29 was originally authored against revision
`6080ea2d874b780df47a1633ca994de011b37029`, whose compiler manifest was
`1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff`.
That source scope and any results for it are historical, not acceptance of
the current compiler closure. P194 updated only the selected manifest pin and
this guide; the mathematical interpretation and open bridges are unchanged.

## Public interface and open gates

`mask_obligations emit REPO NEW_OUTDIR` reads the original source root.
`mask_obligations controls REPO` runs synthetic development controls only;
the REPO argument identifies the intended root but controls perform no repo
mutation or compiler reconstruction. A controls result is not compiler proof.

Library `mo_collect(c, typedProgram)` returns owned `[goalsBytes, siteRowsBytes]`.
The input is the independently typed program returned by `r_read_frozen` /
`r_source_decode`, not a candidate AST. Both returned byte references and their
refs table belong to the caller. The typed program lifetime remains the caller's
responsibility. The standalone command runs in one bounded process.

The manifest is fixed to SHA256
`d2ee4b6c172ed333afaa41e7fc5d9e0fd550749c73cbf964fdca4fcc646ce487`.
`r_read_frozen` checks every original compiler part against that pinned manifest,
rejects aliases and invalid boundaries, resolves imports and type-checks every
instruction, including eager operands and cold code. This is structural typing,
not proof that operations can execute without fault. Original files, signatures,
part lengths, instruction offsets and register def-use remain the subjects.
No peer obligation implementation is imported or inspected.

Every cast whose full source integer domain is not contained in its destination
integer domain is mapped. This includes signed-to-unsigned casts even when the
destination is wider. Total input-type casts are outside this component.
A supported local pattern is a cast of a single-result, earlier, same-block
integer AND result, with a typed literal mask on either side. Its unmasked
operand is not required to be a parameter: earlier computation remains open.
The mask must be exactly the low contiguous mask `2^k-1`, including k=0, with
`k < sourceWidth`. Require `k <= destinationWidth` for unsigned destinations
and `k <= destinationWidth-1` for signed destinations. Masks reaching the source
sign bit, noncontiguous masks, too-wide masks, nonliteral masks, transfers,
guards and other producers remain open with no generated range class.

**Every matched site also remains open**, even if every generated lemma is
proved. The exact missing operand-to-bit bridge is:

1. Establish existence and uniqueness of a full source-width bit decomposition
   of the actual typed unmasked operand in the actual pre-AND state, preserving
   its signed/unsigned interpretation and def-use identity.
2. Establish that each output bit of the actual typed AND equals the conjunction
   of the corresponding operand and literal-mask bits. Bits above k-1 are zero;
   low output bits equal the corresponding actual operand bits.
3. Connect the actual masked result's mathematical value to the weighted low-bit
   sum S below. For signed source types establish that the cleared sign bit
   makes this value the same nonnegative sum, not a negative interpretation.
4. Supply definedness of the operand producer and **all** earlier eager work,
   plus any required reachability, path, memory, loop and execution obligations.

These facts are NOT inserted into H, NOT silently supplied by a trusted bitwise
primitive, and NOT discharged by a solver verdict. Arbitrary already-narrowed
masked words are never used as the range domain. The decomposition lemmas are
useful necessary lower-level work, not a claim that the actual source result
has been decomposed. No gate is closed merely because output files exist.

## Precise kernel goals

Class order is first applicable cast occurrence in manifest-part, function,
block, instruction order. Classes are deduplicated by `(k, destination type)`;
every applicable original site points at its class. Source width, signedness,
mask and def-use are recorded per site, not merged into a fictitious operand.
Within a class the goal order is lanes 0..k-1, range, nonvacuity.

Let `Z(n)=[z 'n']`, with canonical exact signed decimal string n. Define
`b(t)=[ite [eq t [word 8 '0']] [z '0'] [z '1']]`.
A Word8 code of zero denotes bit zero; **any** nonzero code denotes bit one.
This covers every bit assignment (codes 0 and 1 suffice), without assumptions
that lane integers are already in 0..1. No free Bool case-split rule is needed.

`S = sum(i=0..k-1, [mul Z(2^i) b([v (k-1-i)])])`.
The empty sum is `Z(0)`. Addition is a **balanced**, ascending-position binary
tree, split at `first + floor((past-first)/2)`. Every weight and bound is an exact
Int decimal literal, through `2^128-1`. Thus k=0..127 is preserved without pruning;
transport/kernel depth 128 is respected with logarithmic sum-tree depth.

For key `mask.k<K>.t<TYPE>` (for example `mask.k8.tu8`):

* `<key>.lane.<I>`: `D=[[Word 8]]`, `H=[]`,
  `B=[and [le Z(0) [mul Z(2^I) b([v 0])]]
          [le [mul Z(2^I) b([v 0])] Z(2^I)]]`.
* `<key>.range`: `D` is k copies of `[Word 8]`, `H=[]`,
  `B=[and [le Tmin S] [le S Tmax]]`.
  Unsigned destination: Tmin=Z(0), Tmax=Z(2^width-1).
  Signed destination: Tmin=Z(-2^(width-1)), Tmax=Z(2^(width-1)-1).
* `<key>.nonvacuity`: `D=[]`, `H=[]`,
  `B=[and [eq S0 Z(0)] [eq S1 Z(2^k-1)]]`.
  S0/S1 are exactly the same balanced sum, replacing every code variable with
  `[word 8 '0']` / `[word 8 '1']` respectively, retaining the ite and products.

The output is the ordered `!1 [[id [D H B]] ...]` array. The number of goals is
the sum of k+2 over discovered classes, not a supplied count or expected verdict.
For k=0 there are no lanes, and both endpoint witnesses yield zero.
No proof derivation is emitted or bundled.

## Output and exact identities

The new destination must not exist. Files:

* `goals.trc`: the generated kernel goals above.
* `mapping.trc`: canonical `trame.mask-obligations/1` record, fields in order
  `bridge=open`, `format`, `inputs`, `sites`, `status=unresolved`.
* `lengths.bin`: exact original positive little-endian u64 part lengths from
  the typed frozen reader; no joined-source rewrite replaces these boundaries.
* `problem.trc`: exact ordered Artifact array, written last.

Every generated compact file has canonical encoding, one separator space,
minimal legal quoting, byte-sorted map keys, and no final LF. Stdout alone uses
LF framing. Original input bytes are never canonicalized before hashing.
Artifact fields are exactly `(bytes N name ROLE sha256 DIGEST)`; role names are
short lowercase ASCII letters/digits/hyphens, never paths. Counts and SHA256 are
computed from actual consumed bytes. `goals` is the exact final role.

Problem reference order:

1. `compiler-manifest`: exact original compiler.trc.
2. `part-0`, `part-1`, ...: each exact original source part in manifest order.
3. `part-lengths`: the exact bytes also written to lengths.bin.
4. `dep-0`, ... `dep-25`: the installed path list in `mo_paths`, in that order:
   six host/entry files; ten independent recovery files (core, containers,
   compact, canonical, wide, files, program, source, words, source_files);
   mask.trame, controls.trame, main.trame, local tools.trc, this README;
   original bootstrap/host/tools.trc; spec03, spec12, spec13, compact decision.
5. `mask-map`: exact generated mapping bytes.
6. `goals`: exact generated goal bytes.

The separate `inputs` list maps every original role to
`[role original-relative-path actual-byte-count]`. `part-lengths` is an explicit
generated role at lengths.bin, not a source pathname. Part index plus the bound
length vector identifies each original boundary in the frozen aggregate.
No derivation, result, problem itself or container referring to them is an input.
The mapping contains paths and spans, not a digest of itself, so no circular
identity is introduced. Every consumed source/dependency is actually bound.
The local manifest contains only paths, no self-hash. External executable,
startup provenance and exact source-packet verification remain owner duties.

Each site row is an ordered 16-item tuple:
`[part function block castSite castBegin castEnd sourceType targetType status
  classOrNull producerBeginOrNull producerEndOrNull k operandSide maskLow maskHigh]`.
Offsets are half-open original part-relative byte offsets. The cast's actual
operand and the AND's typed ordered operands are resolved by these exact bound
source spans. `operandSide` is the **unmasked** operand index, zero or one.
Absent k/operandSide use u64 all-ones (`18446744073709551615`), not a kernel
integer assumption. Unmatched sites remain in the map rather than disappearing.

Status is `open-no-direct-low-mask`, `open-mask-exceeds-value-bits`, or
`open-operand-bit-bridge-and-eager-definedness`. No status means execution proved.
When both operands are literals, the first qualifying literal in operand order
is selected deterministically; the other is still the actual unmasked operand.
The 4 MiB existing source/record bounds and typed decoder resource limits apply.
Failure/exhaustion is unresolved, never evidence of impossibility.

## Owner validation commands (not executed here)

Freeze inputs. Copy only manifest-selected files at their relative paths into a
fresh private scratch tree, and copy local tools.trc to scratch's
bootstrap/host/tools.trc. Never replace the original repo manifest. From scratch:

```powershell
& $Start build mask_obligations "$Build/mask_obligations.exe"
& $Start check mask_obligations "$Build/mask_obligations.exe" $MaskInputPin
```

Run the admitted executable against the same frozen original source root,
not scratch's replacement host manifest:

```powershell
& "$Build/mask_obligations.exe" controls $Repo
& "$Build/mask_obligations.exe" emit $Repo "$Evidence/mask_obligations"
```

`$MaskInputPin` is this program's independently established source-packet pin,
not the startup pin or a candidate assertion. Supply fresh output paths. Record
settings, identities, durations, diagnostics and statuses. Independently validate
all generated references/role paths, the complete site inventory and the exact
kernel goals. Even accepted decomposition lemmas leave the bridges open.

Authored controls exhaust 256 byte operands for masks k=0..8, exercise 64/127/128
mask boundaries, noncontiguous/high-only masks, signed/unsigned direction, exact
128-bit bounds, typed same-block positive/negative AND/cast probes, zero masks,
OR substitution, too-wide masks and invalid typed literals. They check canonical
goal encoding and role IDs. They are public synthetic development controls, not
compiler-site execution, full kernel replay or a hidden trial. No fixture files
are rewritten. This delivery has not run them.

## P194 selected-closure integration review

At P194, static local verification matched compiler.trc's 33,242 bytes and SHA256
`9cc4c62a0b46d5117d639b7fbed75329addbb27064a29fe1e9f092584335cefc`,
and all 250 ordered source-part hashes: 3,214,196 source bytes at that review.
These are historical observations of that selected closure, not
hardcoded inventory limits or site/class/goal totals. Every site's eligibility,
first occurrence and class remains derived by the unchanged typed collector;
current measured totals and all execution/replay results belong to the owner.

All consumed source parts, exact original partition lengths, selected transport
dependencies, original host manifest and local source/manifest/guide bytes are
still captured dynamically under the unchanged ordered roles. No old publication
hash admits changed dependency bytes. Rebuild/admit the current selected source
packet, establish a new program-specific input pin, and regenerate all four
outputs in a fresh directory. This metadata change alters exact input/problem
identities; neither old generated artifacts nor previous proof results transfer
automatically. No logic, target, typing, eligibility, scope, cap, role or bridge
is weakened. No builds, tests, Trame/proof execution or Git operations were
performed by this worker for P194.

## P219 installation metadata refresh

At P219, compiler.trc was 33,242 bytes with SHA256
`7bd298c8aa8db62cbf556b53e48826bdd7ae3f4b8ff0d9bbe5241383db84adf7`;
all 250 ordered part hashes matched. The 26 installed dependency inputs were
also hashed. Those historical byte-identity checks
are not build, typing, control, proof, coverage or execution results, and provide
no current site/class/goal totals. Low-mask semantics, first-occurrence order,
every cast/class and unsupported-site record, eligibility, typing, roles, caps,
formulas and open bridges are unchanged. Historical P29/P194 disclosures apply
only to their original inputs.

Rebuild/admit with a new program-specific source-packet pin, then regenerate all
four outputs against the same frozen repository in a fresh directory, following
the commands above. Prior outputs and proof results do not transfer to changed
identities.

## P237 installation metadata refresh

At P237, compiler.trc had SHA256
`88d0bf88f7d8abefd6af469ab0a6b22aeb84bb7d7d8e13be493b437dd1381f18`,
33,242 bytes and 250 ordered parts totaling 3,290,127 source bytes; all part
hashes matched. The original host manifest was then 42,803 bytes, dynamically
hashed under the existing dep-21
role. No formula, eligibility, first-occurrence order, class/cast coverage,
unsupported-site record, premise, cap, ABI or open bridge changes. These are
byte identities, not new build, control, proof or execution results.

Rebuild/admit and regenerate all four outputs using the commands above with a
fresh program-specific source-packet pin and output directory. P29/P194/P219
observations and prior outputs/results remain scoped to their original inputs.

## Current installation (P252)

The installed compiler pin above identifies 33,242 bytes and 250 ordered parts
totaling 3,335,868 source bytes; all part hashes match. The original host manifest
is 42,843 bytes and remains dynamically hashed under dep-21. This metadata-only
refresh leaves low-mask semantics, all class/cast and unsupported-site coverage,
first-occurrence order, formulas, premises, eligibility, caps and open bridges
unchanged. Byte-identity checks are not new build, control, proof or execution
results. Rebuild/admit and regenerate all four outputs as above with a fresh
source-packet pin and output directory; earlier disclosures/results remain
scoped to their historical inputs.
