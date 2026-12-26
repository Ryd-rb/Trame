# Local transfer obligations (P25, sharded package v2)

Source-only submission. The owner performs all builds, execution, kernel replay
and integration. No build, test, derivation, compiler verification or release
result for these revised sources is claimed here. The current exact subject is
`compiler.trc`, SHA256
`d2ee4b6c172ed333afaa41e7fc5d9e0fd550749c73cbf964fdca4fcc646ce487`.
No producer implementation, previous compiler proof or other proof component's
internals are imported. Only public designs and independent recovery interfaces
are used. Sharding changes packaging, not any goal ID, D/H/B or global root order.

## Build and CLI handoff

Copy this directory into the selected source checkout. In an isolated build
copy, put its `tools.trc` at `bootstrap/host/tools.trc`, preserving exact sources.
Do not overwrite the original checkout's host manifest. Use an independently
bound startup compiler and new product paths:

```text
start build transfer_obligations NEW_TOOL.exe TRANSFER_INPUT_PIN
start check transfer_obligations NEW_TOOL.exe TRANSFER_INPUT_PIN
start build transfer_cases NEW_CASES.exe CASES_INPUT_PIN
start check transfer_cases NEW_CASES.exe CASES_INPUT_PIN
```

TRANSFER_INPUT_PIN and CASES_INPUT_PIN are independently retained,
program-specific host input-packet SHA256 pins. Obtain each from the
owner-verified packet preparation; never reuse another program pin or the
dependency-manifest pin. Each build/check pair uses its own exact program pin.

Run from the original source root, not the build copy. PIN is the independently
retained SHA256 of this directory's exact `dependencies.trc`, not a value learned
from an untrusted executable. SELECTED is a separately selected *complete*
TCODE01 file. NEW_PACKAGE must not exist. Explicit evidence KIND is mandatory:

```text
NEW_CASES.exe
NEW_TOOL.exe diagnose PIN reconstruction-only SELECTED
NEW_TOOL.exe emit PIN reconstruction-only SELECTED NEW_PACKAGE
NEW_TOOL.exe check PIN reconstruction-only SELECTED NEW_PACKAGE
```

Use `selected-product` instead of `reconstruction-only` only for an externally
selected actual product. This is a caller-declared classification, **not an
origin authentication mechanism**. Both kinds require complete byte equality
with independent `r_source_words`. Reconstruction-only output records
`product-match open-reconstruction-only`; selected-product records
`product-match exact-selected-bytes-origin-open`. `origin` remains
`caller-declared-unverified` in both cases. Neither means producer correctness,
authenticated provenance, or release. A mode change changes bound problem
identities; reconstruction evidence must not be relabeled as product success.
There is no silent reconstruction fallback and no implicit/default evidence kind.

For every ordinal N listed in `inventory.trc`, in its numeric recorded order:

```text
recovery derivation PACKAGE/problem-N.trc PACKAGE/goal-shard-N.trc DERIVATION_N
```

Use the independently selected installed kernel and a separately authored
derivation per problem. Keep derivations and logs **outside** the closed package.
The attachment's problem Artifact uses role `problem`; the last problem member
uses exact role `goals`. Physical filenames and package roles are not kernel
role IDs. Regenerate/check the exact package before and after kernel checking.
An attached kernel result alone does not authenticate the generator, its actual
executable, the machine-value bridge, assumptions, global paths or producer.
Only the owner can qualify exact build receipts and installed kernel identity.
All CLI success records explicitly repeat evidence kind and remain unresolved with null release.

The reusable library is the `transfer_lib` group (no main). Its public entry is
`t_prepare(context, dependencies_pin, evidence_kind, selected_path)`.
`t_bundle_write`, `t_bundle_check`, `t_bundle_drop` manage the resulting bundle.
`check` reconstructs from original sources and selected target, checks the exact
closed file set and every byte, and rejects missing, additional or altered files.

## Actual input pairing

`r_read_frozen` validates original manifest identities and calls existing
independent `r_source_decode` on original typed `!s1` module bytes and positive
part lengths. No expanded !s2, textual census, target-to-source guess, expected
verdict or previous selector proof is used. Original manifest, concatenation,
lengths and each exact part are retained. The complete selected TCODE01 must
exactly match `r_source_words` byte for byte before proceeding.

`decode.trame` is a distinct reader of actual target fields. It consumes magic,
entry, every function and block header/signature, all instruction fields, result
bindings, operands, terminators and final sentinel. It maintains target local
types from actual parameter/result fields and validates destinations against
separately read actual target blocks, including future and cyclic ones. Source
instruction offsets are checks, not target positioning instructions. It neither
calls `r_emit_value` nor decodes target operands from source operands.
Non-transfer instructions are structurally parsed; their semantics remain open.

`pair.trame` compares GO/IF tags, ordered guard fields, exact source and target
labels, full arity, every operand's type, local ordinal or extended literal bits,
and both edge orders. True and false retain separate ordinal slots even when
the destinations are equal. Source locals are numbered by block parameters then
prior results; forward or stale bindings fail closed. Every block is visited in
manifest/function/block order, without reachability pruning. CALL, RET and other
instruction sites are inventoried as open, not proved.

## Exact public D/H/B (unchanged)

Let `M = [Map Nat [Word 128]]`. Source scalar values are embedded into Word128:
unsigned values zero-extend, signed values sign-extend, bool is 0 or 1. This
embedding and real machine-step correspondence are **explicit open bridges**,
not installed axioms or proved facts. Pointers have no scalar embedding here
and are never logically transported. Type codes remain attached to positions.

Each unique schema has `transfer.HASH.step`:

* `D = [M M]`, oldest source map S (`[v 1]`), newest target map T (`[v 0]`).
* GO `H = [[eq S T]]`.
* IF adds `[or [eq Sg W0] [eq Sg W1]]` to H, where Sg is the independently
  decoded source guard value, `W0=[word 128 '0']`, `W1=[word 128 '1']`.
  This is canonicality, **not branch agreement**.
* Local VALUE(E) is `[read E [n ALPHA]]`; literal VALUE is its separately read
  exact Word128 constant. Alpha keys are introduced by first scalar source use;
  target substitution is separately checked against exact original bindings.
* `Ps=[eq Sg W1]`; `Pt=[imp [eq Tg W0] -]`. They are different trees evaluated
  on different incoming maps. H assumes neither branch nor edge agreement.
* Payload `P(edge,E)` is an ordered tuple headed by full destination arity,
  followed by `[tuple [n POSITION] [n TYPECODE] VALUE(E)]` for every scalar
  position in original order. Pointer positions are omitted from this logical
  projection and explicitly listed open. Every local lookup reads incoming E,
  never an incrementally updated successor environment. This is the simultaneous
  fresh-binding plan, not an in-place assignment sequence.
* Agreement A(x,y) is true for syntactically identical independently constructed
  terms; otherwise it is `[eq x y]`. Identical closed fields reduce to true,
  not fabricated reflexive `eq X X` goals. Empty/all-literal payload cases are
  not advertised as symbolic transport.
* GO B is `[and A(source-label,target-label)
  A(P(source-edge,S),P(actual-target-edge,T))]`. Exact independently decoded
  global GO labels are checked before both normalize to 0; their closed
  agreement reduces to true.
* IF B is `[and A(Ps,Pt) [and A(Ls,Lt)
  [and [imp Ps A(P(source-true,S),P(target-true,T))]
       [imp [imp Ps -] A(P(source-false,S),P(target-false,T))]]]]`, where
  `Ls=ite Ps source-label-true source-label-false` and
  `Lt=ite Pt target-label-true target-label-false`.
  Distinct target labels normalize to 0,1; equal targets normalize to 0,0 only
  after exact pairing. Coverage retains exact substitutions. The two payload
  tuples can have different arities; no ill-typed ite over tuple sorts is used.
  Equal destinations never collapse true/false payload arms.

Nonvacuity goals have `D=[M]`, `H=[]`. For free source base map U and IF outcome
b, inside `some M` use `W=put [v 1] [n GUARD_ALPHA] W1/W0`, or retain `[v 1]`
for an already matching literal. B is:

```text
some M (and (eq W [v 0])
            (and canonical(source_guard(W)) (eq Ps(W) b)))
```

Inside `some`, U has depth 1. GO `.nv` is `some M (eq [v 1] [v 0])`.
Root order is `.step`, then GO `.nv`, or feasible IF `.nv-true`, `.nv-false`.
A symbolic IF emits both. A literal IF emits only its possible outcome; the
impossible local arm remains explicitly open for global path coverage, not
credited through contradiction. These are local witnesses conditional on
reaching the instruction, not whole-function reachability.

## Deduplication, coverage and exact global membership

Schema rows are `[hash shape feasible-true feasible-false]`. Shape is
`[opcode source-guard target-guard [source-label source-args target-label
 target-args] ...]`. Types, ordered scalar aliases and exact literal bits are
retained. Pointer descriptors in the logical shape reduce to `[2]` because their
values remain open. A collision between distinct shapes rejects. One goal family
is emitted on first use; subsequent source sites have checked instantiations.
No per-site clone problems or candidate-supplied shape registry is trusted.

Every instruction, including every cold GO/IF, has one coverage row:

```text
[part function-ordinal function-name global-block block-name instruction-ordinal
 site source-begin source-end target-word-begin target-word-end opcode disposition
 schema-hash-or-null source-guard-or-null target-guard-or-null aliases edges]
```

Byte spans are original part-local, end exclusive. Word spans are zero-based,
end exclusive. Operand is `[type local low high]`; local `18446744073709551615`
means literal. Raw typed source literal bits and target extended literal bits
are both retained. Alias is `[alpha source-local type]`. Edge is:

```text
[outcome source-block-name source-local-block source-global-block target-global-block
 target-block-header-word source-parameter-types target-parameter-types
 source-operands target-operands pointer-open-positions]
```

Type codes: bool=1, ptr=2, u8/u16/u32/u64/u128=3..7,
i8/i16/i32/i64/i128=8..12. Source/target operands pair exactly before projection.
Destination parameter index defines simultaneous assignment order. Original
manifest/parts disambiguate function/site identities. No branch execution or
unreachable-edge exemption follows from any row. Global summary is
`[transfer-sites pointer-occurrences scalar-occurrences goals open-other-sites
schemas all-sites functions]`; occurrence counts include both IF arms.
`parts.trc` rows remain `[part start bytes sha256 role original-relative-path]`.

## Shard and package schema v2

All row packing is deterministic greedy packing of complete ordered rows.
There is no heuristic sorting, dropped row, statement splitting, truncation,
merged hypothesis or new rule. Each goal is serialized/typechecked as before,
then placed into the current shard if prefix + separator + row + suffix fits;
otherwise the current shard closes and the same whole row starts the next one.
A family may cross a shard boundary. A single oversized goal fails unresolved.
There are no phantom empty goal shards and no duplicated global root IDs.

* `goal-shard-N.trc`: ordinary kernel goal-pair array `!1 [[id [D H B]] ...]`.
* `coverage-N.trc`: `(format trame.transfer-coverage/2 sites [ROWS...])`.
* `schemas-N.trc`: `(format trame.transfer-schemas/2 schemas [ROWS...])`.
* Every file above is at most **131072 bytes**, including !1 and delimiters.
* `problem-N.trc`: complete common ordered Artifact closure, then an exact
  `name goals` Artifact alias for goal-shard-N. Each problem is also <=131072
  bytes. Common inputs include every original subject, dependency and data/goal
  shard, ledger, evidence kind, global inventory and role-path table. Problems
  never contain problems, derivations, verdicts or the sealing package manifest.
  Immutable count/SHA256 bindings are computed from real bytes once and reused;
  each problem does not rehash the same complete source closure.

`inventory.trc` is a closed record with exact fields:

```text
(coverage DATA_ROWS format trame.transfer-inventory/2
 goal-shards GOAL_ROWS schemas DATA_ROWS summary GLOBAL_SUMMARY)
DATA_ROW = [ordinal first-row count Artifact]
GOAL_ROW = [ordinal first-root count Artifact problem-role problem-path [ordered-IDs...]]
```

Goal Artifact names are `goal-shard-N`; data names are `coverage-N` and
`schemas-N`. Offsets are global zero-based row/root offsets. Counts are positive
per shard and contiguous across the entire class. Their totals match generated
source-site, schema and root counts. Inventory construction separately reads
each actual goal shard and checks its ordered row IDs/counts against recorded
membership, rejects duplicate global IDs, and leaves no missing-site exception.
No lexical filename sort may substitute for recorded ordinal order.

`role-paths.trc` has fields `format`, `paths`, `scoped`:

```text
(format trame.transfer-role-paths/2 paths [[package-role relative-filename] ...]
 scoped [[problem-N problem problem-N.trc]
         [problem-N goals goal-shard-N.trc] ...])
```

Package roles are lowercase letters/digits/interior hyphens, <=96 bytes, never
paths. Scoped aliases preserve installed kernel roles `problem` and `goals`.
The table anticipates problem files and manifest.trc by path only, without
self-hashes. It is itself pinned in every common problem closure.

`manifest.trc`, written last, has exact fields `artifacts`, `format`, `inventory`,
`problems`, `status`, `target-evidence`, with format `trame.transfer-package/2`.
`artifacts` lists every package file except the manifest itself; `problems` is
the exact ordered Artifact list of problem-N files. Both inventory and evidence
are Artifact references. Inventory contains no problem hashes; the manifest is
not a problem input. This avoids all problem/inventory/manifest identity cycles.
`check` regenerates every item and the exact manifest/file set, not just hashes
of candidate-supplied statements. Every per-shard derivation must be separately
bound and checked; no one-shard result can represent global closure.

## Byte binding, limits and diagnostics

`dependencies.trc` is an externally pinned exact-byte source dependency manifest.
Every listed file is read and byte-count/SHA256-checked, captured and copied,
not merely named. It includes local manifest/library/controls/public contract,
independent recovery/logic dependencies, selected host adapters and public
normative designs. All original compiler sources are bound by the exact original
manifest and retained individually and as concatenation with original lengths.
Selected target/evidence kind are explicitly bound. Original ordinary-file
identities are checked internally without emitting personal source paths.
Sources are reread for exact bytes and identities before completion.

Generated compact records have one-space separators and no final LF. Original
input bytes, including any original CRLF/BOM, remain untouched. No generated
ordinary record exceeds 4 MiB. Goal/data/problem shard limits are 128 KiB;
source/target inputs, global manifest, inventory, parts and role paths retain
4 MiB limits. Aggregate closed shard budgets are 64 MiB coverage, 16 MiB schemas,
64 MiB goals. These are aggregate many-file budgets, not increased record or
kernel grants. Tuple <=256, locals <=65536, blocks/functions <=131072,
unique schemas <=8192, roots <=24576, shards per pool <=4096, dependency entries
<=1024, total bundle roles <=4096. Existing proof typechecker depth, allocation
and operation limits remain unchanged. A closure too large for a bounded
problem, or any exceeded bound, fails unresolved; no subject or goal is dropped.
Partial failed output remains evidence, not an approved package.

`diagnose PIN KIND SELECTED` follows the same preparation path without writing a
directory. Stderr phases identify original decoding, table construction, global
inventory, common closure, kernel problems and sealing manifest. A failed goal
row reports its exact ID, bytes used and grant. Pool diagnostics report aggregate
used/granted bytes, current shard bytes/limit, rows and sealed-shard count; the
source function/block/instruction location is retained. The original failure is
re-raised. Diagnostics are framing only, not proofs or producer-match evidence.
The library frees completed bundles. Isolate failed invocations and preserve
diagnostics; this component provides no cleanup authority. Use quiescent private
directories and single writers.

## Controls and independent validation still required

`transfer_cases` retains original public synthetic !s1 controls: same-target but
different-payload IF, both symbolic polarities, cold constant IF with impossible
local arm left open, distinct destinations/arities, zero payload, pointer-open
payloads, signed/full-width constants, CALL/RET exclusions, preceding result
bindings and cyclic swaps. Deterministic complete tables, actual deduplication,
source/target term separation, canonicality/incoming-equality counterexamples,
pre-state simultaneous assignment and all previous target corruptions remain.

Target corruptions exercise the independent scanner/pairing path and selected
complete-word match: wrong magic/entry/function/type, truncation, suffix, opcode,
non-bool/unavailable guard, invalid target, duplicated/reordered operands,
same-target arm exchange, stale result binding, sign extension and wide literal.
Binding controls reject path-shaped/duplicate roles, premature goals, stale
hashes, and unrelated resource errors as supposed corruption refusals.

New controls force a 32-byte exact-fit shard, whole-row rollover, numeric global
offsets, deterministic repeated packing, zero-root behavior, duplicate root IDs,
append-after-close, single-row and aggregate-budget refusal. Public synthetic
bundle controls check complete common closures, kernel-final `goals` aliases,
actual shard row IDs/counts, closed manifest membership, global gaps/overlaps,
stale inventory IDs and explicit reconstruction-only/product distinction.
They do not authenticate a producer or prove any compiler claim. Revised
controls have not been run by this author.

Owner batch: build/check both entries with separate updated input pins; run all
controls; diagnose/emit the explicitly classified complete target; check all
exact package files; audit inventory totals and first/last rows/shards; then
submit every problem's ordered derivation to the installed kernel. Repeat exact
regeneration after kernel replay. Include refusal after altering any retained
module, dependency count/digest, coverage row/shard, schema, global membership,
problem order, goal body or ID; missing/additional/reordered shard files; stale
source/target identities and changed evidence kind. Do not equate control passes
or well-typed statements with proof closure. All execution remains with the owner.

Normative scope remains public design/spec/03-systems.md, 04-proof-and-evidence.md,
07-protocol.md, 12-proof-kernel.md, 13-systems-format.md, 15-lowering.md and
progress/0001-compact.md; host/recovery boundaries remain bootstrap/host/PROFILE.md
and bootstrap/recovery/TRUST.md. Open ledger includes scalar embedding and
machine-step bridges, generator/decoder correctness and exact executable
provenance, installed kernel authority, all pointer/CALL/RET correspondence,
arithmetic/selectors, memory/safety, incoming invariants, whole-loop induction,
return values, termination, global path feasibility, producer origin/correctness
and whole-compiler verification. No sharding or local lemma closes these claims.
## P203 identity rebind (historical)

This integration rebind changes only the strict compiler manifest identity,
this guide and exact dependency byte counts/SHA256. No formula, CLI, controls,
coverage/filtering, budget, source/target pairing or authority gate is changed.
For P203, compiler.trc was 33,242 bytes with SHA256
9cc4c62a0b46d5117d639b7fbed75329addbb27064a29fe1e9f092584335cefc.
Independent file hashing then verified all 250 listed original parts in manifest
order, with positive lengths totaling 3,214,196 bytes and no part-digest mismatch. These are
input identity checks only, not Trame execution, target matching or kernel replay.
The original bytes and part boundaries remain runtime inputs; no source is
rewritten to obtain a match.

Historical subject SHA256
1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff
identifies the earlier source-only work, not the current subject. No historical
site/schema/root/shard counts, build receipts, target matches or proof verdicts
are claimed to apply after this rebind. Current counts and exact package bytes
must be freshly recovered, inspected and checked by the integration supervisor.

### Public host trust-description additions; P25 selection unchanged

The integration supervisor reviewed the additions now bound by dependency 44
PROFILE.md and dependency 45 TRUST.md. PROFILE describes CNG-backed native_system paths; TRUST
describes block replay, fallback boundaries and within-call semantic-verdict
reuse on other checking paths. They remain separately described host/recovery
trust additions, not new authority or execution evidence for P25.

This directory's unchanged tools.trc selects the original system group with
bootstrap/host/digest.trame and the unchanged recovery_source/logic_ast groups.
It selects neither native_system nor the block interpreter. The baseline
normative design dependencies are unchanged. P25 neither supplies nor accepts
semantic-verdict reuse. External compiler reconstruction/product selection is
never an origin or execution proof. Updating these public-document pins does
not import the other paths' implementation, results or trust claims.

### Fresh validation required

Rebuild/check both programs with newly established, distinct program-specific
TRANSFER_INPUT_PIN and CASES_INPUT_PIN as above. Independently retain the new
SHA256 of dependencies.trc outside this self-bound guide, and use it as PIN.
Do not use the historical dependency pin, another program pin or an executable's
own untrusted report. Keep selected local tools.trc only in isolated build
scratch; run the admitted tools from the unchanged original source root.

Run controls, diagnose, emit and check a fresh closed package. Evidence KIND
must match the independently selected complete target and remain explicit:

```text
NEW_CASES.exe
NEW_TOOL.exe diagnose PIN selected-product SELECTED
NEW_TOOL.exe emit PIN selected-product SELECTED NEW_PACKAGE
NEW_TOOL.exe check PIN selected-product SELECTED NEW_PACKAGE
```

Use reconstruction-only instead only for independently reconstructed evidence,
with the existing open producer-match/origin qualifications. Neither evidence
kind authenticates producer origin or correctness. Audit every fresh inventory
row and all shards, replay every exact problem with independently supplied
derivations under the installed kernel, then repeat exact package checking.
Retain input/tool pins, settings, start/end/stage/exit diagnostics and failures.
No build, controls run, package generation/check, target comparison, derivation
or kernel result was performed for this rebind by its author. All prior logical,
machine-value, global-control and release openings remain explicitly open.
## P222 subject metadata rebind (historical)

P222 used compiler.trc, 33,242 bytes, with SHA256
7bd298c8aa8db62cbf556b53e48826bdd7ae3f4b8ff0d9bbe5241383db84adf7.
Independent hashing then verified all 250 original part digests in manifest
order, with positive lengths totaling 3,221,299 bytes and no mismatch. These
are input identity checks, not source execution, target matching or proof replay.
The P203 identities and measurements above are historical, not current results.

Before this rebind, all 46 dependency entries matched their recorded bytes and
hashes, including selected recovery modules and public normative specifications.
Only the strict subject identity, guide metadata and their dependency rows are
updated. The same 46 roles/order, canonical encoding, filenames, CLI, controls,
selection, formulas, premises, resource limits and trust boundaries remain.
Neither the host trust additions described above nor external reconstruction
confer origin, execution, semantic-verdict reuse or release authority on P25.

The integration supervisor must freshly establish both program-specific input
pins and the external dependencies.trc pin, then follow the build/check,
controls, explicit evidence-kind diagnosis/emission/check and all-shard replay
instructions above. Use new product/package paths and repeat exact package
checking after replay. No prior inventory counts, build receipts, target matches
or proof verdicts are asserted for this compiler. All prior open gates remain.
No builds, tests, Trame execution, target comparison or kernel replay were run
by the author for P222; no Git writes or changes outside this component occurred.
## P257 current-subject metadata rebind

The current compiler.trc is 33,242 bytes with the SHA256 at the top of this guide.
Independent hashing verified all 250 ordered original part digests, positive
lengths totaling 3,335,868 bytes, and no mismatch. These are byte-identity checks
only, not execution, target matching or kernel replay. The original P25 work
and the P203/P222 integration metadata above remain historical; their subjects,
counts, pins, build receipts and proof results are not current-stream evidence.

All 46 dependency entries matched their recorded actual bytes/hashes before
this rebind, including selected recovery modules and public specifications.
Only the strict subject pin, current guide metadata and their dependency rows
change. Roles/order, canonical encoding, filenames, local tools selection,
function bodies, goals, assumptions, semantics, trust boundaries and caps stay
unchanged. No other dependency is rebound by name alone or silently omitted.

The current integration's stream-enabled host selection is separately
identified by public bootstrap/host/tools.trc: 42,843 bytes, SHA256
24fd070b11b88f2f684dc3b603ef2aaf987f5b94867d47b8ff17945f86c57f42.
Its actual bytes were hashed here. This is distinct from this component's
unchanged local tools.trc and its exact existing 46-role closure; no extra role
or streaming authority is added to P25. The public host-manifest identity is
integration-selection metadata, not a substitute for the actual selected tool
packet/content bindings, dependency pin, independent execution or provenance.
Stream enablement is not relabeled as originally authored P25 verification.

The integration supervisor supplies fresh evidence after rerunning the build,
program-specific input-pin checks, controls, explicit evidence-kind diagnosis,
emission, exact package checks and every required kernel replay described above.
Use fresh products/packages and a newly retained external dependencies.trc pin;
repeat exact package checking after replay. selected-product still means only
externally selected complete bytes with origin open; reconstruction-only must
remain so labeled. No old counts or verdicts are asserted for this compiler.
All logical and authority openings remain. This author performed no builds,
tests, Trame execution, target comparison, kernel replay or Git writes for P257.
