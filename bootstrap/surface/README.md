# Trame surface applications

For an all-device application, see [integer compute and device graphs](../gpu/COMPUTE.md). The `!d2` build uses `stage_product.exe --device` and keeps authoritative word arrays on the Vulkan device.

`!a2` is an experimental device program for a standalone Trame application. [The clock sample](sample/main.trame) exercises the CPU compiler, GPU compiler and device bindings. The application supplies the ordered loop, inputs, state transitions, drawing commands and every shader. There is no game API, native source import or run-time script evaluation.

## Reconstruct the sample

If your project's `README.trame` names `trame-export.exe`, see
[existing Windows projects](../verify/README.md#existing-windows-projects).
The command below is a campaign control, not an installed application command.

Use the [private Windows x64 reconstruction tools](../verify/RECONSTRUCTION.md), a Vulkan SDK
with `spirv-val` on PATH and an unused output path outside the source
directory. From the checkout, with the verified exporter on PATH and the
external installation digest substituted for PIN:

```text
stage_product.exe --application bootstrap/surface/sample --output-file ../Clock.exe --evidence ../Clock-checks --installation-pin PIN
```

The Trame compiler uses baseline x64 instructions. The standalone player
requires Windows, Vulkan 1.3 with dynamic rendering, and installed Segoe UI
regular and semibold fonts. No checkout or SDK is needed at run time. A
private development build is outside the release pipeline. It grants no
publication authority. For the historical Rust and Node commands, use
[the original checkout and guide](https://github.com/Ryd-rb/Trame/blob/44e8e825cbd0649bea3ab41d3df9ed9de9700bcc/bootstrap/surface/README.md).

## Project builds

A sibling [README.trame](sample/README.trame) can supply a `!b2` build program. The linker requires the application name, `windows-x64-vulkan13` target, `main` entry and exact set of linked module names without extensions. The `requires`, `build` and `play` fields accept 1–64 nonempty lines each. The `notes` field accepts 1–128. Each line is limited to 1,024 UTF-8 bytes. The compiler treats the guide as data and never executes its text.

Each row of `verify` contains seed, case, steps and sum, in that order. Seed and case are signed 32-bit words. Write a negative integer as `neg magnitude`. Use 1–16 distinct workloads, 1–4,096 steps each and at most 8,192 steps combined. The sum of the signed benchmark results must equal the declared total. A new source directory without a build program still gets the fixed source, predicate, shader and executable checks.

The exporter runs the checked executable's `--trials` mode. The independent
checker reads the original sources and verifies the observations, including
the signed workload total, the declared state on every 120th and final
step, and five continuation frames. This is not a claim about unobserved
paths. See the [player observations](../../progress/provisional/self-host/compiler-01/work/TARGET.md#player-observations).

## Optional CPU tuning

Add `--tune 812,0,60,-124,1,245` to the export above. Each triple gives a
seed, case and step count, with the same workload limits. Use a fresh
destination and evidence directory. The exporter checks the instrumented
workloads and branch counts before rebuilding. It checks the resulting
totals and ordinary observations on the tuned executable. Counters
measure execution frequency; they do not establish lower latency. Use
held-out seeds and paired measurements on the target device.

## Source and device contract

* Use the [source revision 2 record and layout grammar](../source/README.md) with the fields in [the sample](sample/main.trame). `kernels` names up to 64 ordered [structured Trame](../kernel/) modules. The linked table holds at most 1024 functions and the combined source and expanded program each have a 4 MiB limit. Declarations may use earlier functions. Module names, constants, label IDs and signatures are checked at link time. `graphics` names one [Trame GPU](../gpu/) module. Every resource name and declared word count must match the corresponding binding.
* `memory` allocates zeroed, nonoverlapping arrays. Up to 32 arrays share a limit of 33,554,432 words (128 MiB), including the event and metric loans. A single word array can use the entire remaining budget. `words name count` is writable. The single `events name` and optional `metrics name` are read-only loans. Label declarations have a unique ID, text, nominal size and `regular` or `bold` weight. A label ID indexes four metric words. The atlas and text layout metrics come from the device. Draw positions and text selection belong to the application.
* `images` declares `screen name` for a surface-sized intermediate, `texture name width height levels` for a fixed-size intermediate and `atlas name` for label sampling. `display` is implicit. Sampling before production, sampling an active attachment and drawing to an atlas fail linking. The linker follows calls in both vertex and fragment stages.
* `init`, `check` and `bench` each take one explicit call list, such as `:3 call init state`. Its count includes the `call` tag and function name. Initialization returns void. A check returns zero for success. A benchmark returns an application-defined count. `state` identifies the gameplay arrays used by differential replays. The [finite verifier](../finite/) requires nonempty `proofs`, checks all named predicates against the serialized UM-S program and emits native replays for those exact extents.
* The loop begins with `poll eventsName`. CPU commands may call functions, `idle :2 buffer index` or `quit :2 buffer index`. A nonzero tested word returns to polling or exits respectively. CPU loans must be disjoint at the call boundary. The installed program uses instruction budgets of 8 billion for initialization, 4 billion per frame or benchmark call and 64 billion for the check. A fault stops execution.
* `draw vertex fragment target vertices instances mode key` issues a triangle list. `instances` may be a literal or, for display overlays, `:3 buffer index maximum` checked before submission. First writes use `opaque`. Later display overlays use `blend`. Use `always` or an offscreen cache key `:2 buffer index`. The application must change the key whenever it needs a refresh. A loop may have up to 32 draw passes within its 64 body commands. All draws follow the CPU calls. A stage can be reused across multiple passes. The loop ends with `present`.

The Windows host owns the event pump, XInput polling, window and Vulkan resource lifetimes. Two fenced submission slots protect coherent mapped word buffers. The Trame program receives raw inputs and chooses how to use them.

| Event array words | Value |
|---|---|
| 0–3 | Client width, height, elapsed microseconds capped at 250000, initial signed seed |
| 4–10 | Button mask, signed LX, LY, RX, RY, unsigned left and right triggers |
| 11–15 | App focus, record count, controller present (plus opt-in device review flags below), frame or benchmark index, case |
| 16 onward | Up to 1024 records of six words each |

A record starts with the event code, ID or value, client x and y, secondary-button flag and a reserved word. Codes 1–3 are contact begin, motion and end. ID 65536 denotes a mouse. Code 4 supplies wheel delta. Codes 5 and 6 supply a virtual key for initial press and release. Codes 7–10 mean cancel, focus change, close and mouse leave. An overflowing queue cancels the previous contacts.

## Checks and measurements

The [verification campaign](../verify/README.md) separates source and
native checks, original-source interpretation and device probes. The
exporter checks the SPIR-V from the actual application with the SDK
validator. CPU checks include predicates, gameplay state, outcomes and
remaining budgets from the candidate's `--witness` run, including a
zero-size window and a close event. These checks do not compare images.
Driver execution and path coverage are separate obligations.

The player accepts `--seed N` and `--windowed`. Use one of these modes for local diagnostics.

* `--check` runs initialization, every finite predicate on the installed code and the application's check routine.
* `--profile N --case K` measures N CPU benchmark calls without a device.
* Add `--samples` to a CPU profile to inspect each signed benchmark return value in order. A line starts with `steps`, the zero-based index of its first call and up to 64 values. The last line still reports the sum. The player reserves at most 200,000 additional words and prints them after the run. Collect timings with sampling off.
* `--probe N` submits N frames to a hidden native window. It discovers devices and supplies neutral input. Add `--validation` for SDK validation and synchronization checks, or `--isa NEW_DIRECTORY` to request the driver's compiled pipeline representations. Availability depends on driver support. GPU timestamps measure command execution. Submission times include presentation backpressure and do not measure display latency.
* `--probe N --workload --case K` runs the Trame benchmark once per submitted frame before the application loop. The benchmark receives 8,333 microseconds and the loop receives zero elapsed time so a fixed-step application can present the benchmark state. Retries reuse that step. This permits bounded tests under load and reports the sum of the benchmark return values alongside the device timings. A general application's loop may still change state. Compare the sum with the headless case only when the application defines that relation.

The initial host, OS bindings, font service, Vulkan implementation and physical CPU/GPU remain outside an end-to-end checked target model. The probes support development on this host. They cannot establish all-path coverage, objective alignment, driver correctness, hardware fault safety or release approval. See [coverage and release](../../design/spec/05-coverage.md).

Authored CPU, GPU, app and build programs use the mandatory [revision 2 source grammar](../source/README.md). Legacy authored source is accepted only by the explicit offline migrator. Typed UM-S and frozen exchange formats retain their own versions.

### Optional local feedback (Windows device development builds)

Pass `--feedback TRUSTED_EDITOR.exe` to the [Trame exporter](../verify/RECONSTRUCTION.md)
with `--device`. The development exporter separately checks the original
application and the [local review binding](../../progress/provisional/self-host/compiler-01/work/TARGET.md#optional-device-editor-binding-tramelocal-review1).
Install the exact selected editor (at most 2 MiB) as
`Feedback/Review.exe` beside the application. This is a trusted host
build input, not a path chosen by a Trame program. Without the option,
a matching editor and display transfer support, the application receives
no feedback capability. Probes cannot launch the editor or copy a frame.

In an interactive packet, word 13 keeps its controller bit. Bit 1
advertises feedback. After a pointer down or F8, the program may hold
its clock and write `-2147483648` to the last report word. Leave word
zero at zero and keep submitting this state until bit 2 of input word
13 acknowledges completion or cancellation. Clear the request on
acknowledgment. Stale requests without a recent gesture are dismissed.

For a matching request the host copies just the application's next
rendered frame before presentation. It waits for the transfer fence,
opens the editor and pauses submission until it returns. Standard input:
ASCII `TRMREP01`, then little-endian 32-bit width, height, format
(0 BGRA, 1 RGBA), report word count, that many little-endian signed
report words, then tightly packed four-byte texels, top row first.
The host does not write the frame to disk. The editor owns consent,
annotation and any submission. Review those operations manually.
