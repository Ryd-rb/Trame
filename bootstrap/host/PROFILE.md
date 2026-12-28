# Trame host programs

This private structured Trame profile builds the Windows x64 tools that
surround the independent interpreter. It is separate from application
inputs and the public compact `!s1` profile. The self-built compiler is
still the complete [compiler.trc](../../compiler.trc) program. The
interpreter reads that original source list. This host compiler does
not supply linked source, a parse tree, placements, opcodes, maps or
answers to the interpreter.

The public `Trame` kit does not contain these producer or queue tools.
Its [protected UM16 client](../verify/INSTALLED.md) has no configured
service and exits 5 until an authenticated operational host is supplied
externally. The host owns the plan, current requirements and approvals.
No host-tool recipe is a fallback. Only the separately packaged
[development command](../verify/DEVELOPMENT-KIT.md) supports checked
local builds without release authority.

## Inputs and trust

[tools.trc](tools.trc) lists named groups and programs. Use a reviewed
checkout and the project root as the working directory. All groups have
one role. A `source` module cannot import or call an OS function
directly, fabricate an address, write a host global, access a runtime
private procedure or supply entry and export declarations. Only
explicit `host` modules below `bootstrap/host/` have those rights.
Review the manifest with the OS adapters. Selecting an unreviewed host
module grants it native code authority. The compiler does not sandbox a
host tool. Use it on the frozen development tools only.

The `native_system` group uses Windows CNG for SHA-256 on the
orchestration, launch, focus, context-cost, export and host-test
paths. It requires the Windows 10 or later SHA-256 pseudo-handle.
The startup, interpreter and read-only verifier still select the
Trame digest implementation. Both implementations use the same
one-shot and streaming contracts; the launcher tests a segmented
million-byte vector as well as a one-shot digest.

The compiler accepts `start build PROGRAM NEW [INPUT-SHA256]`.
`check` reconstructs and compares a supplied product. `pack` writes
the ordered source packet instead. No external assembler, object file,
linker, SDK header or runtime library enters this mapping. `build` and
`pack` require a new file. The receipt binds the manifest, packet and
product independently. Keep expected hashes outside the installation.
A match says nothing on its own about the correctness of a translation.

The private [reconstruction queue](../verify/RECONSTRUCTION.md#incremental-project-builds),
`reconstruct.exe`, adds a campaign-only host closure. Its lowering verb is
`lower`, not `build`; it is not installed in the public kit. It uses the system SQLite interface
in a private local directory. Its two backend programs are fixed by the
installation, not by requests. The worker verifies their digests on open,
keeps non-write-shared, non-delete-shared read handles until shutdown and
checks the volume and file identity at each launch. Each child has its own
job, logs and scratch directory. The private command context is reclaimed
between work batches; only byte results cross back to the caller.

The version 4 store is private to the reconstruction pin. Each ticket can
pin a reviewed [effect contract](../verify/RECONSTRUCTION.md#checked-effect-contracts)
in the same transaction that attaches it to the shared work. Even a cache
hit must store a new policy. The reconstruction key and worker cost cover the
ordinary pinned source, not a caller's policy: the client checks the
verified product against the saved bytes on every collection. No existing
store is upgraded in place.

The [effect solver](../../tools/effect-flow.trame) uses four words for
the 256 input positions allowed by a checked UM-S signature. A pointer
carries a set of possible input positions, not a permission. Each function
summary has separate read, write and fault sets and one origin set per
pointer result. At a call, for example, the origins of argument `i` flow to
the caller's write set only if the callee writes through input `i`.
Both sets wake the edge, so neither declaration order nor recursive calls
require a guess. Sets only grow. The first reason for each summary bit
links to earlier reasons, giving finite diagnostics even for cycles.

[Local guard rules](../../tools/effect-guards.trame) remove only specific
operation faults. Two unsigned inputs each widened to at least twice
their width fit both a sum and product in the wider type. Other facts
come from the actual argument transfer on a unique incoming conditional
edge, never from a matching name alone. An entry, a second incoming edge
(including the other arm), or a new definition loses that information.
An ordered pair can establish unsigned subtraction order or a constant
upper limit for a shift count or unsigned narrowing. Excluding zero does
not exclude signed quotient overflow.

The scheduler keeps 512 MiB free before reserving work against the smaller of physical
and commit headroom. It admits at most half the logical processors (one
minimum), capped at eight jobs and 64 claims per command scope.
A snapshot of at most 16 KiB reserves 64 MiB. Count the single source or
the pinned list plus every module occurrence. Each small compile and check
runs with a 64 MiB Windows Job commit limit, set and read back before
starting its one process. Larger builds keep the 512 MiB reservation.

Within each class the oldest request goes first. A new group starts with
the oldest eligible request, then alternates classes when both fit. If
the normal class cannot fit even on its own, small builds may pass it.
When a normal build can fit but needs the last small builds to finish,
admission can pause to leave it room. No slot is freed between compilation
and checking. Resource limits do not turn refusals into cache hits.

The worker holds an exclusive writer lease, not a transaction, while
compilation runs. It relinquishes the lease inside the final empty-queue
transaction so a racing submitter either has a reader or starts one.
Interrupted attempts are not products. File I/O exit 6 from the native
compiler permits a fresh attempt, up to three attempts total including
interrupted claims. Full compilation refusals other than that I/O exit
are final. A rejected site proposal gets a fresh full build, never a
retry of the proposal or a waiver of verification. Proposal bytes go
straight into the new, private attempt directory. A partial write there
forces a new attempt; a complete write alone never makes a job ready.
Client-visible publication still requires a checked, non-replacing move.

To find a previous build across interleaved requests, the worker groups
inputs by ordered module paths and a digest per module. It hashes the first
16 KiB of each module after skipping up to 20 decimal digits immediately
after each single quote. This byte pattern is only a hint. It chooses the
most recent earlier ready product in the group; an unrelated match can
cost a full build. The cache key still binds the entire pinned input and
installation. The worker validates the earlier product against its source
before using it. For small inputs (1 MiB source, 4 MiB per member,
at most 16 operand edits), it can re-emit one unsigned literal in a
scalar return, call or binary site. It checks operand layout in TCODE
and in the mapped native range. If a mapped site carries the supported
[scalar-tail guard](../../tools/build-delta.trame), the proposer also walks
its dependent operands in emission order, including forwarded lanes. It updates
the corresponding immediate there only at the same encoded width.
The site report counts changed source operands and dependent tail copies
separately. It updates declarations, map positions,
partition lengths, linked source and evidence when a literal changes
length. A different shape, unknown operation or unsupported encoding
uses a full build. A proposed product is private until a separate,
unchanged checker reconstructs the complete program from the new input.
The source-site count describes generation only, not verifier work.

This closure is absent from the protected service client,
raw compiler, verifier and checked export tool.

Batch commits cover at most 16 snapshots; the group also ends after the
first request that brings the command heap charge to 2 MiB. No snapshot
read or child launch holds a write transaction. Each ticket has separate
cancellation state. After the last cancellation the claim remains pending
until its worker has joined that attempt, or the next owner recovers it.
Termination is scoped to the current attempt's child job, never a PID.

A packet occupies the prefix of a zero-filled 512 MiB arena. Its first
two little-endian u64 words count the modules and select command (0),
verifier (1) or library (2). The verification-only executable selects
its own explicit source closure. A profile number is never permission
to include a producer. At offset 4096 each module supplies its authority
word (0 source or 1 host), positive u64 byte length, unmodified UTF-8
and zero padding to eight bytes. The entire packet must fit in 32 MiB.
Error reports identify a zero-based module and original byte position.
Reserved initial words 2 through 6 hold reason, module, position,
output offset and byte size during compilation. Never execute an output
after a fault or diagnostic.

Both emitters size the scratch name table from the validated packet
length, not the declared module count. Round up to a power of two at
one eight-byte bucket per 16 packet bytes, capped at 131072 buckets.
Only the low hash bits select a chain; lookup still compares full names.
The host compiler controls use four spellings with the same low 17 bits
(114673) to exercise a chain, a duplicate and a miss.

## Source

A file is `!s2 (name Module decls [ ... ])`. Names use ASCII letters,
digits and underscore and may not start with a digit. Files use space,
LF or CRLF separators. Scope is the exact ordered module set. All
declarations are bound before bodies. Names and module IDs must be
unique. The word `nil`, operators and statement names cannot name
declarations. Source modules cannot declare an `rt_` name. Every
statement including cold code is checked.

* Use `[fn name result [x y:type ...] [statements]]`, `[global name
  type]` or `[const name literal]`. Parameters without an annotation
  are u64. Types are u8, u16, u32, u64, i32, i64, b, m and v. The last
  is only a void result. A constant is a decimal or hexadecimal u64,
  boolean `+` or `-`, `nil`, or a single-quoted UTF-8 string.
* Bind with `[let name value]`, assign with `[set name value]` and
  return with `[return value]` or `[ret]`. Locals are block scoped,
  initialized and mutable. No live local may be redeclared. A value
  call must have a consumer. Void calls are statements.
* Use `[if b [yes] [no]]`, `[while b [body]]`, `[for i from past
  [body]]`, `[break]` and `[continue]`. The optional else may be
  omitted. For bounds are evaluated once, with a checked u64 increment
  and an exclusive upper limit. Evaluate left to right. Only `select`,
  `both` and `either` skip unselected expression operands.
* Checked add, sub, mul, div and rem reject overflow and zero divisors.
  Append w to add, sub or mul for wraparound. Bitwise and, or, xor,
  inv, boolean not, shl, lsr, asr, eq, ne, lt, le, gt and ge use the
  declared type. Shift counts are u64 below the operand bit width.
  `[cast type value]` checks the value. `[bits type value]` requires
  equal integer widths. Comparisons of references use handle identity.
* `[require condition exit]` is fatal. `[raise payload]` propagates a
  nonnil m through direct Trame calls only. `[attempt [f args...] table]`
  evaluates a refs table before the arguments, invokes f and writes
  nil or the raised handle to slot zero. A raised call returns the zero
  value of its type. Failures while evaluating the arguments propagate
  to the enclosing caller. A trap cannot be caught. An uncaught raise
  at an OS boundary is fatal.

## Memory and transport

All m references are opaque. `new` and `refs` make zeroed bytes and
nil reference slots respectively. The try forms return nil on resource
exhaustion. The per-call heap budget is 1536 MiB including slabs of
stable 32-byte descriptors. `len` is bytes or slots. Use `get8` through
`get64` and `put8` through `put64` with natural byte offsets, and
`getm` and `putm` with slot indices. All byte operations use u64
values with a fit check on write. `slice` keeps the root permissions,
`drop` revokes the handle and releasing an owner revokes every view.
String literals are immutable. Reference storage cannot be read as
bytes. `copy` handles overlap. `compare` gives a signed i64. Each call
to the DLL has a separate thread context and private heap.

The console entry provides counted UTF-8 arguments. `os_input`,
`os_output` and `os_file_output` return the transferred count or
all ones on failure. A partial failed operation returns the valid
prefix first and latches its error. Check `os_flush` or
`os_close_output` at completion. For a pipe, require consumer EOF,
ordered comparison and both process statuses. A successful write
alone cannot confirm consumption. File reads require a local absolute
drive after resolution, ordinary nonredirected ancestors, no hard
links, a size bound, an open read-only snapshot, exact EOF and
unchanged identity on that handle. Use quiescent private directories.
Path checks do not protect a directory concurrently controlled by
another principal.

## Native layout

[start.trame](start.trame) emits three disjoint sections with 4096-byte
alignment and zero timestamp. Text starts at RVA 4096. RIP-relative
references resolve to code, read-only literals and imports or writable
zero-filled globals. The relocation block has only absolute padding.
The read-only section also holds the ordered exception table, unwind
codes, import names and any sorted DLL exports. The loader populates
the IAT. Trame procedures use the Windows x64 register and stack
convention with a fixed, aligned frame of at most 4048 bytes, a saved
RBP and a separate outgoing area. Raised results use the private RDX
channel between Trame procedures only. Calls across the OS boundary
have no such channel. The compiler checks the module, expression,
parameter, frame, text, read-only and arena bounds before publication.

[launch.trame](launch.trame) pins the executable by a retained read
handle and starts it suspended with a restricted environment. Both host
launch paths pass three standard handles and bind the kill-on-close job
at process creation (Windows 10 or later, process attribute 0x2000d).
There is no gap between creation and job assignment if a worker dies
before resuming the child. Failure to attach the job is a launch failure. Audit runs retain
actual loader events, process lineage, exit status, timeout and
complete pipe comparison. Only the bound protocol fixture can start
as a second process under its parent. Device runs admit driver loads.
Timing runs omit debug events and cannot include a second process.
The [fixture](../verify/protocol.trame) has no approval authority.
The [test callback adapter](probe.trame) is outside the DLL closure.

## Cross-build of the startup program

The initial executable is a distinct trust input. Freeze its digest
and provenance outside each working installation. Keep it separate
from the application compiler and from every candidate in the chain.
After verifying the initial identity, create `start.in` by packing
the nine original modules selected by the start program. Check their
order and every source slice against a separately frozen file list.

The [source packer](packet.trame) is ordinary compact Trame. It does
not require an existing `start` executable. From a separately admitted
Windows compiler and verifier, build and check `packet.trame` and
`lift.trc` for `windows-x64` in a fresh directory containing the
originals from this folder. Both the single source and the two-module
descriptor use paths relative to that directory. Use the same named
source, byte and length checks and package replay as any other program.
Never use an unchecked stage just because it rebuilt itself.

Run the admitted packer without arguments in a new directory containing
`memory.trame`, `io.trame`, `files.trame`, `output.trame`,
`digest.trame`, `entry.trame`, `text.trame`, `start.trame` and
`driver.trame`. These names, in order, are the UTF-16LE words in
`packet_name`. Only the first six records have host authority. The
packer rejects empty modules and more than 4,190,000 source bytes.
Even the maximum overhead (4096 + 9 × 23) leaves the packet within
the lift's 4 MiB read grant. The packer writes a fresh `start.in`
and never runs its contents. Compare the packet with the frozen
inputs before using it. A prior compiler or a separately trusted
startup binary is still a trust input, not a proof from nothing.

There are three reconstruction routes from that packet.

1. Recompile `start` directly from its named sources with the initial
   Trame tool in a new directory.
2. Run `recovery host bootstrap/host/lower.trame start.in NEW`. The
   separately authored interpreter processes [lower.trame](lower.trame)
   as original compact, typed Trame. Its one grant is a zeroed 512 MiB
   arena, aligned to eight and initialized with the packet prefix. It
   calls `boot_emit` with that pointer, used bytes and capacity. A
   returned zero or nonzero error word invalidates all outputs. The
   successful interval begins at byte 444596224 (0x1a800000).
3. Have the private self-built producer lower [lift.trc](lift.trc)
   for `windows-x64` and independently verify the complete result
   before executing it. In a private empty directory with the original
   `start.in`, this executable must create `start.exe`. The
   [adapter](lift.trame) requests no command expansion or arbitrary
   file operations. It stages a single input through WinFilesV1 and
   the existing WinBuildV1 object grants. It explicitly initializes
   96 MiB of the scratch loan. The smaller grant has a 32 MiB code
   limit and an 8 MiB data limit. Neither bound affects successful
   output layout. The adapter receives at most 4 MiB.

The structured [host source](start.trame) and the compact
[bootstrap form](lower.trame) describe the same emitter. The compact
form exposes the block parameters, types, transfers and fault edges
needed by the ordinary compiler and independent source interpreter.
Preserve both as subjects of the cross-build. They share emitter logic
and cannot serve as two independent checks of that logic. Require the
complete products to agree with one another and the startup identity.
Keep separate negative cases for bad operands, cold code, grants,
output mutation and consistent miscompilation. No bootstrap agreement
discharges the application verifier or protected review.

The draft [campaign](../../tools/verify.trame) builds and checks
the packet, startup tool and other tools twice. [Recovery](../verify/startup.trame)
keeps interpreter and compiler workspaces separate. It requires the
interpreter output to match the supplied startup before C0, and the
ordinary C3-built packer and lift to reproduce both products before
recording a completed chain. Empty input, occupied packet output and
a nonzero reserved packet word are refusal cases. These are development
checks, not a protected installation or an independent proof of the
shared emitter. The earlier C++ campaign does not establish a pass for
the new Trame tools.

## Repository tools

Run these commands from the project root. Keep the source and Git object
database quiescent. No build invokes a source refresh. The journal and
history commands use a local Git for Windows installation with the pinned
commits. They disable replacement objects, lazy fetching and credential
prompts. The archive requires the Brotli decoder in the same distribution.
Set `TRAME_GIT_BIN` to an absolute directory containing both tools when
the standard installation is unavailable. Neither executable participates
in compiling or running an installed application.

Git for Windows installs hard links to its own executables and OpenSSL
library. Only the two named Git executables and the default OpenSSL DLL
under Program Files can use this installed-file rule. Ancestors and the
leaf must still be free of redirection. The history tool holds the selected
Git executable open for read only through the last child exit. The campaign
binds both history tools and stages a private single-link copy of the
default DLL after reading it from one open handle. A supplied
`--signature-library` and all project, compiler and application files
retain the ordinary single-link requirement. The kit contains none of
these external tools.

| Command | Scope |
|---|---|
| `history check --git` | Validate the closed claims and checkpoints, compare any materialized runs, reproduce the tar bytes and verify the Windows transition tree. |
| `history list`, `history reference` | List archived attempts or check frozen reference bytes. |
| `history restore NEW TASK/ATTEMPT ...`, `history export NEW`, `history legacy NEW` | Restore selected closed attempts, both original reference trees or the predecessor. Require a fresh directory outside any checkout. |
| `history transition NEW` | Restore the last tested pre-retirement Windows sources from `d256b731` outside any checkout. The command checks all 1,284 files and runs none of them. |
| `session help`, `session start`, `session brief ID` | List coordination operations, reopen the journal or inspect an order. A provisional reservation has no acceptance authority. |
| `project kit`, `project inventory`, `project legacy` | Check the original handoff, the current tree or the archived product inventory. |
| `project sources` | Bind the complete client, embedded digests and compiler manifest. Only `project sources --refresh` updates stale bindings. |
| `compare FILE`, `compare --controls` | Evaluate the three-metric paired decision or exercise its synthetic controls. |
| `collections 7945hx`, `collections z2 [--csv]` | Recalculate the public [collection tables](../../benchmarks/collections/results/report.trame) from the four pinned archives, not new measurements. |
| `wire_cases` | Recheck the public compact vectors against the original records and schema. This development regression does not replace the historical review. |
| `disasm` | Compare fresh [native regions](../rivo/x64/INTERFACE.md) with a pinned external static disassembler, without executing the regions. |
| `clean --plan component ID ...`, `clean --plan tools SESSION ...` | Show named caches with complete upstream proofs. Use `rejected` for rejected reviews. Only an explicit `--apply` permits retirement. |
| `focus`, `context-cost` | Derive and measure [development excerpts](../../benchmarks/tokens/README.md) with the checked source scanner. |

The journal reads exact JSON bytes because existing event checksums,
evidence and review subjects use that representation. New compiler and
service exchanges use compact records. The disposable journal program
has a different source list and refuses a live repository. Its fixture
reader is absent from both coordination and inventory executables.

Retire a campaign's tool builds only after all steps and comparisons
have finished. The plan checks the exact recipe, originals, build
receipts, executable identities and retained copies. It refuses unknown
members. It leaves the installation, logs, receipts and private tools
alone. After retiring the default signature snapshot, use a fresh
campaign for any further verification.

The measurement evaluator represents nonnegative binary64 numbers by their
bit patterns. It converts decimal inputs, adds and divides using integer
words, rounding each result to nearest with ties to even. Finite binary64
rounding boundaries are multiples of 2^-1075 and have fewer than 1100
significant decimal digits. The parser retains that many digits and a flag
for any subsequent nonzero digits. It uses exact integer binomial tails for
the decision and divides the denominator before comparing the family bound.
An interval that merely touches supplies no win. The output cannot qualify
the machine, input selection, family size, uncertainty, independence or
equivalence of a real experiment.
