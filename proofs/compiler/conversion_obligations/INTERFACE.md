# P46: conversion obligations

Author-only frozen sources; unbuilt and untested by author. No derivations,
safety proof, interpreter proof, global claim or release authority. All prior
components remain unchanged. No generated outputs belong in Git.

## Reuse and scope

The local manifest selects the independent Recovery source graph and frozen
P33 decode/terms/driver library read-only. Reused directly: whole-stream binary
reader, typed operand decoding, original definitions, class keys, exact integer
serialization, typed frame/operand expressions, role/artifact writing, problem
rows and per-invocation immutable common prefix. This directory supplies only
conversion-specific semantics, profile-specific traversal/packaging adapters,
entry and controls. No P33 CLI/cases or candidate proof component is imported.
The small sequent adapter keeps P33's context/H/frame/B structure unchanged;
P33 exposes no callback for an alternate operation's definedness/result terms.

Every original opcode29 (`cast.T`) and30 (`bits.T`) is inventoried across every
function/block, including cold sites, before mathematical goal generation.
All signed/unsigned8/16/32/64/128 integer pairs are supported for cast, including
identity, narrowing and cross-signed cases. Bits requires equal widths, with
all signedness combinations. Boolean/pointer/handle conversions are excluded.
Invalid source signatures fail in the independent typed graph; any unsupported
selected class remains explicitly unproved, not omitted. Other opcode classes
are decoded for complete-stream binding but have no conversion proof credit.

## CLI and owner reproduction

From the original frozen repository root, not the scratch build stage:

```text
conversion_obligations dependencies NEW_DEPS.trc
conversion_obligations emit compiler.trc CODE NEW_DEPS.trc NEW_DIRECTORY
conversion_obligations check compiler.trc CODE NEW_DEPS.trc DIRECTORY
conversion_obligations_cases
```

CODE is separately selected complete raw TCODE01 (e.g. code.words), not a
fragment or a native executable. First compare all actual bytes to independent
r_source_words, then decode actual function/block signatures, all instructions,
operands/results, sequential destinations, terminals/edge payloads and end-of-
stream through exact EOF. Selected conversions are correlated to original
opcode spelling/qualifier, ordered operand/local/literal identity, result type
and destination. Source-side terms use original typed graph operands and target
terms use separately decoded actual operands. Do not copy a source expression
as the target expression. A reconstruction-only pilot may supply a reconstructed
stream, but that is only a labelled pilot: stream equality establishes no
selected producer provenance or operational semantic bridge. No reconstruction
is silently substituted for the supplied code file.

`r_read_frozen` checks all manifest-selected original files and exact positive
part boundaries. The manifest's independently computed SHA-256 must equal
`1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff`.
Dependency generation hashes this directory's tools.trc and every selected
source module, including read-only P33 helpers. Emit/check re-read and verify
all pins, require exact closure, retain the original descriptor bytes, and
bind the running generator executable. No supplied digest/count is trusted
without checking actual bytes. Tool provenance, OS/loader, startup compiler and
kernel remain explicit residual trust; a self-image binding is not admission.

Copy the selected closure to private scratch and this local tools.trc to
scratch's bootstrap/host/tools.trc; never modify the shared manifest. Host
paths are single-quoted and program/group identifiers use underscores.
From scratch, using a separately admitted start executable:

```text
start build conversion_obligations NEW.exe
start check conversion_obligations NEW.exe CONVERSION_INPUT_PIN
start build conversion_obligations_cases NEW_cases.exe
start check conversion_obligations_cases NEW_cases.exe CONVERSION_CASES_INPUT_PIN
```

Use the distinct independently bound64-digit input-packet pin for each program,
not its product digest and not the other program's pin. Join and independently
admit both products before executing. Then run the CLI above against originals.
New outputs must be absent. Retain all input/tool identities, settings,
commands, start/end/exits and diagnostics. Check regenerates expected files
from originals/code/dependencies, never from supplied goal contents, and
requires exact bytes and closed directory membership. It is not a second
independently authored generator, proof checker or correctness verdict.

## Exact kernel interface

Each goal shard is directly compatible bare compact text, with no trailing LF:

```text
!1 [[conversion-ID [D H B]] ...]
```

D (oldest first), exactly P33 for n=1:

```text
[[Word sourceWidth] [Word sourceWidth]
 [Map Nat [Word destinationWidth]] [Map Nat [Word destinationWidth]] Nat Nat]
```

The source operand is v5, target operand v4, source frame v3, target frame v2,
arbitrary index v1, destination v0. H is ordered: eq(v5,v4); for a literal,
its exact Word constant on each respective side; finally eq(v3,v2). Local
operands have no extra literal hypothesis; no safety guard is added to H.
The typed source/target operands must be available before conversion. Exact
local and literal origins remain in the site table, including operands of
operations which may fail.

For each side independently, cast mathematical value M is `sint(v)` for a
signed source type and `uint(v)` otherwise. Its definedness d is exactly
`and(le(z(minDestination),M),le(M,z(maxDestination)))`. Interpret signedness
from each side's own operand/result types. Result V is `wrap(destinationWidth,M)`
only compared under successful guards. For bits, d=true and
`V=wrap(destinationWidth,uint(v))`; equal-width gating preserves the exact
Word bit pattern regardless of either signed interpretation. No narrowing,
truncate-on-failure or implicit unsigned interpretation replaces cast semantics.
All integer limits/literals are serialized exactly through128 bits.

With Us=put(v3,v0,Vs), Ut=put(v2,v0,Vt), B is unchanged P33:

```text
and(eq(ds,dt),
 and(eq(imp(ds,false),imp(dt,false)),
  and(imp(and(ds,dt),eq(Vs,Vt)),
   and(imp(ds,eq(Us,Ut)),
    imp(and(ds,imp(eq(v1,v0),false)),
        and(eq(read(Us,v1),read(v3,v1)),
            eq(read(Ut,v1),read(v2,v1))))))))
```

These are local definedness/fault-predicate, conditional result and typed-bank
frame facts, not absence-of-fault or checked range-safety goals. No source/
target result match is assumed. The abstract bank is not the whole heterogeneous
VM state. Operational correspondence, concrete fault behavior, ticks, traces,
progress, complete functions and execution remain explicit unproved semantic
bridges. Only chapter12 existing Bool/Nat/Int/Word/Map terms are generated;
there are no new trusted rules, evaluator, algebraic acceptance or proof nodes.

## Inventory, deduplication and bindings

`sites.trc` (trame.conversion-sites/1) retains original part/function/block,
original Site/node/half-open byte span, exact opcode tuple/qualifier, actual
TCODE word offset and checked sequential destination. It includes the result
binding span and source/decoded result types, both typed operand records, and
the operand's original span plus exact defining binding span (or literal).
Operand records use P33 `[typeCode localIndexOrAllOnes lowBits highBits]`.
Original concatenated bytes, ordered positive partition lengths and manifest
seal every local node/span identity. No name-only or supplied map replaces it.

Every selected site is checked before class reuse. Full class key includes
original and decoded opcode, exact destination/result type, source operand
type and normalized local correlation or complete literal bits. Cast target
qualifiers equal the separately checked result type; original qualifiers are
also retained in each site tuple. Map lookup compares full shape bytes, not
hashes alone. IDs conversion-0, conversion-1,... follow first occurrence.
`shapes.trc` records all keys; there is no hardcoded real-compiler site count.

Shards have1..16 roots, preserve global class order, and use balanced boundaries
floor(j*count/ceil(count/16)). At most65,536 classes/4,096 shards. Zero classes
is unsupported rather than a vacuous complete conversion proof.

External manifest artifacts are exactly the actual originals, partition,
compiler-manifest, dependencies, generator, code, sites, shapes, roles, then
paired goals-N/problem-N files. `roles.trc` binds distinct lowercase/digit/
hyphen role IDs to flat paths; IDs begin/end alphanumeric and are<=96 bytes.
Role IDs are not paths. All consumed inputs have computed lengths/SHA-256s;
input bytes are retained without normalization. The external manifest is not
its own artifact and has no circular self-pin.

Every problem-N.trc is the bare list:

```text
!1 [(bytes N name originals sha256 HASH) ... (bytes N name goals sha256 HASH)]
```

Exactly nine non-goal records ordered originals, partition, compiler-manifest,
dependencies, generator, code, sites, shapes, roles; exact goals bytes last
under the name `goals`. No problem/verdict/derivation/proof role is admitted
inside the kernel problem. External roles still bind both paired filenames.
Finalize path-only role entries and roles bytes first. Hash the nine immutable
artifact byte strings once into a common prefix for this invocation; append
each exact shard's goals record. Recompute fresh on every emit/check, never
cache across runs. Then externally pin all problem files and goals. Goals,
problems and D/H/B carry no verdict; bundle/result metadata remains open.
Every new compact output is canonical, shortest legal atoms, sorted record
keys, single spaces and no final LF. Original bytes are never rewritten.

Limits inherited from P33: originals/code<=4MiB, dependencies<=4MiB,
generator<=32MiB, inventory<=64MiB, goal/shape files<=16MiB, sequent<=1MiB,
<=65,536 local indices/block and classes, <=16,384 artifacts. The caller retains
input bytes; bounded per-invocation heap/process lifetime applies because
intermediate allocation cleanup on raised failures is not exhaustive. Parsers
must be dropped before their borrowed raw input owners; controls follow this.
Library entry cv_bundle(c,frozen,actualCode,checkedDependencyBytes,toolBytes)
returns role/path/bytes rows; no OS entry is in the library groups.

## Outstanding verification

Controls are supplied, not executed: every integer source/destination pair,
identity/narrowing/cross-signed bounds, legal/illegal bits widths,128-bit
pattern preservation, literal/local/cold retention, canonical n=1 D/H/B,
cast/bits substitution, header/local/cold-qualifier mutations, kernel bare
arrays, actual ten-role lengths/hashes and1..16 sharding. No proof derivations.
Owner must run frozen builds/checks/cases, exact complete-code emit/check,
independent kernel typing and mutation controls, preserving all failures.
No claim is made from the unrun controls or predecessor pilot outcomes.
