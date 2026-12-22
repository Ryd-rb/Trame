# The Trame-written UM16 compiler

[encoder.trame](encoder.trame) is a real UM-S module. It reads a byte slice through [Scan](../../../../../stdlib/bytes/scan.trame), recognizes all 16 mnemonics, checks register, shift and immediate ranges, packs each four-byte instruction and verifies every successor including after a return. It writes the header last. No host code tokenizes the submitted UM16 text or supplies opcodes. The old Rust producer is a development test dependency.

## Reproduce the first translation

From the repository root in an environment with the locked dependencies cached, choose a fresh candidate path.

```powershell
$compiler = 'progress/provisional/self-host/encoder-01/work/Cargo.toml'
$audit = 'progress/provisional/bootstrap-audit/audit-01/work/Cargo.toml'
cargo run --release --locked --offline --manifest-path $compiler --target-dir .trame-build/encoder-01 -- examples/split.trame --emit-new split-candidate.um16
cargo run --release --locked --offline --manifest-path $audit --target-dir .trame-build/audit-01 -- examples/split.trame split-candidate.um16
```

Omit `--emit-new FILE` for compact text on stdout alone. A path must be new. No file is written on a source rejection. Exit codes 0, 4, 5 and 6 indicate candidate, rejection, unresolved and I/O failure. Check the returned exact identity before consuming any bytes. See the [retained audit](example/audit.trc) and [independently checked rejection](example/refusal-check.trc). An audit establishes the stated translation correspondence only. Objective alignment, complete branch coverage and publication are separate gates.

## Calling convention

`compile(src, len, dst, capacity) -> (status, position)` takes two disjoint live allocations. The first is initialized and read-only for exactly `len` bytes. The second is aligned to eight, with exclusive writes up to `capacity`. Only completed words can be reread by the edge check. The caller must discard scratch on any error. Capacity 264 covers all 64 instructions. Position is a byte length on success, the zero-based PC for control errors, the minimum next capacity for error 8, the record size for 9, or the cursor of the detected source error otherwise.

| Code | Meaning |
|---:|---|
| 0 | All words and successors checked |
| 1 | Incorrect source header |
| 2 | Unknown or empty mnemonic |
| 3 | Malformed operand, arity, separator, decimal or line ending |
| 4 | Register or shift outside 0 through 15 |
| 5 | Instruction count outside 1 through 64 |
| 6 | Direct target outside the program or not forward |
| 7 | Fallthrough beyond the last instruction |
| 8 | Output buffer too small |
| 9 | Over the 4 MiB transport bound |
| 10 | Target fails the input schema's 0 through 63 field bound |

The host links only the five declared scanner imports by exact name and signature. It gives the typed interpreter explicit capabilities. The development interpreter caps a source at 32 KiB and a run at 250,000 logical steps. Resource exhaustion gives an unresolved result. The separate language limit remains 4 MiB. No untrusted source may change the installed compiler. Two closed compiler runs are documented below. A hidden trial and general compiler proof remain outstanding.

## Reading UM-S source

[layout.trame](layout.trame) links [CompactLex](../../../../../stdlib/bytes/lex.trame)
and the checked byte reader. `layout(src, len) -> (status, value)` accepts a
read-only source. It checks the exact `!s1 ` header, the transport size limit,
a named root, atom boundaries, key positions, separators, matched delimiters,
at most 128 open containers and complete consumption. One unsigned 128-bit
word tracks which open levels are records. A successful value counts every
container and scalar once, including the root and excluding field names.

| Status | Meaning of the value |
|---:|---|
| 0 | Structural value count |
| 2–7 | Lexer error position inside the record |
| 8 | Zero for invalid header or transport length |
| 9 | Expected a root record at this byte |
| 10 | Unexpected close, missing value or incomplete container at this byte |
| 11 | A separator was required here |
| 12 | A key was required here |
| 13 | Container depth would exceed 128 |
| 14 | Additional input after the root |

Positions are zero-based. The first failing phase supplies the diagnosis.
This pass checks structure only. It deliberately exposes no permission to
execute or type-check the input. Duplicate decoded names, reserved names,
schema and meaning are separate checks.

## Complete compact record grammar

[keys.trame](keys.trame) provides
`check_record(src, len, scratch, words) -> (status, value)`. Give it an
immutable initialized byte region and a separate exclusive scratch region
aligned to eight. Scratch capacity counts 64-bit words. Its bytes need no
initial content. First call with zero words for a capacity query.

After structural validation, a second token walk tracks the enclosing record
at each depth and stores offsets into the immutable source. The root's
`format` and `profile` are already implied by the header. Each name is hashed
as decoded scalar values with its enclosing record as a seed. Probing uses
the [Trame word helpers and bucket function](../../../../../stdlib/hash/hash_map.trame).
Every candidate in the same scope undergoes exact decoded comparison. A
hash collision cannot establish equality. Each new name consumes one slot.
Every name has a value, so a table of twice the value count plus one always
has spare slots. The 4 MiB limit keeps both packed offsets within 32 bits.
Probing is explicitly bounded even when all hashes collide.

| Status | Meaning of the value |
|---:|---|
| 0 | Compact source grammar passed, with this many serialized values |
| 2–14 | Same as the layout pass |
| 15 | Required scratch words, 129 plus twice the structural count |
| 16 | Byte position of a repeated name in its record |
| 17 | Byte position of a repeated implicit root field |
| 18 | Internal inconsistency at this position, withhold any result |

The host discards scratch after each call. A machine fault or exhausted
step budget supplies no decision. The entry validates source *syntax*.
It does not build the typed instruction graph, resolve procedure contracts,
prove a program or authorize execution. Those remain distinct checks.

## Declaration index

[symbols.trame](symbols.trame) exports `check_headers(src, len, scratch, words)`.
It first calls `check_record` with the same grants and capacity contract.
It recognizes exactly three root fields in any order, checks decoded
identifiers and resolves the entry to a defined function. A single table
covers functions, imports and statics. It requires exact name equality even
on hash collisions. Packed short tags are restricted to ASCII identifiers.
A seventeenth character disables the short comparison. Longer names remain
valid and retain their complete spelling.

The signature reader walks nested type lists iteratively. It checks all ten
integer widths and signs, Boolean, pointer, cell, ticket, task, transmit and
receive syntax. The pass also checks import kinds and contract names,
requires nonempty function bodies, and checks static data spelling.
Compound layout and block contents are deferred. The type checker must
still validate their contents, sizes, initializers, signatures and effects.
The [tests](tests/headers.rs) include inputs that pass this index and fail
the next stage.

| Status | Meaning of the value |
|---:|---|
| 0 | Number of indexed declarations |
| 2–18 | Same failure or capacity query as the compact reader |
| 19 | Unknown, missing or malformed module field |
| 20 | Malformed identifier |
| 21 | Duplicate declaration name across any two declaration kinds |
| 22 | Bad declaration tag, shape, import kind or static spelling |
| 23 | Entry does not name a defined function |
| 24 | Malformed input or output type list |

Codes 19–24 return a zero-based byte cursor in the failed field. Discard
scratch on every unsuccessful result or fault. On success the private
index is valid only with the original immutable bytes and the same loan.
Read five little-endian 64-bit words at offsets 0 through 4 for the name
span, entry span, zero-based entry ordinal, first declaration word and
declaration count. Each span packs its start in the low 32 bits and its
exclusive end in the high 32 bits. Name spans omit quotes and retain
escapes. Decode them before comparing.

Declarations occupy four words each, in source order. The first is 1 for
a function, 2 for an import and 3 for a static. Then come the name span,
the offset of the opening bracket and the offset just after the closing
bracket. With N serialized values, the reader reuses the first 128 words,
then N + 1 hash slots, leaving N words for declarations. Even a minimal
declaration includes its list and four values. An explicit capacity check
precedes each write. No internal allocation is required.

## Function body index

[blocks.trame](blocks.trame) links to the declaration pass and exports
`check_blocks(src, len, scratch, words)`. It checks every function, including
blocks without known predecessors. Block names are unique in each function,
sites across all steps and terminators of a function, and locals across
parameters and results within one block. The three namespaces remain distinct.
Decoded spellings determine equality, even when quoted or escaped. It checks
binding types, step and terminator tuple shapes, both explicit edges, literal
kinds and argument list syntax. This pass alone cannot resolve a name, prove
an operation or permit execution.

The header capacity query remains exact. For N serialized values, the same
129 + 2N words suffice. The N + 1 probing slots keep declarations in scope
zero. A function's opening bracket offset scopes its blocks. Setting bit 31
of that offset scopes its sites. A block's opening offset scopes its locals.
All offsets are distinct where required and below 4 MiB. Each slot still
contains an exact name cursor and a scope. A matching hash never decides
equality. Only entries from this invocation may be read.

Header words 6 and 5 give the start and exclusive end of the body index.
It follows the four-word declarations, with one word per block (1), parameter
(2), step (3), result binding (4) and terminator (5) in source order. The
high half holds the kind, the low half the exact opening bracket byte offset.
These indexed names consume distinct serialized values beyond the four values
already charged per declaration. Every append checks capacity. Status zero
returns the body record count. On any failure discard the index.

| Status | Failed check |
| ---: | --- |
| 25, 26 | Block shape or repeated label |
| 27, 28 | Binding shape or repeated local |
| 29, 30 | Step shape or repeated site |
| 31, 32 | Terminator or value shape |
| 33, 34 | Edge shape or missing operation list |

Earlier codes retain their meanings. Error cursors are source byte offsets.
Run the [body tests](tests/blocks.rs) with the locked bootstrap manifest.

## Control flow and values

[flow.trame](flow.trame) links to the block index. Call `check_flow` with
the same input and scratch as `check_blocks`. A successful call preserves
the index and its count. The check covers every function and every block.
It resolves decoded names in their own scope, requires each operand to
precede its step's result bindings, checks signed and unsigned decimal
literals through 128 bits, and compares complete nested types. An allocation
edge checks its implicit first argument before checking the explicit ones.
Both destinations are checked even for a constant condition or a shared label.

| Status | Failed check |
| ---: | --- |
| 35, 36 | Unavailable local or missing block |
| 37 | Invalid scalar literal or out of range |
| 38, 39 | Function entry or block argument tuple |
| 40, 41 | Return tuple or non-boolean condition |
| 42 | Allocation service, operands or implicit argument |

A [flow result](tests/flow.rs) alone leaves operation signatures, resource
linearity, contracts, external bindings and proofs unresolved.

## Operation types and transfers

Use `check_ops` in [ops.trame](ops.trame) after linking the previous passes.
It checks each operation's exact qualifiers, arguments and ordered results.
It also checks task signatures, messages, cell widths, device names, static
and service kinds, and every root return. Local calls resolve even across
forward declarations. A returning root cannot export a group handle.

[Moves](moves.trame) provides `check_moves` with the same four arguments.
It checks nested ticket device references and tracks each linear binding,
including parameters in unreachable blocks. Two temporary bits per binding
in the ordered index distinguish alternative arms. A normal move sets both.
The live count must be zero on each exit. Calls consume before defining
their results. Each successor starts with its own parameters. Success
clears all temporary bits and preserves the earlier index exactly. Capacity
is unchanged. An exhausted check leaves no decision.

| Status | Meaning |
| ---: | --- |
| 43, 44 | Unknown operation or invalid static qualifier |
| 45, 46 | Wrong operand, result or message signature, or wrong declaration kind |
| 47 | Group handle returned by root |
| 48 | Unresolved external procedure signature or device port |
| 49, 50 | Repeated move or live handle left on a transfer |

Only zero returns the usable body record count. Status 48 identifies the
first unresolved site if all other checked obligations pass. A definite
error elsewhere still fails. No source spelling can authorize a device
access, validate an external contract or grant memory rights. These passes
alone cannot approve static layout, behavior, coverage, effects or execution.

See [operation comparisons](tests/ops.rs) and [ownership cases](tests/moves.rs).
The tests use only synthetic development signatures and retain the interpreter
budget. The Rust host links the installed functions by exact name and type.

## Layout and linking

`statics.trame` runs after linear checks. `check_statics` has the same
source, scratch and result convention as `check_moves`. It validates each
static, including a declaration following a deferred external use. Return
48 survives only if all statics pass. The layout walk rejects an unknown
primitive, duplicate decoded field name, zero count, overflow or impossible
length. Under the 4 MiB source bound a hex value cannot encode more than
2 MiB. Check the bound before multiplying. The earlier header walk already
requires lowercase hexadecimal pairs. The data walk checks each decoded
boolean and each explicit, internal and trailing padding byte, including
every repetition of a nested element.

| Code | First detected issue |
| --- | --- |
| 51 | Invalid layout or field |
| 52 | Duplicate field in one record |
| 53 | Layout too large to have data in this record |
| 54 | Wrong length for layout |
| 55 | Invalid boolean or nonzero padding |

The scratch requirement stays at `129 + 2*N` words for N serialized values.
The body log ends at W[5]. Work above it is private and is reused across
statics. Each scalar or pad takes one word. Arrays and records take two
plus their children, charged against the compound list and tag. Fields use
the hash table in scope `record_position | (1 << 30)`. A completed node
contains size in bits 0–21, alignment in 22–26, kind in 27–31 and the
first word beyond its subtree in the high half. The iterative layout and
data walks reuse the second word of each compound node for continuation
state. Only the original exact source gives these offsets meaning.

`linker.trame` takes the following grants for `link_core` in order.

| Input | Meaning |
| --- | --- |
| src, n | Immutable source batch and total bytes, at most 4 MiB |
| sizes, count | Immutable positive little-endian u64 lengths partitioning src exactly |
| w, capacity | Disjoint scratch and complete u64 words |
| q, limit | Disjoint output and byte capacity, also limited to 4 MiB |

The result is a status, a zero-based part and a value. Part equal to count
denotes the combined output. On success the value is its exact initialized
length. Discard output and scratch on **every** fault or nonzero status,
even if a full candidate was written. Existing stage codes retain their
meaning in the indicated part. Additional diagnostics follow.

| Code | Meaning of value |
| --- | --- |
| 56 | Zero, invalid partition or aggregate bound |
| 57 | End of next output span that did not fit |
| 58 | Unsupported service import offset |
| 59 | Missing procedure offset in original input |
| 60 | Contract mismatch offset in original input |

The last part supplies the root name, entry and outer bytes before and
after its declarations. Preserve every complete function and static in
part order, separated by one ASCII space. All input modules pass the local
checks first, deferring external typing where necessary. Check the entire
joined candidate again with no deferred use. Finally resolve each original
procedure import, including unused imports, against an actual function and
its contract identifier. Compare full decoded names across loans even when
hashes or short prefixes match. No external service or dynamic resolution
is installed. This is a bounded development linker for the compiler graph.
It does not establish contract truth, resource adequacy, region safety,
termination, task scheduling, target refinement or permission to release.

## Closed compiler emission

`emitter.trame` takes the immutable linked source and byte length, scratch
and its capacity in u64 words, then a disjoint destination and capacity
in u64 words. The entry `emit_core` runs the static and body checks before
assigning ordinals at resolved identifier endpoints. Functions and blocks
are numbered in source order. Locals restart at each block and include
parameters before step results. The extra table needs `n + 1` scratch
words after the body records. The overall bound `130 + 3*n` suffices.

The result is a status and a value. Zero gives the exact number of
initialized output words. Code 61 reports an unsupported construct,
62 the required scratch words for indexing, and 63 the complete output
word count when the destination is short. Other stage diagnostics retain
their existing meaning. Discard both loans on failure. Never execute an
emission on the strength of the status alone.

The private words start with `TCODE01` plus a zero byte and the entry
ordinal. Function and block tags are 1 and 2, with the ordinal above the
low byte. Instructions carry the operation and any type or callee ordinal.
Types, arguments and the full program each end with a zero word in their
own grammar. Locals use 16 plus their ordinal. Literals carry a type and
one word, with a second word for 128 bits. Return, jump and conditional
tags are 3, 4 and 5. Each edge carries its block ordinal and ordered
arguments. [The portable build](../../../../../bootstrap/portable/README.md)
binds every word and site against the independent typed traversal before
the two compiler generations. This subset has no static, service,
allocation, task or device implementation.

## Source locations for the closed compiler

[sites.trame](sites.trame) exports `emit_sites` with the same argument
and result types as `emit_core`. Destination capacity and returned length
count **bytes**. The caller grants exclusive disjoint scratch in u64
words, immutable input and a separate writable destination. The source
and indexing bounds of the emitter apply. Status 15 reports the first
scratch requirement in serialized values converted to words. A later
62 reports the full indexing requirement. Status 64 gives the required
number of output bytes. Discard all destinations on fault or nonzero
status. Only status zero publishes the initialized prefix.

A function row is `F`, tab and its name. A block row uses `B`. Each
instruction and terminator has `S`, tab, zero-based unsigned decimal
word offset without leading zeros, tab and its site name. Every row
ends with a single LF. Use decoded ASCII identifiers. Scopes change
in source order, including for blocks without incoming edges.

The procedure validates the complete module and walks the body index.
It uses the word encoders with output capacity zero to count exact widths
without writing any words. Rows cover odd record kinds 1, 3 and 5.
Parameter and result records belong to the enclosing encoding. The
[portable rebuild](../../../../../bootstrap/portable/README.md#guest-produced-source-locations)
checks every byte against an independent typed traversal. A successful
write confers no authority to run an unverified program.
