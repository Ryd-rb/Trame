# Clean development reconstruction

[The Trame campaign](../../tools/verify.trame) drives the
source bootstrap, independent checker, negative controls and private product
replays. Use the same frozen revision for every route. These controls are
not application authority or a fallback for the protected public command.
The [public kit](INSTALLED.md) has only the UM16 client, instructions,
library sources and read-only verifier; no host service is configured, so
its build command exits 5 until an externally authenticated operational
host is supplied. The host owns the plan, current requirements and
approvals. Native, web, GPU and other targets below remain private controls.

The [historical comparison driver](https://github.com/Ryd-rb/Trame/blob/38d482a31bf9d7e7791bc1f37767c46226208dfe/tools/verify.mjs) built a second stage zero and compared both complete chains. Reproduce that comparison in its original checkout. The current recovery and application routes have no dependency on that binary.

## Existing Windows projects

For current checked local builds use the separate
[development command](DEVELOPMENT-KIT.md). It is not a release client.
Build and independently check the `develop`, `devkit` and `launch` programs
from the same reviewed revision with the bound startup tool. Check the
confirmed compiler against the frozen `compiler.trc` with the original-bound
verifier and match it to the external recovery record. From the project root:

```text
devkit PUBLIC PUBLIC-PIN CONFIRMED-EXE COMPILER-PIN DEVELOP-EXE DRIVER-PIN LAUNCH-EXE LAUNCH-PIN PLAYER-PIN DOC-PIN NEW
```

Use the protected installation pin and the reviewed SHA-256 identities
of each tool, `progress/provisional/self-host/compiler-01/work/player.trame`
and `bootstrap/verify/DEVELOPMENT-KIT.md`. The installer copies only
the public library and verifier from PUBLIC. Keep the installation
identity printed by `devkit` outside NEW. Bind the driver independently.

### Historical reproduction

Two different programs are named `tramec.exe`. Since `085c6bb5`, the public
client rejects the old `build SOURCE --installation-pin …` syntax (exit 4)
and the kit no longer includes `trame-export.exe`. Exit 5 on a valid UM16
request means the protected host is missing. Configuring that host would
not add a Windows target. Neither error diagnoses your source.

For a project built with the earlier **development** toolchain, keep that
version and its external installation pin together. Use an absolute kit
path in the project's build settings, not the first `tramec.exe` on PATH.
For example, with the verified [027f781e kit](https://github.com/Ryd-rb/Trame/blob/027f781e12b19b55298ee0e176aeb3c2f1a0c161/bootstrap/verify/INSTALLED.md)
and fresh paths, choose the command matching the original project:

```powershell
# $kit is the verified development directory; $pin is from its installation report.
& "$kit\tramec.exe" build modules.trc --out build --installation-pin $pin
& "$kit\trame-export.exe" --application clock --output-file Clock.exe --evidence checks --installation-pin $pin
```

The first also accepts a single `.trame` file. The second takes an
application directory; keep the output and evidence outside it. Preserve
`--device` for device projects and any required effect policy. If the kit
is missing, follow [that revision's reconstruction instructions](https://github.com/Ryd-rb/Trame/blob/027f781e12b19b55298ee0e176aeb3c2f1a0c161/bootstrap/verify/README.md)
in a separate checkout. Never mix kit files or derive trust from the
candidate inventory. These checks reproduce development builds only.
Do not retry a refused protected request with another tool or treat a
development product as an approved executable.

## Prerequisites and use

Use an ordinary, private, quiescent Windows x64 checkout with full
history. The development entry points are [Trame programs](../host/PROFILE.md).
Use a previously reviewed `start.exe` and an independent external record
of its SHA-256. Keep a second copy of the exact source identities and
verify the complete startup and driver binaries before executing them.
The first executable is an explicit trust input, not a result of a clean
source build. A fresh checkout alone cannot run it. An alternative path
from a previously admitted application compiler uses the
[packet writer and lift](../host/PROFILE.md#cross-build-of-the-startup-program).

The current tools require no MSVC compiler, SDK headers or external linker.
For repository history use a local Git for Windows distribution with its
Brotli utility. The signature controls exercise the selected OpenSSL
verification DLL (`--signature-library PATH`) and record its digest;
the default location is Git for Windows. Storage uses Windows SQLite.
Select the pinned o200k_base vocabulary via `--vocabulary PATH`.
The Vulkan SDK's spirv-val validates emitted modules in the Vulkan 1.2
environment; supply `--validator PATH` if needed. Only Device needs
a physical GPU, driver, validation layer and presentation session.

Keep the selected startup tool beside the campaign. From the project
root use a new session name. In these examples STARTUP is the
independently obtained lowercase digest. To make the driver use
`start build campaign PRIVATE/campaign.exe`, then verify it with
`start check campaign PRIVATE/campaign.exe` and the external binding.
Place the bound startup at `PRIVATE/start.exe`.

```text
campaign All --session fresh01 --start-pin STARTUP --jobs 2 --vocabulary FILE
```

For staged diagnosis, use a *different* fresh name:

```text
campaign Prepare --session fresh02 --start-pin STARTUP --vocabulary FILE
campaign Controls --session fresh02
campaign Recovery --session fresh02
campaign Programs --session fresh02 --jobs 8
campaign Install --session fresh02
```

Prepare freezes ordered module packets and complete source identities.
The two tool builds use separate destinations. The second uses the
rebuilt startup; both must match before admission. Keep failure logs,
source and product pins, dependency records and replay evidence outside
the installed kit. Review the [trust boundaries](../recovery/TRUST.md).
For host tools, `imports.json` records each static DLL and function.
Prepare compares both import tables with the `api` declarations in the
selected host modules. Write one declaration per line with single spaces.
This check does not describe dynamic loads or establish compiler correctness.
The interpreter is independently authored, but it shares the structured
host compiler and Windows adapters with other tools. Reconstructing the
same startup through the interpreter and the ordinary Trame compiler
does not independently validate their shared emitter.

Choose a fresh session name each time. Controls and Recovery are
independent after Prepare. Programs needs all checked generations.
Programs also asks C0 itself to compile the multi-module freight program
and the GPU scan application. The independent verifier compares every
member with the corresponding C2 product under the original source
bindings, including the selected player for scan. A C0 site-index test
also reuses a name across functions and repeats it in an untaken arm.
The second case must report the original module and byte and publish
nothing, including when the spelling uses a compact text escape.
For direct exports and applications without a separate parts list, the
verifier checks both builds against the named originals. Neither product
may act as the other's input selection. The shared export and campaign
path also checks the distinct directories and compares all eleven members.
Device needs the admitted applications. It runs the scan workload on a
physical queue and checks retirement, host and GPU timings, pass names,
lifecycle transitions and invalid invocations. Reports go to stdout.
Pipeline creation and option failures go to stderr, as do the six
expected fault masks. The formatter controls check every byte and
initialization mark, including guard bytes and short buffers.

The current driver always starts at source. For a separate, read-only
comparison, run `campaign Compare --session NAME --reference DIRECTORY` on a completed
recovery session. The reference directory must contain the same
`compiler.trc` and the prior C0, C1, C2, C3 and confirmed packages.
Before comparing the receipts, the driver checks the eleven files in
each pair byte for byte. A mismatch identifies both files, lengths,
digests and the first differing offset. The independent checker also
compares all ten directories. It never runs the
prior executables. To run the original transition with its temporary
predecessor, use the historical checkout linked above.
Never apply a prior binary digest or step total to changed compiler
inputs. For a transition that changes those inputs, also build the
new list with the retained prior toolchain in a new directory. Compare
only like-for-like generations. Replay the earlier list separately
against its original products, counts and pins.
`All` runs through Install. Measure is a separate, explicit
invocation after competing work has ended. Use the same frozen inputs.
The clock must report 65,536 per workload step, including when a probe
retries a submission. The scan must submit all 120 requested steps and
report a drain time. Check the sample counts, units and ordered timing
summaries; these checks establish neither a speed target nor a performance win.

Install requires Controls, Recovery and Programs to pass with
the same input and tool identities. It stages private controls under
`private/self-host-SESSION/installed-recovery/reconstruction`, checks
their inventory and repeats a complete self-build from source using the
private producer and read-only verifier. It compares that result and a
replay with checked C3, exercises private library and service-free client
controls, then uses private `stage_product.exe` for single-source and
multi-module programs, the scheduled store, WebAssembly and preview,
clock, tuned build and device controls. The freight staging control
compares both physical source files, their descriptor and the ordered
byte and length records. Stale pins and repeated paths must leave the
destination absent. Each control has its own input snapshot and evidence.
The queue is `reconstruct.exe`, with verb `lower`, not `build`; the
private producer is `bin/tramec-native.exe lower`. None is supported for
application work or installed in the public kit. See the
[private reconstruction recipes](RECONSTRUCTION.md).

The separately checked public kit remains
`private/self-host-SESSION/installed-recovery/Trame`. Its complete
contents are `tramec.exe` from `client.trc`, `README.md`, `stdlib` and
`verify/recovery-verify.exe`: no queue, producer, stager, player, launcher
or configured service. Its [public instructions](INSTALLED.md) describe
only the protected UM16 request and status-5 refusal. Keep expected
identities outside both trees. Reconstruction, Device, the historical
bridge comparison and protected release obligations remain separate.

The launcher verifies the selected executable's SHA-256 through a held
file handle and creates a single-process job before execution. It uses
a fresh working tree, empty PATH directory, private temporary directory,
an explicit standard handle list and a child process restriction.
[Windows loader events](https://learn.microsoft.com/en-us/windows/win32/debug/debugging-events)
record loaded modules. Audited children request the
[standard Windows heap](https://learn.microsoft.com/en-us/windows-hardware/drivers/debugger/debugging-a-user-mode-process-using-cdb)
with `_NO_DEBUG_HEAP=1` in the private process environment. The audit
still observes every loader event. The launcher joins each process, records
its exit status and closes its handle before reading [job accounting](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-jobobject_basic_accounting_information).
Every audit requires the exact lifetime process count, zero limit kills
and zero active processes. Only a pending active count can be read again,
for at most one second within the existing deadline. A shared service job
is checked after both exits. None of these waits re-executes a command.
Guest access, lifetime and initialization checks run in every mode.
Compiler and checker runs reject dependencies
outside the Windows tree. Device runs record other driver and validation
libraries. The measurement mode omits debugger attachment. Preserve the
per-stage logs, source and binary identities and exit statuses in the
private session. The stage directory must be protected by the caller.
This process and file isolation does not establish a separate OS install,
adversarial containment or protected role separation.

Each source bootstrap starts with the descriptor, its original modules,
the source interpreter and the read-only verifier. The launcher records
this set in `logs/bootstrap-inputs.json`. Every C0 product is checked
against the frozen source partition before use. The launcher then moves
the interpreter to a separate evidence directory. It requires
exactly two executables in the working tree at this point, the admitted
C0 and the read-only verifier. Each successor uses the preceding checked
executable, a fresh directory and the same complete source manifest.
Application fixtures and their tools enter only at the Programs stage. A bounded binary pipe connects the producer to original-source
interpretation. Both process exits and exact stream completion are
required. The complete observation count must be nonzero and identical
for C0, each successor and the private reconstruction self-build. Matching counts do
not replace the ordered stream comparison. Each checked package is compared
with C0 before becoming the next compiler. Rebuilding the same error still
fails independent admission. Only the toolchain's local development
contracts are exercised.
No image observations, hidden trials or release authority are involved.

The independently checked `systems/1` example binds both the original
source and the selected job. Replay the six-tick `put` once with
file events and once over the comparison stream. Both need an exact
end. Changed, shortened and extended observations must fail.

For the [optional device review export](../surface/README.md#optional-local-feedback-windows-device-development-builds),
check the ordinary application before binding an explicitly selected
editor. Check the separate export again against those original inputs.
The private reconstruction controls use an unrelated checked executable as opaque
binding bytes. They never install or launch it as an editor. The controls
reject a substituted binding, an unextended file and a changed call bound.
Player trials exercise gesture expiry, one-shot acknowledgment, probe
exclusion and byte comparison, not image transfer. Leave actual review
and consent to the person running a supporting application.

The [cross campaign](CROSS.md) is a private producer group. It has no
Windows executable exports. Explicit external observations are separate
read-only comparisons, never substitutes for the independent checker.

## Protected client controls

Programs also builds the service-free client, one client with an
intentionally wrong service digest and one pinned to [the public protocol
fixture](protocol.trame). Only the last client may run in the launcher's
`service` mode. It gets a two-process job. The launcher holds the separately
pinned fixture open and matches the child image by volume and file identity
before continuing its initial loader event. It rejects missing, additional
or substituted children. The checker separately requires the externally
selected client descriptor before the client can execute. No test fixture
is installed in the public kit or grants application authority.

The fixture handles only the public request shapes used by this campaign.
It cannot approve a build, grant service access or authorize publication.
The checks cover the missing service, installation mismatch, reserved
arguments, exact paths, command roles, stale nonce, malformed and excessive
responses, pipe progress and mismatched exit codes. A protected deployment
still requires the trusted service and immutable installation specified by
[the original process contract](../../implementation/process/INTERFACE.md).

## Historical controls

Controls stages the ten original public inputs in a separate directory.
The campaign checks the returned input roles, byte lengths and digests
against the frozen originals and the separately translated vector record.
It requires a canonical response, no release, and a diagnostic rejection
when another value follows the vectors. A successful process exit by
itself does not establish which originals were replayed.

## Public M1 exchange

Prepare also needs Git and the local historical objects for commit
`79a5362874dedf732e85b72ecbc31013fb75aef7`. It reads the published UM16
model and three inert tool attachments by exact object name. These
opaque bytes stay outside the installed tools and the clean compilation
directories. There is no JavaScript execution step. The immutable public
verdict binds the role graph including these bytes. The parent records
the actual independently built inventory executable separately.

Programs invokes the private reconstruction producer on all five original roles,
then sends the same inputs to the separate `trame-inventory` process by
file and length-framed stdin. The two independent results must agree,
including all streams and the original frozen stage records. The public
report in `exchange.trc` must refuse release even after successful numeric
verification. Rebinding every changed role cannot turn an example into
an authenticated request. Timeout or malformed evidence fails the group.

## Scheduling and campaign boundaries

`campaign All` first freezes the input inventory and builds
the external tools, then starts independent child campaigns. Pass
`--jobs 1` through `--jobs 4` to cap workers (default 3). The driver also
reserves three GiB for other work and allows 2500 MiB per tool build or
two GiB per campaign worker. It uses one worker if it cannot estimate
free memory. Each process receives a fresh temporary directory. Each
native compilation also has a separate working directory. The log
prefix retains the exact invocation, binary identity, stdout, stderr,
exit and elapsed time. All started processes must be joined, including
after a failed stage. Compiler generations remain serial within a route.

The standalone Programs step accepts up to eight jobs. Its workers
run one stage at a time; the cap is also limited to half the logical
processors and 768 MiB per worker after a 1.5 GiB reserve, using the
lesser of available physical and commit space. If the estimate is
unavailable, it uses one worker. Use `--jobs 1` for serialized diagnosis.
An All run preserves its smaller overall cap.

Programs checks the generation chain and stages the originals once,
then dispatches independent groups to fresh processes with private
temporary directories and distinct log and output names. Each group
binds the session and selected tools. The coordinator joins every
worker and checks its receipt and actual exported executables. It
runs dependent mutations after the relevant groups, transfers only
the original staged prefix to the service exercises, and assembles
the application receipt in the original order, excluding the separate
view scanner. Build, independent checks and replay for a given product
stay together. A failed group prevents publication of a pass marker.

Keep the pin printed by a successful Programs run outside the session.
`campaign Recheck --session fresh02 --programs-pin PIN` re-reads the
retained evidence without launching a target. It binds the Recovery
pin, selected originals, tools, external inputs, archive, staged tree,
products, replays and diagnostics, including directory membership.
Logs and scratch that belong to later independent steps are separate.
Use exactly one pin type. This is a local check for unchanged evidence,
not an execution, replacement for a required fresh run, or approval.
Keep the checkout and retained session private and quiescent.

The controls exercise scheduler overlap where two workers fit, an
intentional nonzero exit, distinct output streams and duplicate-label
refusal. They also replay the original proof and lowering vectors, check
the frozen systems examples and perform synthetic statistical checks with
`compare --controls`. This last command measures no candidate.
Use `compare FILE` for arithmetic on the chapter 8 data format.
The [collection replay](../../benchmarks/collections/results/report.trame)
uses retained public archives, not new timing runs. The campaign checks
both summary tables and the order and extent of all 12,288 CSV rows.

The [procedure controls](driver-cases.trame) call the same original Trame
definitions on the separate development interpreter. Each case supplies
typed arguments, explicit grants, initialization patches and a finite
budget. The harness compares returned values, exact initialized bytes,
ordered accesses and completed ticks where required. It checks each
reply against its fuel grant and sums the number of calls, ticks and
bytes from the reply files before accepting the interpreter's summary.
The aggregate reply limit is 128 MiB. It covers the former
Rust editor regressions, including bounded queues, integer transport,
player options, service argument layouts and the driver's exact and
one-short grants. DMA controls use read-only grants for conflicts. They
cover interval edges, inactive and malformed tickets, unreadable bounds
of an unrelated object, failed credit, pool accounting, invalid Boolean
loads and successful transfers. Six groups retain the complete observation
bytes and initialization marks under the 128 MiB transport bound. Player
controls inspect the sampler request, the rejected creation result and
destruction of an existing handle. Device exercises actual dispatch.
The finite-machine and synthesis cases check exact
integer carries, first witnesses, live ranges and branch traces. The
domain group constructs separate expected results and ordered observation
bytes for every one of the 65,536 inputs to a branch with a shared
destination. The verification-only executable must deny this command.
These are producer regression checks. Independent source and final-byte
admission remain mandatory. The verifier must deny every development-only
command at dispatch. A resource failure with the same exit code does not
count. The [proof suite](../recovery/trame/proof_control_main.trame)
runs separately from the public fixture and its fourteen mutations.
