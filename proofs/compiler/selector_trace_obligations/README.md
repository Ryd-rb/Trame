# P37: extensional selector value/trace obligations

Original P37 authorship and its reported function/root counts are historical.
P259 rebinds onto main base `b0cf1a5c8bd892186b03600a62ece72e8994329d`
with proof-topic merge `2ae6e10b8ffb83122606690ccf47722d9933a059`. Only the
strict compiler-input binding and this guide change. P19 and both local tool
selections remain unchanged for the current stream-enabled dependency inputs.
No externally supplied goals are read. No build, control run, current-input goal
replay, derivation or release decision was performed for this rebind. Original
authorship and earlier integration metadata/results are not current validation
authority; fresh evidence belongs to the owner's rerun.

Both selectors' `recovery source` groups retain P205-02's 52 ordered paths and
still exactly match the current public host manifest. The obsolete
`bootstrap/recovery/trame/replay.trame` is in `verification_commands`, not this
selection. No host authority or block groups are added. The complete actually selected tool basis remains captured,
including manifest bytes, source paths/authority, offsets, lengths and hashes;
regenerate all program-packet pins and packages for the current inputs.

The current public `bootstrap/host/tools.trc` is 42,843 bytes, SHA-256
`24fd070b11b88f2f684dc3b603ef2aaf987f5b94867d47b8ff17945f86c57f42`.
The existing ordered dependency closure, authority and filenames are retained.
Actual selected shared dependency bytes were hashed without inspecting their
implementations. Their current content identities must be captured afresh by the
unchanged tool-basis procedure; no earlier digest or result is reused as current.
This static metadata review does not validate stream behavior or proof replay.

## Current binding and historical evidence

The current `compiler.trc` is 33,242 bytes with SHA-256
`d2ee4b6c172ed333afaa41e7fc5d9e0fd550749c73cbf964fdca4fcc646ce487`.
Static input checking found all 250 manifest-ordered source parts present, positive
lengths totaling 3,335,868 bytes, and exact agreement with every declared SHA-256.
The little-endian u64 length partition SHA-256 is
`67a350ceb41278c2884ae7ec4bff6b60e087fd63a75b89ac112d2500a5c13b4a`.
This is byte-binding evidence, not a build, semantic proof or current inventory.

The prior P224 integration at main base
`c6b7323d8878817394b794cdce3dcc91fea5c8cb`, with source merge
`6afbd34979e65323973098eff08e39c48c3c939e`, used manifest SHA-256
`7bd298c8aa8db62cbf556b53e48826bdd7ae3f4b8ff0d9bbe5241383db84adf7`,
250 parts totaling 3,221,299 source bytes, and length-partition SHA-256
`3da708174dd033ff92a90807903bd3f3509054da6f7eba9b4e8521df29cea54d`.
That earlier binding and any earlier results are historical only.

The prior P205/P205-02 binding at main base
`4df0eea4c707c41dcb56400dcc65b644c34f2f80` used manifest SHA-256
`9cc4c62a0b46d5117d639b7fbed75329addbb27064a29fe1e9f092584335cefc`,
250 parts totaling 3,214,196 source bytes, and length-partition SHA-256
`6909745c1cde67d13104462e67cb1fac063812d481a0e80889e833a104985bdf`.
These are historical input identities only, not current validation authority.

Earlier owner-reported 36 selected functions and 72 selector-trace roots refer
ONLY to the historical `6080ea2d874b780df47a1633ca994de011b37029` source and
compiler-manifest SHA-256
`1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff`.
They do not establish counts, replay results or closure for the current binding.
Regenerate all inventories, program-packet pins, dependencies and both target-mode
packages from current inputs. Exact selections, D/H/B, roles, scopes and modes
are unchanged; no formula, filtering, policy, budget or authority is relaxed.

## Build and validate

Use this local `tools.trc` as scratch `bootstrap/host/tools.trc` in the owner's
isolated build copy. Do not replace the original shared manifest. All paths are
single-quoted host-manifest paths. Build/check with independent program packet
pins (replace placeholders with reviewed lowercase SHA-256 values):

```text
start.exe build selector_trace_obligations scratch/selector_trace.exe INPUT_PIN_TRACE
start.exe check selector_trace_obligations scratch/selector_trace.exe INPUT_PIN_TRACE
start.exe build selector_trace_cases scratch/selector_trace_cases.exe INPUT_PIN_CASES
start.exe check selector_trace_cases scratch/selector_trace_cases.exe INPUT_PIN_CASES
start.exe pack selector_trace_library scratch/selector_trace_library.bin INPUT_PIN_LIBRARY
```

Pins include ordered source bytes and the packet profile. Commands select profile
0; the library packet selects profile 2 and needs its own pin. `start check`
compares executables, not packed library bytes. Independently validate the library
packet and profile using the normal packet procedure. The library source group
is `selector_trace_lib`, depending on the read-only P19 group and public recovery
closure; exclude either main group when composing another library consumer.

Run from the original source root with both source directories present:

```text
scratch/selector_trace_cases.exe
scratch/selector_trace.exe reconstruct compiler.trc scratch/p37-reconstructed
scratch/selector_trace.exe check-reconstruct compiler.trc scratch/p37-reconstructed
scratch/selector_trace.exe emit compiler.trc inputs/code.words scratch/p37-subject
scratch/selector_trace.exe check compiler.trc inputs/code.words scratch/p37-subject
```

Output directories must be new. Generation is complete before directory creation;
I/O failure can leave an unusable partial directory. Every stored byte is read
back, and replay checks exact closed directory membership. No outputs belong in
Git. No cleanup is attempted. The selected original compiler manifest must have
SHA-256 `d2ee4b6c172ed333afaa41e7fc5d9e0fd550749c73cbf964fdca4fcc646ce487`.
Original module bytes and positive little-endian u64 part lengths remain bound.

## API and equations

`st_tool_basis(context)` captures the complete selected command's local host
manifest, dependency sources (including P19 and P37), paths, source/host authority,
offsets, lengths and computed SHA-256. `st_generate(context, frozen, words,
selected, basis)` returns P19's bundle shape; `frozen` is an unchanged
`r_read_frozen` result, not a producer parse tree. Use `sr_store`/`sr_check` on the
returned bundle. Retain borrowed frozen/basis/word objects while using it.
`st_trace` is a lower-level composition helper, not a whole-subject admission API.

P19 generation is rerun against the complete word bytes before composition.
All original cold bytes and missing sites are bound by its exact-image check and
complete inventory. P19's generated goal trees are neither inputs nor templates
for P37. P37 directly calls the independently spelled source expression decoder
and separately decoded numeric word expression reader. It checks every site
boundary, register schedule, type, return order and function extent again.

D contains exactly interleaved typed **inputs** S0,T0,S1,T1,... . H contains only
ordered equalities of those input pairs. Source and target have separate
register environments. At each typed use, earlier results are recursively inlined
through the corresponding environment. Each step result is appended to the
corresponding trace even when unused; returns follow all steps in signature order.
There are no result variables, result hypotheses or assumed output matches.
All SELECT operands are read and typed eagerly, with both value arms retained.

Let L/R be the resulting `[tuple step0 ... last_step return0 ...]` expressions.
T is the corresponding `[Tuple ...]` type, including every intermediate and return.
The nonempty return signature inherited from P19 prevents an empty tuple. Each
included ordinal N produces two goals in this exact order:

```text
[fN.total  [D H [some T [and [eq [v 0] L'] [eq [v 0] R']]]]]
[fN.unique [D H [all T [all T [imp [and [eq [v 1] L''] [eq [v 0] R'']] [eq [v 1] [v 0]]]]]]]
```

Primes mean capture-avoiding free-variable lifting by one/two, implemented by the
existing kernel lifting facility. Each sequent is kernel type-checked. No rule,
proof node, root or derivation is supplied. The claim is only pure extensional
value/trace agreement for typed `!s1` functions; no execution, fault, cost, global
compiler, coverage or release claim is made.

## Bounds and inventory

Before constructing an expanded expression, a no-allocation traversal checks the
substitution and expanded replacement trees. It counts up to 20,000 cumulative
visited nodes per function across both complete traces, with depth at most 40.
The construction traversal repeats those checks before each node copy. Atomic
source values are bounded scalar identifiers/literals; raw expressions have the
P19 fixed arity bounds. These limits also bound subsequent tuple construction,
lifting, formula copies and kernel type checking; binder/context depths remain
below the installed 128 limit. P19 contributes at most 64 steps, 128 registers,
256 values per signature, and nonempty return signatures. Each shard is at most
4 MiB, retained P37 shard bytes at most 32 MiB, and the final bundle at most 64 MiB.
No capacity is expanded on demand or hidden by a sampled shortcut.

`inventory.trc` records every source function in ordinal order as
`[ordinal original_name status]`. Status is `included`, `tree-capacity`, or the
unchanged P19 missing reason. No unknown name list or expected eligible count is
used. `p19-inventory.trc` retains every original block/site/offset/signature and
missing reason. Uncalled functions are included when eligible. Tree-capacity
omissions are explicit; other invalid bindings/type failures or whole-package
resource limits stop the run with no package, rather than silently dropping sites.
Current eligible/shard/root counts must be regenerated for this manifest; no
historical count is asserted for it.

## Binding and retained package

Common files/roles, in exact problem order:

```text
compiler-manifest manifest.trc
source-bytes sources.bin
source-lengths lengths.bin
word-subject words.bin
tool-manifest tool-manifest.trc
tool-bytes tool-sources.bin
tool-inventory tool-inventory.trc
p19-scope p19-scope.trc
p19-inventory p19-inventory.trc
spec-kernel spec-kernel.md
spec-systems spec-systems.md
compact-contract compact-contract.md
scope scope.trc
inventory inventory.trc
role-paths roles.trc
```

The spec bytes are copied from the exact selected `design/spec/12-proof-kernel.md`,
`design/spec/03-systems.md` and `progress/0001-compact.md` files. `roles.trc` pins the
ordered common role/path table and `[ordinal goal_filename]` shard mapping.
Per included function N, `fN.problem.trc` references every common member above by
computed byte count and SHA-256, followed by exact role `goals` referencing
`fN.goals.trc`. Role names are distinct lowercase-letter/digit/hyphen identifiers of at most 96 bytes,
not paths. Neither problems nor derivations/verdicts appear as their own inputs.
Canonical generated records have shortest legal atoms, sorted keys, and no final
LF. Original input bytes are never normalized. All authored files use LF UTF-8.

`reconstruct` explicitly retains P19's open producer-match gate. `emit` binds a
separately selected complete TCODE01 image and requires byte equality to exact
reconstruction; it does not attest external provenance. Both modes retain their
exact P19 scope. The executable/source match and eventual derivations remain
external gates. Check commands regenerate dependencies and equations instead of
trusting output trees; any missing, changed, surplus or unsafe member refuses.

Standalone public synthetic controls inspect input-only contexts, exact two-goal
order, separate source/target variables, both binder lifts, recursive substitution,
full ordered traces including unused intermediates, SELECT arm mutation, invalid
eager source conditions, whole-subject mutation and capacity refusal. Constant
zero-input functions still require a nonempty trace. This rebind has not rerun
these controls or replayed the current compiler. Owner validation should run the
controls, reconstruct/replay the entire current pinned compiler, then separately
emit/check against independently retained complete C0 `code.words`. Supplied-target
and reconstruction-only packages must remain distinct; neither closes provenance,
derivation or full-refinement gates by itself. No historical certificate/control
result or reconstruction-only result may be promoted to a current compiler proof.
