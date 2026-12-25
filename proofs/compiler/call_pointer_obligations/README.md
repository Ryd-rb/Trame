# P57: CALL / RETURN allocation identity + offset transport

Frozen source handoff, **unbuilt and untested**. P27 is reused read-only; its prior
proofs do not establish P57. No P28/constructor/checker internals are read.

## Exact model and interface

Each original ptr value expands in position to `(Nat allocation-identity,
Word(64) offset)`, in that order. Every scalar value retains its exact type and
literal. No pointer literal is admitted. Alias equivalence is preserved for both
components; unrelated scalar values remain correlated with the full call tuple.
Original source locals and independently decoded target locals each get their own
checked cumulative expansion map `[original-local original-type start width]`.
The original instruction is matched first; expanded source and target fields are
then built separately. Scalar width=1, ptr width=2. This changes logical component
count only, not the original 256-value TCODE/source bound.

P27's installed-grammar model is reused on these expanded instruction descriptors:
D is source used components, target used components, source expanded callee-body
outputs, target expanded callee-body outputs. Identity components use Nat; offsets
Word64. H starts with a bridge equality for every referenced component. CALL adds
**exactly one** callee gate `imp(A,C)`: A is equality of ALL ordered expanded
arguments (identities, offsets AND scalars/literals); C is equality of ALL expanded
callee-body outputs. It is not a contract over offsets alone. CALL B is A and
ordered source outputs equal to target result-tuple projections. RETURN B is the
selected ordered expanded return tuple equality. Exact one-block CALL/immediate
RETURN adapters substitute source outputs and independently decoded target result
projections, including each offset, into both complete return tuples. Whole D/H/B
sequents are deduplicated and retain P27 transport-K IDs. No derivations/new rules.

These are conditional value-boundary equations. Machine-to-logic representation,
identity allocation meaning, offsets, callee semantic contracts and registered
contract authority remain OPEN. There is NO heap, physical pointer, memory,
permission/grant, fault, recursion/progress/termination, control-flow or execution
claim. The reused dependency ledger retains those gates; P57 adds explicit model
scope and an exact code-index Artifact. Solving this companion does not silently
discharge the physical bridge or verify the compiler.

## Complete inventory and omissions

All original functions, blocks and sites are inventoried and matched, including
cold sites. CALL qualifies if any input or result is ptr; RETURN if any returned
value is ptr. Exact forwarding adapters qualify if either CALL or RETURN bears a
pointer (including a scalar-only CALL followed by returning a pointer parameter).
No scalar-only local site goal is duplicated. All other classes remain open.
Function rows append explicit adapter eligibility/omission reasons. Scalar-only
sites append omitted-scalar-only, other sites open-other-class, and retain ordered
source/target operand and result types. Counts are sites / eligible pointer CALLs /
eligible pointer RETURNs / eligible adapters / omitted-or-other sites / schemas.

### Compact coverage protocol: trame.call-pointer-coverage/2

This version replaces /1's repeated calculated maps/operand expansions with
lossless shared map references. It is not a reduction in sites or obligations.
All original source/target operands, literal bits, types, destinations, callee
qualifiers and import-binding evidence remain recorded separately. All indices
below are zero-based. The first eleven function-row fields retain P27 order:

```
[fi name contract part begin end source-input-types source-output-types
 target-input-types target-output-types adapter-reason block-maps]
```

Each block-maps item is `[bi global-block-id original-local-types]`, exactly once
per original block, including cold/omitted-only blocks. Original source local
types are reconstructed independently and compared byte-for-byte to the decoded
target's complete local-type prefix BEFORE sharing the map. Source/target map
references are separately recorded, both naming that checked global-block-id.
This equality check is structural transport evidence, not a physical pointer fact.

Every site row now has exactly 22 fields:

```
[fi bi ii part site begin end target-word opcode
 source-qualifier target-qualifier source-destination target-destination
 source-result-types target-result-types source-operands target-operands
 goal-or-null reason source-map-id target-map-id callee-binding-or-null]
```

Operand items remain `[type local-or-null low high]`; raw signed source and target
literal bits are separate. Reasons are eligible-pointer-transport,
omitted-scalar-only, or open-other-class. CALL callee binding retains the original
`[ordinal fn-or-import declaration-begin declaration-end]`. Other sites have null
callee binding. No cold site, scalar-only omission or other class is discarded.

Adapter rows are exactly:

```
[fi goal call-word return-word source-map-id target-map-id
 source-return-operands target-return-operands]
```

Their unique CALL and RETURN site rows supply every original call operand/type,
result type, destination and qualifier. To reconstruct the formerly duplicated
expanded fields and canonical bindings EXACTLY: for local l compute
`start(l)=sum(width(type[j]), j<l)`, width(ptr)=2 and width(scalar)=1. Scalar locals
map to `(original-type,start(l))`. Pointer locals map in order to `(2,start(l))`
for Nat identity and `(6,start(l)+1)` for Word64 offset. Literal scalar records
remain unchanged. Expand each ordered result-type list similarly; expand CALL
destination by its own source/target prefix, and substitute each return local
using its respective map. P27's unchanged first-use scan (source arguments,
target arguments, then adapter source/target return operands, excluding result
registers) gives the same canonical aliases and full D/H/B as before. No
correlation, scalar or literal is inferred from an offset-only premise.

Interning is by exact canonical D/H/B bytes as before. P57 now copies a new
sequent into the persistent goal arena once and transfers fresh nodes to one
parent, rather than retaining intermediate copy trees. ID order, deduplication,
term grammar and logical sequents are unchanged. Coverage uses a separate arena
with single-parent fresh nodes, not the goal arena. It is freed after all indexed
coverage parts have been serialized; the inventory's table and arena slots become
null at that point. All resulting files remain bound and checked by the existing
whole-package regeneration path. The goal bank remains live and independent.

## Allocation correction and verification boundary

Supervisor P57-01 evidence: build/check pins and controls passed, but selected
generation twice failed at call-model, function 1303/block 0/site 5, part 151,
word 272027 after 26600 sites/8695 calls/58 returns/3026 schemas. The isolated
250ms profile reported peak WS 1,657,479,168 and last active private bytes
1,626,832,896 against the unchanged 1536MiB host cap plus overhead; diagnostic
65536 was an allocation failure, not a reason to enlarge a cap.

Focused source corrections: full block maps are stored once, not twice per
call; site/adaptor expansions are no longer regenerated just to store derivable
fields; expanded instruction buffers and temporary goal arenas are freed on
normal and caught-model-error paths; reconstructed block-type buffers are freed
after each block/adapter; coverage construction avoids copy-only intermediate
trees; exact-sequent interning retains only one persistent copy. Borrowed site
names, edges, source IR and target IR are never freed by expanded-instruction
cleanup. P27 stays unchanged. No cap, eligible class, logical term, hypothesis,
coverage obligation or proof scope is weakened. No throughput claim is made.

This corrected freeze has not been built/run/profiled by its writer. Supervisor
must repeat separate program build/check pins, all controls, complete selected
generation/check and the isolated memory profile. Controls compare compact
interning byte-for-byte with P27, preserve nonvacuity, reject stale shared map
references, and check that coverage release leaves goal bytes intact and borrowed
source/target inputs usable. If live memory still exceeds the cap, that remains
unresolved; an exact bounded inventory-partition design would require a further
review rather than dropping coverage or raising grants. External coverage readers
must explicitly support /2; the logical kernel-goal grammar has not changed.

## Package and code binding

P27's bounded indexed serializer is reused, not reimplemented. Files include:

- package.trc, roles.trc, dependencies.trc, coverage.trc, modules.trc, shards.trc;
- coverage-functions-N.trc, coverage-sites-N.trc, coverage-adapters-N.trc;
- modules-parts-N.trc, exact source-part-N.trame, original manifest/bytes/lengths;
- target-input.tcode; goals-N.trc and problem-N.trc;
- code-manifest.trc, code-index.trc and code-part-N.trame.

Each goals file is unwrapped `!1 [[id [D H B]] ...]`; each problem is an actual
unwrapped Artifact list ending exact local role goals. Its identical nine-record
common prefix binds the complete originals, target, indexed coverage, dependency
ledger, shard index and role table. The P57 ledger additionally pins code-index,
which pins the actual local manifest and **every source file selected for the
call_pointer_obligations program**, including all reused recovery/P27 files.
Disk code snapshots do not themselves attest the running executable; the separate
supervisor build/check pin remains mandatory and implementation trust stays open.
Code is read from the original root, copied byte-for-byte, counted and SHA256
hashed once, then its bytes and identities are revalidated before/after write or
check. No circular digest: problem filenames in indexes are names only; package
catalog binds actual final members and is compared as the selected root.

The fixed compiler.trc SHA256 is
1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff.
Independent r_read_frozen / r_source_decode and exact complete-word comparison
against r_source_words are mandatory. Only selected/check_selected are admitted;
no reconstructed mode can acquire producer-match credit. Hash reuse, one compiler
walk per invocation, complete package checking, 1..16 whole goals per shard and
64KiB soft goal target follow P27. Oversoft indivisible goals remain whole under
the unchanged 4MiB hard cap, otherwise unresolved. Existing total/member/module,
proof-context/depth/work and original typed source/target bounds remain. No bound
failure changes the model or emits a successful partial theorem.

## Supervisor commands

Copy only this local tools.trc into the supervisor's scratch bootstrap/host/tools.trc;
include its selected source paths unchanged. P27 and the real host manifest stay
frozen. Programs/groups use underscores, source paths single quotes. Compute
separate actual build/check input pins for call_pointer_obligations and
call_pointer_obligations_cases. Runtime code binding selects the generator's
closure; the controls program has its own build/check pin, not the generator pin.
Run from the original root (so the exact local manifest and selected code exist):

```
call_pointer_obligations_cases
call_pointer_obligations selected compiler.trc COMPLETE-TCODE01 NEWDIR
call_pointer_obligations check_selected compiler.trc COMPLETE-TCODE01 NEWDIR
recovery derivation NEWDIR/problem-N.trc NEWDIR/goals-N.trc DERIVATION-N
```

Replay EVERY pair in shards.trc using the installed kernel and the independently
supplied constructor/author. Never accept one shard as whole-package proof credit.
Controls cover separately authored target bytes, shared-map ownership/interning,
mixed pointers/scalars, offsets,
identity, aliases, output offsets, selected returns, scalar-dependent callee gate,
result-only recursive shape, literals, imports, cold calls, scalar-only omissions,
corrupt operands/target and nonvacuous valuations. They neither execute recursion
nor prove any external constructor. Supervisor must additionally mutate code,
manifest/part boundaries, coverage/index/goal/problem roles and shard files in
private copies and require full check refusal; repeat deterministic output and
inspect all actual pointer cases. Current counts, sizes, compilation, controls
and kernel replay remain unverified for this freeze. No builds/tests or Git actions
were run by this writer. No release authority.
