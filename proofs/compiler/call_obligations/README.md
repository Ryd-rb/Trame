# CALL / RETURN obligations (P27)

Independent !s2 library, CLI and controls. This sharded source freeze is
**unbuilt and untested**. No derivations, execution theorem or release claim.
Public design and independent recovery interfaces are the only dependencies.
No producer/other proof component, shared source, host wiring or design is edited.

The authorship/unbuilt statement above describes the original author freeze;
it does not erase later owner verification. Earlier integration metadata and
the current P258 stream-enabled selection are recorded separately below. Fresh
validation evidence for this selection belongs to the integrating root owner.

Historical supervisor evidence for the original P27 sharding freeze: P27-03
programs built
and checked and its controls passed; full reconstruction then refused at exactly
4,194,304 coverage bytes, after 41,906 sites / 16,369 calls / 3,674 returns /
5,739 schemas, stage coverage-serialize. Those are prior-freeze observations,
not results for the current compiler snapshot. That historical input used
compiler.trc SHA256 `1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff`. No historical inventory count,
build/control result or replay verdict transfers to this rebind. Hard caps and
eligibility have not been enlarged.

## Proof-author D / H / B contract

`goals-N.trc` is the installed kernel's ordered list `[goal-id [D H B]]`.
Variables use installed reverse/de Bruijn indexing. Each distinct sequent is
emitted once. Exact use-site instantiations and cold sites are in coverage.

For m referenced pre-call locals and k results, D is ordered: source locals,
target locals, source **callee-body outputs**, target **callee-body outputs**.
RETURN alone has k=0. Bool maps to Bool, integers to Word(width), ptr to Nat
**identity tokens, not addresses**. Source/target locals and body outputs are
distinct variables. Integer literals are exact residues, with signed transport
extension checked separately. Literal decoding is independent on each side.

Locals are canonically renamed by first occurrence, retaining aliases: scan
source arguments, target arguments, then (for adapters) source and target RETURN
operands. Adapter result registers are excluded from this pre-call-local list.
H contains one source/target local equality per referenced local. CALL adds
exactly `imp(A,C)` as an **OPEN callee-contract gate**, where A is ordered
argument equality and C is ordered equality of the callee-body outputs.

For target result register destination+j, its modeled value is
`get(tuple(target-callee-body-output-0,...),j)`. This is built from the separately
decoded target destination and result order, not a premise that a target result
register already equals the source output. CALL B is A AND ordered equality of
source outputs with these target result projections. RETURN B compares source
RETURN operands with separately decoded target RETURN operands. For an exact
one-block, one-CALL/immediate-RETURN adapter B is A AND ordered returned-value
equality, substituting source body outputs and target result projections at the
independently decoded result registers. Aliases, permutations, entry locals and
literals in RETURN retain their actual positions. Empty conjunctions are true;
conjunctions are balanced. Source and target expressions are not aliases in the
generator. Two independently decoded equal literals may of course normalize to
the same closed term.

This is a **conditional value-boundary model**, not an execution theorem. H's
local equalities need an unproved machine-value/logic bridge; the interpretation
of target tuple projection as physical register transfer also remains in that
bridge. The callee implication is a separately required relational contract of
the exact named/imported body, not a proven callee theorem and not an assumption
that the CALL instruction's transport result holds. `proj`, logical rules and
substitution in the installed kernel suffice as the intended proof vocabulary;
no derivations or new rules are supplied here.

Effects, faults, pointer identity/liveness/permissions, recursion, call stack,
termination, registered contract Artifact authority and implementation trust
are explicit OPEN gates in `dependencies.trc`. No gate becomes a fact upon a
proof of these sequents. No GO/IF correspondence, selector body, memory helper
or scalar safety proof is supplied. Every other instruction is marked open.
Every eligible forwarding shape gets a composed goal, and every CALL/RETURN
(including non-adapters and cold blocks) gets a local goal. No whole-compiler,
physical-execution, release or trading authority follows.

## Sharded public files and kernel handoff

Decimal suffix N starts at zero; order is the order in each index, not filename
sorting. All generated compact files are canonical !1 with **no final LF**.
Original files retain their exact bytes, including any original final newline.

| File | Meaning |
|---|---|
| `package.trc` | Whole-package catalog, `trame.call-package/1`; ordered `[Artifact path]` members. It is the selected root, not a self-referential member. |
| `manifest-input.trc`, `source-input.bin`, `source-parts.bin` | Original manifest, concatenated original bytes and original little-endian u64 part lengths. |
| `source-part-N.trame` | Exact individual original part. |
| `modules.trc` | `trame.call-modules/1` index: `part_count`, `parts`. |
| `modules-parts-N.trc` | Unwrapped list of original module ledger rows. |
| `target-input.tcode` | Complete selected or explicitly reconstructed TCODE01. |
| `coverage.trc` | `trame.call-coverage/2` whole-coverage index, including counts and all three ordered table partitions. |
| `coverage-functions-N.trc` | Unwrapped function rows. |
| `coverage-sites-N.trc` | Unwrapped site rows, including every cold and open-other-class site. |
| `coverage-adapters-N.trc` | Unwrapped composed adapter records. An empty table has no part files. |
| `dependencies.trc` | Same exact open-gate ledger as before sharding. |
| `shards.trc` | `trame.call-shards/1`: complete ordered goal-ID partition and exact kernel file pairs. |
| `roles.trc` | Separately pinned unique role/path table, including the planned problems and root path. |
| `goals-N.trc` | **Exactly** `!1 [[id [D H B]] ...]`, unwrapped, kernel-ready. |
| `problem-N.trc` | **Exactly** `!1 [(bytes ... name ... sha256 ...) ...]`, unwrapped Artifact list ending with exact role `goals`. |

Each goals shard contains at most **16** whole goals, targeting **65,536 bytes**.
Whole goals are never weakened or split. An indivisible goal exceeding that soft
target is a singleton if it fits the unchanged 4 MiB record cap; otherwise the run
is unresolved. Coverage and module rows use the same byte target with at most
256 rows per file. This is a soft partitioning target, not a new read grant.

Each part-index row is `[first count Artifact path]`, first/count zero-based in
that table. No gaps, overlaps, reordering or zero-length parts are permitted.
Module ledger rows remain `[part original-relative-path role bytes sha256]`.
Coverage counts are `[functions sites adapters]`; dependencies counts remain
`[sites calls returns adapters other-sites schemas]`.

`shards.trc` contains `dependency_roles`, `format`, `goal_count`, `max_goals`,
`shards`, `soft_bytes`. Each shard row is:

```
[first-goal-index count goals-Artifact goals-path problem-role problem-path]
```

Goal IDs are exactly `transport-K`, contiguous K=0..goal_count-1 in first-use
order. The complete goal list is checked against the deduplicated bank before
partitioning. The index ranges give a unique ID-to-file lookup; the library helper
`p27_goal_part(c,parts,K,goal_count)` enforces unique membership and refuses
unknown IDs, gaps and overlaps. Every use site
retains its global goal ID; no per-shard renaming or repeated compiler walk.

### Exact common dependency prefix

Every `problem-N.trc` reuses the **same bytes**, in the following order, for
these nine non-goal Artifact records:

```
original-manifest original-sources original-parts modules
(target-selected OR target-reconstructed) coverage dependencies shards roles
```

It then appends that shard's actual byte count and SHA256 under exact local role
`goals`, and closes the list. There are ten Artifact records per problem, not
one record per source part, site part, goal or sibling problem. The global role
for its goals file is `goals-N`; the local `goals` alias reuses the same verified
count and digest without hashing again. No path is used as a kernel role ID.
All IDs obey lowercase letters/digits/hyphens, alphanumeric endpoints, <=96 bytes.

Thus each problem binds its exact goal bytes, the full source/target identities,
whole-coverage mapping, global ID partition and unchanged open premises. The
module/coverage indexes pin every subordinate part by actual Artifact record;
`shards` pins the exact goals files and ranges. Per-shard dependency roles are
explicit and identical, not an implied minimal or smaller theorem. The role
index and shard index contain problem *names/paths*, never their digests, so
there is no circular problem hash. `package.trc` pins all actual problem files
and every other indexed member, and check compares the selected catalog itself
byte for byte with regeneration.

Immutable common inputs are hashed **once per invocation** for package binding.
The original manifest pin is checked once; `r_read_frozen` computes/checks each
original module digest once. Source-part copies reuse those already verified
counts/digests, not unchecked expected labels. Every new member is hashed once.
All problem prefixes, aliases, catalogs and indexes reuse the stored exact
Artifact records/digests. Original inputs are re-read before and after package
write/check using exact byte comparisons and file-identity/duplicate checks,
without re-decoding or rehashing the compiler. Package readback/check similarly
compares every expected file to its immutable already-hashed bytes; it does not
rehash common data once per problem. No byte-normalization or repaired partition.

## Coverage rows (unchanged semantics)

Function row:

```
[ordinal name contract part begin end source-input-types source-output-types
 target-input-types target-output-types]
```

Every site starts with:

```
[function block index part site begin end target-word opcode goal-or-open]
```

Spans are half-open, part-local source byte offsets. Target words are zero-based
u64 offsets. Non-CALL/RETURN rows end with `open-other-class`. CALL/RETURN rows
append these fields directly, not as a nested wrapper:

```
canonical-local-bindings source-operands target-operands source-result-types
 target-result-types source-destination target-destination source-qualifier
 target-qualifier callee-binding-or-null
```

Bindings are `[local type]`; operands `[type local-or-null low high]`. Null means
literal, not pointer. Signed target literals retain transported low words while
original source bits remain separate. RETURN destination metadata is unused;
source zero need not equal target next-register count. CALL callee binding is
`[ordinal fn-or-import declaration-begin declaration-end]` in the original caller
part. The function table retains the name, contract, defining part and both
signatures. Registered contract Artifact authority remains open, never invented.
Adapter records retain function, CALL/RETURN words, schema, canonical bindings
and both exact RETURN operand lists. The unique CALL is in that one-block
function. Deduplication compares complete canonical D/H/B bytes, not hashes or
counts. Sharding changes only physical serialization, never eligibility or use
instantiation. All non-CALL/RETURN classes and all prior execution gates stay open.

## Library, CLI and validation

`p27_package(c,mode,manifest,target_path,directory,check)` remains the entry point.
Mode is selected/reconstructed. check=false writes only a new directory;
check=true regenerates and checks the **entire package and every shard in one
invocation**, without writing. Each invocation decodes/walks the compiler once,
then emits or compares all deterministic shards. Low-level `_at` variants carry
`p27_trace(c)` state through caught failures. Inventory now returns ordered table
nodes for partitioning, not one oversized serialized coverage record. Other
helpers are implementation interfaces, not admissions on arbitrary supplied IR.

Build from the local `tools.trc`, copied only as the supervisor's scratch
`bootstrap/host/tools.trc`. Do not replace the real manifest. Include the new
`shards.trame` and existing `diagnostics.trame`. Single-quoted paths and underscore
program/group names are preserved. Build/check pins are **program-specific**:

- call_obligations: `system entry call_public call_library call_main`
- call_obligations_cases: `system entry call_public call_library call_controls`

Bind each actual selected closure separately; never reuse one program's input
pin for the other. The compiler.trc pin below is a theorem-input pin, not a tool
build pin. Run from the original source root with newly built tools on the path:

```
call_obligations_cases
call_obligations selected compiler.trc COMPLETE-TCODE01 NEWDIR
call_obligations check_selected compiler.trc COMPLETE-TCODE01 NEWDIR
call_obligations reconstructed compiler.trc ANOTHER-NEWDIR
call_obligations check_reconstructed compiler.trc ANOTHER-NEWDIR
recovery derivation NEWDIR/problem-N.trc NEWDIR/goals-N.trc DERIVATION-N
```

Use the exact N/file pairs listed in `shards.trc`; there are no aggregate
`problem.trc` or `goals.trc` files. Obtain independent derivations for **every**
listed shard. A proof of one shard is not credit for siblings, gates or runtime.
The selected target must be complete, separately selected original TCODE01;
full byte equality against independent `r_source_words` is enforced before its
fields are independently decoded. Reconstruction leaves producer-match open.
Both modes enforce compiler.trc SHA256:
`d2ee4b6c172ed333afaa41e7fc5d9e0fd550749c73cbf964fdca4fcc646ce487`.

Hard caps remain: 4 MiB per record/source/target, 64 MiB total package (catalog
included), 4096 indexed members plus root, 1024 original modules, 256 values per
tuple and installed proof context/depth/work caps. A single goal or table row
that cannot fit is unresolved. No larger grants, dropped row, smaller domain,
changed eligibility, vacuous premise or hidden callee fact resolves exhaustion.
Extra unconsumed directory files confer no credit and are not cleaned. Failed
writes retain an unaccepted partial directory for diagnosis.

Failure stderr is canonical `trame.call-diagnostic/1`, retaining stage, artifact,
original diagnostic offset/part, last source/target position and partial counts.
New stages distinguish table sharding, whole-index serialization, goal partition
validation, goal sharding and problem-shard serialization. Existing exit codes
4 rejected / 5 unresolved / 6 I/O remain. Success adds a `shards` count. No stage
or counter is an execution proof. Stdout/stderr LF is framing, not hashed bytes.

Controls retain all prior positive/negative/corruption/nonvacuity cases and add
33-goal 16/16/1 partitioning, exact unwrapped kernel envelopes, identical common
prefixes, exact goals aliases, full-catalog membership, duplicate/missing ID
refusals, empty-table handling and oversized-soft-row singleton controls.
They do not execute recursive programs or manufacture derivations.

Supervisor: build/check both programs with separate new input pins; run controls;
generate and check the whole exact compiler package; audit all ID ranges/table
counts; repeat into another fresh directory and compare outputs. On private
copies delete, reorder, substitute or alter a coverage/goal/problem part, an ID,
role/path table, index, input part/boundary or dependency and require the matching
whole-package check to refuse. Replay all independent shard derivations in the
installed kernel. This source writer has run no builds or executable tests for
this freeze; current compatibility, output sizes/counts, costs and proof success
remain unverified. No release authority is conferred.

## Current integration input binding (P258; stream-enabled selection)

The strict manifest identity above is the current compiler.trc, not a fallback
or a relaxed admission rule. At this P258 rebind snapshot the actual public
manifest is 33,242 bytes and matches that SHA256. Read-only metadata inspection
checked all 250 ordered, distinct regular original parts: positive lengths,
3,335,868 total source bytes, and every actual part digest matching its manifest
entry. These are closure-byte observations ONLY, not typed instruction/goal
inventories, semantic equivalence, build results or proof/replay evidence.

Historical P204/P5 used compiler.trc SHA256
`9cc4c62a0b46d5117d639b7fbed75329addbb27064a29fe1e9f092584335cefc`
and recorded 3,214,196 source bytes. Historical P223 used compiler.trc SHA256
`7bd298c8aa8db62cbf556b53e48826bdd7ae3f4b8ff0d9bbe5241383db84adf7`
and recorded 3,221,299 source bytes. Neither identity is a fallback. No earlier
count, tool pin, compatibility claim or verdict is relabeled as current.

The current stream-enabled integration selection has public host manifest
bootstrap/host/tools.trc of 42,843 bytes, SHA256
`24fd070b11b88f2f684dc3b603ef2aaf987f5b94867d47b8ff17945f86c57f42`,
checked from actual bytes. This is observational selection metadata, not a new
runtime host pin or authority claim. That manifest, the local tools.trc, existing
dependency paths and actual dependency content digests are not replaced or
relaxed by this edit. The root owner must freshly admit the current selected
closures and obtain all new evidence; stream availability alone proves no
compatibility, formula, package, kernel replay or execution result.

Protected implementations were not inspected. External host/recovery dependency
bytes may differ from earlier integrations; neither old tool pins nor old results
are automatically applicable. Re-admit both current program-specific closures
and regenerate/replay all current artifacts. No function semantics, formula,
CLI, selector, filename, sharding, policy, budget or authority change is made by
this metadata rebind. All prior trust boundaries and open premises remain.

Build both programs under their unchanged CLI, with separate independently
established program-specific INPUT pins, using the existing local manifest in supervisor
scratch (never change the original host manifest):

```
start build call_obligations NEW.exe
start check call_obligations NEW.exe CALL_INPUT_PIN
start build call_obligations_cases NEW_cases.exe
start check call_obligations_cases NEW_cases.exe CALL_CASES_INPUT_PIN
NEW_cases.exe
NEW.exe selected compiler.trc COMPLETE-TCODE01 NEWDIR
NEW.exe check_selected compiler.trc COMPLETE-TCODE01 NEWDIR
NEW.exe reconstructed compiler.trc ANOTHER-NEWDIR
NEW.exe check_reconstructed compiler.trc ANOTHER-NEWDIR
```

The existing documented recovery derivation PROBLEM GOALS DERIVATION spelling
remains unchanged. Replay every actual indexed shard with the separately admitted
installed checker against freshly generated exact problem/goal bytes. Recompute
all inventories from current originals and complete selected CODE; do not use
historical counts as expected current verdicts. Reconstruction still leaves the
producer-match gate open. All earlier trust, callee and runtime gates remain.
The root owner runs validation/integration; this metadata rebind has no author
build, test, executable replay, Git staging/commit or release claim.
