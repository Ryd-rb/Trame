# Recovery trust record — Trame migration

**Current implementation path: [Trame checker sources](trame/), built through
[the host profile](../host/PROFILE.md) and exercised through
[clean reconstruction](../verify/README.md). This is a trust model,
not a parity, acceptance or release report.** [README.md](README.md)
distinguishes the full development runner, read-only verification entry and
separate controls. Historical C++ instructions/results are evidence about their
exact historical subjects only; they are not current build prerequisites or
proof that the replacement works.

This documentation revision ran no compiler, generator, lint, test, replay or
benchmark. Integration and exact-artifact checks remain lead-owned after the
complete implementation/regression freeze. Source review and declared command
interfaces cannot establish successful execution. Do not retire the historical
implementation or controls on the strength of these documents.

## Current trust boundary

The checker remains independently authored semantic checking code, not a
producer verdict wrapper. The Trame port was based on the earlier independent
recovery implementation, its controls, normative specifications and authorized
public interfaces. Candidate products, supplied maps/ordinals, replay summaries,
expected verdicts, repeated generations and receipts cannot select their own
original inputs or supply a correctness premise.

The implementation language change does **not** make every dependency
independent:

| Dependency | Premise, not a proved result |
|---|---|
| Initial `start.exe` and selected driver | Exact bytes and provenance must be bound outside the installation before use. A fresh checkout is insufficient; an unverified candidate cannot authenticate itself. The packet/lift alternative still starts from an admitted compiler or separately trusted startup. |
| Structured Trame host compiler/emitter, runtime and adapters | Shared native mapping, allocation, hash, file/process/pipe and callback mechanisms are explicit common trust dependencies. Independent semantic algorithms do not independently validate that shared emitter. Rebuilding the same startup by two routes is not such a proof. |
| Host authority | Only reviewed manifest-selected host modules have OS/native privileges. A host-tool compiler is not a sandbox. No source packet/profile number authorizes linking a producer into the verification closure. |
| Windows loader, OS and ordinary filesystem | Native execution, file identity, handle lifetimes, memory and process transport remain host premises. Retained reads, complete hashes and inventory/identity revalidation are not an atomic defense against a concurrently hostile filesystem principal. Protect private quiescent directories throughout. |
| Launcher | Select/pin actual tools, enforce clean environments, handle/process/job policy, successful exits, timeouts and exact stream completion, then join every job. Development containment is not separate protected roles or an adversarial OS boundary. |
| Normative source/model/target baselines | Exact pins identify reviewed bytes; they do not prove the normative specification, human grounding, browser/DOM semantics or physical behavior. Imported service/model digests identify data, not service authority or authenticity. |
| Approval host and signature provider | The protected host authenticates the requested domain, authorities configuration, full current Head and expected Subject, supplies approved Ed25519 verification and holds its lease through its own eventual transaction. Candidate bytes cannot choose a signer, service or configuration. |

The approval endpoint copies/bounds views, checks exact canonical role messages,
revalidates package/PINS and rereads current state before returning a
non-releasing observation. There is no signing implementation, provider lookup,
service selection, Permit, acceptance, commit, rollback or publication operation.
Native pointer validity, immutable callback views/lifetimes, provider semantics,
authentication and the protected transaction remain embedding obligations. A
changed/withdrawn state stays unresolved. The actual loaded-DLL probe and ABI
marshalling must be checked separately from an in-process endpoint.

A shared writable checkout, separately named executable, successful callback
shape or public model label supplies no blind-review, isolation or human-origin
authentication claim. Substantive review must preserve the exposure limitations
below rather than relabeling this work as producer-blind.

## Required semantic scope and non-claims

- Retain complete original-source binding, exact partitions/descriptors,
  all cold declarations, imports/signatures, operations and sites. Reconstruct
  complete linked/word/site/origin/target bytes and check fixed runtime envelopes,
  not just reachable code or terminal values. Do not execute candidate native
  code in a checking path. Original snapshots survive final package checking;
  equal wrong generations cannot become a trusted stage zero.
- Typed execution retains exact arithmetic, resource identities, grants,
  initialization, lifetime, transfers, ordered effects, faults and completed
  logical time. Separate monitored/native decoding and execution remain separate
  from original-source control flow. Every event and terminal tuple is checked;
  transport buffers are not a sampling exemption. EOF, I/O and first divergence
  remain distinct.
- Finite checking covers all 65536 inputs and required paths/outcomes, including
  cold instruction validation. Every retained proposal is checked before winner
  selection. Original logical return time and post-execution cost are different
  quantities; a slower valid retained alternative is not itself a semantic fault.
  Pinned baseline failures are not bypassed by silent exclusion.
- UM-S selected jobs check only their exact original source, explicit model and
  schedule. Named run/2 roots do not erase the declared main or cold functions.
  Foreign-procedure relations, arbitrary contract predicates, atomic permission
  publication, universal refinement/progress and physical effects are not proved
  by one observed grant/effect trace. A job cannot grant private module ABI rights.
- Device/surface applications require the externally selected complete player;
  clients require the externally selected descriptor. Nil/unbound required
  selections fail closed. Original flat-tree inventories, complete runtime/CPU
  expansions, shaders, plans, payloads, PE bytes and occurrence maps remain bound.
  Training replays and canonical feedback/branch counts are semantic placement
  evidence only; native observation streams and successful producer exits remain
  separate inputs. No physical performance credit follows from those counts.
- The read-only `application-feedback` route checks only the separate export in
  the public [optional editor-binding contract](../../progress/provisional/self-host/compiler-01/work/TARGET.md#optional-device-editor-binding-tramelocal-review1).
  The full ordinary application check comes first; editor bytes are independently
  selected opaque data and every exported byte must match the unique permitted
  transformation. It does not launch/install an editor, grant consent, transfer
  a frame or alter the original eleven-member product.
- Web normative HTML/adapter byte equality is a baseline identity premise, not
  JavaScript/DOM correctness, service authority or host liveness. The private
  guarded wide representation needs a separate reachable-range argument for
  unrestricted UM-S equivalence. Actual Wasm execution checking is not a general
  Wasm validator. SPIR-V type/dominance validation remains a separate Vulkan
  validator premise; no physical GPU/display behavior is established.
- Proof kernels establish supplied formal judgments only. The caller must
  authenticate the entire original problem and regenerate complete goals; an
  empty/arbitrary goal list does not prove a human objective. Finite-progress
  APIs need independently derived complete transition products, including safety,
  deadlock, pending exits, fair continuation and fresh witness replay. A supplied
  closed flag or finite graph cannot discharge unmodeled infinite-state or
  environmental obligations. Unknown rules/versions and exhausted bounds remain
  unresolved, never positive proof.
- Scope observations retain the general original and exact captured order and
  multiplicity; guarded specialization still needs both full-domain guard arms
  and the verified fallback. Preview proves exact template/substitution transport,
  not source equivalence, rendering or host W1 approval. Library, hardware,
  historical-vector, corpus and raw-trial campaigns remain public development
  observations, not live admission, hidden-trial evidence or physical measurement.

Inventory, pair, adversary and immutable closure entries return technical
evidence only. Exact mathematical agreement, complete stage streams and compact
transcripts do not authenticate human intake, meaning, alignment independence,
registry facts, charges, audit roles or signatures. Opaque attachments are bound
and retained without being executed. Earlier historical contracts cannot prove
earlier execution/grounding when their subject streams are absent. The healthy
UM16 circuit/fault exclusions remain explicit, not unimplemented claims credited
by a successful numeric check. Every release obligation remains separate.

## Block replay trust and scope

Only the two build interpreters and the recovery control executable
select the [block adapter](../host/replay_blocks.trame) and its
[stream predicate](../host/replay_stream.trame). These are additional
reviewed host dependencies. They compile internal step templates from
the independent typed source decode, never a submitted executable, map,
event stream or candidate word stream. The templates and their x64
encoding are trusted implementation code, not a proof of the interpreter.
The host only invokes its own bounded code, written into private
read/write pages, changed to execute/read and instruction-cache flushed.
There is no writable executable mapping. Allocation counts against the
host budget. No code pages, native continuations or predicates survive
the invocation. If the OS prohibits this tier, execution uses the
reference interpreter. The separate differential controls require the
tier, so a fallback cannot silently qualify it.

The fast path is limited to fresh, canonical build VMs with the usual
frame, transfer and register limits, no tracing extension and a counting
or comparing sink. Scalar bailouts resume at the same original word;
flow, terminal and budget boundaries can resume the reference loop.
The comparison transport can run ahead by one bounded event block.
Only the first refusal or a fully sealed stream is externally observable.
On divergence or I/O error the private execution state is discarded,
not resumable, inspectable as a verified prefix, or publishable. The
build comparison CLI returns no VM, effects or partial product.

Equal-generation checking reuses a full semantic verdict only inside
one call, for the same retained originals and selections, after exact
comparison of all member names and bytes including the manifest. Each
directory, identity and snapshot is still checked. Changed subjects take
the full checking path before difference reporting.

## Control and privacy boundary

Dedicated Trame controls use independently authored public subjects and explicit
non-image contracts. Development fixture constructors may reuse this independent
checker's own primitives; that does not make them an additional independent
verdict. They are excluded from production service/DLL and verification closures.
Public inert signature bytes are not signing material or authenticated events.
Scripted callback success used to reach a negative freshness case does not prove
signature validity, a real backend, approval success or trial admission.

Controls with output paths require fresh caller-private locations. Authorized
mutation controls preserve each original at a fresh evidence path, verify its
identity there and retain both versions; they have no implicit cleanup or
production mutation permission. A pinned actual-module probe is required where
the contract calls for DLL loading. The lead owns that host adapter and the
subsequent protected-provider integration check.

Keep hidden inputs and answers outside the shared checkout under their required
access controls. Public fixture labels, developer expectations and historical
receipts are not hidden answers and never become admission dependencies. No
browser/UI automation, image tests, captures, pixels, visual hashes, image
encoding tests/fixtures/metadata or physical device automation were introduced
by this documentation slice. Native instruction bytes and textual preview
transport are non-image subjects.

## Retained historical evidence and negatives

The complete chronological record is preserved, without copying its long C++
recipes into the current route:

- [Original recovery implementation and controls at d256b731e7f9cc6537f6160c86b1f401697ec36e](https://github.com/Ryd-rb/Trame/tree/d256b731e7f9cc6537f6160c86b1f401697ec36e/bootstrap/recovery),
  [original README](https://github.com/Ryd-rb/Trame/blob/d256b731e7f9cc6537f6160c86b1f401697ec36e/bootstrap/recovery/README.md)
  and [original trust record](https://github.com/Ryd-rb/Trame/blob/d256b731e7f9cc6537f6160c86b1f401697ec36e/bootstrap/recovery/TRUST.md).
- [Immediately prior README at 1f9e462c25aea5b45285da14e2905f32942b5b9a](https://github.com/Ryd-rb/Trame/blob/1f9e462c25aea5b45285da14e2905f32942b5b9a/bootstrap/recovery/README.md)
  and [trust record](https://github.com/Ryd-rb/Trame/blob/1f9e462c25aea5b45285da14e2905f32942b5b9a/bootstrap/recovery/TRUST.md).
  These retain exact public pins/lengths, command/wire/C ABI details, private
  capacities, normative/manual references, failed attempts, authorized reads and
  each source-only continuation's unbuilt/unexecuted status.

The historical C++ root was built independently with MSVC, its standard library
and the Windows loader/OS, not with the compiler under review. That was an
explicit historical trust route. It is not the current Trame build route and
must not be carried over as an independence property of the shared host emitter.

### Reported past runs — exact historical subjects only

The following summarizes lead-reported public development evidence in the prior
record, not new measurements or replacement-checker results:

| Historical subject | Reported evidence and retained failures |
|---|---|
| 2026-12-24 frozen waves `cd2cf74`, `d3d4b70`, `1e590543`, `fb45a42d`, `d6c8fb62` | Libraries completed 513722 calls and 37647152 logical ticks; the second wave completed 31 of 32 broad families, with 705 source conditionals and 1202 witnessed outcomes. Subsequent waves exposed source/migration framing, RV joint evidence, fixed-point framing, per-byte comparison overhead, a broad-control `cuts` name collision, duplicate-site indexing and original-time/post-cost confusion. Corrections and their authoring freezes are recorded separately. |
| `38d482a31bf9d7e7791bc1f37767c46226208dfe` (checkpoint 43) | 33 independent control families, failures 0; both 250-module C0–C3 chains plus confirmed replay; all eleven members matching across ten directories; 12647390553 completed steps per self-build. Programs, Install, Device and separate measurements were reported passing on that exact revision. |
| `83ca45aaf1280d9e0c2594ee86844224d6da7cda` | First reported clean public run after the old bridge's retirement, using a fresh detached checkout without development language tools on PATH and MSVC 14.44/SDK-built roots. The report includes full chains/replay, 33 controls, installed rebuild, ten-directory comparison, five application comparisons, Device and separate Measure. Separate checks found retirement-marker whitespace and native-root timestamp-field differences for later correction. |

These runs used the historical checker/root route. They do not validate changed
Trame checker sources or command coverage, establish parity, or discharge
protected review/admission/release. Later “unexecuted” paragraphs in the archived
record describe their own source checkpoints, not a retraction of earlier
revision-bound runs. Conversely, an earlier successful run is not evidence that
a later correction or source port has run. Retain both positives and negatives.

### Source exposure and reference limitations

The archived disclosure remains applicable to the scope of any independence
claim; the implementation-language change does not erase it:

- A designated arity-table read also exposed three adjacent canonical-spelling
  arms. A reserved-name read exposed adjacent legacy graphics math, lane,
  broadcast and word-read helpers. The graphics checker predated the latter
  read, but the originating worker cannot supply a strict producer-blind graphics
  review.
  Both accidental overlaps were reported; no general producer access followed.
- Public RV interface examples exposed demonstration bytes/digests, recorded as
  unused in the replacement. Explicitly authorized wire-input builder reads
  were limited to `Get-RegionFile`, `Add-RegionText` and `New-RegionRequest` in
  the historical RV harness, not its producer or checker implementation.
- After independent campaigns were written, authorized diagnosis read the public
  hardware and sparse-minimum input subjects, informing FIFO-after-flip and
  sparse-construction read/write-grant corrections. The hardware campaign retained
  357 successful calls and 32 explicit flips. Completion before submit, stale or
  wrong-device tickets, initialization and ownership refusals were not weakened.
- Later authorized public clock/sample, migration, RV/fixed-point subjects and
  the pinned `bootstrap/rivo/sys/emit.trame` fragment subject were read. The last
  is an explicit source exposure, not a source-blind fragment-review basis. Earlier
  “not opened” notes in the chronological record precede that authorization.
- The immutable public eighteen-case compiler batch and its receipt were read
  with explicit permission for the separate corpus exercise only. Its recorded
  expectations do not select original compiler inputs or enter admission. Public
  historical diagnostics and fairness classifications were exposed as input data;
  independent executions/paths/witnesses, not those labels, supply checks.
- Reviewed normative Web adapter/HTML bytes were explicit baseline inputs, not a
  browser semantics proof. The original put subject was read as public source
  input. Prior blanket exclusions of producer implementations/test bodies must be
  read with these specific disclosed exceptions and dates, not as strict blindness.
- An independent source review found the retained C++ AArch64 MOVZ mask ignored
  a reserved halfword bit; the Trame decoder/refusal control was drafted to reject
  that undefined 32-bit encoding. The retained C++ was not changed by that finding.
  It was not a tested result at its authoring freeze.
- Historical ISA consultations include official RISC-V RV32I/RV64I 2.1, Intel
  SDM version 093, mirrored Arm aarchmrs2024-12, SPIR-V and Wasm integer/core
  references. The official latest Arm landing page yielded no readable content;
  the residual manual-version gap and absence of processor-errata/physical claims
  remain explicit. Full source/version links are retained in the archived README.

### Runtime, storage and diagnosis caveats

The comparison buffering correction was motivated by the lead's existing frozen
CDB samples/linker map locating `istream::get`, tied `ostream::flush` and
`EventSink`. It was not justified by a new timing claim. Counted 64 KiB input
preserved valid prefixes, delayed EOF/I/O state and first divergence while all
source events were reconstructed. No new throughput or CPU-reduction measurement
was established at that source checkpoint. An uncertain current runtime fix
still needs profiler/debugger evidence from the appropriate frozen inputs.

The prior record also gives source-derived storage bounds, not measured peaks:
512 MiB each for startup arena/readiness, and 402656768 bytes for ordinary
compiler replay region 2..9 data plus initialization, before parser/IR, retained
sources, descriptors, allocator capacity and frame storage. Whole-block frame
vectors can exceed the active-slot semantic count. A roughly 3.13 MiB padded
250-module partition or exact 4 MiB source boundary does not show that actual
IR, code, sites, executable outputs or frames fit. Pure and monitored/scheduled
module limits are distinct; no profile is enlarged by a source-size observation.
The host profile has its own heap/packet bounds, not a new replay success claim.

A reported 12.65 billion instructions fits the old 100-billion fuel grant, but
even eight bytes per instruction implies about 101.2 GB for a complete stored
stream, before memory records. Streaming bounds do not establish feasible
elapsed time or available memory. Preserve exact-source/source-output grant,
fuel, initialization, first-fault, first-divergence, partial-write and final EOF
controls. Allocation or bound exhaustion remains unresolved. Separate timings
from builds/profilers and distinguish logical counters from physical metrics.

## Next evidence boundary

Complete all independent implementation and regressions before running the
lead's frozen batch. Bind generated/embedded sources, features, callers,
independent checker closures and exact integrated artifacts. Record every
attempt's input identity, command/settings, start/end/stage durations, exits and
first failures; isolate writable outputs, collect failures, batch fixes, rerun
affected dependents and join every job. Preserve required non-image gameplay/RNG,
geometry, lifecycle, allocation, ownership and replay controls. No successful
build substitutes for replay or independent obligations.

Keep current runtime/build, notices and brief instructions separate from scratch,
logs and historical evidence. Only the lead may retire owned historical code or
regenerable outputs after the required evidence and exact-artifact checks. This
record authorizes no cleanup, external action, configuration change or release.
