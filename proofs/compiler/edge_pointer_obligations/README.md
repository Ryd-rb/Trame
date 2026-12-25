# P56: pointer components on GO/IF arms

Source-only independent companion to frozen P25. No build/test, derivation,
producer acceptance, whole-compiler verification or release is claimed here.
Only this directory is authored. The local manifest imports P25 read-only;
no P25 source, proof package or logical goal forest is copied or regenerated.
No other proof component internals or producer implementation are used.

## Build and run

In an isolated build copy, select these sources and copy this directory's
`tools.trc` to scratch `bootstrap/host/tools.trc`. Leave the original host
manifest unchanged. Use independently bound startup tools and an independently
retained **program-specific** host input-packet SHA256 INPUT_PIN:

```text
start build edge_pointer_obligations NEW_TOOL.exe INPUT_PIN
start check edge_pointer_obligations NEW_TOOL.exe INPUT_PIN
```

Run from the original source root. OUTPUT must be fresh. CODE is a separately
supplied complete code.words file, not produced by this component:

```text
NEW_TOOL.exe cases
NEW_TOOL.exe generate compiler.trc CODE OUTPUT
NEW_TOOL.exe compare compiler.trc CODE OUTPUT
```

There is one CLI/standalone library closure. The library entry is
`ep_prepare(context, manifest_path, code_path)`. Its packet contains a P25 bundle
and retained source-part views. Use `t_bundle_write(packet[0], directory)` or
`t_bundle_check(packet[0], directory)`, then **ep_drop(packet)**, not direct bundle
destruction. Failed invocations must be isolated and their diagnostics retained.
No cleanup, Git, configuration or release authority is provided.

Keep the delivery `dependencies.trc` SHA256 independently. Compare the package's
`dependencies` Artifact to that retained pin and verify the host input packet;
this CLI is not a self-authentication mechanism. Source-to-executable and
installed-kernel authority remain external owner obligations.

For every ordinal N in the immutable inventory, in its recorded numeric order:

```text
recovery derivation OUTPUT/problem-N.trc OUTPUT/goal-shard-N.trc DERIVATION_N
```

Use the installed independently selected kernel. Keep derivations/logs outside
the closed package. The attachment's problem Artifact role is `problem`; the
last problem member has exact role `goals`. Physical filenames are not role IDs.
Every shard needs its own bound roots and checking. Regenerate/compare before
and after replay. Statements only are supplied: no derivations or new rules.

## Scope and actual subjects

The original compiler manifest is fixed by SHA256
`1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff`.
`r_read_frozen` authenticates each original typed !s1 module and ordered length;
`r_source_decode` and `r_source_words` supply the independent original recovery
path. Actual separately supplied complete CODE must match the reconstructed
TCODE01 bytes exactly. P25's distinct `t_decode` reader then consumes actual
word fields, and `t_pair` checks the exact source/target terminal and both edges.
P56 reads actual target operands separately; it never substitutes a source
expression for a target expression.

Every GO/IF arm is visited in manifest/function/block/arm order, including cold
and locally impossible arms. Equal destination labels do not merge arms. Full
labels, arities, payload positions/types, guards and bindings are checked before
pointer projection. Pointer-free arms have explicit rows without pointer roots.
A terminal counts as pointer-bearing if either arm has pointers. Counts are
computed, not acceptance constants. RET is counted open; CALL, scalar operations
and all other semantic classes remain outside P56. Unsupported source classes
or any mismatch fail closed, not by dropping a site.

Only **conditional pointer value transport** is generated: both abstract
allocation identity (Nat) and offset bits (Word64) at every pointer argument of
each directed arm, independently of selection. P25 branch correspondence,
machine-value representation, validity, grants, permissions, memory, faults,
fresh successor environments, CALL/RET, loop induction, producer origin and
whole-program claims remain open. No memory-map, range, fault or permission
premise is added. Matching CODE to independent words is not producer provenance.
`scope.trc` states these limits and is authenticated by a compiled exact SHA256.

## Exact public D/H/B

For one pointer-bearing arm, number distinct referenced pointer **locals** by
first occurrence in the full payload, ignoring scalar positions. Duplicate
uses of the same typed local share one pair; different locals are not assumed
to denote different pointer values. U is the number of these locals and M the
number of pointer arguments, including repeats. Source and actual target local
substitutions are separately extracted and checked. Canonical shape is:

```text
[U [[source-alias target-alias] ... M entries in payload order]]
```

One goal per distinct logical shape is emitted on first use:
`edge-pointer.HASH.transport`. Exact full positions are bound at every use site,
not duplicated into logically identical schemas. Digest collisions reject.

D lists, oldest to newest, **all U source pairs, then all U target pairs**:

```text
[Nat [Word 64] ... U source pairs ... Nat [Word 64] ... U target pairs ...]
```

For alias a (0 <= a < U), de Bruijn components are:

```text
S_id(a)  = [v (4U - 2a - 1)]    S_off(a) = [v (4U - 2a - 2)]
T_id(a)  = [v (2U - 2a - 1)]    T_off(a) = [v (2U - 2a - 2)]
```

H has exactly 2U entries, alias order 0..U-1, identity then offset:

```text
[eq S_id(a) T_id(a)]
[eq S_off(a) T_off(a)]
```

No branch, edge agreement, selected outcome, map relation, pointer validity or
fresh-environment fact is in H. H is consistent for arbitrary source pairs by
choosing corresponding target components equal; no infeasible-arm premise is
used to make the theorem vacuous.

For each pointer argument in full-payload order, with independently decoded
source alias s and actual target alias t, form the actual target **argument's
pointer pair** Q = `[tuple T_id(t) T_off(t)]`. Append these two ordered B leaves:

```text
[eq S_id(s)  [get Q 0]]
[eq S_off(s) [get Q 1]]
```

Q is the two-component tuple of that argument, not a repeatedly expanded tuple
of the entire edge. This keeps statement size linear while coverage binds each
argument's position in the full edge tuple. B is the balanced conjunction of
all 2M leaves: split each ordered range at `first + floor(length/2)` recursively.
All reads are incoming component variables; no progressive destination update
can overwrite a cyclic or duplicate argument. There are no scalar goals, map
terms, branch hypotheses, or extra conjuncts. The existing proof typechecker
checks every sequent before emission. Tuple/projection, hypothesis and
conjunction construction suffice at the installed logical interface; no rule is
added or weakened. The bridge to actual machine pointers remains open.

## Coverage and exact instantiations

Coverage rows, one per directed GO/IF arm, are:

```text
[part function-ordinal function-name global-block block-name site
 source-begin source-end target-word-begin target-word-end opcode arm-ordinal
 source-guard-operands actual-guard-operands
 source-target-name source-local-target source-global-target actual-global-target
 actual-target-header-word full-arity source-parameter-types actual-parameter-types
 source-operands actual-operands positions aliases schema-or-null goal-or-null status]
```

Spans are half-open; bytes are original part-local, words are zero-based.
Operands use P25's exact `[type local low high]`; local UINT64_MAX denotes a
literal, forbidden for pointers. Types are bool=1, ptr=2, unsigned widths=3..7,
signed widths=8..12. Scalar entries are structural data only, not scalar proofs.
`positions` rows are `[full-payload-position source-alias target-alias]` in
increasing payload order. `aliases` rows are `[alias 2 source-local target-local]`.
This binds every typed pair and every repeated use. Source and target local
ordinals include parameters and preceding results, scoped by function/block.
No unreachable/cold exemption is used. Status is `pointer-components-local` or
`no-pointer-values` with null schema/root in the latter case.

Summary fields are:

```text
[go-if-terminals pointer-terminals directed-arms pointer-arms pointer-occurrences
 schemas roots functions ret-sites-open blocks]
```

Schemas rows are `[hash goal-id shape]`. One root may cover many checked directed
arms with the same logical shape, including distinct equal-label IF payloads.
Source/target pointer order or stale bindings never become new H assumptions.

## Immutable package/index

Use the frozen P25 generic row pools, bindings, role paths and exact-file-set
comparison, without invoking P25 analysis/generation. Coverage/schema fragments
and goal/problem files are <=131072 bytes. Goal shards contain **1..16 roots**;
whole-row packing may end a shard sooner on its byte bound. There are no empty
phantom shards, dropped roots, or duplicate IDs. One oversized root fails open
as unsupported, without changing its statement. Other generated ordinary records
are <=4 MiB; existing kernel depth/context/operation limits remain unchanged.

`inventory.trc`, format `trame.edge-pointer-index/1`, has exact fields
`coverage format goals schemas scope summary`. Data and goal rows are:

```text
DATA_ROW = [ordinal first-row count Artifact]
GOAL_ROW = [ordinal first-root count Artifact problem-role problem-path [ordered-IDs...]]
```

Offsets/counts are global and contiguous. Actual goal bytes are independently
read back in memory to compare all ordered IDs/counts with the immutable index.
Every count matches derived source-arm/schema/root totals. Coverage/schema
artifact roles are `coverage-N`, `schemas-N`; goals are `goal-shard-N`.

`role-paths.trc` reuses P25's exact generic `trame.transfer-role-paths/2` contract:
all flat package paths plus scoped aliases `[problem-N problem problem-N.trc]`
and `[problem-N goals goal-shard-N.trc]`. It is separately pinned in each problem.
Artifact IDs contain only lowercase letters/digits/interior hyphens, <=96 bytes;
no path is used as an Artifact name. The scoped kernel roles are exact.

Each `problem-N.trc` binds the same complete ordered common closure, then a
final `goals` Artifact for its shard. All original subjects, actual helper
source bytes, scope, coverage, schemas, all goal fragments, index and role table
are common inputs. Hash/count bindings are computed from real immutable bytes,
not candidate-supplied statements. Common closure serialization is reused, not
rehashing or copying the complete inputs into every problem. Problems never
include other problems, derivations, verdicts or the sealing manifest.

The final `manifest.trc`, format `trame.edge-pointer-package/1`, has fields
`artifacts format index problems scope status subject-map`. Artifacts list every
file except this sealing manifest; problems are in numeric order. The index
contains problem names/paths but no problem hashes. Role paths contain paths,
not self-hashes. The sealing manifest is not a problem input: no identity cycle.
Exact compare regenerates the entire closure/file set and every byte.

The original manifest is retained once, original source bytes once as aggregate
plus ordered binary lengths, and actual code.words once. `parts.trc` rows
`[part start bytes sha256 original-relative-path]` preserve every original part
boundary and digest. Part snapshots are borrowed views of retained source bytes,
not duplicate per-part file copies. Rechecks use ordinary-file identities and
exact bytes. There is no rebundled P25 subject/proof forest or unrelated input
store. `subject-map.trc` binds these roles and declares only complete-word
matching, with producer origin open.

`dependencies.trc` authenticates count/SHA256 for every compiled helper path in
the local manifest, the manifest itself, scope and public contracts. Missing or
duplicate paths/groups/roles fail closed. Every listed file is actually read,
checked and retained once. Required P25 public contract and normative source,
kernel, compact, host and recovery references are explicit dependencies. Scope
has a separate compiled digest; the exact compiler manifest pin is enforced.
Original bytes are never normalized. New ordinary records have no final LF;
new sources are LF UTF8 without BOM. No personal/machine paths are embedded.

Bounds: original source/target and each ordinary record <=4 MiB; tuples <=256;
locals <=65536; blocks/functions <=131072; schemas <=8192; goal roots <=8192;
root contexts <=1024 variables/512 hypotheses; <=4096 fragments per pool and
<=4096 total package roles. Aggregate pool budgets are 64 MiB coverage, 16 MiB
schemas, 64 MiB goals. These are aggregate many-file budgets, not raised record
or kernel grants. Any exceeded bound is unresolved, never truncation.

## Controls and remaining validation

`cases` uses public synthetic original !s1: duplicate pointer locals, interleaved
scalars, equal-label IF arms with different bindings, a cyclic pointer swap,
a cold literal-false IF whose unselected pointer arm still receives a goal, a
pointer-free arm and RET. It checks derived site/arm counts, actual deduplication,
exact full positions and distinct use-site aliases, D/H order/types, both ordered
component projections and balanced B. Seventeen small real component goals force
the 16-root shard boundary. In-memory package controls check exact goals aliases
and global membership; corruptions exercise target labels, pointer order/type,
stale locals, magic, truncation, stale symbolic aliases, scope and production
manifest pins. Resource/internal errors cannot count as corruption refusals.
No revised control has been run by this author.

Owner batch: build/check the program with its exact input pin; run cases; generate
from authenticated originals and the separately supplied complete actual CODE;
compare exact files; independently audit all directed arms, summary counts,
positions/aliases and schema uses; submit every shard's derivation to the
installed kernel, then compare again. Mutate coverage rows/shards, root IDs,
index counts/order, source/dependency bytes and roles to exercise refusal.
Controls or local logical roots cannot authorize a whole compiler or pointer
memory model. P25 remains frozen and its branch/fresh-environment/representation
boundaries remain explicit; P56 adds only this component-value family.
