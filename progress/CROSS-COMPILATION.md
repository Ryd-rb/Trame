# Cross-compilation for tramec

**Design proposal 1 · producer baseline [0508d56](https://github.com/Ryd-rb/Trame/tree/0508d56fd09ea6967264a962400439b776f1d810) · no change to accepted profiles or release authority.**

Build a Linux x86-64 executable on the existing Windows x64 development host.
Then build the same program for Linux AArch64. The first port tests whether
the compiler can change OS without changing CPU. The second tests whether
it can change CPU without replacing the frontend or the Linux product model.
Neither requires a Linux-hosted compiler first.

The first useful result is small and observable: compile the existing
`halve` + `choose` modules into an ELF program, run it on a qualified Linux
runner and observe **42**. Also distinguish a successful return of 5 from
a checked fault that exits with 5. Neither the file header nor the exit
status by itself proves correct translation.

This is a product roadmap, not a replacement for the [milestone order](../design/implementation.md),
[target contract](../design/spec/06-targets.md) or [package protocol](../design/spec/18-packages.md).
The RV64I-first refinement work, W1/W2 browser obligations, independent
acceptance, blind trial and release gates stand. Use the
[session prompt](#persistent-session-prompt) to begin implementation.

## 1. Support goals and priorities

Use Rust as a reference for [target selection](https://doc.rust-lang.org/rustc/targets/index.html)
and [platform coverage](https://doc.rust-lang.org/rustc/platform-support.html),
not as a build dependency or a source of Trame guarantees. Locally,
`rustc --print target-list` on Rust 1.98.1 returned 330 entries. Those are
combinations of architecture, vendor, system, environment and sometimes
features, not 330 code generators. Revisit the inventory when promoting
a family; pin the comparison version. Never import new targets automatically.

### Architecture backlog

Rank reflects product value, reuse and testability. P0 forms the core;
P1 expands devices and compute; P2 needs a concrete workload and runner;
P3 needs a maintainer and demonstrated demand before implementation.
These are investment priorities, not support tiers. Variants need separate
profiles where bit width, endian order, features or calling rules differ.

| Rank | Priority | Family | First useful scope |
|---:|:---:|---|---|
| 1 | P0 | x86-64 | Preserve Windows; add Linux desktop/server CLI |
| 2 | P0 | AArch64 | Linux, Windows on Arm, Apple Silicon, mobile |
| 3 | P0 | Wasm32 | General computation without a host, then WASI and web |
| 4 | P1 | RISC-V 64 | Continue RV64I checks; qualify Linux RV64GC separately |
| 5 | P1 | Arm32 / Thumb | One Cortex-M board, then Linux Arm |
| 6 | P1 | RISC-V 32 | One bare-metal board with explicit extensions |
| 7 | P1 | x86-32 | i686 Linux, then legacy Windows |
| 8 | P1 | NVIDIA PTX | Integer kernels; distinguish PTX from device code |
| 9 | P1 | AMDGPU | One named GPU and runtime, not all GCN/RDNA |
| 10 | P2 | Wasm64 | Large linear memory and checked address arithmetic |
| 11 | P2 | eBPF | One kernel program type, helper set and verifier version |
| 12 | P2 | PowerPC64 | Little-endian Linux first |
| 13 | P2 | LoongArch64 | Linux |
| 14 | P2 | s390x | Big-endian Linux |
| 15 | P2 | Xtensa | One specified MCU configuration |
| 16 | P2 | AVR | Small-device memory model |
| 17 | P3 | MIPS32/64 | Explicit ISA revision, endian order and ABI |
| 18 | P3 | PowerPC32 | Industrial controllers |
| 19 | P3 | SPARC32/64 | Legacy systems |
| 20 | P3 | Hexagon | DSP kernels |
| 21 | P3 | MSP430 | Constrained controllers |
| 22 | P3 | LoongArch32 | Embedded systems |
| 23 | P3 | M68k | Legacy devices |
| 24 | P3 | C-SKY | Embedded systems |

### Platform rollout

The names below are **Rust comparison points**, not proposed aliases for
partial implementations. A family may start with a smaller, separately
named Trame profile. In particular, PE does not imply MSVC compatibility,
and static ELF does not imply either GNU or musl compatibility.

| Order | Comparison target | What has to be added or retained |
|---:|---|---|
| 0 | `x86_64-pc-windows-msvc` | Retain `windows-x64`, its existing ABI and replay; qualify foreign interoperability separately |
| 1 | `x86_64-unknown-linux-gnu` | Closed ELF first, then Linux services and GNU integration |
| 2 | `aarch64-unknown-linux-gnu` | Second native ISA, Linux adapter and ABI |
| 3 | `aarch64-pc-windows-msvc` | ARM64 PE, imports, exceptions and unwind rules |
| 4 | `aarch64-apple-darwin` | Mach-O, Darwin ABI, loader and signing requirements |
| 5 | `wasm32-unknown-unknown` | General modules, explicit memory and imports; retain W1 |
| 6 | `wasm32-wasip2` | Component interface, capabilities and host tests |
| 7–8 | `x86_64-unknown-linux-musl`, `aarch64-unknown-linux-musl` | Separate libc, linking and startup evidence for each |
| 9–10 | `aarch64-linux-android`, `aarch64-apple-ios` | Platform SDK contracts, application lifecycle and packaging |
| 11 | `riscv64gc-unknown-linux-gnu` | Extensions, ABI, ELF flags and Linux runtime |
| 12–13 | `x86_64-apple-darwin`, `x86_64-unknown-freebsd` | Reuse CPU and format work; qualify each OS |
| 14–15 | `thumbv7em-none-eabihf`, `riscv32imac-unknown-none-elf` | Board startup, memory map, interrupts, fault and handoff evidence |

Do not block the second ISA on libc, FFI or a native Linux toolchain.
Qualify the two closed Linux profiles first. Expand OS coverage where
there is a runner and an owner. Reorder later targets using actual
workloads, available hardware and the cost of maintaining independent checks.

## 2. Baseline and boundaries

At the design base the [development compiler](provisional/self-host/compiler-01/work/README.md)
builds standalone Windows x64 PE32+ programs. Its [command inventory](provisional/self-host/compiler-01/work/COMMANDS.md)
also includes UM16, restricted CPU regions, a monitored systems target,
and web products. The [GPU path](../bootstrap/gpu/COMPUTE.md) has its own
device contract. These products are not interchangeable.

| Existing path | Decision |
|---|---|
| [Driver](provisional/self-host/compiler-01/work/driver.trame) and [common preparation](provisional/self-host/compiler-01/work/win_common.trame) | Preserve `build_exe` / `WinBuildV1`. Reuse linking, TCODE01, sites, spans and maps after inspecting Windows assumptions. No replacement IR. |
| [Native emission](provisional/self-host/compiler-01/work/native.trame) and [Windows contract](provisional/self-host/compiler-01/work/TARGET.md) | Separate checked scalar lowering from PE layout, Windows services and adapter addresses. Preserve the old Windows product contract. |
| [Finite selection](provisional/self-host/compiler-01/work/target.trame) | `rv64i/1`, `x86-64/1` and `aarch64/1` produce bounded regions with a private runner convention. Never wrap one as a process or extend its meaning. |
| [Installed tools](../bootstrap/verify/INSTALLED.md) | Begin with the local development compiler. Protected client, installation, checker and export permissions do not expand when the compiler gains an emitter. |
| [Independent recovery](../bootstrap/recovery/README.md) | Separate ownership and implementation. Producer supplies the public contract and sealed subjects, not the checker, expected verdicts or private controls. |

Implementation remains Trame-only. Do not introduce an LLVM, Rust, C,
external assembler, system linker or retired bootstrap fallback. An OS
loader, optional SDK, runtime or device driver is an explicit dependency
of its particular profile. No automatic downloads, remote execution,
signing, publishing or machine configuration.

## 3. User interface and target identity

Proposed development commands, **not available at this baseline**:

```text
tramec-native --print host
tramec-native --print target-list
tramec-native --print target-info --target linux-x64-closed/1
tramec-native build choose.trc --target linux-x64-closed/1 --out linux64
tramec-native build choose.trc --target linux-arm64-closed/1 --out linuxarm
```

`choose.trc` denotes a fresh ordered source descriptor for the existing
two modules, not a checked-in file. Use the current descriptor grammar.
Keep existing `build SOURCE --target PROFILE --out NEW`, omission behavior,
status codes and historical readers unchanged. Introduce discovery only
after dispatch and refusal tests exist. Expose it through the protected
client only under separately verified policy.

- **Host** names the environment running this compiler. **Target** names
  the requested product. Cross-building never runs it. A run requires a
  compatible, explicitly selected runner and its own evidence.
- **Selection** is an exact lookup in a small compiled-in, versioned table.
  No string splitting to invent combinations, fuzzy matches, host CPU
  inference, external target files or default-to-x64 branch. Preserve
  existing profile spellings and numeric tags. Reserve new tags only after
  checking all live and historical readers. Never recycle a tag.
- **Discovery** lists only implemented build targets in stable order.
  Target info shows product kind, limitations, features, runtime, checker
  coverage and whether a host toolchain exists. Planned targets stay here,
  not in the build list. Later `--print target-cpus` and
  `--print target-features` must be target-scoped.
- **Refusal** identifies the requested name, first failing field, stage,
  source span or offset where meaningful, and missing capability. Unknown
  name, unsupported feature, unsupported entry, capacity, missing runner,
  missing independent check and failed check are different outcomes.
  Never replace an unsupported request with another product.

### Target descriptor

One immutable descriptor per admitted combination. Use compact Trame
records under a new reviewed version for new persisted data. This table
defines logical fields, not another wire grammar.

| Group | Required information |
|---|---|
| Identity | Canonical profile and revision, product kind, source dialect and semantic model |
| ISA | Architecture, revision, endian order, address and pointer widths, alignment, baseline and optional features, instruction model |
| ABI | Internal calling convention, process entry, external ABI if any, stack alignment, saved registers, argument/result layout, unwind policy |
| Container | Format, machine ID, page constraints, address model, segment permissions, relocation and loader policies |
| Runtime | Entry shapes, allowed services, memory limits, fuel and fault policy, library subset, dependencies and minimum environment |
| Evidence | Observation model, required stages, checker contract and supported execution environments |

For example, the first two descriptors share a closed-process product,
TCODE01 semantics, a u32 result, no library, and Linux termination only.
They differ in machine ID, ISA model, register roles, call and branch
rules, kernel interface and instruction checker. Changing any of these
contract fields requires a new revision, not a local override.

Keep actual verdicts outside the descriptor. Bind the requested spelling,
resolved descriptor, effective features, original ordered sources, tools,
runtime, transformations and exact output to the build. Include all of
these relevant inputs in reuse decisions. Never mark evidence current on
the strength of a name alone. Distinguish the host in provenance without
embedding host paths, clocks or environment-dependent values in output.

## 4. Compiler architecture

Reuse [plan → emit → seal → submit](../design/spec/06-targets.md).
The following are logical boundaries, not a request for a plugin framework.
Use ordinary Trame procedures and explicit dispatch. Introduce a shared
abstraction only when two paths need it.

1. **Prepare.** Parse and validate every ordered source and import. Reuse
   `link_core`, `emit_core`, `emit_sites` and `source_map`. Preserve original
   bytes, module boundaries, entry identity, types and both arms of every
   branch. Preserve existing byte versus word units and capacity checks.
   Never assume a Windows service entry from a matching name alone.
2. **Plan.** Resolve product kind before selecting an emitter. Validate
   the complete program, including untaken blocks, against the profile.
   Derive required operations, helpers, effects, grants, clobbers and
   resource bounds. Reject incompatible exact instruction pins. Share
   `native_index` and `native_shapes` only where their assumptions hold;
   separate process admissibility from Windows `native_abi` rules.
3. **Lower.** Map each portable site to typed target operations or a
   justified elimination. Keep explicit fault exits, branch arms, transfer
   staging, checked arithmetic, fuel and memory observations. Assign
   registers and spill slots per ISA. Model the internal Trame convention
   separately from process startup, kernel calls and future foreign calls.
4. **Lay out.** Compute sizes before writing. Name destinations by role
   (entry, site, continuation, fault, event, data), not PE file offsets.
   Resolve fixups using the ISA's PC rule, scale, alignment and signed range.
   Check every addition, multiplication, alignment and conversion. Reject
   out-of-range forms until a separately modeled long form is available.
5. **Seal.** Write only within checked bounds. Verify predicted and actual
   lengths and all resolved destinations. Freeze the final bytes, link and
   loader inputs, site/PC map, helper ranges and clobbers. Emit into a fresh
   staging destination; expose a complete candidate only on success.
6. **Submit.** Hand the exact subject to the independent path. A producer
   replay is useful but cannot confer independent or publication status.

**First refactor:** put a new development dispatch alongside, not inside,
the historical `WinBuildV1` ABI. Audit `native_text`, `xfunction_rva`,
transfers, fault branches, event calls, startup and all address literals.
Retain the Windows wrapper and its layout values. Isolate only the values
or procedures needed by Linux. Trace direct callers in `cpu.trame`,
`client_build.trame`, the shell, replay and embedded source lists before
changing a shared signature. Do not route all products through the finite
selector or force web/device products through a native file writer.

## 5. First executable: linux-x64-closed/1

**Scope.** Little-endian baseline x86-64 Linux, 64-bit addresses, 4 KiB
page model, one thread, no interpreter, libc, dynamic linking, TLS, FFI,
unwinding, arguments, file services, time, networking or device access.
Use only a closed scalar entry `[] → [u32]`. Accept one module or an ordered
linked program. Initially support the explicitly inventoried integer,
boolean, branch, tuple transfer and internal call/return operations needed
by the acceptance cases. Reject any other operation, effect, entry or
service role before writing. No source-specific special cases.

**Container.** Start with a fixed-address development executable, not
position-independent code. Use the [ELF loading specification](https://gabi.xinuos.com/elf/07-pheader.html)
and [x86-64 psABI](https://gitlab.com/x86-psABIs/x86-64-ABI). Pin exact
specification revisions, Linux UAPI and the tested kernel/loader before
claiming compatibility. Initial layout proposal:

| Region | Rule |
|---|---|
| Headers | ELF64, little endian, `ET_EXEC`, `EM_X86_64`; base 0x400000, read-only first page; no section table required |
| Code | RX load at file offset 0x1000 and base + 0x1000; entry at the first adapter instruction; fixed ordering of adapter, helpers and sites |
| Data | RW, non-executable, next page after rounded code; zero-initialized bounded workspace; no overlap with code or stack |
| Stack | Explicit non-executable `PT_GNU_STACK`; bound native scratch separately from logical frames |

Use ascending load addresses, congruent offsets and virtual addresses,
file size ≤ memory size per load, deterministic zero padding, no writable
executable page, no interpreter, dynamic segment or unresolved relocation.
Define exact header fields, offsets, padding, size caps, allowed instruction
forms and the workspace map in a versioned producer-facing contract before
freezing implementation. Reject malformed or overflowing ranges. A later
PIE profile must check permitted load bases and relocation equivalence;
it cannot silently replace this one.

**Entry and return.** The adapter establishes direction flag, stack
discipline, register state, bounded workspace, transfer area, frame limit,
root continuation, initial fuel and fault state explicitly. Do not rely on
incidental loader register values. Retain the checked scalar semantics,
including simultaneous transfers and faults before commit. No hidden
allocator. Keep the 16-byte logical cell representation where applicable;
it is not a declaration that all targets have 128-bit native pointers.

The only OS interaction is termination via the pinned Linux
[syscall ABI](https://man7.org/linux/man-pages/man2/syscall.2.html).
On normal return retain the full u32 in logical observations and terminate
with its [low eight bits](https://man7.org/linux/man-pages/man2/_exit.2.html).
On a modeled fault retain the fault kind, site and tick and terminate with
5. Distinguish signal termination, launch failure and timeout from both.
Never infer the logical outcome from the process status.

**Observation.** Reconstruct ordered logical commits, arms, calls, returns,
fuel, faults and result from the actual sealed instructions using the
independent model. Account for all generated helper paths and terminal
transitions. No Windows trace call, unmodeled stub or disabled obligation
may remain. This profile does not claim an OS trace stream. If a required
observation cannot be established, leave verification unresolved; do not
substitute a run of a differently instrumented executable.

**Product.** Keep original inputs, target identity, portable words, origin
and site maps, layout, final bytes and producer replay together under the
new development product version. Use `program` for the ELF payload, not
`program.exe`. Record required execution mode separately for transfers
from Windows. Verify the exact transferred file before running. Never
execute malformed negative cases as a substitute for checking them.

**Replay.** Dispatch from the retained version and target, not the current
host or filename. Require the externally supplied input binding. Reject
duplicate, missing, reordered or extra components and mismatched lengths.
Rebuild into a fresh destination from retained inputs; compare every
required deterministic output against the original. Check the original
sealed subject independently, not only the regenerated copy. Unknown
versions must fail closed in old readers. A target-aware development
reader must not silently upgrade an old manifest.

## 6. Second ISA and subsequent portability work

**linux-arm64-closed/1.** Keep the same source subset, logical events,
entry shape and terminal policy. Reuse ELF field writing and checked range
arithmetic, not x64 displacements, page assumptions or instruction templates.
Use little-endian AArch64, `EM_AARCH64`, an explicitly selected page model
and a separate Linux adapter. Pin the [Arm ABI documents](https://github.com/ARM-software/abi-aa)
and ISA revision. Specify register roles, stack and link-register discipline,
reserved platform registers, 32/64-bit write semantics, flags, aligned
fixed-width branches, literal reach and wide-value operations. Test the
last in-range and first out-of-range fixups. Reject unsupported page sizes
and extensions. The finite AArch64 region is a source of design experience,
not the scalar backend or its proof.

**From closed programs to useful CLIs.** Version additional capabilities:
arguments and environment with explicit byte/string rules; standard
streams and partial I/O; file grants, paths and lifetime; clocks and
processes; storage and memory protections; diagnostics and debug/unwind
policy. Define error and cancellation semantics before adding a service.
Run the same [indexer workload](RUST-PARITY.md) on Windows and Linux with
matching logical behavior, including refused access and short operations.
Expose per-target library capability lists. An unavailable service is a
compile-time refusal, not an empty success.

**Foreign ABI and hosting.** Qualify object emission, symbols, relocations,
library startup, external calling conventions, layout and callbacks before
advertising GNU, musl or MSVC interoperability. Bind the complete sysroot
and linked dependencies where applicable. A native host additionally needs
the compiler's own services, local rebuild, tool and checker availability,
replay and a separately verified installation. Cross-build from a trusted
host, exercise the new compiler on that target, rebuild successive
generations and compare the required products with independent evidence.
Matching generations alone are insufficient.

**Other families.** Admit Wasm memory, imports and traps separately from
WASI interfaces and browser adapters. For 32-bit and big-endian ports,
check pointer narrowing, paired-word operations, alignment, byte order
and serialized records independently. Never change UM16 byte order.
Bare metal needs reset, memory placement, interrupts and board evidence.
Device products bind kernel, dispatch, copies, synchronization, tail
handling and driver transformations. A virtual ISA verdict says nothing
about unobserved device-native instructions.

## 7. Evidence, failure behavior and qualification

Use the [repository's separation rules](../design/WORKERS.md). The checker
author receives the reviewed specification, allowed public vectors and
sealed inputs through the authorized boundary, not producer code or expected
decisions. Do not assign the producer to build its own independent checker.

1. Reconstruct the source semantics independently. Decode the final
   container, effective loader mapping, instructions, helpers and control
   transfers from bytes. Treat producer maps as claims. Check every
   applicable edge, including untaken code, exceptional exits and faults.
2. Compare the complete logical stream and permitted physical effects,
   not just final values. Preserve source, preopt, postopt, target, binary,
   fault and any other required inventories and witnesses. Distinguish
   unsupported, unresolved and disproved claims. No unreachable-edge waiver.
3. Record the first mismatch with original module/span, site, target PC,
   event, input and expected versus observed effect where available.
   Preserve failed attempts. A changed subject, model, loader assumption or
   tool invalidates dependent evidence until checked again.
4. Bind execution evidence to the exact sealed subject, runner, OS/kernel,
   architecture, CPU features, page size and environment. Record model,
   emulator, compatibility layer, VM and physical execution separately.
   Missing hardware limits the claim, not unrelated implementation.
5. Replay the final integrated bytes after packaging. No automatic export
   or release from cross-build, producer replay, successful execution,
   independent development checking or tier assignment.

### Acceptance matrix

These are engineering checks on public inputs, not independent review
answers or a replacement for work-order acceptance. Extend the existing
[program campaign](../bootstrap/verify/README.md) through its owner.

| ID | Input or change | Required observation |
|---|---|---|
| C01 | Existing Windows closed programs, ordered modules and historical replay | Unchanged contract and exact bytes for unchanged deterministic application inputs; rebuild and rebind changed compiler generations, never reuse their old pins |
| C02 | Unknown, duplicate, malformed, incompatible, wrong-kind or unavailable target/feature | Stable refusal before publication; no fallback, stale output or protected export |
| C03 | [halve](provisional/self-host/compiler-01/work/cases/native/halve.trame) then [choose](provisional/self-host/compiler-01/work/cases/native/choose.trame), as in [grants](../bootstrap/verify/grants.trame) | Resolve import, preserve selected arm and call, logical u32 and process status 42 on both Linux profiles |
| C04 | Single-module returns 0, 5, 255, 256 and maximum u32 | Exact logical values; statuses 0, 5, 255, 0 and 255; no false faults |
| C05 | [Overflow](provisional/self-host/compiler-01/work/cases/native/overflow.trame), [recursion](provisional/self-host/compiler-01/work/cases/native/recurse.trame), fuel and shift boundaries | Match portable fault class, first failing site, commits and fuel; fault status 5 is not a successful 5 |
| C06 | Same-destination arms, swapped tuple arguments, nested calls, widths through 128 bits | Match arm identity, simultaneous staging, extension, limits and result; unsupported forms explicitly refused until admitted |
| C07 | Missing or reordered dependencies, invalid unused code, unsupported service, conflicting exact pin | Specific refusal with original location, no silently stripped operation |
| C08 | Exact capacity and one short; alignment overflow, branch range endpoints and workspace overlap | Valid boundary succeeds; invalid boundary fails without out-of-bounds or partially accepted output |
| C09 | Changed machine, entry, permissions, lengths, fixup, instruction, helper or map; resealed substitutions | Independently reject for the relevant structural or semantic reason, not only a stale digest |
| C10 | Fresh repeat builds in isolated paths and replay after transfer | Same deterministic payload for the same frozen inputs; changed target or runtime cannot reuse prior verdict |
| C11 | Cross-build with no runner; runner mismatch; missing independent authority | No implicit execution or verified status; record exactly which stages remain unavailable |
| C12 | Legacy finite, web, monitored systems, bootstrap, client and installed routes affected through shared inputs | Preserve route-specific replay and refusal behavior; no new publication authority |

### Support tiers

Publish a row per exact product profile and revision. Track build, model
check, independent verdict, execution environment, library subset, host
tools, continuous checks and last evidence separately. A verified subset
must remain named as a subset.

| Level | Minimum evidence |
|---|---|
| Planned | Roadmap only; not selectable |
| Experimental / 3 | Development emission and documented limits; no implied verification |
| Build-tested / 2 | Continuously rebuilt with deterministic replay and refusal controls; execution and independent status explicit |
| Qualified / 1 | Continuous target execution, complete applicable independent checks, final replay and maintained environment for the named scope |
| Qualified / 1 + host | All of the above plus continuously tested native compiler, tools, bootstrap and installation |

Missing required evidence suspends the affected claim. Retain the prior
revision's replay. Do not report a performance win without independent
matched measurements of time, energy and peak memory.

## 8. Implementation batches and handoff

Each row is a coherent change with its own regressions. Complete all
independent edits in the batch before building or testing. Do not turn
these rows into a succession of speculative refactors.

| Batch | Deliverable | Exit condition |
|---|---|---|
| A — first cross-build | Target lookup and refusals, preserved Windows path, closed x64 Linux emitter, adapter, product, replay and checks | Actual standalone two-module ELF and single-module controls, with C01–C12 as applicable; distinguish producer completion from independent and runner gates |
| B — second ISA | AArch64 scalar lowering and Linux adapter using the same product boundary | Same acceptance matrix on ARM64 plus instruction-range and ABI controls; compare logical behavior, not x64 bytes |
| C — usable programs | Versioned Linux services, library subset, real CLI, discovery and host qualification work | Windows/Linux workload and service negatives; name the precise supported combinations |
| D — platform breadth | Windows ARM64, Apple Silicon, general Wasm, then remaining backlog | Each profile gets a contract, execution environment, independent path and support row before promotion |

**Start A with the smallest vertical path.** Inspect the current shell
dispatch, descriptor and replay readers, `win_common`, `native_pe` and
all call sites. Trace how the existing two-module case reaches its first
site. Record the precise portable operation set, hard-coded Windows
addresses and helper dependencies. Write the new profile contract,
target selection, ELF adapter and regressions together. Avoid a registry
of future backends, global file moves or wholesale IR redesign. If Linux
execution or independent checking is blocked, finish the local producer
and handoff; report that gate as pending, not passed.

**Verification procedure.** Follow [current development instructions](../DEVELOPMENT.md)
and [reconstruction prerequisites](../bootstrap/verify/README.md), not
retired Node commands. Resolve ownership and journal state first. Review
the ordered [compiler](../compiler.trc) and [client](../client.trc) inputs,
embedded runtime identities and campaign consumers. Refresh producer
bindings only through the documented process before freezing; never
refresh independent pins. Record exact inputs, commands, settings, start
and end, stage timings, exit status, failures and dependencies. Isolate
writable outputs and logs, schedule independent checks within capacity,
join all jobs and rerun affected dependents after fixes. Keep timings
separate. No automated image checks. Preserve required non-image tests.

If active work or an upstream change overlaps, reconcile with its owner
before editing. Keep the last working Windows route usable. A failed
candidate stays unavailable; never repoint its name at a different target.
Preserve evidence before cleaning only owned regenerable outputs. Record
the tested revision, outstanding gates, concrete next action and evidence
locations. A missing tool, independently supplied pin, owner or runner is
a specific blocker, not permission to bypass a gate.

## Persistent session prompt

```text
Resume in the Trame repository root. Implement batch A
of progress/CROSS-COMPILATION.md, then proceed to B when its dependencies
are ready. This is an implementation request, not another design review.
First read AGENTS.md, AGENTS.override.md, START_HERE.md and DEVELOPMENT.md.
Use the current Trame coordination tools and journal; verify the actual
base, owners, active edits, reservations and tool availability. Preserve
unrelated work. Do not take over an active writer's files or change the
frozen design, checker, review evidence or release permissions.

Start with the existing ordered halve + choose case. Trace the development
build, shell, native lowering, adapters and replay. Implement the smallest
Trame-only path from the Windows x64 host to linux-x64-closed/1: a real
standalone Linux ELF64 program returning 42, not a wrapped finite region.
Preserve windows-x64, WinBuildV1, old tags and replay. Add the contract,
refusals, fault/return distinction, product binding and applicable C01–C12
regressions in the same batch. Do not claim GNU, musl or host support.

Finish independent edits before verification. Freeze inputs, use the repo
campaign and isolated checks, collect failures, batch fixes and replay the
exact integrated outputs. Keep producer, independent checker, actual Linux
execution and release claims separate. If a runner or independent owner is
missing, complete authorized producer work and record the precise missing
evidence. Never invent results or use a retired toolchain. Follow owner
rules for evidence, cleanup, focused commits, normal push and upstream
verification. Report what actually works, what remains blocked and the
next concrete step. Continue authorized work without waiting for routine
engineering decisions.
```
