# Integer compute and device applications

This development profile adds `!c2` compute modules and a `!d2` closed
surface graph. The [scan application](../surface/compute/main.trame)
is a complete example. A device executable contains the application as
Vulkan modules. Win32 collects input and font metrics, records commands,
presents and retires a bounded diagnostic record. There is no host kernel
interpreter, simulation fallback or dynamic native code in this profile.

## Build and exercise the sample

Use the [surface toolchain](../surface/README.md) with Vulkan 1.3,
synchronization2, a graphics + compute queue, SPIRV-Tools and the validation
layer. Provide an unused executable path outside the application's directory.

For older `trame-export.exe --device` projects, see
[existing Windows projects](../verify/README.md#existing-windows-projects).
For this campaign control use the [private reconstruction stager](../verify/RECONSTRUCTION.md),
replacing PIN with the external installation digest:

```text
stage_product.exe --application bootstrap/surface/compute --device --output-file ../Scan.exe --evidence ../Scan-checks --installation-pin PIN
../Scan.exe --probe 24 --validation --workload --samples
```

Use `--unit NAME` to select a stem other than `main`. Builds are offline
and portable within the Win64 development target. The exporter identifies
the direct .trame files, checks the exact generated
SPIR-V against the executable, checks stable inputs and copies without
overwriting an existing output. Run application checks on those same bytes.
The older `!a2` compiler, replay, witness and CPU workload entry points stay
separate. Existing UM16, UM-S and proof formats are unchanged.

## Session and access rules

* Use the normal [revision 2 source syntax](../source/README.md). List
  imports in dependency order in `kernels`. `!k2` helpers keep explicit
  parameters. A `!c2` file supplies a name matching the file stem, constants
  and functions, without a module entry clause. The plan selects void
  zero-argument functions as entries. Helpers see their arguments and
  constants. They cannot capture entry storage. Calls go to earlier
  declarations. View aliases are permitted. A write loan is exclusive in a
  call. Each distinct reachable buffer specialization has fixed descriptors.
* A row of `entries` contains name, local X Y Z sizes, shared words, total
  source loop iterations per invocation (including calls), read-only list and
  read-write list. Bindings must be unique. Input and metrics are immutable.
  The compiler checks local products up to 1024, 16384 shared words and
  16777216 iterations. Hardware limits can be stricter. `shared` starts at
  zero for each workgroup and becomes visible after an automatic barrier.
* `gid`, `local`, `group` and `groups` take a literal axis 0, 1 or 2.
  `popcount` counts set bits. `firstbit` gives the least significant set
  bit index, or -1 for zero. Scalars are signed 32-bit words and booleans.
  Checked arithmetic reports faults. `++`, `--` and `**` wrap. Both operands
  of boolean operators and both arms of `select` are evaluated. Use a branch
  to protect a conditional read. Wide arithmetic requires shaderInt64.
* `atomAdd`, `atomMin`, `atomMax`, `atomAnd`, `atomOr` and `atomXor` take
  writable array, index and value. Min and max use signed order. Operations
  use relaxed workgroup scope for shared memory and device scope for
  storage. No return value exposes an implementation-dependent winner.
  Use disjoint ownership or a common commutative reduction at each address.
  Mixing an ordinary access with a conflicting concurrent write is invalid.
  The compiler enforces types, permissions and bounds. Proving application
  ownership across invocations remains the author's responsibility.
* `barrier` synchronizes a workgroup with acquire-release visibility for
  storage and shared memory. It is legal in the entry's outer sequence
  and directly in a `syncFor` body, before any possible return. Use separate
  dispatches for a device-wide dependency. A bounded loop fault ends the
  exhausted loop, allowing later barriers to execute.
* `syncFor i 7 64 ::` runs up to seven phases with an immutable zero-based
  index. Before each phase, including the first, the workgroup synchronizes,
  reads shared word 64 and synchronizes again. It stops together when the
  word is zero or the bound is reached. The count and shared index are
  nonnegative literals, with a positive count and an in-range word.
  Reserve the sum of all phase bounds against the entry's iteration budget
  before execution. Ordinary loops and calls share the remaining fuel.
  Only unconditional entry statements may start phases. No early return,
  indirect launch or nested phase loop is allowed in the body. The scan
  example uses a single writer for its continuation word.

## Dispatch and presentation

`startup` runs on the first successful submission and `frame` on each
submission including the first. Use `run entry x y z` for direct group
counts. `repeat n` expands a fixed block at link time. A phase holds up to
4096 source dispatches after expansion with up to four repeat levels.
`indirect` declares names and maximum group counts. A direct, single
invocation entry can issue `launch slot x y z` in its outer sequence before
any return. Zero groups are legal. Every `via entry slot` needs a preceding
unconditional producer in the same phase. The compiler reserves command
storage and prevents access as application data. Its fixed 897 words keep
unrelated shader modules stable across changes to the number of commands.
The binary checker rejects writes to undeclared rows and padding. A later direct producer
can update a slot before reuse.

The loop polls one packet, issues ordered graphics passes and
presents. Graphics bindings point to the same persistent buffers. Dynamic
instance counts can use module constants as offsets. They are checked by a generated compute entry and consumed by
indirect draws. The device owns up to 31 public word arrays (at most
268435456 words each and 536870912 combined), plus a private command and
fault array. Hardware limits and allocation checks apply before use.
Use `always` for fresh targets. An opaque offscreen draw may instead use
`draw triangle paint layer 3 :3 state Refresh 1 opaque retain`. The
one-instance count is a device refresh bit. It is still bounded and checked.
A new surface and the first draw after any compute-only packet initialize
the target with one instance, regardless of the bit. Subsequent passes load
the previous contents and execute the indirect count. Zero preserves the
contents and one runs the shader over the loaded attachment. The program
must request a refresh when its dependencies change and cover every part
it wants replaced. Mips are still regenerated. This mode is unavailable
for display or blend passes and never reads a device key on the host.

The single queue orders initial clears, packet copies, storage accesses,
indirect commands, graphics, feedback copies and later frames explicitly.
Two fence-retired slots prevent simultaneous host access. The compute
allocation survives swapchain replacement. A rejected acquisition retries
the same input. A minimized surface can advance without presentation.

`report` names 1 to 256 writable words. A nonzero word 0 requests platform
exit on retirement. Define other words in the application and check them
explicitly. A separate sticky fault mask terminates a run on retirement.
Invalid memory operations never form out-of-range pointers or redirect
stores. An invalid command component becomes zero. Faults invalidate the
run and have no transactional rollback guarantee.

An interactive development application with at least two report words
can opt into [local review](../surface/README.md#optional-local-feedback-windows-device-development-builds).
The last report word is a request only for a separately bound player.
Without that binding there is no editor or readback capability.

| Bit value | Meaning |
|---:|---|
| 1 | Array bounds |
| 2 | Overflow, division or shift domain |
| 4 | Source loop budget |
| 8 | Dispatch dimension |
| 16 | Indirect instance count |

## Evidence

`--probe N` exercises the submission loop in a hidden 1920 × 1080 window.
`--workload` fixes elapsed microseconds to 8334, 8333, 8333 cyclically.
The event header carries width, height, elapsed time and seed at 0–3,
event count at 12, submitted index at 14 and case at 15. Use `--case` and
`--seed` for reproducible inputs. `--compute-only` skips graphics and
presentation. `--validation` enables Vulkan diagnostics. `--samples` writes
ordered retired application records, which adds host I/O. The last report
is always printed in probes. Run diagnostics separately from timing.

Use `--lifecycle` with `--probe 6` or longer, `--workload` and `--validation`
to check surface recovery. At zero-based submissions 1 and 4 the platform
uses a zero presentation extent. Submission 3 requests one less column.
The following draw restores the original request. The system may choose a
fixed swapchain extent. Both rebuilds drain live slots and retain the same
compute state. Scripted application inputs stay unchanged. Compare retired
reports to a normal run and inspect `--frame-times` for the two skipped draws.
The probe also checks rejection of missing features, insufficient storage and
allocation limits, and a real buffer whose host memory filter cannot match.
It exercises cleanup before memory binding without exhausting device memory.
Where available, the driver reports heap usage after setup and each rebuild.
These samples do not bound peak use. Exclude lifecycle probes from timing.

Interactive device players display progress while the GPU programs load.
Each desktop session admits one overlapping startup for a given application
title. Hidden probes skip this guard and the loading window. Esc or close
cancels outstanding work after calls already inside the driver return.
The window thread keeps pumping messages while up to three workers create
independent compute pipelines. Their results retain the declared kernel
indices. Each worker releases its temporary module before reporting.
Use `--fast-compile` with `--probe` to investigate the Vulkan
`DISABLE_OPTIMIZATION` hint. This flag can change timing and the driver
may ignore it. Interactive builds always request normal optimization.

The probe reports module byte counts and elapsed pipeline construction time
in the driver, separate from queue measurements. With queue timestamps
the probe reports execution after prior work drains,
graphics within execution, submission span and prior queue time. By default
it also inserts extra query dependencies around each dispatch for attribution.
`--kernel-totals` keeps those probes and combines repeated invocations of
each kernel into one sample per submission. It sums masked timestamp
differences before conversion to microseconds. A startup-only kernel has
one sample. A zero-work indirect dispatch still has a measured interval.
With `--samples`, each kernel measured on every submission also emits
`kernel_us NAME FIRST_INDEX VALUES...` in runs of up to 128 samples after
the queue drains. Incomplete series are omitted to avoid shifting indices.
This attribution includes the extra query dependencies. Use it to find
expensive kernels and measure frame pacing separately.
`--frame-times` omits per-dispatch probes and cannot be combined with
`--kernel-totals`. Each scope retains the first
16384 timings in whole microseconds and reports dropped samples. The GPU total
sums retained frame samples. Host run time starts before the first poll and
ends after final queue drain, including first-use buffer initialization and
presentation, excluding compilation, pipeline creation and teardown. Host
submission time includes backpressure and excludes the initial poll.

Detailed probes also bracket graphics passes with consecutive bottom-of-pipe
timestamps. These deltas include pipeline overlap and transitions, including
mip generation on offscreen passes. The markers inside dynamic rendering
have no intervening execution barriers. These scopes describe completion
boundaries and should not be added to the enclosing graphics scope.

Use both `--samples` and `--frame-times` to print up to 16384 ordered
`frame_time` rows after drain, with integer microseconds for the host API
calls and GPU frame, graphics, and end-marker intervals. Check availability,
interval validity and the dropped-row summary. The time between present
returns is a host observation. The fence observation is an upper bound on
GPU completion latency. Neither measures the physical display. Sample
reports still incur stdout cost during the run.

The compiler checks generated modules with spirv-val and a separate binary
audit of storage interfaces, access forms, synchronization and command ABI.
The sample checks scan results, atomics, zero and nonzero indirect work,
retirement order, persistence, rendering submission and six deliberate
faults. These are development checks. They do not certify every possible
program, prove race freedom or confer a work-order or release status.
