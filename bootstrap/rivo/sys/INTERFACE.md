# Direct systems lowering

This development compiler fills the missing RIVO 07 port locally. The returned
archive contained only a blocker report. No native program is mapped executable.
The installed producer and its Rust interpreter share implementation assumptions.
An independently checked observation covers only that exact invocation.

## Calling the compiler

Build the standalone `rivo-sys` package offline with its lock file. The two
commands take distinct OS arguments and require a private, quiescent local tree.

```text
rivo-sys compile S IMAGE
rivo-sys run S IMAGE JOB RESULT
```

S is the [closed scalar bundle](../front/INTERFACE.md). Compilation takes one
validated snapshot of its manifest and every listed module. The library function
`compile` returns the retained sources, length-framed bytes, actual code and site
map. `Compilation::install` creates a fresh directory with exactly `code.bin`
and `manifest.trc`. Both files are regenerated and compared in full before
`run` decodes the supplied bytes. Every branch, cold block and trailing byte is
checked. A stale input, extra file or occupied destination cannot be repaired.
A failed or changed staging tree is kept if exclusive cleanup cannot be shown.
Use ordinary single-link files. The process does not prevent concurrent writers.

Stdout is one compact record with code, detail and status. An observed guest
fault has a valid result record. Exit 0 means compiled or observed, 4 rejects
the request, 5 leaves it unresolved and 6 reports I/O failure. No exit approves
a package or invokes the protected client.

## Machine and obligations

* `rivo.sys-image/1` binds SHA-256 of both the exact source manifest and code,
  the identity-loaded base 65536, entry offset 0, ABI `rivo.sys-x64/1` and
  contiguous, half-open byte ranges in declaration order. The first and last
  sites are `[host host entry]` and `[host host fuel]`. These exact triples are
  reserved. Inside, each site carries its original module, procedure and local
  site name, including imported procedures after resolution.
* A wrapper clears status, calls the selected entry and transfers to the
  exclusive end. The only other wrapper sets the fuel status. Actual rel32
  targets must be boundaries. Source sites start with a fuel guard. A completed
  transition consumes one unit, including a call before its callee. Return costs
  one unit and resuming its saved continuation costs none. A guard failure
  completes no operation. Other faults keep the completed prefix.
* RDI addresses private 16-byte slots. Status, remaining fuel and ticks use
  offsets 0, 16 and 32. Arguments then results start at 48. A disjoint working
  bank reuses offset 48 for block parameters then local definitions. Staging
  starts at 4096. Both halves of every operand are read before simultaneous
  transfer. Signed bits have zero padding outside their own width. Pointers are
  two little-endian u64 words, allocation index then byte offset. Scratch RAX,
  RDX, flags and a private call stack never alias a granted object.
* The interpreter stages at most 16 operands in a fixed scratch array.
  Jumps reuse the working bank only after all selected operands are read.
  Calls save the caller bank and allocate separate callee storage. Integer
  arithmetic uses width-masked slots with sign extension for signed checks.
  Shifts validate the original count. Division, remainder and conversions
  retain the arbitrary-precision path, also used to test the slot operations.
* [emit.trame](emit.trame) computes instruction templates, destinations,
  immediate fields, service numbers and inline operations. The producer uses
  the [x64 encoder](../x64/INTERFACE.md) for conditional and direct jumps.
  Rust resolves slots and relocations, drives the guest, links and stages
  files. The direct instruction stream has its own ABI. It cannot be executed
  as an M2 region. MOV, logic, comparisons, control transfers and the guarded
  counter updates have closed forms in [decode.rs](src/decode.rs).
* A MOV EAX, MOV EDX, UD2 sequence requests one checked monitor transition.
  There is no host trap handler. An ordinary scalar ID combines the one-based
  opcode in [lower.rs](src/lower.rs), the first argument type shifted by 8 and
  result type shifted by 16 (stored type for a store). Type numbers are bool,
  ptr, five unsigned widths 8 through 128, then the five signed widths.
  EDX gives the next local offset. ID 128 rebinding and 130 return carry a
  count in EDX. ID 129 embeds argument and result counts in place of types
  and carries the first destination in EDX. The saved return site is mandatory.
  All other encodings fail closed. No process callback, allocator or raw
  pointer is available to guest code.

A `rivo.job/1` contains args, buffers and fuel. Values are `[bool +]`,
`[int '-2']` or `[ptr 0 0]` with the signature determining the actual type.
A buffer row gives capacity, initialized lowercase hex prefix, read length and
write length. Grants of length zero permit no access. Each allocation denotes
a distinct aligned object. Two pointers into one object share that index.
Offset arithmetic allows one-past, access does not. Bounds and alignment
precede grant checks. Reads additionally check initialization and Boolean
encoding. `rivo.result/1` records status, completed ticks, trace triples,
returns and buffers. On a domain fault it exposes no returns and the original
buffers. A sparse final mask, even after a fault, is unresolved. A compiler
diagnostic returned as a guest value remains a normal guest return.

Limits include 4 MiB per file or combined buffer capacity, 64 modules, 16,384
source sites, 16 arguments or results, 240 locals per block, 128 nested calls,
65,536 fuel, 1,024 buffers, 128 compact containers and 250,000 compact values
per accepted monitor record. The frontend also imposes its own bounds. A
trace may reach its transport bound before exhausting fuel. Unsupported
operations and resources do not acquire a fallback execution privilege.

## Reproduction and limits

Run `cargo test --locked --offline --manifest-path bootstrap/rivo/sys/Cargo.toml`
with a dedicated target directory, then repeat in release. The tests compare
the installed scanner and encoder through the typed machine, bootstrap and
direct interpreter. The encoder has 29,517 code bytes with SHA-256
`139a534c28ff15e355c40fd5c9725b4326c3498e3385ef797bb68b7e572d6cb3`.
The split program emits the original 40 UM16 bytes at 3,463 logical ticks.
Other controls cover arithmetic widths, nested frames, fuel cuts, simultaneous
moves, aliases, first faults, altered bytes, changed source, malformed jobs and
output exhaustion. Observations establish neither a general translation
theorem nor physical hardware or live-trial evidence.

## Staged emitter

`Frozen::read` seals one validated source snapshot for repeated compilation.
`Frozen::compile(None)` seeds the instruction template evaluator on typed-02.
`Frozen::compile(Some(&previous))` requires a compilation of the exact
single installed SysEmitter module. For every distinct fragment key the
interpreter consumes the previous generation's decoded bytes, with fresh
state, zero buffers and a 256-tick limit. A missing, malformed or faulting
result stops the build. There is no retry on the seed evaluator.

The `own_emitted_fragments` control closes the source directory before
building. Two generated stages reproduced the seed's entire 10,558 bytes
(`acad0941b53e2f3cfc8009834ee2dc8b6e57225c470135a878fd97cc027ffa64`),
manifest (`c0c352375186668d734c391a118249ce53453ba4bca322e731c8c936c7ba65ae`)
and frame (`f0a3ad11c71a2375db3b655cd93ceadc5c1c40571fa65faee6fdcae81c7c4951`).
Both generations also rebuilt Scan and Um16Encoder, then matched the
bootstrap and typed execution of split. The counterexample seed is the
wrong but otherwise valid compiler package. This fixed point covers the
fragment evaluator. Full source parsing, scheduling, relocation, argument
serialization, storage and monitoring still depend on Rust. It gives no
whole-compiler chain or checker authority.

## Site and instruction index

`rivo-sys map S IMAGE NEW` emits `rivo.sys-map/1` for exactly the same bytes
as `run`. It includes the two digests, type numbers, entry triples, register
bank offsets, all instruction boundaries and an exclusive end. In the
transition list, index zero is the wrapper and the last index is the fuel
stop. Each regular row has the additional guard edge to fuel. Edges name
site indices. A call names the callee and its own distinct continuation.
Branch operands retain both destinations, including equal targets. The
map is optional development evidence and cannot replace translation checks.

## Independent-audit runner interface

A separately pinned `rivo-observe run IMAGE JOB OUT` port is available to
a trusted auditor. It accepts absolute arguments in a new private working
directory with a read-only request, compiler files, job and empty dependency
record, and an empty host directory. The first job allocation must contain
the complete read-only frozen source frame and the second must start empty
with full write grants. The frame uses a little-endian u64 length before
the manifest and before each module in manifest order. No trailing data.
The runner reads the frame for the declared signature and source site
identities. It decodes the actual code and never calls the compiler to
obtain its result. Only the absent `actual.trc` may be installed.
Successful replies return `run.observed` with the request challenge.
Failure after reading a valid challenge binds the refusal to the same run.

The parent must pin the implementation, freeze all input paths and control
the process environment. Read-only file attributes and a fresh challenge
do not establish that protection. The independent systems checker must
still compare every invocation with source execution. The public process
test covers a real load/store, role and path checks, tampered bindings,
a rehashed code change, altered site, source framing, grants, fuel, unwanted
host services, output collision and unknown files.
