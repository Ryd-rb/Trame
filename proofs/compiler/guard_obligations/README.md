# Guard-derived scalar obligations

P31 independent first slice originated at source subject base
`6080ea2d874b780df47a1633ca994de011b37029`, with historical compiler manifest pin
`1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff`.
Those historical bindings/results do not establish this installation's results.
Fresh installation validation is required. No proofs, new kernel rules, producer
imports, compiler-source changes or release authority. P17 is read-only; its
generic negative statements are neither replaced nor made provable here.

## Installed subject (P251)

The enforced current compiler manifest pin in `gd_pin` is:

```text
d2ee4b6c172ed333afaa41e7fc5d9e0fd550749c73cbf964fdca4fcc646ce487
```

Static byte/hash review matched all 250 ordered manifest rows to installed files
(3335868 module bytes total). Both declared tool closures were hashed; their local
manifests and the four bound systems/typed-format/kernel/compact references retain
their P218 identities. This stream-support refresh establishes no new
semantic, ABI, platform-support or proof result for these components.

The main `bootstrap/host/tools.trc` installation identity is 42843 bytes, SHA-256
`24fd070b11b88f2f684dc3b603ef2aaf987f5b94867d47b8ff17945f86c57f42`.
This is installation context, not either component's standalone build manifest
or an executable/packet pin. Continue to use the copied local manifest below
and independently selected current program/profile input pins.

Historical P236 used compiler manifest
`88d0bf88f7d8abefd6af469ab0a6b22aeb84bb7d7d8e13be493b437dd1381f18`,
33242 bytes, with a static match of 250 module rows totaling 3290127 module bytes.
Its Linux product-support installation used main host manifest SHA-256
`c7e5862785fce1e948abd6baf87cb6a789debe4dab174f21117fc55b0c42a34a`
(42803 bytes). These identities and disclosures are historical, not validation
of this stream-support refresh.

Historical P218 used compiler manifest
`7bd298c8aa8db62cbf556b53e48826bdd7ae3f4b8ff0d9bbe5241383db84adf7`,
33242 bytes, with a static match of 250 module rows totaling 3221299 module bytes.
That refresh changed compiler pe/startup/invoke/files and recovery
file_services/pe/pe_container/control_package_legacy. Those identities and static
disclosures remain scoped to P218 and do not validate this installation.

Historical P197 used manifest
`9cc4c62a0b46d5117d639b7fbed75329addbb27064a29fe1e9f092584335cefc`,
33242 bytes, with a static match of 250 parts totaling 3214196 module bytes and
unchanged bound systems/typed-format/kernel/compact references relative to the
historical source base. Those disclosures apply to P197, not this refresh.
Current typed site/goal, unsafe, infeasible and no-success counts, builds,
controls, generated packages and replay require fresh validation.
Regenerate from the complete current closure; do not transfer historical counts,
shape IDs, selected site ordinals, packet pins or results. The only model edit is
the installed manifest identity; no formula, scope, selection, residual,
infeasible/no-success case, resource limit, closing rule or authority is changed.

## Build and commands

Copy the selected sources and this local `tools.trc` into an isolated build
root, installing its copy as `bootstrap/host/tools.trc`. Do not edit the
original host manifest. Paths are single-quoted; group/program names use
underscores. Use independently bound, program/profile-specific input pins:

```text
BOUND_START build guard_obligations NEW_TOOL
BOUND_START check guard_obligations NEW_TOOL GUARD_COMMAND_PROFILE_0_INPUT_PIN
BOUND_START pack guard_obligations_library NEW_PACKET GUARD_LIBRARY_PROFILE_2_INPUT_PIN
```

The public build syntax permits an optional input pin:
`start build PROGRAM NEW [INPUT-SHA256]`; the short example above is valid.
The checking pin is independently selected for the exact current guard command
program/profile and artifact; the pack pin is separately selected for the current
entry-free library/profile. Neither is the compiler-manifest SHA-256. Recompute
these input pins from the installed closures rather than reusing historical pins.

The library is entry-free: pack it, do not add a dummy entry or try to build
it as an executable. Run the CLI from the **original source root**:

```text
NEW_TOOL generate compiler.trc MANIFEST_SHA256 NEW_DIRECTORY
NEW_TOOL check compiler.trc MANIFEST_SHA256 PACKAGE_DIRECTORY
NEW_TOOL controls compiler.trc MANIFEST_SHA256
NEW_TOOL site compiler.trc MANIFEST_SHA256 SITE_ORDINAL NEW_DIRECTORY
NEW_TOOL check-site compiler.trc MANIFEST_SHA256 SITE_ORDINAL PACKAGE_DIRECTORY
```

`MANIFEST_SHA256` must equal the frozen pin above and the actual manifest bytes.
`SITE_ORDINAL` is the canonical unsigned zero-based row index in `sites.trc`,
not a function allowlist. Only an `OPEN.entailment` row can be selected.
All destinations must be fresh. Incomplete writes are not reusable packages.
Success exits 0 with `status OPEN`, `released ~`; invalid inputs exit 4,
unsupported/resource/internal failures 5, I/O failures 6. No command invokes a
compiler, solver, submitted proof or generated executable.

## Soundness boundary and supported expressions

Authenticate every ordered source part and decode the actual `!s1` closure
with recovery `r_source_decode`. Cross-check AST function/block/instruction
counts and spans. Inventory every control-flow edge, including cold blocks,
cycles and both alternatives of an IF with the same destination. Independently
re-enumerate the complete incoming list before constructing its site's goals.
Function block zero additionally has unrestricted typed function entry.
A nonentry block with no predecessors remains OPEN, never vacuously discharged.

For every cast/shift whose generic typed envelope cannot establish P17's
condition, attempt **one-hop** ingress entailment. Source def-use expands:

- integer/Boolean comparisons `lt`, `eq`, `le`;
- Boolean `and`, `inv`, `xor`, `or` (not integer masks);
- integer/Boolean `select`, as kernel `ite`;
- integer `cast`, as mathematical value preservation **conditional on the
  earlier cast being defined**, with its source site in the trace/prefix gates.

Other already-defined scalar locals are opaque, source-typed variables, shared
by exact local identity within one state bank. No arithmetic, mask, callee,
loop invariant or hand-written range fact is imported. Forgetting unmodeled
relationships overapproximates states and makes entailment harder. A relevant
pointer value is unsupported; an opaque Boolean result can still be a Boolean
input to selection, without assuming facts about its producing operation.

Only definitions strictly before an operand use may be expanded. Target
block parameters are related to the actual edge arguments by exact typed
transport equalities. Irrelevant parameters are projected away. Different
incoming cases use separate predecessor state banks; even self-edges never
identify a predecessor value with its successor value without transport.
This slice does not propagate guards across an intervening block.

**Eager evaluation is not waived.** Both selector operands have already been
computed in source execution. Every target/predecessor prefix retains its own
OPEN definedness gate, including operations on an unselected arm. A later
selector/branch never protects an earlier operation in the same execution.

## Exact kernel goals

All statements use installed `trame.derivation/1` sorts and terms. Let `T` be
`[Tuple S0 ... Sn]`, with each source root's sort `Int` or `Bool`, and
`xj = [get [v 0] j]`. For each integer root of source type U, `H` contains,
in root order, exactly:

```text
[le [z MIN_U] xj]
[le xj [z MAX_U]]
```

Boolean roots have no extra assumptions. Bounds include signed/unsigned
8/16/32/64/128-bit types; literals retain their exact mathematical values.
There is no assumed target range or unexplained guard predicate in H.
The target condition G is exactly:

```text
cast:  [and [le [z TARGET_MIN] X] [le X [z TARGET_MAX]]]
shift: [and [le [z '0'] X] [lt X [z WIDTH]]]
```

For each incoming case i, Ri is a conjunction of its actual expanded branch
condition/polarity and relevant parameter-transfer equalities. GO uses `+`;
true IF uses its condition; false IF uses `[imp CONDITION -]`. Function entry
has Ri=`+`. No incoming case may be dropped to strengthen the precondition.
The joined goal and each case's separate numeric nonvacuity goal are:

```text
D = [T]; H = SOURCE_TYPE_BOUNDS; B = [imp OR(R0 ... Rk) G]
D = [];  H = [];                 B = [some T [and AND(SOURCE_TYPE_BOUNDS) Ri]]
```

The above is schema notation, not emitted names. Actual records contain only
binary, balanced `and`/`or` trees. Empty conjunction is `+`, disjunction `-`.
With no roots there is no Tuple binder: D/H are empty and nonvacuity is the
closed conjunction itself. Sequent valuations universally quantify D.

Nonvacuity is satisfiability in this typed local model, **not** a source
execution/coverage witness. Impossible edges keep an unsatisfiable live goal;
no unreachable/cold exemption follows. Conditional entailments may themselves
be unprovable. No output is labeled safe or proved by the generator.

## Packages, sharding and identities

Each package has exactly eight files, in fixed order:

1. `inputs.bin`: unmodified captured input bytes concatenated.
2. `subjects.trc`: `(format trame.guard-subjects/1 inputs ROWS scope
   trame.guard-definedness/1)`, row `[role logical-path offset bytes sha256]`.
3. `parts.bin`: the exact positive little-endian u64 source-part lengths used
   by the decoder, in original compiler-manifest order.
4. `edges.trc`: complete ingress inventory described below.
5. `sites.trc`: complete cast/shift inventory and goal/guard mappings.
6. `goals.trc`: `!1 [[guard-gN SEQUENT] ...]`.
7. `problem.trc`: exact ordered kernel Artifact array.
8. `manifest.trc`: seven preceding `[filename Artifact]` rows, format
   `trame.guard-obligations/1`, explicit scope and `status OPEN`.

Artifacts have `(bytes N name ROLE sha256 DIGEST)`. Roles use short lowercase
letters/digits/hyphens, never paths; the final problem role is exactly `goals`.
The global problem orders: compiler manifest; all original modules; systems,
typed format, kernel and compact specs; local tool manifest; its complete
ordered source closure, including the two read-only P17 helper sources;
running tool bytes; generated subjects, parts, edges, sites and finally goals.
All captured bytes are retained, not merely hashed. Absolute paths/OS file
identities are used for revalidation, never emitted as logical identities.

Intern identical sequents in first site/goal encounter order. Join precedes
that site's nonvacuity goals; repeated sites may share a theorem shape but
keep separate source/edge mappings. Every consumed file is byte-counted and
SHA-256-bound. No derivation/verdict/problem circular input is admitted.
New records are canonical compact UTF-8, no BOM or final LF. Original bytes,
including manifest spelling/line endings, are never normalized.

The global goal set is an inventory, **not a promise all its goals hold**.
Use `site` for a useful indivisible proof shard: its `goals.trc` contains the
selected site's join and **every** incoming case's nonvacuity goal, deduplicated
and filtered in global goal order. `inputs.bin` additionally retains the full
global goals and exact selection record `(format trame.guard-selection/1
site N)`. Their `all-guard-goals` and `selected-scope` Artifacts and offset rows
are bound before generated inputs in the new problem. Full parts/edges/sites
are unchanged; other sites and all residual gates remain OPEN. Manifest scope
is `selected-immediate-ingress/1`, not full compiler correctness.

`check`/`check-site` rebuild from the authenticated source and compare all
files, names, original identities and bytes. Neither accepts a proposed
selection/goal list as authority. Before proof authoring, freeze and check the
chosen package, then preserve its exact problem/goals bytes for:

```text
RECOVERY derivation PACKAGE_DIRECTORY/problem.trc PACKAGE_DIRECTORY/goals.trc DERIVATION
```

## Mapping and composition gates

`edges.trc`: `(edges ROWS format trame.guard-edges/1)`, each row:

```text
[edge-id module function source-block edge-index target-block polarity begin end prefix-limit]
```

Polarity is GO=0, true=1, false=2, function entry=3. Entry source-block and
edge-index are U64_MAX. Other spans are the actual terminator's module-relative
half-open span. Prefix limits count preceding steps, excluding the terminator.
All ordinals are zero-based; function ordinals are global, blocks local.

`sites.trc`: `(format trame.guard-sites/1 scope immediate-ingress/1 sites ROWS
 totals [scalar-sites negative-envelope-sites emitted-sites residual-sites goals])`.
Rows, root descriptors and def-use traces:

```text
[module function block instruction begin end opcode status reason join-id ingresses roots traces prefixes gates]
ingresses = [[edge-id nonvacuity-goal-id Ri] ...]
roots     = [[bank block local type definition-index begin end] ...]
traces    = [[bank block local definition-index begin end opcode] ...]
prefixes  = [[block exclusive-step-limit] ...]
```

Bank 0 is the target state; each real predecessor bank is `edge-id+1`.
Root list order gives Tuple projection indices. Parameter definition-index is
U64_MAX; other definitions have exact source spans. Type/opcode encodings are
those of recovery `wide.trame`/`program.trame`. Traces include expanded casts,
selectors/comparisons and opaque definitions. Prefixes include the target's
pre-site steps and every real predecessor's complete pre-terminator steps.
All are still separate required source-definedness subjects.

Statuses are `OPEN.entailment` (goals generated, not proved), `OPEN.unsupported`
(no new goal; exact reason), or `OPEN.prior-envelope` (no P31 claim, including
identity casts; does not assert anything was closed by P17). Unsupported and
prior rows retain all ingress IDs with null goal/relation fields.
Every row retains the following unresolved composition gates:
`prefix-definedness`, `source-execution`, `edge-semantics`, `branch-coverage`,
`calls-loops`, `translation-composition`. Numeric proofs cannot close these.
This is not GO/IF target translation validation or full function correctness.

## Library, controls and resource limits

The entry-free library exports `gd_*` without CLI/controls. Call `gd_freeze`,
`gd_flow`, `gd_package`; optionally `gd_select_package`; then `gd_write` or
`gd_check`. Provide the frozen executing runtime's path to `gd_freeze`.
Dispose success objects with `gd_package_drop`, `gd_flow_drop`,
`gd_frozen_drop`. Treat the graph/index immutable outside development controls.
Failures use recovery's raised diagnostics: decode failure needs a disposable
bounded process because the decoder has no partial-graph destructor. Original
revalidation is a snapshot check, not a filesystem lock or a compilation proof.

Fourteen defined controls require fresh execution: deterministic
regeneration; stale manifest pin; source-byte mutation; missing partition;
omitted edge, site, goal and problem member; weakened goal; missing incoming
case; flipped edge polarity; forbidden forward definition; a real expanded
integer comparison changed between lt/le in copied source and redecoded,
requiring a changed resolved joined statement; and a selected-shard omission
with retained-original prefix checking. No synthetic source/function lists,
proofs or generated class-specific artifacts are checked into this directory.

Limits: inherited 256 modules, 512 captured files, 4 MiB compiler source,
64 MiB retained input pool and recovery parser/word limits; 131072 total
entry/edge cases; per-site 16 complete ingress cases, 64 scalar roots, 256
trace definitions, 24 recursive def-use calls, 100000 expression work units,
64 KiB terms; globally 4096 unique goals and 4 MiB per compact output.
Explicit per-site representational/work limits leave that complete site OPEN;
global capacity/allocation failures stop without a usable package. No limit
may truncate predecessors, remove nonvacuity or approve a source operation.