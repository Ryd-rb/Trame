# P214: exact guarded full P138 preservation cases

Independent !s2 library/CLI; AUTHOR UNBUILT/UNTESTED. P138 s0 remains unchanged
and OPEN. This adds exactly eight mandatory singleton obligations, not proofs,
receipts, new rules, assembly registrations or compiler correctness credit.
P173/P138/P126 are read-only source dependencies, never imported theorem results.

## Exact contract and origins

For k=0..7, D and H are RAW byte slices of the actual regenerated P138
`goals-0.trc` / `pc-step-current-preservation` sequent: exactly15 domains and12
hypotheses, unchanged in content/order. Let B0 be that sequent's entire original
B. Let Gk be the raw antecedent of the implication in P138 `goals-(3+k).trc`.
The new sequent is exactly:

```text
[D H [imp Gk B0]]
```

No hypothesis is added, removed or weakened. In particular NO reduction equality,
target guard, post-invariant, proved leaf or receipt is a premise. The original
transition equations already in H remain exactly as originally bound. No case
tuple is substituted into B0. Both whole Dec terms, the complete quantified live
StackRel, all original binders and original conjunction shape remain intact.

All eight source guards must equal the corresponding raw leaves of original
P138 s14 / `pc-step-guard-cover`. Its balanced OR tree is traversed at depth3,
left then right (paths use0=left,1=right), and recomposed byte-for-byte. Each guard
also matches unchanged `ps_guard(ps_inputs(),k)`. Both original reduction and
cover sequents must have exactly the original D/H. No requested subset/count,
Boolean authority or target guard selects the cases.

|k|New exact ID|P138 root|s14 path|
|--:|---|--:|---|
|0|pc-guarded-preservation-stutter|3|000|
|1|pc-guarded-preservation-terminal|4|001|
|2|pc-guarded-preservation-internal-return|5|010|
|3|pc-guarded-preservation-call|6|011|
|4|pc-guarded-preservation-go|7|100|
|5|pc-guarded-preservation-if-true|8|101|
|6|pc-guarded-preservation-if-false|9|110|
|7|pc-guarded-preservation-ordinary|10|111|

These are not P138's reduction-only EQ conclusions, P173's scalar guard transfer,
its eleven projections, its curried composition implication or local witnesses.
Equal-label IF arms remain distinct; no successor equality merges them.

P173 `pco_split`, `pco_slice`, `pco_restore`, `pco_find`, `pco_parent_read`,
`pco_bindings` and `pco_index` are reused directly. Only the narrow raw
reduction/cover guard extraction and eight-case construction are new. P173's
internal splitter is reused for original-byte validation; its leaves are NOT
emitted again or registered as facts here. No new state/transition/guard model.

## Commands and admission

Copy only the local quoted-path tools.trc's selected closure to fresh supervisor
scratch, placing its copied manifest at scratch bootstrap/host/tools.trc. Do NOT
edit the original manifest. All paths are single quoted; group/program names
use underscores. Independently build/admit both programs:

```text
start build pc_guarded_obligations NEW.exe
start check pc_guarded_obligations NEW.exe GUARDED_INPUT_PIN
start build pc_guarded_cases NEW_cases.exe
start check pc_guarded_cases NEW_cases.exe CASES_INPUT_PIN
```

Use distinct independently computed program-specific source-input pins, not
executable digests or self-issued authority. Run at the ORIGINAL frozen root:

```text
NEW.exe dependencies DEPS
NEW.exe generate compiler.trc CODE DEPS P138_DIR NEW_OUT
NEW.exe compare compiler.trc CODE DEPS P138_DIR OUT
NEW_cases.exe
NEW_cases.exe CODE P138_DIR
```

New destinations must be absent. Cases accepts no operands or exactly CODE and
P138_DIR. Bare cases uses independently reconstructed complete CODE ONLY for
structural controls; the normal CLI has NO reconstruction fallback. It accepts
no derivation, verdict, receipt, successful-run flag or supplied contract.

The complete original compiler.trc must actually hash to:
1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff

r_read_frozen binds ALL original modules, byte order, positive part boundaries,
types/imports and complete graph. Existing independent P59/P126/P138 helpers
compare complete selected CODE to independently reconstructed words, then decode
actual headers, types, operands, destinations, qualifiers, cold rows, ordered
edges, sentinel and exact EOF. No dead-code exemption or count-only inventory.

P138_DIR is the original selected obligations bundle, NOT a proof-results area.
`pco_parent_read` freshly recomputes P126 and P138 dependencies, reads both retained
generators as INERT bytes, regenerates P126 then P138, compares every inherited
and parent member and exact closed membership. The original111-member closure,
including original goals/problems/roles/manifest, sources, partitions, full CODE
and both generators, remains REQUIRED. No retained tool executes; no supplied
hash/name/count or alleged provenance confers authority. Origin/admission and
physical/model validity remain OPEN.

## Artifacts and exact bindings

Own common order: dependencies, generator, parent-index, origins, open, roles.
Then goals-0/problem-0 through goals-7/problem-7, then manifest:23 own artifacts.
Each goals file is canonical bare `!1 [[ID [D H B]]]`, exactly one mandatory root.
Each problem is a bare array of the111 original parent members in regenerated
role order under p138- names, these six own common inputs, then exact `goals` LAST.
There are118 references; no own problem/manifest/verdict/derivation is an input.
No circular identity. Parent members are not copied to the output directory.

The reused parent-index pins every original role/path/actual byte count/SHA256,
including original parent manifest; the separately pinned roles table resolves
`parent` to the required P138_DIR and `output` to OUT. Original internal parent
namespaces/bytes are unchanged. No machine paths or executable locations are
serialized. Supplied parent hashes are never substituted for regeneration.

origins.trc pins original D,H,B0 and each exact guard/new sequent. Per-case rows
record new ID/k, original s0 goal role/ID, reduction goal role/ID with sequent path
[2 1], coverage role/ID with three left/right bits, guard and sequent byte pins.
Original main conclusion path is[2]. References resolve through exact parent
bindings; map keys use canonical byte order. These commitments carry no proof.

Common input descriptors are computed once into an immutable per-run prefix;
parent descriptors are reused for index and problems, not rehashed per singleton.
Fresh compare recomputes dependencies, parent and all output. Generation reads
back every emitted file. Before/after checks bind complete original bytes,
partition, manifest, selected CODE, dependencies, original parent (including both
generators) and executing tool bytes. This is frozen-input checking, not a
concurrent-adversary filesystem or authenticated physical-provenance model.

Inherited caps stay unchanged: ordinary goals/source/CODE/dependencies4MiB,
retained/executing tool32MiB, binary64MiB, parent111/output<=128, existing typed
site bounds and reference count<=128. Proof4MiB/8M ceilings remain unchanged.
Unsupported, malformed, missing, changed or oversized material refuses; no
truncation, hidden fallback or larger resource budget. Generated ordinary records
are canonical !1, minimal quotes, one spaces, byte-sorted keys, no final LF.
Original received bytes are never normalized. Source files are LF UTF8/no BOM.
No generated packets or derivations belong in Git.

## Same-DAG obligation and owner validation

P138 s0 stays OPEN until its OWN unchanged full goal is replayed. Each guarded
case must derive the full B0 under its source guard; required reduction, guard
transport, stack push/pop, terminal and data-coupling applications must be replayed,
not cited as receipts. Genuine assembly requires all eight case derivations and
the exact s14 cover derivation in ONE legitimate DAG, with matching contexts and
installed impE/orE rules. No unrestricted Bool split or theorem-import rule.
Separate successful cases, projections, registration or this origin table cannot
close s0 or any P126/history/physical/compiler correctness join.

The reported live-stack leaf near4MiB does not establish that full-case DAGs or
final assembly fit. Fit is unmeasured; cap failures remain unresolved. No case
may be omitted, weakened or relabeled closed to fit. All original semantic,
physical state/stack/pointer/ownership, event/history, hooks/fault/exhaustion/
charge/commit, caller and progress gates remain OPEN.

Authored controls are UNRUN: exact IDs/order/eight-way coverage paths; raw D/H
and entire invariant preservation; missing/duplicate/reordered guards; malformed
parent goal/cover/identity; swapped cached guards; added H; reduction-only or
leaf-only conclusions; no guard; ninth root; restored originals; incomplete CODE;
and optional actual closed parent regeneration plus independently recomputed
ordered problem references/goals-last and malformed problems. These are structural
controls, not inference/type-checking authority or proof derivations.

Owner must build/check both pins, run both cases modes, generate/compare selected
actual inputs and independently generate a second fresh output. Replay EVERY
mandatory root under unchanged caps; preserve all failures. On disposable copies
also omit/rename/substitute same-count parent members, mutate original/CODE/cold
bytes/EOF/dependencies/tools, swap IF guards, alter whole Dec or quantified StackRel,
add target/reduction premises, case-expand B0, and mutate goals/problems/roles/
digests or add outputs; require refusal. Regenerate clean inputs between mutations.
Retain input identities, commands/settings/times/exits and replay evidence. No
release, execution, correctness or closure is claimed by this authoring delivery.
