# Checked-arithmetic obligations: local compiler slice

Independent source-definedness obligation extraction, not P33 source/target
correspondence. No derivations, producer artifacts, generated compiler-specific
records, new kernel rules, or evaluation engine are supplied. This directory
is the complete write scope. The shared host manifest and design stay unchanged.

## Run and freeze

Build the `arithmetic_obligations` command using the local `tools.trc`; its
`arithmetic_library` program selects the standalone library without an entry.
All group/program identifiers use underscores, and every source path is quoted.
The library entry is `ao_prepare(c, manifest, runner, first, count, reconstruct)`;
`runner` is supplied explicitly, so the library does not depend on CLI argument
services. `ao_bundle_drop` releases a successful returned bundle.
A build owner may copy this manifest to a scratch `bootstrap/host/tools.trc`
while selecting sources from the original root. Do not replace the original
shared manifest. Run the resulting executable **from the original source root**.
Use the same exact executable for generation, comparison, checking and controls:
its complete bytes are a dependency. Changing the executable changes the problem.
No executable is shipped here. `TOOL` below denotes that locally built executable;
`OUT` denotes a new, otherwise unused scratch directory outside tracked outputs.

```text
TOOL generate compiler.trc OUT 0 1
TOOL compare compiler.trc OUT 0 1
TOOL check compiler.trc OUT 0 1
TOOL controls compiler.trc OUT 0 1
```

The first command writes nine files, none containing a proof. `compare` separately
reconstructs every arithmetic model from original source, compares all nine
complete byte strings and makes no proof claim. An independent proof author must
supply `OUT/derivation.trc` before `check` or `controls`. These two commands require
exactly ten ordinary files and invoke the existing `r_verify_derivation`; they
never trust submitted source graphs or accept an artifact merely because a
candidate supplies its digest. All inputs are reread with original file identity
and complete-byte comparisons before reporting success. Output writes are fresh,
flushed by the public file API and reread. No in-place overwrite or cleanup occurs.

`FIRST` is a zero-based **shape** index, `COUNT` is 1 through 32. The half-open
interval `[FIRST,FIRST+COUNT)` must fit the independently reconstructed catalog.
The first `generate` provides the full catalog for selecting useful later shards;
each new shard uses a fresh directory. Canonical decimal arguments only. No shard
may omit a goal within its selected interval. Distinct proofs can cover distinct
shards without repeating every site. Every shard still binds the entire original
compiler and the entire inventory/catalog. There is no automatic proof search.
An unproved/failed shard remains unresolved, not a compiler fault finding.

The P254 integration rebind at `f4f25c8` is static only: no build, test or proof
replay was performed for these installed inputs. The owner must build and check
both program selections, run generation/comparison, obtain independently supplied
derivations, then check every selected shard and run controls on the exact final
integrated bytes. Historical receipts do not validate this changed problem.

Keep the admitted startup executable, local host manifest, ordered source packet
and resulting product pins distinct. The host `build` optional `INPUT-SHA256`
pins its selected input packet, not `compiler.trc` or the resulting executable.
Retain the actual host build/check receipts and product byte count/SHA256 for
both `arithmetic_library` and `arithmetic_obligations`; use the checked command's
unchanged executable for all obligation commands. No numerical build/product pin is
claimed here before that build. A closed replay requires the exact regenerated
problem, all ordered selected roots and their complete derivation-node closure
under the installed kernel; successful build/check or `compare` is not that replay.

## Frozen originals and artifact roles

Only root `compiler.trc` is accepted, SHA256:

```text
d2ee4b6c172ed333afaa41e7fc5d9e0fd550749c73cbf964fdca4fcc646ce487
```

This installed manifest is 33,242 bytes and names 250 original parts totaling
3,335,868 bytes. The P254 read-only closure audit recomputed every member SHA256
and byte length and found all manifest digests matching. The 36 source files
selected by the local host manifest were also read and hashed. The selected
host/recovery sources and five bound specification/decision files are unchanged
from the original 6080ea2 baseline. These are byte-identity checks, not typed inventory,
semantic correctness, build admission or kernel replay results. No historical
shape/site count or checked derivation is carried forward by changing this pin.

The current shared host manifest is 42,843 bytes, SHA256
`24fd070b11b88f2f684dc3b603ef2aaf987f5b94867d47b8ff17945f86c57f42`.
Its changed bytes are independently bound; prior packets/receipts are not reused.

Historical P239 metadata at `c3779df` bound manifest
`88d0bf88f7d8abefd6af469ab0a6b22aeb84bb7d7d8e13be493b437dd1381f18`
and 3,290,127 source bytes; its shared host manifest was 42,803 bytes, SHA256
`c7e5862785fce1e948abd6baf87cb6a789debe4dab174f21117fc55b0c42a34a`.
That static audit does not validate current inputs.

Historical P221 metadata at `1c4aebb` bound manifest
`7bd298c8aa8db62cbf556b53e48826bdd7ae3f4b8ff0d9bbe5241383db84adf7`
and 3,221,299 source bytes; that static audit does not validate current inputs.

Historical P198 metadata at `6261c95` bound manifest
`9cc4c62a0b46d5117d639b7fbed75329addbb27064a29fe1e9f092584335cefc`
and 3,214,196 source bytes. Its static audit and any historical receipts do not
validate the current installed inputs.

The public `r_read_frozen` independently parses and typechecks its complete source
closure, preserving all parts and original definitions. A second capture of each
manifest member must match the corresponding decoded byte partition exactly.
The manifest, every complete original, original partition, all listed local tool
sources, the local and shared host manifests, this contract, public systems,
evidence, kernel and format specifications, compact decision, and executing
binary are bound by actual byte count and computed SHA256. No placeholder hashes.
Inputs remain exact retained bytes, not canonicalized copies. Generated ordinary
records alone use compact canonical emission with no final LF. The stdout LF is
framing. Raw source bytes and the binary length table remain untouched.

| File | Meaning |
| --- | --- |
| `compiler.trc` | Exact copy of the original manifest, not a replacement source selection. |
| `sources.bin` | Complete originals concatenated in manifest order, with no separators or edits. |
| `lengths.bin` | Original part byte lengths, little-endian u64, one per module. |
| `inventory.trc` | Every original checked add/sub/mul, including dead/cold/unreachable sites; excluded opcode counts and exact division/remainder locations. |
| `shapes.trc` | Full first-occurrence-ordered list of `[goal-id [D H B]]` entries, before shard selection. |
| `selection.trc` | Exact shape interval. |
| `roles.trc` | Separately pinned role/path table, described below. |
| `goals.trc` | The selected contiguous slice of `shapes.trc`, in exact order. |
| `problem.trc` | Existing kernel Artifact list, with exact `goals` role last. |

Artifact names are role IDs, never paths: `source-manifest`, `source-0` etc.,
`tool-0` etc., `local-host-manifest`, `shared-host-manifest`,
`arithmetic-contract`, `systems-specification`, `evidence-specification`,
`kernel-specification`, `systems-format`, `compact-decision`, `runner`,
`source-blob`, `source-partition`, `inventory`, `shapes`, `selection`,
`role-paths`, `goals`. They are distinct lowercase ASCII letters/digits/hyphens,
start/end with a letter/digit and are at most 96 bytes. The separately pinned
`roles.trc` is `!1 [[role input relative-path] ... [role generated filename] ...]`.
Input paths resolve from the original root, generated paths from `OUT`.
The one reserved input locator `@executable` means OS argument zero; its resolved
path is retained privately in memory, never emitted as a machine-specific path.
`compiler.trc`'s output copy has the already-bound `source-manifest` bytes.
The problem container and derivation are not circular inputs to themselves.
The existing derivation format is exactly:

```text
!1 (body (nodes [...] roots [[goal-id node-index] ...]) format trame.derivation/1 problem (bytes N name problem sha256 '64-hex-digits'))
```

The proof author computes `N` and the digest from the exact selected `problem.trc`.
All nodes and roots remain subject to the installed kernel rules, complete root
order/ID/context checks, transitive-closure requirement and resource limits.

## Inventory, identities and deduplication

Historical context only: a read-only textual scan of the original `6080ea2`
manifest (`1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff`)
found 1,981 `[add]`, 396 `[sub]`, and 424 `[mul]` operations: 2,801 total, plus
31 `[div]` and 20 `[rem]`. These lexical counts are **not** an executed inventory
receipt and are not counts for the installed manifest above. Regenerate its full
typed inventory and shape catalog; do not reuse historical indices or counts.
Runtime inventory walks all functions, blocks and steps of
the independent typed graph; it never consults reachability, profile heat, a
producer's claimed site list or another proof component. No count is used as a
safety premise. A complete first pass records every checked-site identity and excluded opcode
count before a second pass performs any mathematical shape deduplication.

The `rows` field contains:

```text
[site-ordinal shape-index goal-id location [function-name block-name site-name]
 opcode source-type-code operand-tuples variable-bindings]
location = [part function-index block-index step-index begin end block-begin block-end]
operand-tuple = [source-type-code local-register-or-none literal-low literal-high]
variable-binding = [domain-slot local-register source-type-code producer-step-or-none
 result-slot definition-begin definition-end discovery-depth origin equation-H-index-or-none]
```

All ordinals are zero-based. Byte spans are half-open offsets into that original
part, not a linked source, normalized spelling or target instruction stream.
`none` is the unsigned sentinel 18446744073709551615, not a free variable.
For block parameters, `result-slot` is the parameter ordinal; its exact original
binding is identified by the part/function/block and that ordinal. The definition
span is `none` in this case; the original block span and full bytes are retained.
For results the exact original defining step, result ordinal and complete step
span are recorded, even for opaque multi-result calls. Literal source spelling
is retained in the original site/definition bytes, not inferred from a name.
The root operand tuples separately preserve type, register aliasing and exact
128-bit literal limbs. Source type codes are the unchanged recovery codes:
bool=1, ptr=2, u8/u16/u32/u64/u128=3..7, i8/i16/i32/i64/i128=8..12.

Shape IDs are `arith-` followed by SHA256 of the entire canonical `!1 [D H B]`
byte string. Deduplication keys are the **full bytes**, not hash equality alone;
a digest collision of distinct shapes is refused. Variable discovery order,
ordered domains, all hypotheses, exact literal values, signed bounds, arithmetic
operator, same-value aliasing, prior equations, and both conclusion bounds all
participate. Each original site retains its own full instantiation. Equivalent
but differently written formulas are not silently identified by algebra.
No syntactic identity is counted as a proof.

## D / H / B and premise origins

`D` is the ordered list of `Int` or `Bool` sorts for the discovered local value
cone. Discovery starts with left then right root operand; a local is registered
before recursively visiting its producer. Literals create terms, not domains.
The domain slot is **not** a de Bruijn index: `[v (len(D)-1-slot)]` names its value.
Aliased registers share a slot; distinct source locals never alias merely because
their names match elsewhere. No target result or future definition is in `D`.

`H` first contains lower then upper integer type bounds for every `Int` slot in
slot order (no range hypotheses for Bool). It then contains one exact equation
for each expanded producer in slot order. Bindings identify each equation's exact
H index. Range indices can be recovered by counting the two entries of preceding
Int slots. Origins and dependency limits are not erased by deduplication:

* Parameter ranges describe arbitrary well-typed values at that block. No caller,
  predecessor, loop invariant, reachability or profile fact is assumed. The precise
  missing origin is `block-parameter-context-missing` at that binding.
* Earlier result ranges describe values **only after successful execution of the
  prefix**. They do not prove that earlier operation is safe or that control can
  reach this point. Opaque load/call/bitwise/shift/conversion results supply only
  their type range, never an invented function postcondition.
* Earlier checked add/sub/mul equations use exact mathematical `add`, `sub`, `mul`
  and carry `checked-arithmetic-successful-prefix-bridge`. They are conditional
  source-semantics premises, not assumptions that the target checked site is safe.
* Numeric cast equality is expanded only where the complete source type's range
  fits the target (same signedness, nondecreasing width; unsigned to strictly wider
  signed). This exposes useful narrow ranges without proving new cast obligations.
  Other casts remain opaque with `cast-range-bridge-not-modeled`.
* Local integer/bool comparisons and selections use exact comparison terms and
  `ite`, preserving actual register use. Bool and/or/inv/xor use logical terms;
  integer masks are never translated into arithmetic facts. There are no imported
  branch guards, path constraints or guard-specific proofs.
* Each site expands at most eight producers and depth four, with at most 32
  discovered values. Boundary bindings record `cone-depth-four` or
  `cone-expansions-eight`; otherwise unsupported definitions record
  `producer-semantics-not-modeled`, with the exact original opcode recoverable at
  that definition. These are precise missing local constraints, not evidence that
  an execution would fault. Stopping expansion never assumes the omitted equation.

For source width/type bounds `L,U` and exact mathematical operands `a,b`,
`B = [and [le L [op a b]] [le [op a b] U]]`. Both expression occurrences are
constructed separately. The target result's declared range is **not** added to H.
Products remain nonlinear `mul` unless an operand is literally a constant; even
then no replacement or unverified linearization is made by this component.
A separate proof author may use only the installed kernel's admitted rules.
Widening-based ranges, ordering from local comparison/selection equations, and
constant-scaled arithmetic are available to that author without added rules.
No validity-restricting input preconditions are introduced.

The emitter in `model.trame` uses a forward definition search and emits terms as
text, then validates each new shape through the installed sequent type checker
and canonical byte emitter. `reconstruct.trame` independently searches definitions in reverse, validates
use/definition types, constructs separate proof-arena terms, computes bounds from
width/sign with wide arithmetic rather than the emitter's decimal bound table,
and validates sequents through the installed type checker. The paths do not call
each other's discovery, producer classification, bound construction or expression
translation. They share public typed decoding, byte/decimal formatting, origin
labels, binding serialization, inventory enumeration, packaging and hashing;
this is not a second implementation of the kernel or an independent review.

## Checked scope, unresolved scope and controls

`generated-unproved` and `regenerated-unproved` mean no theorem has been checked.
`local-shard-checked` means only that every exact selected mathematical sequent has
an installed-kernel-checked derivation. All unselected shapes/sites remain unproved.
Even a selected site's conditional theorem does not prove complete function
safety, all-prefix safety, source-to-logic semantic bridges, source-to-target
correspondence, a concrete execution, termination, reachability, memory legality,
physical behavior, or release permission. These remain unproved in every result.
All non-add/sub/mul classes remain outside this slice. Division and remainder
safety are explicitly inventoried as excluded, not silently closed or delegated
to an assumed guard. No shifts/casts/masks/guard-specific obligation family is
regenerated. No failed search establishes a defect.

`controls` first requires the externally supplied baseline derivation to pass,
then checks 14 refusals without changing source files or the submitted package:

* All nine generated files reject a one-byte mutation, including complete original
  blob, original length table, exact manifest, inventory, shape catalog, shard,
  role/path table, goals and bound problem.
* Four well-framed goal mutations change B to false, append a false H, append an
  Int domain, or change the goal ID. They recompute the goals Artifact, the entire
  problem and the derivation's problem Artifact while preserving the original
  proof body. They must reach proof checking and reject there, not merely fail a
  stale container digest. No replacement proof derivation is synthesized.
* A captured complete original is substituted in memory, then original revalidation
  must reject. It is restored and both original and submitted input sets are
  revalidated again before success.

Controls depend on an independently produced proof and must not be reported as
run until that proof and actual observations exist. Further owner validation:
refuse wrong manifest/source byte, duplicate/aliased source, missing/surplus/unsafe
package member, wrong shard, changed runner/tool/contract, duplicated/missing goal,
invalid proof rule, altered dependency and nonlinear proof without an admitted
rule. Run these with isolated scratch copies, never edited originals. Hold exact
inputs/tools fixed while comparing. Capacity limits are explicit refusals, not
partial successes: 4 MiB ordinary records, 4 MiB complete compiler source, 512
retained inputs and 64 MiB retained bytes, plus the installed proof kernel's limits.
No executable correctness, successful controls, proof closure or performance
measurements are claimed by the unrun source delivery.