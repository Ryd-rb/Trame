# P49 logical-step obligations

Unbuilt/unrun author delivery. Only this directory is writable. P33's independent
library is reused read-only; no P19/P37 code or producer source is consumed.
No derivations, certificates, expected compiler counts or release authority.

## Commands

Use this local manifest as scratch `bootstrap/host/tools.trc`, preserving the
original. All source paths are single-quoted. Build and independently check:

```text
start.exe build logical_steps scratch/logical_steps.exe INPUT_PIN_LOGICAL
start.exe check logical_steps scratch/logical_steps.exe INPUT_PIN_LOGICAL
start.exe build logical_steps_cases scratch/logical_steps_cases.exe INPUT_PIN_CASES
start.exe check logical_steps_cases scratch/logical_steps_cases.exe INPUT_PIN_CASES
start.exe pack logical_steps_library scratch/logical_steps_library.bin INPUT_PIN_LIBRARY
```

Replace placeholders with independently reviewed program-specific input packet
SHA-256s, not product hashes. Commands use profile 0; library pack uses profile 2
and its own pin. Do not compare the library packet with executable `start check`.
Run from the original frozen repository root with separately admitted binaries:

```text
scratch/logical_steps.exe dependencies scratch/p49-dependencies.trc
scratch/logical_steps_cases.exe
scratch/logical_steps.exe pilot-generate compiler.trc scratch/p49-dependencies.trc scratch/p49-pilot
scratch/logical_steps.exe pilot-compare compiler.trc scratch/p49-dependencies.trc scratch/p49-pilot
scratch/logical_steps.exe generate compiler.trc inputs/code.words scratch/p49-dependencies.trc scratch/p49-selected
scratch/logical_steps.exe compare compiler.trc inputs/code.words scratch/p49-dependencies.trc scratch/p49-selected
```

Pilot mode explicitly records `reconstruction-only`; producer-match remains open.
Selected mode requires separately selected complete raw TCODE01 bytes, compared
in full against independently reconstructed words before site selection. It does
not prove provenance. Fresh files/directories are required for writes. Compare
regenerates all files without reading supplied goal trees, rejects changed,
missing, renamed or surplus members, and binds current executable bytes. Writes
are read back. Interrupted directories are unusable; no cleanup is attempted.

The manifest must have SHA-256
`1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff`.
Every original module pin and positive original partition length is checked.
Every dependency descriptor path is normalized, distinct and actually hashed.
Its exact closure is all local manifest groups plus P33 `INTERFACE.md`, systems
and kernel specifications, and the compact transport decision. `runtime.bin`
retains their actual concatenated bytes, not just filenames; `runtime-parts.trc`
records `[path offset length sha256]`. The command's own binary is also retained.
These bindings do not prove executable/source correspondence or trusted models.

## Scope and exact schema

Only source AND/OR/XOR/INV (numeric TCODE01 opcodes 19/22/21/20) are selected.
The one-pass P33-based decoder traverses every function/block/instruction,
including cold blocks, all headers/signatures and the final sentinel/EOF.
Source operation spelling, operand/result types, local/literal identities,
operand order and destination match independently decoded actual words. Other
opcodes, shifts and comparisons receive no proof credit. Source spans, binding
origins and all matching sites remain in ordered `sites.trc` rows.

Bool sites have one lane; signed/unsigned integer sites have every lane
0..width-1 for widths 8/16/32/64/128. Both source and target literal bits are
extracted independently from their normalized exact typed descriptors, including
high128 bits. Repeated locals retain alias correlation; distinct locals stay
independent. Signedness/width/literal words remain bound in the site row.
No sampled lane or functional whole-word result is substituted.

Each lane uses **exactly P33's D/H/B** with n=1 for INV or n=2 otherwise.
All operand/result sorts are Bool (never Word or integer assumptions). D lists
source operands, target operands, two `[Map Nat Bool]` frames, Nat index and Nat
destination. H has paired-operand equalities, source then target literal and
repeated-local constraints in P33 order, and frame equality. ds=dt=true.
Vs/Vt are constructed from their respective source/decoded numeric opcodes:

```text
AND [and a b]    OR [or a b]
INV [imp a -]    XOR [imp [eq a b] -]
```

B is P33's exact definedness/fault/result/update/non-destination-frame conjunction
from the pinned `INTERFACE.md`, unchanged except for these total Boolean result
expressions. No safety, output-match or integer precondition is assumed. The
symbolic destination is arbitrary; each concrete destination is bound in the
site mapping. This is a typed destination **plane** frame, not a word frame.
A separate integer decomposition/reassembly bridge (P47 math), all lanes and
state composition, validity, reachability and production gates remain open.
No whole-word execution, fault, cost, function or compiler claim is made.

## Deduplication, inventories, bindings

Every matching site is decoded before grouping. Each row has P33's first 13
fields (part/function/block/source spans/site/op spelling/word/destination,
source+target result types, complete typed operand descriptors and origins).
Its last field is the full ordered `[[lane logical-ID] ...]` mapping. Supported
source types yield exactly width lanes; unsupported types are explicit. The
site row plus bound originals retains all literal and local identities.

Deduplication keys include actual source+target opcode, Boolean plane result,
operand literal bits and normalized alias classes. Only identical instantiated
Boolean sequent shapes share `logical-N`, in first occurrence order. Each lane
still has its own exact ordered mapping. Mathematical goal text is constructed
once per class, not once per integer bit. `shapes.trc` is the complete class
index (bare `[id sequent]` rows), not an additional proof shard.
`goals-N.trc` has 1..16 roots; a short final shard is supported. Zero classes
produce no proof shards, never an invented success. `status` always stays open.

Common artifacts in exact problem order:

```text
originals originals.bin
partition partition.bin
compiler-manifest compiler.trc
dependencies dependencies.trc
generator generator.bin
code code.bin
sites sites.trc
shapes shapes.trc
roles roles.trc
runtime runtime.bin
runtime-parts runtime-parts.trc
```

Each `problem-N.trc` is an ordered array of these eleven computed byte-count/
SHA-256 Artifact references followed by exact role `goals` for that shard's bare
goals bytes. Role IDs are distinct lowercase/digit/hyphen identifiers, <=96 bytes,
not paths. `roles.trc` separately pins all role/path mappings, including external
`goals-N`/`problem-N` filenames. Construct roles first, then problems, then the
external `manifest.trc`, which hashes all artifacts except itself. No self-hash,
derivation, verdict or other shard enters a problem. Compact output is canonical
and has no final LF; original bytes are retained without normalization.

The reusable `logical_step_library` group depends on P33's library and recovery
closure, without a main. `ls_bundle(c,frozen,code,dependencies,tool,runtime,pilot)`
requires unchanged `r_read_frozen` data, complete selected/reconstructed words,
`ls_capture`-validated dependency/runtime bytes and selected tool bytes. Returned
artifacts use P33 `[role,path,bytes]` reference rows. Retain borrowed inputs during
use; use bounded process lifetimes because intermediate allocations are not fully
reclaimed on failure. Lower-level `ls_walk` is not a frozen-manifest admission API.

Limits fail closed: originals/code/dependencies <=4 MiB, executable <=32 MiB,
captured runtime <=16 MiB, inventory <=4 MiB, shape/goal/role/manifest records
<=4 MiB, each sequent <=1 MiB, classes <=65,536, artifacts <=16,384, local indices
<=65,536. Source tuples retain decoder bounds. No truncation or resource failure
receives credit. Data/spec/kernel semantics and binary admission stay external.

Controls (unrun) inspect all 128 lanes of literal, aliased and unary sites,
cold OR retention, deduplication, distinct pilot scope, exact unary/binary variable
indices, alias hypotheses, XOR/INV connectives, mutation refusal, Bool-only schema
refusal, signed high128 literal bits, every scalar width and lane bounds, and a
single-root shard. Owner validation additionally needs independent kernel typing
of all shards, complete compiler replay and file/dependency/role mutations. No
output package or generated class-specific artifact belongs in Git.
