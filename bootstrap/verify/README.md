# Clean development reconstruction

[Verify-SelfHost.ps1](../../tools/Verify-SelfHost.ps1) drives the
source bootstrap, independent checker, negative controls and application
replays. Use the same frozen revision for every route. The [historical comparison driver](https://github.com/Ryd-rb/Trame/blob/38d482a31bf9d7e7791bc1f37767c46226208dfe/tools/verify.mjs) built a second stage zero and compared both complete chains. Reproduce that comparison in its original checkout. The current recovery and application routes have no dependency on that binary.

## Prerequisites and use

Use Windows x64, PowerShell 7.5 or newer and a private, quiescent ordinary
checkout. The one-time tool build uses MSVC x64 and the Windows SDK.
Set `-VCVars` to an alternate absolute vcvars64.bat if needed. Build
diagnostics include tool identities, compiler input paths, linker
library output and maps. Prepare records SHA-256 identities for the actual
source, included files, object, resolved libraries, map and executable of
each tool. The native tool build uses the MSVC linker reproducibility
option (`/Brepro`). See the [PE debug directory](https://learn.microsoft.com/en-us/windows/win32/debug/pe-format#debug-type).
Prepare rebuilds the launcher, source interpreter and read-only checker
in three other directories from the same sources. It checks the source,
header and library bindings and compares every byte of each executable
before using any of them. A binary mismatch records both hashes and
the first differing offset. Compiler and linker logs, maps
and per-run records stay separate from the installed kit.
Compiler headers and libraries must come from the selected
MSVC installation and Windows SDK. The Vulkan SDK's spirv-val checks the exact
emitted modules outside the compiler, with the original Vulkan 1.2
validation environment. Set `-Validator` to its absolute path as needed.
Only Device needs a suitable GPU, installed driver, validation layer
and working presentation session.

```powershell
$check = './tools/Verify-SelfHost.ps1'
& $check -Session fresh01 -Mode Prepare
& $check -Session fresh01 -Mode Controls
& $check -Session fresh01 -Mode Recovery
& $check -Session fresh01 -Mode Programs
& $check -Session fresh01 -Mode Install
& $check -Session fresh01 -Mode Device
```

Choose a fresh session name each time. Controls and Recovery are
independent after Prepare. Programs needs all checked generations.
Programs also asks C0 itself to compile the multi-module freight program
and the GPU scan application. The independent verifier compares every
member with the corresponding C2 product under the original source
bindings, including the selected player for scan. A C0 site-index test
also reuses a name across functions and repeats it in an untaken arm.
The second case must report the original module and byte and publish
nothing, including when the spelling uses a compact text escape.
Device needs the admitted applications. It runs the scan workload on a
physical queue and checks retirement, host and GPU timings, pass names,
lifecycle transitions and invalid invocations. Reports go to stdout.
Pipeline creation and option failures go to stderr, as do the six
expected fault masks. The formatter controls check every byte and
initialization mark, including guard bytes and short buffers.

The current driver always starts at source. For a separate, read-only
comparison, run `-Mode Compare -Reference DIRECTORY` on a completed
recovery session. The reference directory must contain the same
`compiler.trc` and the prior C0, C1, C2, C3 and confirmed packages.
The current checker compares all ten directories. It never runs the
prior executables. To run the original transition with its temporary
predecessor, use the historical checkout linked above.
All runs through Install by default. Measure is a separate, explicit
invocation after competing work has ended. Use the same frozen inputs.

Install requires Controls, Recovery and Programs to pass with
the same input and tool identities. It stages a kit in a new consumer
directory, checks its inventory and repeats a complete self-build from
source using only the installed executable and the read-only verifier.
It compares that result and a replay with the checked C3, exercises an
installed library and the service-free client, then uses the shipped
export command for the clock, its tuned build and the device application.
Each export has a separate input snapshot and evidence directory. The
kit is published to `private/self-host-SESSION/installed-recovery/Trame`
only after these checks. Keep the installation digest separately. See
[installed instructions](INSTALLED.md) for export and replay details.
The installation is a public development build. Device, the historical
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
required. Each checked package is compared with C0 before becoming the
next compiler. Rebuilding the same error still fails independent
admission. Only the toolchain's local development contracts are exercised.
No image observations, hidden trials or release authority are involved.

## Protected client controls

Programs also builds the service-free client, one client with an
intentionally wrong service digest and one pinned to [the public protocol
fixture](protocol.cpp). Only the last client may run in the launcher's
`service` mode. It gets a two-process job. The launcher holds the separately
pinned fixture open and matches the child image by volume and file identity
before continuing its initial loader event. It rejects missing, additional
or substituted children. The checker separately requires the externally
selected client descriptor before the client can execute. No test fixture
is installed with an application or the ordinary compiler.

The fixture handles only the public request shapes used by this campaign.
It cannot approve a build, grant service access or authorize publication.
The checks cover the missing service, installation mismatch, reserved
arguments, exact paths, command roles, stale nonce, malformed and excessive
responses, pipe progress and mismatched exit codes. A protected deployment
still requires the trusted service and immutable installation specified by
[the original process contract](../../implementation/process/INTERFACE.md).

## Public M1 exchange

Prepare also needs Git and the local historical objects for commit
`79a5362874dedf732e85b72ecbc31013fb75aef7`. It reads the published UM16
model and three inert tool attachments by exact object name. These
opaque bytes stay outside the installed tools and the clean compilation
directories. There is no JavaScript execution step. The immutable public
verdict binds the role graph including these bytes. The parent records
the actual independently built inventory executable separately.

Programs invokes the installed compiler on all five original roles,
then sends the same inputs to the separate `trame-inventory` process by
file and length-framed stdin. The two independent results must agree,
including all streams and the original frozen stage records. The public
report in `exchange.trc` must refuse release even after successful numeric
verification. Rebinding every changed role cannot turn an example into
an authenticated request. Timeout or malformed evidence fails the group.

## Scheduling and campaign boundaries

The default `-Mode All` first freezes the input inventory and builds
the external tools, then starts independent child campaigns. Pass
`-Jobs 1` through `-Jobs 4` to cap workers (default 3). The driver also
reserves three GiB for other work and allows 2500 MiB per tool build or
two GiB per campaign worker. It uses one worker if it cannot estimate
free memory. Each process receives a fresh temporary directory. Each
native compilation also has a separate working directory. The log
prefix retains the exact invocation, binary identity, stdout, stderr,
exit and elapsed time. All started processes must be joined, including
after a failed stage. Compiler generations remain serial within a route.

The controls exercise scheduler overlap where two workers fit, an
intentional nonzero exit, distinct output streams and duplicate-label
refusal. They also replay the original proof and lowering vectors, check
the frozen systems examples and perform synthetic statistical checks with
`tools/Compare.ps1 -SelfTest`. This last command measures no candidate.
Use `tools/Compare.ps1 FILE` for arithmetic on the chapter 8 data format.

The [procedure controls](trials.ps1) call the same original Trame
definitions on the separate development interpreter. Each case supplies
typed arguments, explicit grants, initialization patches and a finite
budget. The harness compares returned values, exact initialized bytes,
ordered accesses and completed ticks where required. It covers the former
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
admission remain mandatory.
