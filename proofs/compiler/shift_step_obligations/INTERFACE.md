# P50: single-bit shift-step obligations

Frozen author-only sources. No author builds/tests; no derivations, safety,
interpreter, full-word execution, complete-function or release claim.
P33/P46 and all shared sources remain unchanged. No generated outputs in Git.

## Reuse and commands

Local tools.trc selects frozen P33 and P46 libraries read-only, not their CLI
or cases. Reuse includes the full independent TCODE reader, typed operand and
original definition helpers, exact word serialization, expression constructors,
role/artifact writer, 1..16 sharding and common problem-prefix writer. P33/P46
hardwire profile selection/terms, so small shift-specific traversal, term and
packaging adapters are necessary. Long helper implementations are not copied.
No candidate producer/proof code is imported and no new trusted rule exists.

From the original frozen repository root, not scratch:

```text
shift_step_obligations dependencies NEW_DEPS.trc
shift_step_obligations emit compiler.trc CODE NEW_DEPS.trc NEW_DIRECTORY
shift_step_obligations check compiler.trc CODE NEW_DEPS.trc DIRECTORY
shift_step_obligations_cases
```

CODE is separately selected **complete raw TCODE01**, e.g. code.words. Compare
all bytes against independent r_source_words first, including cold sites, then
separately decode actual headers, types, instructions, ordered operands,
qualifiers, sequential destinations, terminals/edge payloads and final sentinel
through exact EOF. Selected target operands/literals/local identities/results
must equal the original typed records before any mathematical generalization.
A mismatched alias or literal fails even when both sites could share a more
general goal. Every actual shl/lsr/asr site is inventoried, not sampled.

All original files are read through r_read_frozen, exact pins checked and their
positive ordered partition retained. The original manifest's computed SHA-256
must be `1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff`.
Dependency generation hashes the local manifest and every selected source,
including P33/P46. Emit/check independently reconstruct this exact canonical
descriptor from actual files and require exact equality to the supplied bytes;
noncanonical dependency descriptor spellings are rejected, not normalized.
Physical aliases between source dependency paths fail. Running generator bytes,
actual selected code and every consumed input are bound by length and SHA-256.
No digest/count supplied by another author is automatically trusted.

Selected-code provenance is external: a reconstructed stream may be used for
a clearly labelled reconstruction-only pilot but is not evidence that a real
producer emitted it. No reconstruction substitutes for the supplied file.
Startup compiler, OS/loader, kernel and tool admission remain residual trust;
a pinned self-image is not proof of its provenance or semantics.

Build in an isolated scratch closure using copied local tools.trc as scratch's
bootstrap/host/tools.trc. Never edit the repository's shared host manifest.
Paths are single-quoted as its grammar requires; names use underscores.

```text
start build shift_step_obligations NEW.exe
start check shift_step_obligations NEW.exe SHIFT_INPUT_PIN
start build shift_step_obligations_cases NEW_cases.exe
start check shift_step_obligations_cases NEW_cases.exe SHIFT_CASES_INPUT_PIN
```

Each INPUT_PIN is the distinct independently bound64-digit input-packet digest
for that program, not its product digest or the other program's pin. Join and
independently admit both products before execution. Preserve all input/tool
pins, commands/settings/start/end/exits and diagnostics. All verification is
owner-run and outstanding here.

## Exact kernel goal interface

Each shard is a bare canonical list with no trailing LF:

```text
!1 [[shift-ID [D H B]] ...]
```

D has nine entries, oldest first, exactly:

```text
[[Map Int Bool] [Word 8] [Map Int Bool] [Word 8] Int
 [Map Nat Bool] [Map Nat Bool] Nat Nat]
```

Depths are source plane A=v8, source count c=v7, target plane B=v6,
target count d=v5, arbitrary bit i=v4, source/target Boolean-bit frames v3/v2,
arbitrary frame index v1 and destination v0. Maps are total logical maps.
No Boolean word/shift case is admitted. Value/result types are signed or
unsigned8/16/32/64/128, count is exactly u8, asr requires a signed value.

H order:
1. eq(v8,v6), eq(v7,v5).
2. If the original count is literal, source count equals its exact Word8
   constant; if decoded count is literal, target count equals its own constant.
3. le(z('0'),v4), lt(v4,z(width)).
4. eq(v3,v2).

There is **no safe-count assumption** in H. Literal count values at or above
width are retained and may entail failure, rather than being filtered away.
Each side computes its own count integer uint(c) or uint(d), its own operand
plane and its own width from original or separately decoded typed records.
The predicates ds/dt are each `lt(uint(count),z(width))`, separately.

For each side independently, V is:

```text
shl: ite(lt(i,count),false,read(plane,sub(i,count)))
lsr: ite(lt(add(i,count),w),read(plane,add(i,count)),false)
asr: ite(lt(add(i,count),w),read(plane,add(i,count)),read(plane,w-1))
```

Here i/count/w are Int terms, w and w-1 exact z constants. False is compact
`-`. Read locations outside a machine word remain well-typed total-map terms;
only guarded success is compared. Defining those total maps does not define
an invalid machine shift or grant arbitrary behavior after a fault.

Let Us=put(v3,v0,Vs), Ut=put(v2,v0,Vt). B is exactly P33's structure:

```text
and(eq(ds,dt),
 and(eq(imp(ds,false),imp(dt,false)),
  and(imp(and(ds,dt),eq(Vs,Vt)),
   and(imp(ds,eq(Us,Ut)),
    imp(and(ds,imp(eq(v1,v0),false)),
        and(eq(read(Us,v1),read(v3,v1)),
            eq(read(Ut,v1),read(v2,v1))))))))
```

No result equality is assumed. These are one arbitrary output-bit facts and
one typed Boolean-bit frame, not a simultaneous full-word register update.
Only existing chapter12 Map/Bool/Word/Int/Nat and ordinary logical/arithmetic
terms are used. No new rule, evaluator, derivation or algebraic acceptance.

## Deliberate generalization and open bridges

A value-plane input is unrestricted, even when the real value is literal.
When value and count alias (e.g. u8 x<<x), A is a Map and c a Word8; no ill-
typed cross-sort equality is asserted. The theorem generalizes that relation:
aligned arbitrary source/target planes and aligned arbitrary counts. This is
a stronger local mathematical statement, not a deletion of source linkage.
The exact original+decoded literals, aliases, typed locals, ordered argument
positions and definition spans are validated and retained for every site.
Only the goal's value plane/value-count relation is generalized. Count literal
constraints are not generalized away.

Connecting the real source/target words to A/B and c/d, specializing literals
and cross-sort aliases, assembling all per-bit facts into word/state updates,
concrete fault observations, ticks, traces and execution are OPEN obligations.
Count safety is explicitly OPEN, never proved by this generator or inserted
as H. Other opcode classes, lifecycle/ownership and global proof are unproved.
Generalized goals alone cannot close those instantiation/semantic bridges.

## Inventory, classes, shards and authentication

`sites.trc` is trame.shift-step-sites/1 with status open and explicit
`bit-plane-value-count-link-open` generalization. Every ordered row contains:

```text
[part functionOriginalBegin functionOrdinal globalBlockOrdinal
 [stepNode begin end] siteName originalOpcodeTuple wordOffset destination
 [resultBindingSpan originalResultType decodedResultType]
 originalOperands decodedOperands [OperandBinding...] classOrUnsupported]
OperandBinding = [[operandNode begin end] ~|[definitionBindingNode begin end]]
```

Operand records are the P33 typed `[type localIndexOrAllOnes lowBits highBits]`.
Original immutable source bytes, exact partition and manifest seal all local
node IDs and half-open byte spans. Block parameters and every prior result
are indexed by original typed local IDs, not inferred names or supplied maps.

Selection precedes goal emission. Each full-stream site instantiation is
checked before class reuse. Full mathematical key: original+decoded opcode,
value/result type including signedness, width, and either count literal bits
or a free-count marker. Value literal bits and value/count alias are excluded
from that **mathematical** key only under the explicit generalization above;
they remain exact in the independently checked inventory. Full key bytes are
compared, never digest-only equality or an accepted supplied coverage total.
IDs shift-0,... follow first occurrence; shapes.trc records all class keys.

Balanced shards have1..16 roots, preserving all global class IDs. Limit65,536
classes/4,096 shards; an empty scope is unsupported, not vacuous success.
Artifacts: originals, partition, compiler-manifest, dependencies, generator,
code, sites, shapes, roles, then paired goals-N/problem-N files. External role
IDs are distinct lowercase/digit/hyphen words<=96 bytes with alphanumeric
ends, never paths. roles.trc pins their separate flat relative paths.

Each problem file is the bare list of ten records:

```text
!1 [(bytes N name originals sha256 HASH) ... (bytes N name goals sha256 HASH)]
```

The nine actual non-goal roles occur in the order above, with that shard's
exact `goals` role LAST. No problem/verdict/derivation/proof role is an input.
Finalize all path entries and roles bytes, hash the immutable nine-role prefix
once per invocation, append each shard's actual goals binding, then externally
pin all paired files in manifest.trc. No circular self-pin and no cross-run
cache. Fresh check recomputes from actual originals/code/dependencies/tool and
compares every file byte-for-byte, with closed directory membership. It does
not consume candidate proofs or use supplied goals to construct expectations.
This regeneration is not two independently authored checker implementations.

New records are canonical compact, shortest legal atoms, sorted record keys,
one separator, no final LF. Original bytes are retained unchanged. Limits:
originals/code/deps4MiB each, tool32MiB, inventory64MiB, goal/shape file16MiB,
sequent1MiB, <=65,536 locals/block and classes, <=16,384 artifacts. Exhaustion
is failure/unresolved. A bounded host invocation is required for intermediate
allocations; parsers are dropped before their borrowed raw input owners.
Library sh_bundle(c,frozen,actualCode,checkedDependencyBytes,toolBytes) returns
role/path/bytes rows; its callers must supply already authenticated inputs.

## Controls and remaining validation

Unrun controls cover every width/signedness/direction gate, exact shift and
fault predicates, sign-fill, invalid literal count without a safety hypothesis,
explicit literal/value-count generalization, source/target mismatch rejection
before deduplication (including cold/alias/count mutations), n=9 context,
canonical bare goals/problem bytes, role order/length/hash and1..16 shards.
No proof derivations or expected real-compiler totals are embedded.
Owner must run frozen build/check/cases, complete selected-code emit/check,
independent kernel typing and proof/instantiation checks, preserving failures.
No safety, bit-plane bridge, execution or release claim follows from pilots.
