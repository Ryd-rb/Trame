# Cross-product development checks

[Plan](cross.trc) · [producer contract](../../progress/provisional/self-host/compiler-01/work/LINUX.md) · [qualification gates](../../progress/CROSS-COMPILATION.md#7-evidence-failure-behavior-and-qualification)

This group is private development evidence. No independent Linux verifier,
full instruction model, release, installer, service export or qualified host
claim is selected. Normal build and replay do **not** execute an ELF.
Both `linux-x64-c/1` (40) and `linux-arm64-c/1` (41) are experimental. Do not select the
finite `x86-64/1` region to make a process.

## Inputs and coverage

Use [the normal campaign](README.md) with an externally pinned startup
and a rebuilt and checked driver. Programs selects the entire nonempty
frozen set. The `cross` group runs after the checked generations, uses C2
for builds, checks and fresh replays, and repeats choose and seed-0
using C0. There are no group exports. Group collection and the Programs
pin independently reread the expected receipt, originals, portable results,
member lists and all deterministic bytes. Recheck also binds the negative
cases, logs, staged tree and complete dependencies. A changed input requires
a new campaign. Never copy a path-bound success marker between hosts.

* C01/C12 still run through the Windows, grants, collections, regions,
  finite, systems, web, recovery, history, client and installation routes.
  Keep [transition replay](README.md) separate when inputs change.
* C03–C06/C08: ordered parts, original lengths, names, imports, contracts,
  entry, constants, swaps, both arms, nested calls, widths, first failing
  TCODE word, exact tick/one beyond, last frame/one beyond, integer and
  shift boundaries. Each row is a separately bound closed program; the
  recovery interpreter runs the original sources, not producer words.
  The trial reference checks the full typed result and tick count or
  the first fault and its tick. It is not a trace of the target or L2.
  All profiles share that reference. Limits in the plan are page bytes,
  fuel, frames, register cells, tuple cells, file bytes, seconds, MiB
  and output bytes. Raw interpreter grants exercise exact and short
  payload and indexing capacities, complete initialization, range and
  alignment boundaries. For register pressure each recursive call
  adds 258 live cells after a 256-value transfer. At depth 254 the last
  jump needs four more cells (65,536 exactly) or five (fault 3 before
  commit). Check one operand too many on the raw tuple path. AArch64
  includes signed branch endpoints in both directions, unaligned jumps,
  and a continuation into an instruction. The machine limits are not CLI switches.
* C02/C07/C18: unsupported, ambiguous, aliased and substituted inputs,
  service and opcode refusals, unused code, names and numeric tags.
  Check the intended diagnostic and absence of publication.
* C09/C10/C16: constrain the producer header, map and all twelve members,
  reseal deliberate substitutions and require the expected refusal.
  Keep malformed copies in `cross/changed`, never runnable. Public seeded
  u32 pairs use two successive steps of (1664525 x + 1013904223) mod
  2^32, starting at 419. Keep the original program and input on failure.
  Recheck exact identities after any transfer; repeat compilation never
  replaces a prior subject. Independent decoding of **both** original
  and replay and the malformed cases remains an independent obligation.
* C11/C13–C17: exercise the comparison path with in-memory controls only.
  Reject omission, duplication, stale context, different platform or
  payload, incomplete streams, wrong result, fuel, branch or first fault,
  unmodeled instructions and cross-subject coverage. Constant-true
  choose has no false-arm witness. Refuse completion even when the OS
  reports 42. A separate straight-line source does not cover its guards.

## Explicit external adapter

Use only an authorized, isolated evaluator. The producer's read-only
handoff is `recovery/cross/subjects.trc` under the session. Select exactly
one frozen target and one permitted layer. Each subject lists the label
under `recovery/cross/products/`. Transfer only these positive and
modeled-fault products in plan order. Verify the pinned receipt, all
twelve names, original binding, file sizes and digests before staging.
Use the exact `program` with mode 0555 and no arguments, stdin or
writable resources. Verify bytes on both sides of execution. Never use
the changed directory, separate builds or damaged payloads. Retain the
invocation, environment, tool identities, clocks, raw results and failed
attempts outside the campaign. Preserve the originals for replay after
transport. A missing or unsuitable evaluator leaves its rows PENDING.

The external tool or VM is not a compiler dependency. The Trame
[observation adapter](cross-observations.trame) reads two canonical
compact records (4 MiB each at most). Pins and the unique per-run
ticket are caller-held lowercase SHA-256 values, not approvals. After
Programs, compare with the same bound driver and private session:

```text
campaign Cross --session NAME --programs-pin PIN --target linux-x64-c/1 --layer L3 --ticket TICKET --runner PLATFORM --runner-pin PLATFORM-SHA --observations OBS --observations-pin OBS-SHA
```

* `trame.cross-runner/1`: format, ticket, layer, target, features
  (`closed-scalar/1`), engine, isa, cpu, abi (`linux-le64`), machine,
  page, kernel, isolation, environment, adapter, runtime, seconds,
  memoryMiB and outputBytes. Engine and ISA are exactly those of the
  plan. Constrain the CPU contract to `x86-64-v1` or `armv8-a`; record the actual
  CPU, enabled features, kernel/OS, loader, virtualization, exact
  invocations, grants and timebase in the retained environment file.
  Environment, adapter and runtime are external pins to those records
  or tools. L3 uses user-emulation, L4 full-system, linux-vm or
  linux-hardware, L5 native on linux-hardware only. A VM may satisfy
  a named loader control, never physical qualification. Select a pinned
  baseline QEMU user CPU (qemu64 or cortex-a53); for the platform
  layer use a matching x64 Linux VM or AArch64 full-system guest
  with 4096-byte pages. Check EM_AARCH64, LE and A64 baseline support.
  A shared translation engine is not an independent implementation.
* `trame.cross-observations/1`: format, ticket, target, layer, identity
  (campaign), subjects (receipt SHA-256), runner (platform SHA-256)
  and rows. Each row repeats name, target, input, manifest, program and
  reference from its exact subject; before/after pin the actual program.
  Report kind (`exit`, `signal`, `launch`, `timeout`, `interrupted`,
  `truncated` or `incompatible`), numeric status, stdout and stderr
  byte counts and monotone startNs/endNs. Preserve error details even
  if no complete record is possible. Only a normal exit within bounds
  with no output is comparable. Fault 5 and successful 5, or 0 and
  256, cannot be distinguished at this layer.

When collecting both L3 and L4 on **every** planned profile, avoid
simultaneously rereading the same frozen campaign. In a quiescent
checkout use:

```text
campaign CrossSet --session NAME --programs-pin PIN --set DATA --set-pin SHA
```

DATA is one canonical compact record (at most 4 MiB) with
`format trame.cross-set/1` and `requests`. Each array row is
`[TARGET LAYER TICKET RUNNER-SHA OBS-SHA RUNNER OBS]`; embed the two
records as values. Each digest still covers the **entire** canonical
individual record including its `!1 ` prefix. Pin those and the outer
record externally. Include L3 then L4 in plan order for each profile;
tickets must be distinct. No paths, runner launch, optional rows or
fallback are accepted inside the record. One exact Programs recheck
applies to the whole read-only operation. Reconcile all responses against
that inventory before printing any results. For an individual target,
a missing runner, a single retry, or L5, keep using separate Cross commands
and account for all outstanding obligations.

A successful Cross comparison first prints a compact `trame.cross-result/1`
line. It binds the Programs, subjects, runner and observations pins, ticket,
selected target, single layer and exact number of rows. The build, replay and
portable fields refer only to producer checks on these rows. Other layers
are PENDING in this invocation, even if observed separately. No partial
or negative run prints a success record.

This read-only comparison writes no marker. No external status counts as
a logical witness. Retain separate build, replay, L1, L2, L3, L4, L5,
coverage, independent verdict and release dispositions per revision.
Only the independent owner may admit sources, reconstruct all generated
paths and helpers, model uninitialized state, and issue a verdict. Do
not send that owner producer internals or expected decisions.

## Bounded stdin workloads

The [stream plan](streams.trc) extends the same private group; it does
not change the closed subject set. See the [complete service contract and example](../../progress/provisional/self-host/compiler-01/work/STREAM.md).
Use the same fresh session and campaign dependencies. All versions
remain experimental. No new installer, execution mode in the compiler,
service export or protected target.

* Each profile (50 Linux x64, 51 Linux ARM64, 52 Windows x64) has
  three builds, fresh replays and C0 repeats: a two-module indexer,
  a boundary program and a transfer loop. Build once per subject; run
  20 exact workloads per profile. Keep the 12 members under
  `cross/fold/products/LABEL`. Only these admitted files can be
  runner inputs, never the deliberately damaged copies in `cross/changed`.
* C07 distinguishes a dropped callee (source code 46 at the original
  update site, before contract checks) from an unused unresolved import
  (59) and a present procedure with the wrong contract (60). All three
  must identify the original module and publish nothing.
* The separate `cross/streams.trc` receipt binds every product,
  reference, case and workload. Use its own externally supplied SHA.
  The reference reconstructs independent portable trials on original
  modules. Within **one** workload, identical pure (state, symbol, mode)
  calls with fresh identical bounds need only one trial; reconstruct
  and check every ordered transition. The trace pin covers consecutive
  40-byte rows of five little-endian u64 values (state, symbol, next
  state, ticks, fault). On fault keep the prior state and first word.
  A command or grant refusal can require zero callbacks, not a forged
  trial. Model prefix consumption, partial writes and impossible
  completions separately from the external effects. Do not infer the
  actual kernel's segmentation, short write or any internal event
  from the final bytes.
* At L3 use the same pinned QEMU Linux models. L4 requires a matching
  Linux VM/kernel or full-system guest as above, or the real Windows
  x64 loader, ABI and explicit standard handles. For this PE no L3
  emulator is selected. Require isolation, verified read-only payloads,
  no ambient network or credentials, bounded grants and a fresh private
  directory. Give exactly the argument tokens (excluding executable),
  raw stdin bytes and grant in the reference named by the subject.
  `full` supplies both streams, `unreadable` denies reading stdin and
  `unwritable` denies writing stdout. No other I/O. Verify identities
  before and after transfer and launch. Do not reinterpret a failed
  launch or an output-limit kill as an expected refusal.
* Individual `Cross` uses the same arguments but a stream target
  selects only that receipt. The two outer records use
  `trame.fold-runner/1` and `trame.fold-observations/1`. Retain the
  closed runner fields with features `byte-fold/1`, outputBytes 11,
  machine/engine from the stream plan, and for PE use
  `windows-le64`, `x86-64-v1`, `windows-os` or `windows-hardware`.
  Only the hardware isolation label may support physical qualification.
  Each result row adds `argv` (array of strings), `stdin` (SHA-256 of
  raw input), `grant` and `output` (lowercase hexadecimal raw stdout,
  empty string if none). The numeric stdout and stderr byte counts
  remain mandatory. Never use CRLF rewriting. A closed runner or
  receipt cannot be relabeled as one with stream capabilities.
* For a single recheck covering all available platform observations use
  the exact same `CrossSet` arguments with `trame.cross-set/2`:
  four closed rows in version 1 order, then 50 L3, 50 L4, 51 L3,
  51 L4 and 52 L4. Nine separate non-reusable tickets, platform and
  result pins plus both subjects pins. Reject omission, repetition,
  changed grants, arguments or output, false time/status, semantic
  substitutions, wrong loader and any mixed version. An incomplete
  set is not a partial success; use individual invocations and report
  missing rows explicitly. Version 1 remains closed-only.

## Bounded scans and directory grants

The [scan plan](scans.trc) and [protocol](../../progress/provisional/self-host/compiler-01/work/SCAN.md)
add three builds and 32 workloads per profile (60, 61, 62) to the same
private group. Keep `cross/pipe/products`, `cross/pipe/repeats`,
`cross/pipe/replays` and `cross/pipe/references` separate from fold outputs.
Retain the external pin of `cross/scans.trc`. Changed text library under
an old three-module descriptor, wrong intermediate contract, wrong role,
unused unsupported operation, missing declared or called target, and
swapped or substituted evidence must all fail before admission.

Use the same stream observer fields with `trame.scan-runner/1`,
`trame.scan-observations/1`, feature `byte-scan/1` and 45067 output
bytes maximum. Include prefixes on errors; do not strip LF or decode
the file data. The reference trace hashes consecutive 72-byte rows
of LE u64 fields: symbol, five next-state values, action, completed ticks,
fault. For the fault controls state remains zero and the action is
256 (none); neither is committed. Check every unique original call,
all six results and high halves, and reconstruct order with multiplicity.
The application language services do not grant directory access to
the runner. Only pass the sealed snapshot and declared arguments.

`CrossSet` version `trame.cross-set/3` requires all nine version 2
environments followed by 60 L3, 60 L4, 61 L3, 61 L4 and 62 L4. Keep
the three subjects pins distinct, never reuse tickets, and bind the
whole set before matching. Versions 1 and 2 do not consume scan rows.
Individual `Cross` can still reconcile a smaller explicit selection.
Missing environments remain pending. No new release or installation.

## Windows ARM64 closed products

[woa.trc](woa.trc) reuses the 48 [closed workloads](cross.trc),
their ordered source descriptors and portable observations. Retain the
external pin of `cross/woa.trc` (trame.woa-subjects/1). Positive
products only from `cross/woa/products` with that exact inventory;
verify all twelve [members](../../progress/provisional/self-host/compiler-01/work/WINDOWS-ARM.md),
including program.exe, fresh replay after transfer and the two
first-generation repeats. Resealed changes to the platform register,
stack, unwind, DIR64, import, instructions and other fields are **not**
runner inputs. Keep each missing layer pending.

Use the closed observer fields with `trame.woa-runner/1`,
`trame.woa-observations/1`, machine 43620, aarch64, armv8-a, ABI
windows-arm64. At L3 only, admit a confined **PE leaf simulator** with
engine unicorn-pe-leaf, kernel no-kernel and isolation pe32-leaf/1.
Verify the exact loader subset and every host simulator input. Enforce
section protections, relocate the preferred addresses, vary incoming
registers and flags and check preservation. Model only a nonreturning
ExitProcess import; never forward a system call or service to the host.
Require the same process status on all runs. The extra `simulation` array
in each L3 row contains, in order, for each plan base:

```text
[base return full-u32 high-half ticks 0]
[base fault kind 0 ticks first-fault-word]
```

Use exactly one alternative per base. Compare every field, including
the zero high half and the two status-5 cases. The allowance of 10 seconds
and 512 MiB covers the whole row. A model run is not Windows. L4 needs
matching Windows on Arm (`windows-aarch64`, windows-os or windows-hardware),
L5 a native physical run (`native`, windows-hardware); report real
kernel and exit behavior there, not simulator state.

Use individual `Cross` for one selected environment. For `CrossSet`,
`trame.cross-set/4` appends the single Windows ARM64 L3 request after
all 14 version-3 requests. Prior selections remain separate. A missing
platform is not a request to substitute another ISA, ELF, or x64 emulation.

## Apple Silicon closed products

[mac.trc](mac.trc) reuses the 48 [closed originals](cross.trc) and
their portable references. Pin `cross/mac.trc` (trame.mac-subjects/1).
Retain only authorized, sealed positive products for simulation and
execution, from `cross/mac/products`. Bind every [member](../../progress/provisional/self-host/compiler-01/work/MAC-ARM.md),
the two first-generation repeats, transport and fresh replay. Never
execute mutated controls. No SDK, key or platform security exception.

Use `trame.mac-runner/1`, `trame.mac-observations/1` and the same closed
observer fields. Machine 16777228, aarch64, armv8-a, ABI macos-arm64,
**16384** byte VM pages. For L3 admit a closed Mach-O main simulator
only: engine unicorn-mac-leaf, kernel no-kernel, isolation mach-leaf/1.
Verify the exact header, signature, zero fill, permissions and slide.
No host loader calls. Model dyld's call with a protected return gate;
require direct return with SP, FP, LR and all preserved state intact.
Use the same extra simulation tuples as Windows ARM64 L3, in this plan's
base order. Cover all three invocations in the same 10 second / 512 MiB
budget. Do not infer macOS execution from a simulated main. Real L4
requires matching macOS (macos-arm64, macos-os or macos-hardware),
L5 a native physical run (native, macos-hardware).

Use individual `Cross` or `trame.cross-set/5` for `CrossSet`. Version 5
appends one Apple Silicon L3 request after all 15 version-4 requests.
Other versions keep their previous order. Missing platform, independent
and coverage results remain pending.

## Closed Wasm32 core modules

[wasm.trc](wasm.trc) reuses the 48 [closed originals](cross.trc) and
portable references. Pin `cross/wasm.trc` (trame.wasm-subjects/1).
Use the sealed positive products under `cross/wasm/products` only. Bind
all [members](../../progress/provisional/self-host/compiler-01/work/WASM-CORE.md),
the repeat builds, transfer and fresh replay. Never launch damaged
modules. Use individual `Cross`, or `trame.cross-set/6` for `CrossSet`:
the 16 requests of version 5, then wasm32-c/1 L3 and L4 in that order.
Earlier sets remain separate; no implicit comparison or execution.

Use `trame.wasm-runner/1` and `trame.wasm-observations/1`. Machine
(binary version) 1, isa wasm32, cpu wasm32-core-v1, ABI empty-imports,
kernel no-kernel, logical page 65536. Bind the real host, guest, enabled
features, tool and library pins separately. The whole row has 10 seconds
and 512 MiB. Keep engine diagnostics outside the module. Use closed row
fields plus `exports`, kind `invoke` for a completed run, status the
**full** unsigned run result, module stdout and stderr both 0. Treat
trap and import errors as non-program outcomes like a launch failure.
No L5 native Wasm profile.

* L3: wabt-mvp, isolation core-mvp/1. Validate with proposals disabled,
  run all four exports in order on one fresh instance. Record
  `exports [run fault word ticks]` using actual returned u32 values.
* L4: v8-core, isolation core-instance/1. Admit only the same baseline
  module, check the exact export interface and empty import list.
  Observe the three getters before execution. Call run and all getters
  twice on the same instance and require
  `exports [[0 0 0] [run fault word ticks] [run fault word ticks]]`.
  This checks the empty-import embedding, not WASI or a browser.

Record engine versions separately. Neither layer is an independent
instruction proof, native code audit or application approval.

## Native Linux x64 host probe

[Host ABI](../../progress/provisional/self-host/compiler-01/work/LINUX-HOST.md)
(110) is separate from the closed-application receipts. Check target
discovery, named originals, exact ELF headers and zero padding, return
sites, the shared Windows x64 body and map, fresh check, replay and C0
repeat. Reject foreign, missing, duplicate and malformed roles, closed
selection and stale binding. Collection recomputes `cross/host.trc`.
A matching probe is not a native self-build or an independent verdict.

## Closed WASI command components

[wasip2.trc](wasip2.trc) selects the same 48 closed references. Pin
`cross/wasip2.trc` (trame.wasi-subjects/1). Keep command products under
`cross/wasip2/products` separate from core products. Verify all
[members](../../progress/provisional/self-host/compiler-01/work/WASI.md),
repeats and replay after transfer. Run only sealed positives and modeled
faults. Use individual `Cross`, or `trame.cross-set/7` with the 18
version-6 requests followed by wasm32-p2-c/1 L3 and L4 respectively.

Use `trame.wasi-runner/1` and `trame.wasi-observations/1`. Machine 13,
isa wasm32, cpu wasm32-core-v1, ABI wasi-cli-0.2.0, kernel no-kernel,
page 65536. The extra runner field `grants` must be `none`. Reject any
component imports. Use the same time and memory limits as the core
profile. Stdout and stderr are both empty. Bind the exact runtime,
adapter, empty grants, validation and environment. Keep traps, diagnostic
output, signals, incompatible interfaces and host failures distinct
from a completed command.

* L3: wasmtime-component, component/1. Kind invoke. With an empty linker,
  instantiate a fresh component and call the versioned command export.
  Use the closed row plus `exports`, recording [[0 0 0] [discriminant
  value fault word ticks] [discriminant value fault word ticks]] per
  [contract](../../progress/provisional/self-host/compiler-01/work/WASI.md#exports).
  Status is the first discriminant.
* L4: wasmtime-command, command-host/1. Kind exit. Use the closed row,
  no exports, actual CLI exit 0 or 1. Require confirmation of the
  command dispatch and clean engine termination. Never substitute the
  discriminant observed in L3 for a measured exit.

For the version 51.0.0 development adapters, bind the engine and its
dependencies separately from the producer. The
[component binding](https://github.com/bytecodealliance/wasmtime-py/blob/8202959f035a131d208b81ef1809e7c6347eee3c/wasmtime/component/_types.py#L659-L711)
distinguishes the two unit cases with a tag. Follow the
[command host](https://github.com/bytecodealliance/wasmtime/blob/32656dc4873fcec5c8662aa937bd01acda3b2e85/src/commands/run.rs#L817-L829)
through its result handling, not a generic core function invocation.
Keep cache and parallel compilation off, no inherited environment or
directories for the component, and record the engine diagnostics.

These check two interfaces, not two independent engines. Neither
confers independent checking, native qualification or release.

## Dynamic musl startup

[musl.trc](musl.trc) binds both [closed Linux musl products](../../progress/provisional/self-host/compiler-01/work/MUSL.md)
and their distinct runtime pins. Keep the 96 subjects in
`cross/musl/products` and the receipt `cross/musl.trc` (trame.musl-subjects/1).
Use the same 48 closed inputs per target, independent of the static
receipts. Pin, transfer, verify the original binding and replay all twelve
members again. No malformed or substituted image goes to an evaluator.

Select an individual Cross request or `trame.cross-set/8`: all 20 version-7
requests followed by Intel L3/L4 and Arm L3/L4 in that order. Use the
closed Linux row shape and engine, ISA, kernel, page, isolation, limit
and process outcome rules. Use trame.musl-runner/1, trame.musl-observations/1
and abi musl-1.2.4. The extra runner fields are `loader` (interpreter
basename), `libc` (digest of that same file), `sysroot` (SHA-256 of the
absolute interpreter path, one ASCII space and the lowercase file digest,
no newline) and `process` (empty-env). Check the exact PT_INTERP and compare bytes 736–767 of the payload with
the pinned interpreter digest before admitting it. There is one runtime file in this
target dependency closure. Keep engine, host dependencies, payload, OS and
supervisor identities separately bound. No user-mode runs can stand in for
the matching kernel, interpreter and startup callback under that kernel.
