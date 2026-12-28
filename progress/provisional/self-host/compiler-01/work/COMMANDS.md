# Tool and dependency inventory

This is the migration map for the [development compiler](README.md).
The [target contract](TARGET.md) governs byte layout and status. This
inventory describes the written implementation and required controls.
The [campaign](../../../../../bootstrap/verify/README.md) records actual
outcomes separately. A draft branch or matching generations cannot
establish translation correctness.

## Public application boundary

The [public kit](../../../../../bootstrap/verify/INSTALLED.md) contains
only the protected `tramec.exe` from `client.trc`, instructions, `stdlib`
and `verify/recovery-verify.exe`. Its interface is `build OBJECTIVE
[--source FILE] --profile UM16 --out DEST`. No service is configured;
it exits 5 until an authenticated operational host is provided externally.
That host owns the plan, current requirements and approvals. None of the
private tools or non-UM16 targets below is supported for application work
or provides a fallback for refusal.

## Private reconstruction inputs

Use [compiler.trc](../../../../../compiler.trc) for the complete ordered
set of compiler inputs, including the original library code, compiler
procedures, target selectors, application runtime, driver and file
service. Each row binds an exact file. Module paths are relative to the directory
containing the descriptor. The [client](../../../../../client.trc) has a separate
entry, shares source files and grants no service by default. A caller
must retain both the bytes and the partition. No downloaded crate,
JavaScript engine, assembler, external linker or compiler plugin is an
input to the private reconstruction compiler.

| Previous entry or input | Current boundary | Success and refusal cases |
| --- | --- | --- |
| Native lowering, portable seed, mapped compiler and generated Rust | The [historical bridge](https://github.com/Ryd-rb/Trame/blob/38d482a31bf9d7e7791bc1f37767c46226208dfe/bootstrap/portable/examples/stage0.rs) used the mapped predecessor on original files. The independent [recovery path](../../../../../bootstrap/recovery/README.md) starts at source. | Compare both C0 packages and C1 through C3 built by their checked predecessors. Reject substitutions before execution, missing entries, wrong contracts and shortened buffers. |
| Rebuild and recheck commands, mapped sites and audit probes | `recovery freeze`, `words`, `bootstrap`, `compare`, `check-bound`, `generations`, `corpus` and the separate verification-only build | All 18 original corpus entries, original source positions, untaken arms, terminal events, damaged maps, truncated streams, repeated wrong outputs and disabled production in the verification build. |
| RIVO installer, environment and per-process peer selection | A pinned installation, internal Trame procedures and separate verification processes. The campaign uses [export.trame](../../../../../tools/export.trame) through private `stage_product.exe` to stage control products, not deliver applications. | Verify named originals, admitted product, fresh replay and complete staged delivery. Reject stale pins, partial or additional members, replacement and output collisions. |
| Protected `tramec` binary | `client/1` from its own descriptor. The public `tramec.exe` and private `reconstruct.exe`, `bin/tramec-native.exe` and `stage_product.exe` are distinct; the latter tools confer no application authority. | The private protocol fixture checks valid requests, changed installation, invalid labels, missing service, wrong nonce, excessive output and inconsistent exit. It cannot grant release. |
| Rust library tests, native library calls, collection labs | The private reconstruction Trame sources, `recovery libraries`, `hardware`, [paired source clients](cases/library) and [the native campaign](../../../../../bootstrap/verify/library.trame) | Exercise ordinary and boundary sizes, missing or short requests, storage reuse, rollback and type errors. The old Rust comparison data and its measurement program remain a separate historical experiment. |

The campaign retains its compiler, queue, stager, player, fragment sources,
browser templates, scanner, launcher and private receipts under
`installed-recovery/reconstruction`, separate from the public
`installed-recovery/Trame` kit. Keep expected identities outside both.
The [private reconstruction guide](../../../../../bootstrap/verify/RECONSTRUCTION.md)
describes these control recipes and their fresh paths.

## Development discovery

The development compiler answers these exact queries with one compact
Trame record plus LF. No input files, execution, installation, protected
client, profile overrides, fallback or service permission.

```text
tramec-native --print host
tramec-native --print target-list
tramec-native --print target-info --target linux-arm64-c/1
```

* `trame.host/1` identifies this compiler's execution profile, not the
  OS of an optional runner. `trame.targets/1` gives only implemented
  **lowering target** spellings in increasing numeric order. Subcommands and
  stager-only names are not lowering profiles.
* `trame.target/1` pairs the exact spelling and permanent ID with a
  product kind, feature baseline, runtime, limitation and available
  service class. These short labels summarize [TARGET.md](TARGET.md),
  [LINUX.md](LINUX.md) and [STREAM.md](STREAM.md); they are not user-selectable options.
  `toolchain development` identifies a development compiler profile
  on Windows x64 or [Linux x64](LINUX-HOST.md), not a qualified installation. `none` makes no hosting claim. `checker external`
  requires the applicable separate route for the product and scope;
  it is not a verdict, full-coverage claim or promise that it is
  installed. `unavailable` means no independent route is selected.
* An unknown target in an otherwise valid info query returns status 2
  and `trame.query/1` with the failing argument (including argv[0]),
  field, UTF-16 length and at most the first 128 original code units.
  The lookup never uses a truncated spelling. Wrong options or arity
  use the existing usage refusal. See the [complete selection and
  regressions](../../../../../bootstrap/verify/cross.trc).

## Development commands

For campaign controls only, use private `bin/tramec-native.exe lower SOURCE
--target PROFILE --out NEW`, retain the independent
source binding, then use `check DIR --expect HASH` and
`replay DIR --out NEW --expect HASH`. The latter two recompile the
retained input. Only the separate verifier can validate the original
source and the exact implementation bytes independently. The compiler
uses a new local manifest. A historical `rivo.product/1` binds a
different tool installation and keeps its original reader and pins.

| Historical producer or script | Trame entry | Required campaign examples |
| --- | --- | --- |
| [Closed Windows ARM64](WINDOWS-ARM.md) | `win-arm64-c/1` for closed scalar programs. PE32+ leaf, ExitProcess only. | [Private campaign](../../../../../bootstrap/verify/woa.trc); ARM64 PE simulation, platform and independent gates are distinct. |
| [Closed Apple Silicon](MAC-ARM.md) | `mac-arm64-c/1` for closed scalar programs. Thin Mach-O leaf, ad hoc hashes. | [Private campaign](../../../../../bootstrap/verify/mac.trc); no macOS or distribution approval. |
| [Closed Wasm32](WASM-CORE.md) | `wasm32-c/1` for core modules with no imports and fixed private memory. | [Private campaign](../../../../../bootstrap/verify/wasm.trc); not WASI, W1 or W2. |
| [Closed WASI command](WASI.md) | `wasm32-p2-c/1` for WASI CLI 0.2.0 with no imports or host grants. | [Private campaign](../../../../../bootstrap/verify/wasip2.trc); not Preview 1. |
| [Snapshot index](SCAN.md) | `linux-x64-io/1`, `linux-arm64-io/1`, `windows-x64-io/1`: bounded byte scan and sorted flat file grants. | [Workloads](../../../../../bootstrap/verify/scans.trc); two clients, UTF-8, typed errors, raw prefixes. |
| [Bounded stdin](STREAM.md) | `linux-x64-in/1`, `linux-arm64-in/1`, `windows-x64-in/1`: one borrowed byte stream, mode and decimal output. | [Workloads](../../../../../bootstrap/verify/streams.trc); ordered library, limits, refusals and raw output. |
| [Linux x64 compiler host](LINUX-HOST.md) | `linux-x64-host/1` for explicitly granted file-service programs, including the native development compiler. | [Private probe](../../../../../bootstrap/verify/CROSS.md); use only an isolated working directory. |
| [Closed Linux development](LINUX.md) | `linux-x64-c/1` or `linux-arm64-c/1` for one scalar module or an ordered descriptor. No installed product or independent verdict. | [Private producer group and explicit observations](../../../../../bootstrap/verify/CROSS.md); choose, bounds, faults, mutations and replays. |
| Native bootstrap, driver, portable scalar VM | `windows-x64` for a single closed program or ordered modules. The pure compiler is [build_exe](driver.trame). | Full compiler, calendar, wide pairs, freight, recursion limit, overflow, forward or duplicated dependencies and tampered files. |
| UM16 encoder, UM16 oracle and observation tools | `um16/1`, `encode-um16 SOURCE`, `run-um16 SOURCE K`, `observe SOURCE` or `observe IMAGE --binary` | All instructions, split, invalid registers and targets, hidden invalid steps, wrong image and complete result, tick and edge streams. |
| Front, optimizer, native selectors, packers and driver | `rv64i/1`, `x86-64/1`, `aarch64/1` with optional `--plan PLAN` | Re-evaluate the original and selected region for every u16 input. Accept exact pins and reject changed bits. Check the original whenever search finds no admissible improvement. |
| RV model, hardware lab, powers example, cuts and refinement tools | `rv64-lab/1` and [region campaign](../../../../../bootstrap/verify/region.trame) | Historical requests, alternate profiles, decoded operations, proof witnesses, false histories and changed requests. Region bytes never become OS executables. |
| Systems front, scalar compiler, observer and systems checker | `rivo.sys-x64/1` with optional `--job JOB` and retained `--image CODE` | Standalone and linked subjects, scan, echo, encoder, stopped runs, rehashed substitution and mismatched observations. The monitor interprets the actual instruction bytes. |
| Template evaluator, alignment helper, seed and chain driver | `fragments --out NEW` and `bootstrap SOURCE --job JOB --out NEW` | [Original seed campaign](../../../../../bootstrap/verify/seed.trame), four programs, three generations, complete source framing, faulty layouts and missing successor. |
| Scheduled UM-S, systems fixtures and hardware models | `systems/1` and optional `--job JOB`, including named `trame.run/2` entry | Put, task and port vectors, cold procedures, invalid masks, aliases, cancellation, timeout, rollback and faults. Port access stays modeled. |
| Source migration and compact reader | `migrate FILE`, `syntax FILE`, `canonical FILE` | Exact typed conversion, malformed nested input, trailing data, duplicates and obsolete syntax. |
| Kernel command, finite evaluator | `kernel/1` and application predicate enumeration | Expanded kernels, independent source and expansion correspondence, invalid signatures and failed predicate replay. |
| Graphics compiler and compute shader lowering | `graphics/1` and shader assets in `device/1` or `surface/1` | Check SPIR-V, all bindings and device graph ordering. Reject cold invalid code, stale inputs and bad resource use. |
| Surface and device wrappers and Cargo-built player | `surface/1` or `device/1` with pinned player, optional device `--unit` or paired surface `--train` and `--tune` | Clock and scan, CPU witnesses, trials, predicates, wrong feedback, independent workload replay, lifecycle and device fault masks. |
| W1 compiler, preview and workshop | `web-um16/1`, `preview SOURCE --template FILE`, checked exports `preview/1` and `colorfield/1` | Dense and crossing branches, text transport, altered template and module refusal. Open the workshop manually. |
| Browser build, host, adapter, module and decoder | `web-app/1`, optional `--module PATH` | Palette, toggle, hooks, stale module, wrong hook, cold errors, missing guards and invalid queue bounds. The Trame compiler emits the browser adapter. No Node process runs. |
| Contract generation, adversary and semantic coverage | `propose CONTRACT [--partition]`, `preflight CONTRACT --source FILE [--tests FILE]`, `audit-contract CONTRACT [--tests FILE | --rows]` | Direct and partitioned proposals, first counterexample, dead arm, missing coverage and exact-domain independent comparison. |
| Pruning, external specialization and guarded fallback | `specialize SUBJECT --values VALUES [--mode observe|batch|guarded] [--probe K] [--binary]` | Original SQLite projection, duplicate values, alternate columns, omitted branches, worker mutations and out-of-scope fallback. A proposal conveys no execution permission. |

## Separate authorities and historical inputs

* The [independent tools](../../../../../bootstrap/recovery/TRUST.md)
  include the recovery interpreter, read-only checker, pair, adversary,
  inventory, closure and approval verifiers. The Trame host compiler builds
  these separate tools before the application compiler generations.
  The campaign records the ordered packets and compares complete rebuilt
  executables. These implementations share the host compiler and OS
  runtime, not the application checker or producer logic. The launcher checks process identities and records Windows
  loader dependencies. The compiler programs rely on Windows x64, the OS
  loader and explicit OS calls.
* [Private host functions](../../../../../bootstrap/host/README.md)
  replace the Rust storage, intake, model adapters, charged jobs,
  assembly, inspection, publication and command handling. Windows
  SQLite, independently installed verification libraries,
  externally pinned services and separately protected roles apply only
  at their declared boundaries. The controls include disposable storage,
  malformed envelopes, interrupted publication and approval refusal.
  Public exchange and formalizer fixtures never authorize release.
* Vulkan drivers and a presentation session are physical prerequisites.
  The SDK validator checks emitted shader modules separately. A browser
  with WebAssembly is required for use of a web product. The adapter runs
  there. Host compilation, reconstruction and nonvisual verification
  require no browser. There are no automated image checks.
* [session.trame](../../../../../tools/session.trame) handles the journal,
  dispatch, reservations, shared bindings and review copies.
  [project.trame](../../../../../tools/project.trame) checks kit and product
  inventories. [history.trame](../../../../../tools/history.trame) checks
  closed reservations and restores exact Git inputs. Restart, bad
  references, changed approvals, tampered archives and unsafe destinations
  are separate controls. Git is a project and history prerequisite.
  The archived JavaScript role attachments are opaque bytes needed by
  the public exchange receipt. They are never executed.
* The [bulk runner](../../../../../tools/verify.trame) owns
  reconstruction, independent controls, applications, installation and
  optional physical checks. [compare.trame](../../../../../tools/compare.trame)
  handles the paired chapter 8 arithmetic, including invalid data and
  exact sign tails. Run measurements alone. The Rust benchmark harness,
  Cargo manifest starter, generated Rust experiments, Node verification
  wrappers and previous accepted readers remain replayable at their
  original revisions. No performance claim transfers to a new executable.
* The campaign does not establish a general proof for arbitrary UM-S
  programs, hidden trial success, a protected hardware grant or independent
  role isolation. A missing service or proof stays unresolved.
