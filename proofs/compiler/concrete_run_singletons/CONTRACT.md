# Strict P113 singleton re-registration (P132)

No new statement, objective, model, proof body or kernel rule. P113 and every
previous folder stay frozen. This adapter re-registers exactly the SAME56 inner
`[id [D H B]]` byte strings as56 mandatory local singleton goal/problem pairs.
Even successful local replay is NOT closure of the original unsplit aggregate
as one kernel judgment, and supplies no release/provenance authority.

## Programs and CLI

```text
concrete_run_singletons generate compiler.trc CODE PARENT ADMISSION.trc OUT
concrete_run_singletons compare compiler.trc CODE PARENT ADMISSION.trc OUT
concrete_run_singletons controls
```

Local programs: concrete_run_singletons (command) and
concrete_run_singletons_library (entry-free library packet). Only this folder is
mutable. Local host manifest paths are single-quoted, names use underscores.

PARENT must be the actual complete P113 package, previously generated AND compared
from frozen originals and separately selected complete TCODE. Original compiler
manifest SHA256 is1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff.
Parent controls, startup build/check, source/executable correspondence and actual
owner receipt verification are externally admitted prerequisites, not inferred
from metadata or a claimed favorable verdict. The adapter executes NO parent
binary. Its sole parent executable input is fixed PARENT/generator-input.exe,
read as DATA by frozen P113 cr_package's executable-capture parameter.
No alternate executable path, root selection, editable table or fingerprint input.

## Exact canonical admission record

All uppercase items below are metavariables, not literal placeholder values:

```text
!1 (format trame.concrete-run-admission/1 inventory [[NAME BYTES SHA256] ...] owner-pins (build-inputs SHA256 check-inputs SHA256 start-exe SHA256) receipts (build TEXT check TEXT compare TEXT) subject (code SHA256 compiler SHA256 generator SHA256 goals SHA256 problem SHA256))
```

Exactly5 top-level fields,3 owner-pins,3 receipts and5 subject fields. Inventory
is the entire parent file set in ascending raw UTF8/ASCII basename byte order,
exactly once each. Row has exactly3 fields: basename string, unsigned byte count,
lowercase64-hex digest string. No slash/backslash, leading/trailing dot, uppercase,
caller pathname, selector or undeclared member is allowed. Valid parent output
basenames use lowercase letters/digits/internal dots/hyphens, <=96 bytes.
Do not add ADMISSION to PARENT: it is a separate verification input.

Canonical compact spelling is mandatory: minimal quoting (including quotes around
digests that begin with digits), one space, sorted named-record keys, no final LF.
The adapter may render a temporary canonical comparison but NEVER repairs or
normalizes received bytes. The entire original admission byte string is bound.
Recipe receipt TEXT values are nonempty strings, preserving exact decoded receipt
contents, including CR/LF via escapes. No receipt string is executed or treated
as code, a command, a goal selector or proof of its asserted outcome.

Subject digests are recomputed from actual CODE and compiler.trc and fixed parent
files generator-input.exe, goals.trc and problem.trc. Inventory counts/digests
are recomputed from every actual file. Build/check input-packet owner pins must
have the same well-formed64-hex spelling. start-exe is the externally checked
startup-executable identity, NOT a claim that this adapter has authenticated or
read an external starter from an arbitrary path. Every actual source/helper/tool/
manifest/header consumed by this adapter/P113 closure is separately captured and
hash-bound, as are the running adapter and parent generator bytes. Owner pin and
receipt validity/source-tool correspondence remain an explicit EXTERNAL gate.
A caller can supply a typed record but cannot make that gate true by doing so.

No parent is selected by a submitted commitment. The actual original sources,
actual full CODE and frozen independent P113 library decide the expected content.
Changing parent goals AND all supplied hashes cannot bypass that regeneration.

## Parent verification and strict closure

1. Reject parent/output containment or alias overlap by directory identities along
   both existing ancestor chains before any write (conservative max256 ancestors).
   Existing host path/ordinary-file/reparse/hardlink protections remain in force.
2. Call frozen P113 cr_package in CHECK mode, with original manifest, actual CODE,
   fixed parent generator DATA path and PARENT. This independently reconstructs
   original typed source, complete words and exact P113 roots/closure, and checks
   all named parent artifacts. No source or generator binary is executed.
3. Read the byte-verified roles.trc, derive the expected parent file set, add exact
   aggregate problem/catalog and all14 parent goal/problem pairs. Enforce56 roots
   and14x4 parent shards. Sort expected basenames, enumerate actual directory and
   reject any omission, extra file, subdirectory, case alias or repetition.
   The owner's354-member inventory is validated against that DERIVED set;354 is
   not embedded as an authority or substitute for complete membership validation.
4. Snapshot every actual parent file, byte count, SHA256 and filesystem identity.
   Validate the entire admission against those bytes and actual external inputs.
5. Re-read all snapshots, strict directory membership and dependency identities
   around output. Repeat full frozen P113 CHECK after output. Concurrent/mutable
   inputs are unsupported; use a quiescent private directory. An interrupted or
   refused run has NO usable output, even if a manifest had already been written.

No peer decoder is cloned. Read-only P113/P96/P27/P57 libraries supply independent
reconstruction, selected typed decoding, byte comparisons, Artifact encoding,
file snapshots and checks. Only P113's public package API is invoked for parent
verification; no proof producer, expected verdict or candidate derivation is read.

## Unchanged statements and exact ordinal association

For global ordinal i=0..55:
- original parent shard p=floor(i/4), within-shard row j=i mod4;
- input arrays are exact PARENT/goals-p.trc and original PARENT/problem-p.trc;
- parse only this four-row array under installed unchanged compact limits;
- require every row `[id [D H B]]`, valid unique ID and exact row span;
- copy source bytes from opening row bracket through its exclusive ending span;
- emit only `!1 [` + exact row bytes + `]` as goals-i.trc.
No inner parse tree is reserialized, simplified, lifted, renamed or reconstructed.

Join copied rows in each group of4 and require byte equality with EVERY original
parent goals-p.trc. Join all56 rows and require exact equality with original
unsplit goals.trc, WITHOUT parsing that large aggregate. Counts, order and unique
IDs are independently checked. No root omission, duplication, reordering or extra
root may pass. Parent P113 regeneration also fixes original shard-index content
and all14 original problems; the adapter accepts no edited association map.

Ordinal record ordinal-i.trc is the canonical ordered array:

```text
[i p j ID ParentGoalShardArtifact ParentProblemShardArtifact ParentAggregateGoalsArtifact ParentAggregateProblemArtifact]
```

Those Artifact names are the actual parent-N snapshot roles described below.
Byte counts and hashes are computed from the actual original files, not a
submitted index. These records bind both original problem associations and raw
statement identity; they make no new proof premise or implication.

## Output files, roles and singleton problems

Common outputs capture: own pinned inputs/dependency bytes, own sources/docs/local
manifest, own executable, code-index, original compiler/CODE inputs, actual
admission, all parent files ONCE, parent-index and roles. Parent snapshots are
parent-N.bin in ascending original-basename order, role parent-N. parent-index.trc
is the ordered list `[original-basename stored-path Artifact]`, covering every
parent file, not just goal/problem headers. Source/compiler/header/tool records
inside the original package remain exact bytes. No whole parent is duplicated
per singleton; all problems reference the same captured members.

Every new problem-i.trc is a BARE canonical Artifact array:
1. the full common output closure in computed order;
2. exact ordinal-i.trc, role ordinal-i;
3. exact singleton goals-i.trc, REQUIRED final kernel role goals.
There is no wrapper, derivation, verdict, user-selected dependency, added root
assumption or reinterpretation of P113 H. The shared closure binds parent bytes,
actual dependencies, admission, adapter and the separately pinned roles table.
These are intentionally NEW problem identities for unchanged local statements.

roles.trc maps common and singleton role IDs to stored paths. Global catalog
roles are singleton-goals-i/singleton-problem-i; each actual problem's local final
role remains goals. Artifact role IDs are lowercase letters/digits/hyphens,
alphanumeric ends, <=96 bytes, NOT file paths.

association.trc has56 rows, in exact global order:
`[i ID OrdinalArtifact SingletonGoalArtifact SingletonProblemArtifact]`.
Every ordinal resolves its original shard, original problem and unsplit array.
Association is created AFTER singleton problems; it is not inserted into their
common closure, avoiding a circular digest. The common roles table can name its
path but contains no association digest.

manifest.trc is canonical trame.concrete-run-singletons/1 with count56, every
non-manifest `[path Artifact]` in deterministic storage order, explicit local-only
status and external-admission gate. It cannot hash itself. The owner must retain
its actual identity. It is generated/compared last and directory enumeration
requires EXACTLY its regenerated output set including manifest itself. No surplus,
missing or renamed output is allowed. The manifest is not a trusted user registry.

New files are goals-0..55.trc, problem-0..55.trc, ordinal-0..55.trc, association.trc,
manifest.trc, roles.trc and the common input/snapshot artifacts. All56 pairs are
mandatory outputs; no CLI selection. Local proof success says nothing about
original aggregate closure as ONE kernel judgment. Do not mark the original
aggregate closed or inherit R113/global compiler/provenance/release claims.

## Limits, controls and reproducibility

All existing caps retained: individual input/ordinary output4MiB, compact depth128,
host/parser/proof operation and node limits, complete output64MiB/4096 files.
No proof construction is performed by this adapter, no capacity increased. Actual
parent file set and every singleton exact identity must fit or the run refuses.
No huge generated data or receipts are checked into Git.

Authored controls exercise canonical exact-byte row extraction, changed ID,
noncanonical record refusal, sort/dedup and path/case rejection. A metadata-only
three-member public fixture exercises omitted/extra/repeated/reordered inventory,
byte count, subject digest and version mutations; it NEVER substitutes for P113
verification in the CLI. Owner regression
batch must additionally mutate full-parent inventory omission/extras/repetition,
receipt/index fields, source/CODE together, all parent problem/goal references,
within-shard and cross-shard ordering, singleton inner bytes, ordinals, manifest,
association and every bound output. Each must fail independent parent regeneration,
strict admission/membership, exact reconstruction or complete compare. Controls
are development checks, not favorable verdicts or proof acceptance.

No automatic deletion/overwrite, builds/tests, staging, pushes, new provider,
configuration change or release authority follow. P113 remains byte-for-byte
unchanged. No executable apart from this admitted adapter is launched by it.
