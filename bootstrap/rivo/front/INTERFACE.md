# RIVO-01 | Closed UM-S frontend

This is a private producer for the pinned Trame 1.5 tree. It implements the **validate** operation only. Its positive result covers static typing and exact linking within the scalar-contract profile. It does not grant execution, select a CPU, emit instructions, authorize effects on real buffers, prove chapter 15 refinement, approve a package or close a task.

## Build and run

From the repository root with Rust 1.98.1, a system linker and the locked crates available, use a fresh destination in an existing private parent.

```powershell
$M = 'bootstrap/rivo/front/Cargo.toml'
$env:CARGO_TARGET_DIR = "$PWD/.trame-build/rivo-front"
cargo build --manifest-path $M --release --locked --offline
& "$env:CARGO_TARGET_DIR/release/rivo-front.exe" validate S OUT
```

On Linux the binary has no .exe suffix. Windows x64 and Linux are the no-replace implementation targets. The CLI takes separate OS paths. It writes one compact `!1` record with exactly `code`, `detail`, `status` and exits with 0 for ok, 4 for reject, 5 for unresolved or 6 for io. A missing file is I/O. A missing import is a link rejection. No input selects a command, binary, target, toolchain or filesystem service.

## Bundle contract

The directory contains `manifest.trc` and exactly the listed flat sources. The only record form is `!1 (format rivo.systems/1 main M modules L signatures V)`. Source bytes must start with `!s1 `. Vectors in this package give the complete sorted lists. Each L row is `[module filename 'lowercase-sha256']`, in dependency-first order. One root, last, reaches all modules through declared imports. Each V row is `[contract [inputs] [outputs]]`. Names are decoded chapter 13 identifiers. Types are bool, ptr and u8/i8 through u128/i128 by powers of two. No unreferenced registry rows, duplicate module names, duplicate contract names, duplicate filenames or case-folded filename collisions. Port sets are empty. Filenames have an ASCII alphanumeric, underscore, hyphen or dot stem without leading, trailing or repeated dots, followed by .trame. Windows device aliases are excluded on both platforms.

A module owns its own scope. An import names the **exact decoded function name and contract**. There is no separate alias spelling in this schema. A same-contract different-name function is insufficient. Exactly one provider must exist in the entire bundle, it must be earlier and the function must implement that registry signature. Two different dependencies may define private helpers of the same name. The linked module preserves root names and assigns unique rivo_N names to dependencies in source order, skipping root collisions. Direct recursion inside a module is legal. A cross-module cycle necessarily has a non-earlier provider. Each imported symbol points to its provider's definition ordinal. Static references and spawn require local definitions. All service imports, including unused ones, are denied. A task, tx, rx or cell can be local to a body. The manifest cannot express a group signature or ticket authority.

Outputs use the retained source snapshot, including exact whitespace, quoting, order and manifest bytes. Paths with parent traversal, reparse points, symbolic links, hard-linked input files, nested directories or undeclared entries fail. OUT must be new and outside S. The writer stages files with create-new, syncs them and commits a sibling directory using MoveFileExW without replacement or Linux renameat2 with NOREPLACE. Only known staged files are removed on failure. Use exclusively controlled, quiescent directories with ordinary local filesystem semantics. Path checks cannot prevent a concurrent malicious ancestor swap. The protocol is neither an authenticated transport nor a crash-durable transaction. A crash or cleanup I/O failure may leave a private stage. No output is published on a normal validation failure.

## Rust consumer

`snapshot(&path, Limits::default())` returns `Snapshot { linked, manifest, files }`.
The exact manifest and filename/content pairs in manifest order come from the
same bounded read validated by the returned graph. Consumers must compile these
retained bytes rather than reopening the source directory. No additional read
or publication occurs.

`rivo_front::link(&path)` returns `Result<(Module, Contracts)>` from the exact pinned typed-02 crate. `load(&path, Limits::default())` additionally returns the graph and total completed guest ticks. `validate(&source, &out)` publishes the same validated snapshot. Keep the module, registry and graph together. A modified graph requires revalidation.

The graph contains every declaration, including imports, in manifest/source order. A symbol retains the source module name, digest, declaration name, linked spelling, definition index and inclusive effect mask. A site retains its function's symbol index, block and step ordinals, exact opening byte offset, decoded site, input and output type codes, direct effect and resolved target index for call, spawn or global. A terminator has ordinal steps.len(). Ret/go sites expose value types, if exposes the condition. Both edge argument lists remain in the typed terminator in true/false order, even with a common destination. Use the original digest, function and decoded site as occurrence identity, with the arm ordinal for an outcome. A synthetic linked spelling is not an original occurrence.

### What runs in Trame

1. The installed `flow_frontend` runs `check_flow` on immutable original bytes with a separate uninitialized scratch grant. It checks record syntax, namespaces, scope, literals, block bindings and every edge. Only success exports the source-ordered body index. Site cursors come from the kind 3 and 5 index rows. The bridge checks row count, bounds and bracket bytes.
2. Stage zero uses `Module::decode` for typed tuple construction, operation qualifiers and checked static layouts. Rust interns decoded names and type sequences by full equality, projects local operand types from preceding bindings and serializes ordered facts. It records move events without deciding availability. The guest owns the verdict for signature matching, import order, reachability, reference resolution, operation input and result tuples, type widths, direct effects, linear moves and transitive effect summaries.
3. `front.trame` runs `front_run` with the exact installed registry in `src/installed.rs`. It links only get_word/set_word and their slot dependency from the flow reader. It fills binding indexes and graph columns. Rust consumes those indexes for renaming. A final typed-02 validation vetoes disagreement as unresolved. No accepted bundle supplies executable code to the checker.
4. For repeatable full-sized runs, the existing bootstrap/native development backend specializes the two **installed** graphs at package build time in Cargo OUT_DIR. This is a stage-zero dependency. Generated Rust is not distributed or used to compile supplied programs. Unit tests execute the same installed instructions on the existing typed machine, compare exact outputs, ticks and all arena bytes, and replay the source reader against flow_model. Neither route is an independent checker.

### Private working representation

The guest takes one disjoint 8-aligned initialized region and its size in u64 words. This is an internal ABI built by the bridge, never an input file. Words are little endian. Offsets are word indexes unless identified as source bytes. Header words 0 through 4 give the exclusive ends of declarations, sites and moves, the allowed mask and required words. Words 5 through 7 are reserved. Zero is a missing reference.

| Region | Ordered fields |
| --- | --- |
| Declarations from word 8, stride 8 | Kind (function 1, procedure import 2, static 3, service 4), module ordinal, name ID, registry pair address, input and output tuple IDs, resolved declaration address, module reachability address reused for the final summary |
| Sites, stride 16 | Enclosing declaration address, operation, qualifier, input count, output count, first three inputs, first two results, input/output/tail tuple IDs, byte offset, resolved address, direct mask |
| Moves, stride 3 | Slot address, transition, site address |
| Tail | Registry pairs, one reachability bit per module, one availability word per linear definition |

Tuple ID 0 is empty. Ordered input/output tuple IDs cover arbitrary arity, including calls and channel payloads. Types 1 through 10 alternate unsigned and signed at each ascending width. Bool and ptr are 11 and 12. Cell adds 32 to an integer type. Task, tx and rx add 64, 65 and 66 respectively to 256 times the nested tuple ID. Tuple IDs are local to the graph. The bridge maps each decoded opcode to the dispatch order in `Pool::operation`. The guest checks every site, including dead blocks. Status 0 is the only publishing result.

A linear definition starts with bits 1 and 2 live. An ordinary move consumes both, a branch consumes bit 1 on true and bit 2 on false. A second consumption fails. The sum of remaining positive bit masks must be zero at each exit. The next block starts with fresh slots. This is static single-use checking. Ownership shares, channel pairing, liveness and scheduling require further proofs.

Masks 1, 2, 4, 8, 16, 32 and 64 mean load, store, global, stack, task, channel and atomic operations respectively. The default 127 permits all seven categories at the static boundary. Pass a smaller mask to restrict all functions, including unused code. An OR fixed point includes calls and spawns in function summaries, even across recursion. At most seven bits can be added per function. This conservative policy does not supply dynamic ranges or infer a chapter 13 contract. Runtime implementations must refuse unsupported operations and enforce actual grants and bounds.

### Diagnostics and limits

The flow layer preserves encoder-01 codes 2–42 and their original byte cursor or capacity semantics through `flow`. Codes 13, 15 and 18 withhold a decision. A flow failure precedes IR decoding. The graph reports a declaration or stable module/function/site and byte offset.

| Guest code | Meaning |
| --- | --- |
| 43–44 | Missing or mismatched contract |
| 45–48 | Missing provider, ambiguous provider, invalid order or disconnected module |
| 49, 52 | Denied service or effect |
| 51 | Invalid operation, result tuple or target |
| 53 | Insufficient working words |
| 54–55 | Unavailable/duplicate move or untransferred resource |

Each record has a 4 MiB limit, compact depth 128, at most 256 modules and 4 MiB aggregate source. Per-pass scratch has a 2,000,000-word ceiling. The default shared budget is 350,000,000 completed ticks. Exhaustion and machine faults are unresolved. Only the guest has a logical tick budget. Rust allocation, hashing, decoding, final control and filesystem work also require bounded, trusted host resources. These limits are development choices.

## Replaceable gaps and regressions

| Missing guest capability and minimal example | Host boundary and parity check |
| --- | --- |
| The scalar machine has no file service, digest operation or atomic directory commit. A procedure import alone cannot open manifest.trc. | bundle.rs owns immutable snapshots and publication. The real-bundle tests compare all bytes and reject changed hashes, collisions, extras and invalid paths. |
| A valid flow index does not construct an owned Rust Module or check static padding. A record u8,u32 image 0101000002000000 passes spelling but contains nonzero padding. | reader.rs uses the pinned decoder. graph.rs interns facts and exports the linked IR. The static-image control requires layout.padding, and the alias test executes the linked result. |
| The typed machine retains a trace and the supplied flow_model caps input at 32 KiB and fuel at 250,000. The installed frontend exceeds these bounds. | build.rs specializes only trusted installed sources. Unit tests compare bounded interpreter runs and exact fuel cutoffs. The vectors exercise the larger closures. |
| Registry rows encode signatures only. A pool import can be syntactically typed yet has no service grant. | The closed guest denies it. No proof predicates, immutable Artifact authority, native ABI, VM service or physical evidence are inferred. |

## Reproduce the real encoder bundle

```powershell
$F = 'bootstrap/rivo/front'
$B = 'progress/provisional/self-host/encoder-01/work'
New-Item -ItemType Directory -Path S
Copy-Item "$F/vectors/encoder.trc" S/manifest.trc
Copy-Item "$B/encoder.trame" S/encoder.trame
Copy-Item stdlib/bytes/scan.trame S/scan.trame
& "$env:CARGO_TARGET_DIR/release/rivo-front.exe" validate S OUT
```

The other two manifests bind the full flow closure and the new checker with hash_map. `tests/closed.rs` assembles all three from real pinned sources. Targeted tests run with `cargo test --manifest-path $M --locked --offline --test closed -- --nocapture`. The response double exercises process-record and image-shape rejection only. With packet 07 separately installed, set RIVO_SYS to its trusted absolute binary path and RIVO_SYS_SHA256 to the externally pinned lowercase digest, then run `cargo test --manifest-path $M --locked --offline --test closed sys::installed_sys -- --ignored --exact`. This passes a real validated bundle to the peer. The test only checks framing, hashes and contiguous site coverage and never executes image bytes.

## Producer file adapter

The `output` module reuses the bounded single-link reader and atomic no-replace rename for other local producers. Keep source and parent directories private and immutable during publication. Validate every staged member before publishing a directory. The adapter checks regular file or directory status and the destination boundary. It cannot provide OS isolation or nested content validation. No checker should depend on this producer.
