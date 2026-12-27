# Cross-compilation for tramec

**Design proposal 3.1 · producer baseline [0508d56](https://github.com/Ryd-rb/Trame/tree/0508d56fd09ea6967264a962400439b776f1d810) · no change to accepted profiles or release authority.**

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

**Every backend includes its tests from the first change.** Build the
[verification strategy](#verification-strategy-per-target) with the x64
port, reuse it for ARM64, and require it for every new profile or feature.
Missing hardware need not block compiler work. Missing evidence always
blocks the claim that needs it. Use the [batch workflow](#9-fast-batch-workflow)
for every iteration; it preserves the checks in sections 7 and 8.

This is a product roadmap, not a replacement for the [milestone order](../design/implementation.md),
[target contract](../design/spec/06-targets.md) or [package protocol](../design/spec/18-packages.md).
The RV64I-first refinement work, W1/W2 browser obligations, independent
acceptance, blind trial and release gates stand. Use the
[session prompt](#persistent-session-prompt) to begin implementation.

## Implementation status · paused 27 December 2026

The last completed **development** run is [checkpoint 90](provisional/self-host/compiler-01/checkpoint-0090.json)
on producer `4baabf22`. Its 306 products replayed after transfer. All
740 external observations matched in 20 requests. These are counts of
observations, not distinct programs or proofs. The run preserved all 11
members of each of 13 historical Windows applications. It predates the
Windows build queue changes and does not qualify today's branch tip.

| Delivered scope | Products | External evidence | Still missing |
|---|---:|---|---|
| A/B · closed Linux x64 and ARM64 | 96 | 192 matches; both two-module examples returned 42 | General libraries and foreign ABI support; physical ARM64 runs |
| C · bounded streams on Linux x64, Linux ARM64 and Windows x64 | 9 | 100 matches | Broader service and application support |
| C · explicit file grants and UTF-8 indexing on the same three targets | 9 | 160 matches | General filesystem access is outside these profiles |
| D1/D2 · Windows ARM64 PE and Apple Silicon Mach-O | 96 | 96 simulator matches | Real Windows on Arm and macOS loaders, OS integration and hardware |
| D3 · closed Wasm32 core | 48 | 96 WABT and V8 matches | General imports and browser application qualification |
| D4 · closed WASI 0.2 commands | 48 | 96 Wasmtime API and CLI matches | Capabilities, services and broader component support |

Separately, `linux-x64-host/1` rebuilt the compiler on Ubuntu under WSL2.
All 12 members matched across generations A–D. The Linux build ran 14
Fast38 clients on 288 requests twice and matched 2,304 archived results.
This is a correctness comparison, not a new performance measurement or a
qualified Linux installation.

**D5 is archived, not enabled.** [Checkpoint 91](provisional/self-host/compiler-01/checkpoint-0091.json)
records the two musl startup profiles. The archive merge keeps the draft
in Git history without selecting it in the active compiler or campaign.
To resume, inspect and reapply the focused change `859fe9f0` on a fresh
branch from the then-current main. Merging the archived branch again will
not restore it. Review against the integrated draft `efc56d7f`, especially
the tool registry, installed build queue and runner bindings.

1. Recheck ownership, selected inputs, startup and driver. Freeze the
   integrated sources and rerun the affected reconstruction, transition,
   controls, Programs and Install checks. Do not reuse the earlier pins.
2. With capacity admitted, exercise each pinned musl loader on the exact
   x64 and ARM64 subjects under both user emulation and matching Linux
   guests. Repeat the Linux compiler rebuild and Fast38 checks. Reconcile
   all prior and new rows, replay returned products and verify the final
   integrated bytes. Keep the prior development package until then.
3. Keep independent L1/L2 decoding and semantics, all-path coverage,
   native L5 qualification and release pending for every new profile.
   The remaining [platform rollout](#platform-rollout) includes mobile,
   RISC-V, Intel macOS, FreeBSD and boards. No untested draft counts as a port.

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
tramec-native --print target-info --target linux-x64-c/1
tramec-native build choose.trc --target linux-x64-c/1 --out linux64
tramec-native build choose.trc --target linux-arm64-c/1 --out linuxarm
```

`choose.trc` denotes a fresh ordered source descriptor for the existing
two modules, not a checked-in file. Use the current descriptor grammar.
Keep existing `build SOURCE --target PROFILE --out NEW`, omission behavior,
status codes and historical readers unchanged. Introduce discovery only
after dispatch and refusal tests exist. Expose it through the protected
client only under separately verified policy.

Here `c` means **closed**, not libc or a C ABI. These 13- and 15-byte
names supersede the unimplemented long names in proposal 1. The current
[target table](provisional/self-host/compiler-01/work/profiles_module.trame)
uses a single u128 (16 bytes). Do not truncate names or accept either
long spelling as a prefix alias. Check exact length, spelling, both
lookup directions, unknown sentinel and every numeric range dispatch.
Long Rust triples require a future length-aware interface; do not silently
widen existing records.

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

## 5. First executable: linux-x64-c/1

**Scope.** Little-endian baseline x86-64 Linux, 64-bit addresses, 4 KiB
page model, one thread, no interpreter, libc, dynamic linking, TLS, FFI,
unwinding, arguments, file services, time, networking or device access.
Use only a closed scalar entry `[] → [u32]`. Accept one module or an ordered
linked program. Freeze this initial source subset for **both A and B**;
check the entire linked program before writing. No source-specific cases.

| Admitted form | Minimum controls |
|---|---|
| Typed literals and locals: bool, u8, u32, u64 | False/true, zero, one, highest bit and maximum for each integer width |
| Checked `add` on u32, checked `sub` and unsigned `lt` on u64 | Maximum plus zero/one, zero minus zero/one, less/equal/greater |
| `lsr` on u32 with u8 count | 0, 1, 31, 32 and 255; out-of-range counts fault before commit |
| `go`, boolean `if`, simultaneous typed block arguments | Both arms, same destination, swapped arguments and empty transfers |
| Linked internal direct calls, recursion and typed returns | Ordered import, arguments, result tuples, continuation, last admissible frame and one too many |

Use the [arithmetic and call semantics](../design/spec/03-systems.md) and
the current portable reader's declared type and tuple bounds. Fix the
numeric limits, fault order, initial fuel and workspace in the profile
contract; do not add a caller-controlled override. Exercise small fuel
boundaries in the model or an explicitly separate test configuration;
never credit them as hits in a differently configured final executable.
All other forms, service roles and effects must be refused. In particular,
signed i128 division is not an implicit A/B dependency. Expanding the
accepted set later requires a new profile revision and matching tests.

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

**linux-arm64-c/1.** Keep the same source subset, logical events,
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

### Verification strategy per target

Before implementing an architecture, OS, ABI, runtime or feature extension,
define its **test plan in the existing campaign**, not just in a document.
Key each row by profile revision, feature set, product kind and case ID.
Declare the portable input, allowed observations, required layers, runner
requirements, comparison rule, limits and negative controls. Derive
obligations from the reviewed contract, never from whichever tools are
installed. Freeze the plan before execution. A device model, a function
region, a module and a process require different plans.

| Layer | What to implement and exercise | What it cannot establish |
|---|---|---|
| L1 · Final bytes | Independently parse the entire product, reconstruct loader mappings, decode instructions and check layout, branch boundaries, relocations, register/stack rules, permissions and feature restrictions. Reject malformed, substituted and unsupported forms. | Correct execution from valid syntax alone |
| L2 · Instruction semantics | An independent Trame model executes the decoded subset from the stated initial conditions. Check arithmetic, control, memory, effects, faults, progress and terminal state against portable semantics. Account for all generated paths and helper code. | Behavior of an unmodeled instruction, loader or physical device |
| L3 · External execution | Run the exact admitted payload through a pinned user-mode emulator, module engine or device simulator. Compare only observations the runner actually exposes. | Full guest kernel, real device, or invisible logical events |
| L4 · Platform integration | Boot a matching guest kernel and loader or exercise the specified board/platform model. Check startup, mappings, supported services, errors and shutdown. Test libraries and self-hosting only when in scope. | Physical timing, energy, cache effects or absent peripherals |
| L5 · Native qualification | Use a compatible local or separately authorized remote target. Record CPU, features, OS, virtualization, hardware and driver details. Re-run the same public workload and target-specific controls. | Other hardware revisions, untested environments or universal correctness |

L1 and L2 are required for every independently verified implementation.
For L2, cover only an explicitly specified instruction subset, but cover
**all** forms emitted within it. Model unknown incoming registers, flags,
padding and partial writes; establish initialization or noninterference.
Vary incoming scratch values and flags in regression runs; never assume
zero-filled emulator state proves that a register was written before use.
Bind instruction and helper transitions to original sites, including fault
order. Use exhaustive finite checks where required and independently
replayable symbolic or bit-vector proofs where appropriate. For example,
check both the exact result and pre-commit overflow fault of a checked u32
addition for all operand pairs under stated assumptions. Record the domain,
assumptions, proof obligations and unresolved cases. Sampling is not proof.
The [existing proof library](../proofs/compiler/README.md) is not evidence
for an ISA translation without a checked link to that translation. Follow
the [mathematical verification goal](RUST-PARITY.md#3a-mathematical-verification):
keep proof data and test instrumentation outside the delivered program.
Never remove a required guard to meet a timing or coverage goal.

For each claim specify L3–L5 applicability **before** running. Exercise
emulation where a faithful model exists. Require matching platform evidence
for loader, service or board claims and native evidence for native claims.
An actual target run can cover a platform obligation if it exercises that
obligation; it does not create an emulator result. For a virtual module,
qualify the named engine and interface, not the engine's unseen machine
code. Keep physical-device qualification separate from native execution in
a VM. No emulator timing, host CPU counters or hosted VM measurements count
as physical target performance evidence.

#### Runner selection

These are candidates to validate, not installed prerequisites or a promise
of support. Pin the exact tool build and check machine, CPU extensions,
endianness, ABI, kernel, page model and any guest libraries or firmware.
Use a baseline configuration as well as requested optional features so a
permissive emulator does not hide an accidental instruction requirement.

| Target group | First execution route | Additional qualification |
|---|---|---|
| Linux x86-64 on this Windows x64 host | An available [WSL2](https://learn.microsoft.com/en-us/windows/wsl/compare-versions) Linux VM or pinned Linux guest; optional x64 user emulator | Report the guest kernel and native ISA separately; WSL2 is not bare metal |
| Linux AArch64, Arm32, RV64, i686 | [QEMU user mode](https://www.qemu.org/docs/master/user/main.html) in Linux, e.g. explicit `qemu-aarch64` for the ARM64 ELF | [Full-system QEMU](https://www.qemu.org/docs/master/system/targets.html) with the matching guest and loader, then a native runner |
| PowerPC32/64, s390x, LoongArch64, MIPS, SPARC, M68k | Check availability of a matching QEMU user or machine model per variant | Exercise endian order, alignment and ABI negatives; never infer support for a related variant |
| Thumb, RV32, embedded Arm, Xtensa, AVR, MSP430 | Matching QEMU, [Renode](https://renode.io/) or specialized board simulator if available | Reset, memory map, peripherals, interrupts and fault handoff on the named board |
| Hexagon, C-SKY, LoongArch32 | Confirm a matching specialized simulator or use independent models only | Explicitly pending execution where no suitable runner exists |
| Wasm32/64 and WASI | Pinned compatible engine such as [Wasmtime](https://docs.wasmtime.dev/); verify exact proposal and import support | Distinguish core module, component, WASI and browser behavior; no browser automation |
| eBPF | Matching kernel VM and program-type-specific verifier | Test only the declared helper set and allowed effects; kernel acceptance is not semantic equivalence |
| PTX and AMDGPU | Independently check the admitted kernel model and compare with a portable integer computation | Matching physical GPU and driver for dispatch, synchronization, tails and results; no inference from virtual code to final device instructions |
| Windows, Apple and mobile platforms | Authorized matching OS runner or simulator for that exact product type | Real loader, ABI, packaging and lifecycle; a Linux run of the same ISA is not a substitute |

User-mode QEMU translates system calls through the host kernel. It cannot
alone validate the guest kernel's ELF loader, threading or memory ordering.
Treat system emulation and user emulation using the same engine as related
evidence, not two independent checkers. Record whether execution used
translation or native virtualization. [Hosted runners](https://docs.github.com/en/actions/reference/runners/github-hosted-runners)
may supply native ISA coverage without owning a machine. Tool installation,
VM provisioning, external transfers, CI changes, paid services and remote
execution require separate authorization. No automatic fallback or upload.

**Execution boundary.** Follow the [recovery trust rules](../bootstrap/recovery/TRUST.md).
The checking process never launches candidate code. Use a separate,
authorized private evaluator with a fresh work area, read-only verified
inputs, only modeled effects, no inherited credentials or ambient network
access, and explicit time, memory and output limits. An emulator alone
is not isolation. Require the selected runner's admission checks before
launch; inability to enforce isolation or validate identities blocks the run.
Bind the payload and all loader inputs at the point of use; prevent changes
between checking and execution. Preserve receipts outside candidate control.
Do not install, export or publish an experimental product.

#### Differential campaign

1. **Select common semantics.** Start with C03–C06. Use the same immutable
   ordered sources and inputs on every applicable target. Bind any
   target-specific wrapper separately. Where a mode has no arguments,
   vary inputs through separately bound closed programs, not a hidden
   runtime channel. Keep profile-specific ABI tests separate. Do not
   equate a UM16 region with a scalar executable.
2. **Establish the reference.** Obtain the portable semantics independently
   of the backend. Compare each target to this reference, then compare
   shared logical observations across targets. No majority vote, x64
   oracle or agreement between generations can overrule the specification.
3. **Build once per subject.** Freeze each candidate and its maps. Verify
   the original binding before each run and after any transfer. A repeat
   build is a separate determinism control, never a replacement for the
   subject. Run only authorized, admitted positive and modeled-fault cases
   in isolated, bounded environments. Never launch damaged artifacts.
4. **Compare by layer.** L2 checks logical events and the full result.
   At L3–L5 compare only contract-defined external effects, exit kind,
   status and output. For example, 256 and 0 both exit 0 on Linux; a
   successful 5 and a fault can both exit 5. Record a signal, timeout,
   launch failure, interrupted runner or truncated stream distinctly.
   Never convert an infrastructure error into an expected program fault.
5. **Expand with the backend.** Add each new opcode, width, addressing
   form, fixup, ABI rule, helper, service and optional feature to the
   inventory with positive, boundary and refusal cases. Exercise signed
   and unsigned limits, carry, shifts, division, transfer aliasing, nested
   calls, register preservation, stack limits, alignment, endianness and
   memory initialization as applicable. Add floating point and concurrency
   only under defined semantics. Use deterministic generated public cases
   with recorded generator version, seed, bounds and original failing input.
   Never replace required exhaustive domains or coverage obligations.
6. **Test the harness.** Include a valid control beside each deliberate
   mismatch. Exercise C09 and C13–C16 below. Require the intended failure
   reason. Retain the first divergence and smallest reproducer alongside
   the original. Disagreement blocks the affected claim even if other
   layers pass. Diagnose before changing code, expectations or platform
   assumptions.

For example, the A inventory for C03 includes both bindings (descriptor
and original modules), the portable computation, exact ELF, L1 decode,
L2 selected arm/call/result, L3 status 42 on a compatible emulator when
available, L4 status 42 through the Linux loader, and L5 execution on the
named native ISA. C17 is a separate **negative** coverage control on that
same subject. B repeats the rows with a new machine identity. If only a
Windows host and no approved Linux runner are available, record the
unexecuted Linux rows as PENDING and keep testing the comparator and
refusals offline. Never report these controls as a Linux execution.

Implement a shared Trame campaign driver and narrow runner adapters through
their authorized owners. Reuse existing scheduling, source binding and
replay. External engines are optional test tools, never compiler, build or
checker dependencies. Keep a model-only route usable offline. The normal
build never launches its output. Explicitly select a profile or the frozen
set of implemented profiles; an empty selection or silently skipped row
cannot pass. No new public compiler CLI is required to start testing.

#### Evidence and decision rules

For each planned row retain subject, source, tool, reference, model and
runner identities, settings, limits, invocation, timings, exit kind,
observations, diagnostics and evidence location. Keep a compact summary
with separate build, replay, L1–L5, independent verdict and release fields.
Use versioned compact records and existing evidence storage. Never infer
an independent verdict from producer-generated fields.

| Result | Meaning |
|---|---|
| PASS | All specified checks for this exact row completed with matching evidence |
| FAIL | Observed mismatch, invalid subject, unexpected acceptance or wrong refusal |
| PENDING | Missing owner, dependency, runner, unresolved proof, interrupted or incomplete evidence; give blocker and next action |
| N/A | Not an obligation for this product under the reviewed plan; state why. Missing equipment is not N/A |

Reconcile returned rows against the frozen inventory. Reject duplicates,
unknown rows, stale evidence and identity mismatches. Missing rows remain
pending. Any required FAIL blocks success; otherwise a required PENDING
blocks success. Keep failures even when a rerun succeeds. A missing
optional layer never acquires a PASS. Do not promote a profile based on
a narrower row. Report producer progress separately from qualification.

**Coverage is a distinct gate.** Follow [chapter 05](../design/spec/05-coverage.md).
The public `choose` entry branches on a literal true. C03 is a private
development execution control, not a coverage-complete program. Its false
arm has no admissible witness. Test refusal of the full-coverage claim
separately: a checked impossibility rejects it; without a proof or a hit
it remains unresolved. Later optimization, an alternate source, or
entering a helper directly cannot credit that edge. Add a separate straight-line
return as a positive source control. Independently inventory its generated
guards and fault exits too. Never pool hits across subjects. Where the
closed profile leaves impossible generated branches, withhold qualification;
address them at their originating stage under the same semantics, then
recheck dependents. Do not waive guards, faults or observation requirements.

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
| C05 | Checked u32 maximum + 1, [recursion](provisional/self-host/compiler-01/work/cases/native/recurse.trame), fuel and shift boundaries | Match portable fault class, first failing site, commits and fuel; fault status 5 is not a successful 5. Preserve Windows [i128 overflow](provisional/self-host/compiler-01/work/cases/native/overflow.trame); A/B reject that unsupported division before emission |
| C06 | Same-destination arms, swapped tuple arguments, nested calls, widths through 128 bits | Match arm identity, simultaneous staging, extension, limits and result; unsupported forms explicitly refused until admitted |
| C07 | Missing or reordered dependencies, invalid unused code, unsupported service, conflicting exact pin | Specific refusal with original location, no silently stripped operation |
| C08 | Exact capacity and one short; alignment overflow, branch range endpoints and workspace overlap | Valid boundary succeeds; invalid boundary fails without out-of-bounds or partially accepted output |
| C09 | Changed machine, entry, permissions, lengths, fixup, instruction, helper or map; resealed substitutions | Independently reject for the relevant structural or semantic reason, not only a stale digest |
| C10 | Fresh repeat builds in isolated paths and replay after transfer | Same deterministic payload for the same frozen inputs; changed target or runtime cannot reuse prior verdict |
| C11 | Cross-build with no runner; runner mismatch; missing independent authority | No implicit execution or verified status; record exactly which stages remain unavailable |
| C12 | Legacy finite, web, monitored systems, bootstrap, client and installed routes affected through shared inputs | Preserve route-specific replay and refusal behavior; no new publication authority |
| C13 | Omitted, duplicate, stale, wrong-target or substituted runner result; empty selection | Reject false completion, identify the affected row and preserve any missing obligation |
| C14 | Same OS status but different full result, arm, tick or fault; injected wrong result in the comparison path | External status alone cannot pass L2; the harness detects the first divergent logical event |
| C15 | Wrong CPU feature set, wrong guest ABI, launch failure, signal, timeout or truncated observation | Distinguish incompatibility or infrastructure failure from a program result; no fallback or false PASS |
| C16 | Repeat a seeded case, replay after transfer, add a new emitted instruction without model coverage | Reproduce the same inputs, bind exact output, reject changed bytes and block unmodeled instructions |
| C17 | C03 literal-true branch versus a separate straight-line return | No false coverage credit, including after optimization; keep development execution and full coverage verdicts distinct |
| C18 | Round-trip every target name and ID through command, descriptor, manifest and replay; test overlong, near-prefix and wrong-tag requests | Preserve legacy identities, reject truncation and cross-profile substitutions before dispatch or execution |

For C06 include cyclic transfers and mixed-width high halves. For C08
exercise the last valid frame and fuel tick, one beyond, and fault-before-
commit. For C09 redirect a transfer into an instruction interior, padding
or data, forge a continuation, and substitute a fault helper. Exercise
the independent byte checks without running those malformed variants.
For every negative control, distinguish the expected refusal from the
test outcome: PASS means **the specified rejection was observed**. A
missing checker, an unrelated error or a crash cannot satisfy the control.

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
| Qualified / 1 | Continuous execution on the named platform (native ISA for native targets), complete applicable independent checks, final replay and maintained environment for the named scope |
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
| A — first cross-build | Target lookup and refusals, preserved Windows path, closed x64 Linux emitter, adapter, product, replay, differential driver and Linux runner interface | Standalone two-module ELF and single-module controls; exercise C01–C18 as applicable and report all five layers, including pending checks |
| B — second ISA | AArch64 lowering, Linux adapter, CPU/ABI controls and runner plan | Reuse A's driver and common cases; compare both targets to the reference, exercise range and feature limits and rerun affected x64 cases |
| C — usable programs | Versioned Linux services, library subset, real CLI, discovery and host qualification work | Add Windows/Linux workload and service negatives with each service; test each host claim independently |
| D — platform breadth | Windows ARM64, Apple Silicon, general Wasm, then remaining backlog | Each port includes test inventory, refusal cases, differential checks, runner interface, independent handoff and evidence row in the same batch |

**Start A with the smallest vertical path.** Inspect the current shell
dispatch, descriptor and replay readers, `win_common`, `native_pe` and
all call sites. Trace how the existing two-module case reaches its first
site. Record the precise portable operation set, hard-coded Windows
addresses and helper dependencies. Write the new profile contract,
target selection, ELF adapter and regressions together. Avoid a registry
of future backends, global file moves or wholesale IR redesign. If Linux
execution or independent checking is blocked, finish the local producer
and handoff; report that gate as pending, not passed.

**Integration checklist for A.** Recheck these boundaries at the actual
base; names describe the design baseline, not a license to edit every file.

- **Producer:** follow `paths.trame`, `profiles_module.trame`,
  `descriptor.trame`, `shell.trame` and `package.trame` through build,
  check and replay. Explicitly admit the ordered `trame.sources/1` input
  for the new profiles as well as a single source. Bind original
  descriptor bytes, ordered module names, contents, lengths, pins, entry
  and imports. Specify exact new product members and limits before coding
  their readers. Reject extra options, repeated paths, stale pins, reordered
  lengths and attempts to relabel an existing product.
- **Campaign owner:** [program.trame](../tools/program.trame) constructs
  descriptors and runs source-bound, check-bound and replay checks.
  Its native path assumes `program.exe` and Windows execution. Do not
  simply add Linux to `x_products`, loosen the eleven-member comparison,
  or broaden [installed module selection](../tools/installation.trame).
  Add a dedicated development group and receipt with exact target-specific
  membership. Bind its inputs in [selection](../bootstrap/verify/inputs.trame)
  and validate receipts in [Programs](../bootstrap/verify/programs.trame),
  [scheduling](../bootstrap/verify/schedule.trame) and
  [recheck](../bootstrap/verify/program-reuse.trame). Keep candidate payloads
  out of Windows group exports and protected service scopes. Separate
  private candidate generation from explicit runner selection. Preserve
  every Windows check. Where the new checker is unavailable, exercise
  producer-only checks separately; never stub out the campaign verifier
  or report the gated run as passed.
- **Independent owner only:** separately admit the target in source-bound
  [options](../bootstrap/recovery/trame/source_bound_values.trame),
  bind ordered originals (currently Windows-specific in
  [source_binding.trame](../bootstrap/recovery/trame/source_binding.trame)),
  reconstruct [package](../bootstrap/recovery/trame/package.trame)
  membership and both original and replay bindings, then independently
  decode ELF, instructions, helpers and logical steps. A PE template check
  is not an ELF checker. A reviewer of this proposal or a shared-workspace
  helper is not the independent authority.
- **Lead:** preserve [campaign dependencies](../bootstrap/verify/README.md):
  Prepare before Controls and Recovery, checked generations before
  Programs, and all required predecessors before Install. Retain transition
  checks when sources change. No new installation/export capability is
  part of A. If source pins change, review every affected embedding,
  application, proof binding and checker dependency with its owner.

**Ready to advance.** Require implemented positive and negative cases,
reviewed profile limits, reproducible producer checks, a complete row
inventory and explicit dispositions for failures and blockers. A blocker
may leave a prototype experimental; proceed only with independent work
that does not assume the blocked result. Do not mark the batch qualified
or the work order accepted to clear a dependency. Keep the known-good
route intact. Reapply these rules per architecture, not once per ISA family.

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

## 9. Fast batch workflow

Optimize **time to an independently checked change**, not the number of
workers or the time to the first successful build. Use the existing
Trame campaign. The cross-target group is work to implement in A, not an
existing command. Do not start a parallel build system or a second ledger.

### Start or resume once

1. Compare the recorded base, current Git state, owner, journal, reservations
   and running jobs. Rejoin owned work before scheduling anything again.
   Never write into a live session. An isolated checkout protects files,
   not ownership or the machine's memory budget. Confirm any overlapping
   handoff before touching shared files. Reuse unchanged reading and
   decisions; on resume inspect changed inputs, failures and the next step.
2. Locate the externally bound startup and driver together, authorized
   `session` and `project` tools, original vocabulary, Git history, DLLs and
   validator per [reconstruction](../bootstrap/verify/README.md). Use exact
   executable paths, not shell aliases. A new worktree does not inherit
   ignored tools. Pass the approved vocabulary path explicitly. Never run
   an arbitrary binary found by search or derive trust from a local digest.
3. Check independent ownership and runner availability **once per changed
   environment**. Defer guest boot until an admitted case needs it. A needs
   no emulator to design or emit; Linux execution needs an authorized Linux
   evaluator. B can add explicit QEMU user mode inside Linux before a
   full guest is available. Do not block either emitter on later platforms.
   Report a missing prerequisite once with its impact and resumption trigger.

### Design, implement and challenge one change

Keep a short change map in the task's existing evidence: changed contract
field → source and consumers → emitted product → checks invalidated. For
new profiles review the operation matrix, product membership, original
bindings, independent interface and runner observations together **before**
editing shared dispatch. For extensions, review just the changed contract
and affected callers. Resolve routine decisions in place, not in new plans.

Implement the narrow end-to-end change and its tests together. Reuse the
common cases, driver and receipt comparison from A. Add target-specific
cases only where behavior, an ABI or a failure mode differs. Do not copy
backends to make a one-off demo. Keep required legacy cases intact.

Use two short adversarial passes, not repeated whole-tree reviews:

- **Interface pass:** try to break the proposed change with a wrong profile,
  stale source, unsupported opcode, hidden Windows dependency or missing
  capability. Settle the boundary before it has many callers.
- **Pre-freeze pass:** trace one positive subject and one deliberate refusal
  through the actual diff, including embedded inputs, replays and receipt
  collection. Look for an untested consumer, silent skip or false PASS.
  Batch corrections. Revisit only changed assumptions and unresolved issues.

The lead can do both passes. If authorized, use at most one read-only
helper at a time for a specific risk, with a focused diff and relevant
contracts. No helper on the critical path for routine decisions. This is
development review, never a substitute for independent checking.

### Freeze once and schedule by dependency

Review producer lists and refresh affected bindings together, then freeze
the whole [selected input set](../bootstrap/verify/inputs.trame), including
recursive selections. New files under selected directories can invalidate
a run. Do not edit frozen files, refresh pins, switch revisions or clean
outputs while jobs are active. Review diagnostics and unaffected contracts
read-only while checks run. Record failures as they arrive; join every job.

| Stage | Fast path without dropping obligations |
|---|---|
| Reconstruction | Use one fresh campaign for the integrated inputs, not one per opcode, case, runner or ISA. Choose `All` **or** the documented stages, not both for the same evidence. Use staged execution for diagnosis and distinct capacity caps. |
| Prepare → Recovery / Controls | Prepare once. Respect the [driver's](../tools/verify.trame) bounded overlap, serial compiler generations and single-writer rules. Do not launch competing top-level campaigns to force concurrency. |
| Programs | After checked generations, stage originals once. In the new private group put C18, C03 and the C04/C05 status collision early to expose dispatch, binding and semantic breaks. Run every other required case, including C09 and C13–C17. Independent failures must not hide one another. |
| Per subject | Keep build, original binding, independent checks and replay together. Build once per distinct frozen subject **per required route**, then share the sealed read-only payload across eligible runner rows. Never merge independent generations, repeats, source controls or replay obligations. |
| Runner work | Group by identical pinned environment. Amortize emulator/VM startup only with proven reset between cases. Each case gets fresh state, private paths, limits, exact identity and a separate receipt. Otherwise use a fresh evaluator. Keep external candidate execution outside the checker. |
| Final | Validate the entire expected inventory and receipts. Install only after all prerequisites pass. Preserve final replay, transition checks and separately authorized device gates. Isolate performance runs from checks and builds. |

Use [existing capacity limits](../bootstrap/verify/schedule.trame), not
CPU count alone. Read current physical and commit headroom and the driver's
actual width. `All` caps at four jobs. Standalone `Programs` permits eight
but also limits by half the logical CPUs and 768 MiB per worker after a
1.5 GiB reserve. Two Programs workers need at least 3 GiB available;
two reconstruction workers need 7 GiB physical, two tool builds about
7.9 GiB. These are scheduling thresholds, not guarantees. Account for
VMs and other sessions in the same budget. Under pressure serialize heavy
jobs or defer them if even one cannot safely fit. Preserve mandatory
single-thread runs. No nested independent pools multiplying the cap.

### Optional dedicated verification host

Use this route only with explicit owner authorization for the named host.
The host-specific launch instruction sets permissions; this repository
does not. Keep connection details, local paths and inventory private.

1. **Place work by total time.** Keep one source writer and coordinator.
   Prefer moving the whole expensive Windows campaign to a faster,
   admitted Windows x64 host over splitting its path-bound stages.
   Keep interactive design, diff review and triage local while the host
   verifies the frozen revision. If only a Linux runner is needed, send
   just the authorized sealed inputs to that separate evaluator instead.
   Do not start a matching local campaign just to keep the CPU busy.
2. **Prepare once, only as needed.** Check live capacity, competing work,
   controller ownership, disk headroom, exact tools, dependencies and
   permissions before staging. Provision only missing prerequisites for
   the next useful gate. A full campaign needs full Git history, the
   bound Windows startup/driver pair, vocabulary, signature library,
   history tools, SQLite and a compatible SPIR-V validator. Check resolved
   versions and identities **on the host**. WSL2 or an equivalent Linux
   guest can cover A's Linux loader; add QEMU user mode for B. Neither
   an Android emulator nor the host GPU substitutes for that environment.
   Do not boot a guest during heavy reconstruction unless actually needed.
3. **Stage by identity.** Maintain a private full-history checkout and
   transfer only missing Git objects and explicitly approved inputs.
   Include every relevant uncommitted input in an exact, reviewed snapshot
   or wait for its owner. No dirty-tree mirroring, private trial material,
   credentials or unrelated artifacts. Verify revision, selected file
   membership, executable and dependency bindings after transfer. Use
   separate fresh session, output and temp roots; rechecks stay on their
   originating host and checkout. Never put a producer and independent
   authority into the same writable environment.
4. **Schedule and recover.** Follow the named host's resource controller,
   lease, bounded execution, checkpoint and recovery procedure. Use finite
   jobs, stable IDs, durable status and one budget for all workers, guests
   and concurrent users. Start from measured capacity. Compare useful
   concurrency settings on representative work only when safe; retain
   the fastest reliable width, not the highest permitted value. On loss
   of contact reconcile process identity and outputs before any retry.
   Before a permitted restart, drain owned work, protect unrelated work,
   persist checkpoints and verify the recovery path. Afterward verify
   readiness, tools, inputs and leases again. Never reboot in a loop.
5. **Account for the round trip.** Bind returned evidence to the exact
   subject, host and case IDs; verify the transfer and locally reconcile
   missing, duplicate and failed rows before success or cleanup. Measure
   from freeze to verified result, including queuing, staging, execution,
   replay, retrieval and retries. Use existing comparable timings first.
   Count setup and maintenance against expected savings across upcoming
   batches. A bounded pilot may resolve uncertainty. If a route only adds
   cost, stop using it; if it is the only way to close a gate, compare it
   with the actual alternative, not a local run that skips that gate.

### Retry the cause, not the whole queue

| Finding | Next action |
|---|---|
| Emitter, compiler list, shared runtime or bootstrap changed | Recompute affected bindings and rebuild the changed chain, generated products and consumers in a fresh session. Never carry old generation verdicts forward. |
| Test, adapter or campaign changed | Check actual selections and embeddings. Rerun affected configurations and dependents. A test file in the frozen selection is a changed input, not a free retry. |
| Runner unavailable or interrupted | Keep the row pending. When available, revalidate eligibility, original subject and environment before a fresh isolated attempt. Do not rebuild an unchanged candidate just because a guest was unavailable, unless a required fresh check or missing evidence demands it. |
| Mismatch or unexpected acceptance | Preserve the first divergence, original input and failed receipt. Separate producer, binding, checker, runner and comparison faults. Diagnose with evidence; batch independent fixes before refreezing. No retry-until-green. |
| Unchanged retained evidence | Use [Recheck](../DEVELOPMENT.md#rechecking-an-unchanged-recovery) with exactly one externally retained recovery or Programs pin, matching scope, checkout, tools, session and intact outputs. Not an execution or a substitute for a required fresh campaign. |

Before cleanup retain required evidence and note which reuse expires when
paths or build outputs disappear. Do not retain regenerable outputs just
to enable a cache hit. If identity or completeness is uncertain, recheck
from the earliest affected dependency. Never manufacture a pass marker.

At each batch boundary derive wall time, queue delay, longest dependent
chain, actual concurrency, first actionable failure and repeated work
where supported by existing stage/job records. Mark unavailable quantities
explicitly; without a ready timestamp do not infer queue delay from launch
time. Never sum overlapping durations as wall time. Compare like-for-like
frozen workloads. Optimize the largest measured
avoidable delay next; require profiler/debugger evidence for uncertain
runtime changes. Record the result or regression, not a predicted speedup.
Checkpoint only the current base, owner, remaining gates, evidence links
and next concrete action under the existing retention rules.

## Persistent session prompt

```text
Resume in the Trame repository root. Implement progress/CROSS-COMPILATION.md
proposal 3.1, starting with the first unfinished authorized batch. This is
an implementation request, not another design review.
First read AGENTS.md, AGENTS.override.md, START_HERE.md and DEVELOPMENT.md.
Read the proposal in full on entry. Use current Trame coordination tools and the
journal. Check local and upstream revisions, active writers, reservations,
dependencies, trusted tools and available runners. Isolate work and resolve
ownership before editing. Preserve unrelated work, frozen design, old
profiles, Windows behavior, WinBuildV1, replay and review authority.

Use section 9 for every batch. Resume from verified evidence rather than
replanning. Map changed inputs to consumers once. Challenge the interface
early and the integrated diff before freeze. Separate development review
from formal independence. Implement all related changes and tests together.
Use one admitted compiler chain per frozen input set, the existing bounded
scheduler and explicit runner adapters. Prioritize likely integration
failures, then complete every required check. Do not duplicate cold builds
per target, start competing campaigns or infer capacity from cores alone.
Reuse evidence only where explicitly permitted. Measure critical-path time
and repeated work; optimize observed delays, never by dropping guarantees.

Apply the owner's explicit host permissions from the launch message.
When a dedicated host is authorized, use section 9's host procedure.
Check live capacity and required tools first. Prefer one fast host for
the whole admitted Windows campaign and a separate isolated Linux runner.
Overlap authorized host preparation with independent implementation,
never tests on unfinished inputs. Optimize total time to verified evidence,
including setup and transfers. No cross-host reuse of path-bound receipts.

For A, trace the ordered halve + choose case from command and descriptor
through native lowering, packaging, check and replay. Implement a Trame-only
Windows x64 to linux-x64-c/1 standalone ELF64 returning 42, not a wrapped
region. Use the section 5 operation matrix and section 8 integration
checklist. Build the differential campaign, private development group and
explicit Linux runner interface in A. For B reuse them for
linux-arm64-c/1. Continue C and D as dependencies and authority permit.

For EVERY target and feature implement tests alongside the backend, never
as a later phase. Freeze a per-profile inventory covering C01–C18 as
applicable, new operations and ABI boundaries, negative cases and harness
failures. Follow section 7: final-byte checks, independent instruction
semantics, external execution, full platform tests and native qualification.
Compare each target to portable semantics, not x64 or majority vote.
Keep logical results separate from observable process status. Test the
successful 5 versus fault 5 collision and the choose coverage refusal.
Do not use another binary, test or architecture to fill an evidence gap.

Keep the checker and its verdicts under independent ownership. Supply only
the authorized contract, public vectors and sealed subjects. Use available
approved runners only; no provisioning, uploads, remote runs or new CI
without permission. No automated visual checks. Missing tools, owner,
proof or hardware mean PENDING, not PASS or N/A. Continue unblocked work.

Finish independent edits and regressions before testing. Freeze complete
inputs. Use the current repo campaign, isolated checks and logs, join all
jobs, diagnose failures, batch fixes and replay exact final artifacts.
Report each profile's build, replay, L1–L5 and independent status with
evidence, blockers and next action. Never claim native performance from
emulation or release from tests. Follow repo rules for checkpoints,
cleanup, focused commits, normal push and upstream verification. Continue
authorized work without waiting for routine engineering decisions.
```
