# rivo-scheck 0.1.0

This is a private checker for a single supplied UM-S invocation. It does not publish, execute code on hardware, authorize a service, prove general refinement or certify safety. It has no runtime dependency on a producer. The compact reader is an adaptation of the independent checker-core reader at a01996e. The source linker and machine checker are local. Only the test target assembles synthetic bytes.

## Port

Run `rivo-scheck check S OUT JOB RESULT` with four distinct OS paths. The executable opens inputs for reading and writes one compact record on stdout. Codes 0, 4, 5 and 6 mean ok, reject, unresolved and io. A comparable fault can return ok for correspondence. The detail retains its domain status, completed ticks, memory event count and a subject digest. The digest covers the ASCII monitor tag rivo.scheck.monitor/1 followed by the S manifest, image manifest, JOB and RESULT, each prefixed by its little-endian u64 length. It provides no authentication. The library function evidence returns the matched internal Run with intermediate values, memory transfers, full initialization masks and pre-rollback buffers. PCs index source sites in declaration order, starting at zero.

Use a separate trusted launcher to pin both executable digests and seal the input tree against concurrent modification. With that boundary in place the launcher sets `RIVO_SCHECK_INPUTS=private-readonly-v1` for the checker. Without it an otherwise matching run is unresolved. The setting is an explicit trust assumption, never a proof of isolation. Do not accept it from a candidate. The process does not enforce a mount, ACL, VM or freedom from pathname races on a writable shared filesystem. It takes owned snapshots, checks components for links, checks file link counts and never maps supplied bytes executable. Use only a fixed private local filesystem on x86-64 Windows or Linux.

S contains manifest.trc and the listed flat modules. Each stem uses ASCII letters, digits, underscore or hyphen. Module names and file names are unique, with ASCII case folded for files. All module bytes including trailing whitespace are significant. The signature list gives one sorted row per distinct definition contract, including those referenced by imports. Procedures must match a unique earlier provider by name and contract. Each module declares a local entry. The main module selects the invocation. No implicit foreign procedures or allocator.

The vectors directories contain exact Scan and Um16Encoder sources with their dependencies, plus Echo. The scanner job and result sit next to the directories. Use `vectors/scan` as S, `vectors/scan-job.trc` as JOB and `vectors/scan-result.trc` as RESULT. For the other cases see the test-only corpus. The syntax follows compact transport 1 including !s1 for modules, !1 for all other records, decimal strings, lowercase hex, ordered tuples and exact required fields. Only the launch brief's rivo.systems/1, rivo.sys-image/1 with rivo.sys-x64/1, rivo.job/1 and rivo.result/1 are accepted.

Per file limit is 4 MiB. Each directory is bounded to 8 MiB, each compact record to 250,000 values and 128 containers. Other limits are 64 modules, 256 imports per module, 128 ASCII characters per identifier, 16,384 source sites, 16 arguments or results, 240 locals per block, 128 nested calls, 65,536 fuel, 1,024 buffers and 4 MiB aggregate capacity. Unsupported domains are unresolved or rejected. No input-derived process launches. The argument and return codecs support integer, Boolean and allocation-index plus offset. JOB grants authorize half-open byte prefixes. Distinct indices denote disjoint, aligned live objects. Aliased pointers use the same index and never duplicate authority. One-past is legal only without access. Loads check initialization, Boolean encoding, alignment and the entire read grant. Stores need the entire write grant even for unchanged bytes.

## Closed monitor convention

The common packet fields do not fix runnable service or register semantics. This implementation recognizes only the following explicit **test monitor** convention. The installed packet-7 tests exercise this exact convention; this agreement is limited to their checked invocations. The first and last synthetic rows identify this profile. A different convention needs a new, independently checked decoder and runtime model, with the bytes and service semantics agreed before credit. Strict encoding choices can refuse semantically equivalent code. Never relabel a producer image as a fixture.

The base is 0x10000 with identity loading and entry 0. Site rows are positive, contiguous, instruction-aligned and cover every byte. They consist of host host entry, one row per source operation in module, declaration and block order, then host host fuel. All displacement arithmetic is signed rel32 from next RIP. Only the exact forms below are admitted. No external data or incoming flags influence execution. RAX, RDX and arithmetic flags are scratch, RDI names a bounded bank, and RSP addresses the monitor's private return stack. All other state is preserved. Calls have a distinct continuation and no recursion beyond the budget.

* Invocation slots are little endian and 16 bytes wide. The low u64 at offsets 0, 16, 32 holds status, remaining fuel and ticks respectively. Arguments start at 48 and outputs immediately follow. Integer bits are zero-padded, even for narrow negatives. Pointers use index then offset. Initial padding and inactive slots are zero. The monitor saves the incoming argument vector and exposes a separate logical working bank at the same offsets, backed by fresh zeroed storage on block entry. Slots from 48 hold parameters followed by definitions. Staging starts at 4096 with 16 slots. These ranges, the protected invocation record, calls, code and granted objects are disjoint. The monitor restores the original inputs and copies root results at return. No ownership is inferred from machine addresses.
* The wrapper is `48 c7 07 00000000`, direct E8 to entry, then E9 to exclusive end. The final fuel stub is `48 c7 07 01000000` and falls through to end. Each site begins with `48 83 7f 10 00 0f 84 rel32` to that stub. A completed transition decrements fuel and increments ticks with `48 ff 4f 10 48 ff 47 20`. The aborting operation does neither. Calls tick at entry, returns tick once and continuation resumption is free.
* Each operand stages low then high qword using `48 8b 87 disp32` from its exact slot or `48 b8 imm64`, then `48 89 87 disp32` into staging. All operands and both branch arms are checked even on untaken paths. Conditional branches compare the staged byte with zero using `80 bf 00100000 00` and 0F 84 to the false arm. Each arm or go stages its edge, accounts progress, traps for simultaneous rebinding and jumps E9 to the destination.
* For Boolean and unsigned values through 64 bits, and, or, xor, eq, lt and le use `48 8b 87` from the first temporary, then 48 and opcode 23, 0B, 33 or 3B with ModRM 87 from the second. Comparisons consume flags immediately with SETE, SETB or SETBE to AL and MOVZX EAX,AL. A 48 89 87 store to the fresh destination leaves its high qword zero. Every scalar site accounts progress and jumps E9 to the following source site.
* The monitor intercepts `b8 id32 ba d32 0f 0b` (MOV EAX, MOV EDX, UD2). An ordinary CPU would trap. No OS handler is installed. The checker interprets only this closed service ABI. For scalar services d is the next local byte offset, including the unused offset on a store. ID is opcode + 256 times first type + 65536 times result type (stored type for store). Types numbered from zero are bool, ptr, u8, u16, u32, u64, u128, i8, i16, i32, i64, i128. Operations numbered from one are add, sub, mul, addw, subw, mulw, div, rem, and, or, xor, inv, shl, lsr, eq, lt, le, asr, cast, bits, select, off, pos, load, store. Inline operations above require their actual instruction sequence.
* Rebind uses ID 128 and d equal to argument count. Call uses ID 129 plus 256 times input count plus 65536 times output count with d the first result offset. After accounting progress it creates a fresh bank, executes E8 to the callee and E9 to the continuation upon return. Return stages results, accounts progress, invokes ID 130 with result count and executes C3. Only matching stack continuations are possible. Modeled traps with no hardware handler are monitor transitions, never ordinary native execution.
* Faults are fuel, overflow, division-by-zero, shift, cast, identity, bounds, alignment, grant, uninitialized or boolean. Validation prevents bogus entry identities. Non-fuel monitor failures abort directly to the exclusive end, with a symbolic fault instead of an agreed packet-7 numeric code. Public failed results have no returns and show the original buffers. Private Run evidence retains the fault site, pre-abort stores, byte masks, actor-zero memory events, branch choices, live result bits and completed prefix. A sparse final mask is unresolved, including at a fault. Explicit compiler error returns are ordinary successful UM-S exits.

The target decoder reduces recognized byte sequences to closed transitions, proving operand slots, successor labels, wrappers, progress updates and service identities structurally. It does not simulate arbitrary x86. Target arithmetic uses bounded signed and unsigned integers. Source arithmetic uses mathematical integers. Replay compares the two runs including intermediate values and ordered, byte-exact effects, then compares each with RESULT. Identical successor labels do not erase branch choices. The public trace cannot attest independently to an external machine's unpublished internal actions.

## Evidence and integration

The Echo test enumerates precisely 256 u8 inputs times two fuel values with no memory. The manual object in tests/port.rs has 84 bytes. A second 148-byte literal object exercises a monitor load and a cold fuel edge with a fixed result and trace. The arithmetic controls include signed overflow, division, narrowing, bit reinterpretation, shifts, wrapping and aligned multibyte effects. The assembler corpus reuses the parsed source graph to construct test subjects, so those cases are not independent compilers. The encoder test uses the independently known UM16 bytes for a single ret and derives its long test trace from the source run. Coverage of those cases would not imply exhaustive scanner, encoder or arbitrary-system coverage. Concurrency, devices, dynamic allocation, general contract and loop proofs, physical execution, chapter 15 stage records and chapter 18 admission are out of scope of this monitor.

From repository root use `cargo test --locked --offline --manifest-path bootstrap/rivo/scheck/Cargo.toml`. In a sealed launcher with an absolute RIVO_SYS and independently pinned lowercase RIVO_SYS_SHA256, set the isolation declaration above and run `cargo test --locked --offline --release --manifest-path bootstrap/rivo/scheck/Cargo.toml --test port packet7 -- --ignored --exact`. It invokes the peer's compile port on Scan in a fresh directory, then requires actual correspondence on the supplied scanner run. Keep outputs private. A missing peer, unsupported extension or failed check cannot count as integration.

## Integrated compiler and audit role

The locally implemented packet-7 compiler uses this closed monitor convention.
The installed-peer test must still verify the exact executable hash and each run;
that agreement grants no general compiler theorem. Main-root reachability through
imports is enforced independently. Only the exact source triples host/host/entry
and host/host/fuel collide with the wrapper and remain unresolved; ordinary host
module names are legal.

`rivo-scheck-audit check FROZEN IMAGE JOB RESULT` is a separate, independently
checking role for the pinned auditor. Its current directory must have exactly
compiler/, dependencies.trc, frozen/, host/, job.trc, request.trc, result.trc.
All files must be read-only and the arguments must identify those exact inputs.
Host must be empty and dependencies must be `!1 (files [] format rivo.deps/1)`.
It accepts the compact rivo.replay/1 request with operation check, generation
0..2, and lowercase 64-hex binding/policy strings. After independently decoding
and evaluating source and image, comparing the recorded result and rechecking
the owned snapshots, success returns code translation.checked and exactly the
request binding as detail. Refusals after a valid request prefix their diagnostic
with that binding and a space. A matching stopped invocation remains unresolved.
There is no stored-verdict or producer callback path.

The isolation precondition is the externally pinned auditor's protected private,
quiescent invocation. The adapter does not infer authority from a flag, challenge,
policy digest or read-only file attribute. Windows read-only attributes and Unix
0400 copies are substitution controls, not an ACL or mount proof. External harness
confinement remains required; no host closure or release authority follows. The
ordinary checker API and its explicit launcher assumption remain available.
