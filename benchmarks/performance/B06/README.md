# B06 · Resource and build-cost guardrails

For [P02](../P02/README.md) Windows x64 cells. These are accounting and
admission rules, not measurements or new parity gates. The separate
[chapter 8](../../../design/spec/08-performance.md) assembly goal requires
all three metrics on the same verified candidate and matched work.

## Bind the work and the accounting

For each side retain product and loaded dependency digests, request and
output validation identities, block and order IDs, phase and time
boundaries, environment and tool pins, configuration, calibration, raw
observations and uncertainty. Use P02 cold and resident boundaries.
For resident measurements include the already-committed program state at
entry; report excluded startup/warmup costs separately. If an observer
disturbs timing, use a separate auxiliary replay bound to the exact
verified bytes, request and initial state. Never substitute easier work or
promote the auxiliary timing to a runtime result.

Itemize program, fixed external fixture/observer, and attributable
host/service/driver resources. Only the predeclared fixed external harness
may be outside the program boundary. Application adapters, copies, workers,
services, lookup tables, dispatch and buffers implementing the objective
count even when owned by another process. Quantify observer costs with
pilots. No subtraction from P02 times or gross energy. If instrumentation
changes resource behavior and the effect cannot be bounded, withhold
the result.

## Peak concurrently committed program bytes

Reconstruct an initial inventory plus ordered changes through the boundary.
At each instant count the union of committed backing extents attributable
to the program, then take the maximum of that simultaneous total.
Include mapped code, literals, static data, committed stacks (guard pages
included), heap and allocator slack, retained caches, inputs/outputs,
runtime state, sidecars and attributable driver/device commitments.
Charge actual page or device allocation granularity; don't count a heap
suballocation again inside a counted arena. Count shared backing once
across views, processes and devices; track offsets and private copies
after copy-on-write. Count committed file/image mappings even when not
part of Windows private commit charge. Report host and device subtotals and
overlap; P02 CPU cells do not grant GPU use.

Report uncommitted reservation, resident working set, live payload and
traffic separately; none substitutes for commitment. Report stack
reservation as well as committed stack. Enumerate startup mappings and
events including short-lived allocations, process exit, unload and
decommit. A heap API log alone misses implicit commitments and other
mapping and driver activity. Pin backing identities and granularities;
validate the inventory and lifecycle with known changes. A trace with lost
events or ambiguous overlap is not an exact peak. For unresolved order,
sampling gaps or attribution, report only defensible bounds (a sampled
maximum is ordinarily a lower bound), not a point peak. Without coverage
or a justified conservative interval, report unknown. Never sum independent
peaks or assume unobserved commitments are zero.

## Energy over the same block

Integrate real input power over the gross whole-system window, or
difference a qualified cumulative energy counter for that domain.
Align endpoints to P02, account for asynchronous completion, keep supply
and battery/charging state stable and documented, and do not imply that
wall-input metering covers unmeasured battery energy. CPU package, GPU
rail and other partial domains are secondary, explicitly labeled. Report
idle power and observer controls separately, not as a subtraction.

Register domain/wiring, instrument and firmware, traceable calibration and
validity period, range, resolution, interval, clock alignment, expected
transients and an absolute error budget. Check zero/background behavior
and a known load in range before and after the run. Use matched pilot
blocks to resolve endpoints and reach adequate signal. For sampled power,
integrate duration-weighted watts over the full interval, bounding gaps
and variation between samples. For counter differences require known
scale and unambiguous wrap/reset handling. Bound calibration,
quantization, integration, clock and endpoint error in joules. A uniform
power error bound e over duration d contributes at most e*d; if power is
bounded by p, start/stop uncertainty a and b contributes at most p*(a+b).
Add other error terms conservatively; repetitions cannot remove bias.
Unknown bounds, clipping, unbounded gaps, drift, ambiguous wrap or
inadequate resolution mean no qualified comparison. See
[SPEC power methodology](https://open.spec.org/power/docs/SPEC-Power_and_Performance_Methodology.pdf)
for instrument guidance, not local calibration evidence.

## Size and cost to produce the product

Report on-disk executable and runnable closure bytes: list app-shipped
dependencies, proof/dispatch data and required supporting files. Count an
artifact once if stored once. Break out common system prerequisites,
optional/debug data, compression, installed versus distribution bytes, and
code and data sections (file versus mapped sizes). Don't compare a stripped
payload against a whole package or treat file length as committed memory.

Use separate registered build workloads and output-validation gates. Pin
source including generated and embedded inputs, tool binaries, target,
flags, dependency closure, workers, caches, start state and required
outputs/proofs. Use local pinned dependency inputs and describe OS cache
policy. Clean means fresh writable outputs and no reusable derived state
for the declared build; distinguish process cold from filesystem cache
cold. Incremental means start from the exact successful warm base, apply a
registered edit with a changed required result, then rebuild/recheck.
Disclose no-op, body, API, dependency and generated-input edits separately
as applicable; report the priming work outside the incremental interval.
Verify correct invalidation, actual changed work and agreement with an
independent clean build of the same end state (exact bytes where
reproducibility is required). A no-op is not edit-to-verified cost.

Report wall time to equivalent usable/verified artifacts, process-tree
CPU time, peak concurrent build commitment, and gross build energy where
qualified. Include generation, codegen, link, packaging and required
checks. Itemize compilation, search/training, verification, installation
and external validation stages; retain overall elapsed time for concurrency.
Keep build driver/tool costs, measurement observer costs and runtime costs
distinct. Disclose one-time tuning and amortization volumes: extra build
energy D > 0 breaks even at D/S invocations only with verified per-run
savings S > 0 under matched boundaries. Don't infer savings when either
quantity is unknown.

## Local read-only inventory

PowerShell `[Diagnostics.Stopwatch]::IsHighResolution` was true;
`[Diagnostics.Stopwatch]::Frequency` was 10,000,000 ticks/s.
`Get-Process -Id $PID` exposes working set, peak working set, private bytes
and user/kernel CPU time. `Get-Command wpr,logman,typeperf,powercfg` found
all four; `Get-CimInstance Win32_Battery` returned an instance. No trace
session, profiler, workload measurement, power-policy change or special
access was used.

| Interface | What it can support; current limit |
| --- | --- |
| [QPC](https://learn.microsoft.com/en-us/windows/win32/sysinfo/acquiring-high-resolution-time-stamps), [process CPU time](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-getprocesstimes) | Timing and CPU diagnostics; timer frequency and CPU time are neither calibration nor joules. Include build children for aggregate CPU time. |
| [Process memory counters](https://learn.microsoft.com/en-us/windows/win32/api/psapi/ns-psapi-process_memory_counters_ex) | Working set is residency; PrivateUsage and PeakPagefileUsage are private process commit and its lifetime peak. Historical [sparse-z2](../../collections/results/sparse-z2/README.md) has these diagnostics, not the simultaneous program peak. |
| WPR/ETW and virtual mapping inventory | Candidate sources for lifecycle and mapping events, not evidence that required providers, permissions, backing identities, or no-loss capture are available. No complete memory observation qualified. |
| Battery/status and power-policy tooling | Presence only. No calibrated whole-system meter, package/rail channel, sample stream or uncertainty bound established under current authority. Energy unknown, not zero. |
| Artifact lengths and build timestamps | Accessible in principle; no matched build/product cost measured by B06. |

Replay the [synthetic controls](controls.md) separately from the local
interface inventory. Qualification of real instruments and artifacts
remains with later consumers; do not enter these controls into a matrix.
