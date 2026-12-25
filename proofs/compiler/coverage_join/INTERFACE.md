# P71: exact local-coverage data join

Author-frozen sources, not built or tested by the author. No proof derivations,
new trusted rules, producer imports, generated outputs in Git or release
claim. Only this directory is writable. Existing independent P33, P46, P49,
P50, P53, P54, P52 and P59 libraries are selected read-only by tools.trc.

## Commands and owner validation

Copy the selected closure to scratch and this local tools.trc to scratch's
bootstrap/host/tools.trc; leave the original host manifest unchanged. Build and
check from scratch with separately admitted, program-specific input pins:

```text
BOUND_START build coverage_join NEW_TOOL
BOUND_START check coverage_join NEW_TOOL COVERAGE_JOIN_PROFILE_0_INPUT_PIN
BOUND_START build coverage_join_cases NEW_CASES
BOUND_START check coverage_join_cases NEW_CASES COVERAGE_JOIN_CASES_PROFILE_0_INPUT_PIN
```

Run the admitted products from the original frozen repository root:

```text
NEW_TOOL dependencies NEW_DEPS.trc
NEW_CASES
NEW_TOOL generate compiler.trc CODE NEW_DEPS.trc FAMILY_PARENT NEW_DIRECTORY
NEW_TOOL compare compiler.trc CODE NEW_DEPS.trc FAMILY_PARENT DIRECTORY
```

Generate requires a fresh output directory. Compare independently regenerates
all seven output files and requires a closed directory with exact bytes.
This component has no reconstruction-only mode. CODE is separately selected
complete raw TCODE01, not a fragment or a supplied site list. The original
compiler.trc SHA-256 must equal
1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff.
Recovery r_read_frozen authenticates all original modules, preserves manifest
and little-endian u64 part lengths, types the entire source, and reconstructs
the complete words. P59 si_inventory checks actual CODE equality, separately
decodes the full stream through EOF, and retains every original/target opcode,
operand, result, span and cold site. No supplied coverage count is accepted.
The total site count is derived, not pinned to an advertised census.

## Selected component input contract

FAMILY_PARENT contains seven independently generated, flat bundle directories:

```text
scalar/       P33 scalar_steps
conversion/   P46 conversion_obligations
logical/      P49 logical_steps
shift/        P50 shift_step_obligations
pointer/      P53 pointer_steps
division/     P54 division_steps
memory/       P52 memory_steps
```

Use the original output directory contents, not a renamed subset. Each folder
contains manifest.trc plus exactly its artifact/path inventory from roles.trc:
originals.bin, partition.bin, compiler.trc, dependencies.trc, generator.bin,
code.bin, sites.trc, shapes.trc, roles.trc, and ordered goals-N.trc/problem-N.trc
pairs. Logical additionally has runtime.bin and runtime-parts.trc before the
pairs. Pointer additionally has ordered join-goals-N.trc/join-problem-N.trc
pairs after the primary pairs. All role IDs and paths must match their emitted
flat spellings; numeric shard ordinals start at zero without gaps. Pointer
primary and adjunct pair counts must agree. No orphan problems, extra files,
duplicate roles, unsafe paths, aliased files, wrong profiles or non-open
manifest statuses are permitted. Manifest and roles bytes may retain their
legal received encodings; identities are computed from those exact bytes.

Every artifact length and SHA-256 is recomputed, including dependency bytes,
executing peer binary evidence, roles, goals and problems. The peer generator
binary is evidence only: it is not executed or trusted by this join. Its
manifest metadata, including gates/mode/unproved fields, remains in the output
and its exact received manifest is pinned in inputs.trc. The dependency/runtime
artifacts of peers are bound as evidence, not admitted as semantic authority.
The join's own selected source/document closure is independently read and
hashed each run as trame.coverage-join-dependencies/1, with ordered rows
[path [byte-count sha256]]. Duplicate physical dependencies are rejected.
No cross-run cache or supplied hash assertion substitutes for reading bytes.

## Exact membership and goal catalog

For each family the existing independent public walker regenerates sites.trc
and shapes.trc from the same frozen typed program and actual selected CODE.
Both must equal the supplied artifact bytes exactly. This deliberately strict
protocol requires the canonical writer output; it does not normalize or
rewrite a received artifact. P33 supplies full scalar/pointer outside-profile
rows; P53 supplies all EQ/SELECT rows, including outside-pointer-profile.
Logical includes every lane, with aliases/literals and Boolean versus wide
membership exactly as its writer specifies. Pointer components, division's
nested full inventory, conversion widths/signedness, shift generalization and
memory byte profiles are retained unchanged. Unsupported signatures remain
explicit unresolved rows, never proof credit.

The merge visits every actual instruction in typed source order. Computations
op8..32 have exactly one primary family: DIV/REM to division, SHL/LSR/ASR to
shift, logical op19..22 to logical, OFF/POS to pointer, CAST/BITS to conversion,
LOAD/STORE to memory, and remaining arithmetic/comparison/SELECT to scalar
except pointer EQ/SELECT to pointer. Membership in another family is rejected;
explicit outside-profile rows in that family are retained. The required
primary row must exist even when its signature is unresolved. Rows are joined
by exact first-word index after whole-row regeneration checked original
function/block/site/destination/opcode/qualifier, original spans, operands and
shape identities. Extra, omitted, duplicate, stale and reordered rows fail.
No dead/cold exemption, reachability inference or count-only census is used.
CALL opcode33, RETURN opcode3, GO opcode4 and IF opcode5 remain explicitly open.

Every consumed goal shard must be a nonempty bare !1 [[id [D H B]] ...] list
with at most 16 roots. Exact regenerated class IDs must occur once, in order,
across primary shards; pointer adjuncts have a separate exact ID sequence.
Memory requires its actual defined-fault/effects-frame and, for byte widths
at least eight, both sides' per-byte readback roots, plus its offset companion.
Problems must be exact ordered arrays of the actual nine non-goal roles
(eleven for logical), then the role named goals last, with exact byte counts
and hashes of the corresponding consumed goal file. No verdict/derivation or
circular problem role is admitted. Root expressions are structurally checked
for [D H B] shape but NOT regenerated or kernel-checked by this data join;
every catalog link says statement-and-kernel-unverified. A substituted
statement with the same ID cannot gain correctness credit from this output.

## Output records

Seven closed output files:

- joined.trc: trame.compiler-coverage-join/1, status open.
- source-sites.trc: exact P59 complete source/target inventory.
- inputs.trc: [family file [byte-count sha256]] receipts for all seven manifests
  and every consumed family member, plus selected manifest/CODE.
- dependencies.trc: freshly recomputed join source/document closure.
- generator.bin: exact executing join binary evidence.
- roles.trc: separately pinned role/path table, including its own path.
- manifest.trc: lengths/SHA-256 of those six artifacts, status open.

joined.trc has byte-sorted map keys families, format, sites, status, unproved.
Family rows are positional:

```text
[family [[received-manifest-key value] ...]
 class-catalog [[class-id [goal-link ...]] ...]
 adjunct-and-goal-catalog [goal-link ...]]
goal-link = [root-id goals-role goals-file [bytes sha256]
             problem-role problem-file [bytes sha256]
             primary-record-only|open-adjunct-record-only
             statement-and-kernel-unverified]
```

The complete goal catalog also retains unassigned companion roots. Site rows:

```text
[derived-ordinal first-word module function-begin function-index block-index
 block-ordinal source-site opcode qualifier source-begin source-end
 destination-or-null primary-family-or-null site-status
 [[family row-status exact-original-family-row [class-id ...]] ...]]
```

Class IDs resolve through that family's class catalog; full links are shared
there, not repeated at every site. site-status is local-profile-data-only or
open-control-call-return; row-status is matched-local-signature or
explicit-outside-or-unresolved-profile. These are DATA labels, not acceptance.
Source spans are half-open offsets in the exact original module. Exact typed
operands/results and separately decoded target operands remain in the full
P59 inventory and original family rows. Machine-emitted new records use
minimal quoting, one space separators and no final LF. Original subjects,
received hashes and input encodings are never changed.

## Controls, limits and remaining gates

coverage_join_cases exercises positive ordered row iteration, exact word
matches, optional outside-profile rows, correct profile and paired-role order;
negative duplicate/stale/omitted/truncated rows, wrong family profile, orphan
problem/goal and reordered/skipped shard IDs. It uses no candidate or real
compiler execution and grants no proof verdict. Owner end-to-end negative
checks should alter a copied sites/shapes record, update its external pins,
then require generate rejection by exact regeneration; repeat for wrong
profile, omitted/extra row, duplicate row, incorrect goal ID and problem role
order. Compare must reject any changed output byte or missing/extra file.
Never mutate the original source or a verified bundle in place for controls.

Bounds are fail-closed: source/parser/dependency/problem/goal record 4 MiB,
consumed artifact/output 64 MiB, input receipts 16 MiB, up to 16,384 peer
artifacts, 65,536 shapes and 131,072 root identities per family. Row scanning
avoids parsing a potentially large entire sites file; each small row is parsed
with the recovery parser and its borrowed input outlives that parser. Selected
peer walkers serially rescan the complete stream: this is deliberate reuse,
not a new decoder. No timing/allocation claim is made; owner must measure the
actual integrated run within available memory. All attempts stop on resource
or unsupported-profile failures rather than accepting a partial join.

OPEN: exact goal-statement admission and kernel success, operational semantics,
bit/word and memory/state bridges, pointer adjunct joins, local-to-global
composition, control/call/return, caller contracts, ownership/validity,
observation, progress and release. This is snapshot data validation, not file
locking, compiler correctness or unconditional safety. No new proof root is
emitted. The original compiler, host, recovery implementation and OS remain
trust inputs. Owner builds/checks and exact-artifact replay are still required.
