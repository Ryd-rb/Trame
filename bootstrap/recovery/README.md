# Independent recovery checker — Trame

**Current path: Trame sources and Trame host tools only. This guide is
not a parity, acceptance or release result.** The checker lives in
[trame/](trame/). Historical C++ build recipes and results are archived below;
they are not instructions for building or qualifying the replacement.

## Build and verification route

Use [clean reconstruction](../verify/README.md) for the integrated campaign and
[the host profile](../host/PROFILE.md) for source authority, startup provenance,
program selection, packets and cross-building the startup tool. Follow
[verification scheduling](../../DEVELOPMENT.md#verification-scheduling): finish
implementation and regressions, freeze the complete inputs, then build/check
with isolated destinations and logs. Do not refresh bindings during a build.
The lead owns integration, execution, evidence and any retirement decision.

From the project root, with independently bound `start.exe` and `campaign.exe`
beside one another in a private directory, the integrated route is:

```text
campaign All --session fresh01 --start-pin STARTUP --jobs 2 --vocabulary FILE
```

For staged diagnosis, use another fresh session:

```text
campaign Prepare --session fresh02 --start-pin STARTUP --vocabulary FILE
campaign Controls --session fresh02
campaign Recovery --session fresh02
campaign Programs --session fresh02
campaign Install --session fresh02
```

`STARTUP` is the independently obtained lowercase SHA-256, not a digest copied
from an unverified candidate. The reconstruction guide describes
`start build campaign PRIVATE/campaign.exe` and
`start check campaign PRIVATE/campaign.exe`; a self-check does not independently
establish startup or driver provenance. The source-only migration must pass its
own complete frozen batch before results may be recorded. These command
spellings are not a report that this revision has run them.

There is no current MSVC, Rust, Cargo, Node, external assembler or linker build
route for these checker sources. The initial Trame startup/compiler, shared
host adapters, Windows loader and OS remain explicit trust inputs. Repository,
signature, storage, SPIR-V validation and physical-device stages have their
separate prerequisites in the reconstruction guide. See [TRUST.md](TRUST.md):
independent checker authorship is not an independent proof of the shared host
emitter, and two binaries are not a protected role boundary.

## Development, verification and controls

| Entry | Permitted role |
|---|---|
| `recovery` | Full development runner: original-source interpretation, snapshots, fresh reconstruction outputs, event generation and explicitly selected public exercises, as well as read-only checks. |
| `recovery-verify` | Separately selected verification-only source closure: read-only checking, bounded replay and stream comparison. It must refuse freeze, reproduce, bootstrap/produce, event-file generation, host reconstruction and raw development exercises/trials. |
| Dedicated Trame control entries | Development regressions, with their own source closures and caller-selected private outputs where required. They are neither installed admission authorities nor verification dependencies. |
| Inventory, pair, adversary, closure and approval entries | Separate process/embedding contracts; technical results do not authorize release. Approval uses authenticated protected-host callbacks, not a CLI-selected authority. |

Use the manifest-selected programs through the host/campaign routes, not the
old `cl` recipes or a flag applied to a producer build. The common control
entry is [control_main.trame](trame/control_main.trame); the verification entry
is [verify_main.trame](trame/verify_main.trame). There are additional dedicated
controls for bindings, historical inputs, proofs/progress, UM-S, hardware,
libraries, native monitors/RV, Web, compute, graphics, devices, clients,
surfaces, application bindings, closure and
approval. Do not substitute a historical family count for the selected current
source closure. Scope and preview controls exercise semantic/text transport
only. No automated image tests, captures, pixels, visual hashes, image fixtures
or browser/UI automation belong in this route.

Controls with `NEW_OUTDIR` require an explicit fresh private directory and
preserve diagnostic evidence rather than cleaning it implicitly. Actual DLL
controls must select and pin the loaded module; an in-process callback probe
cannot substitute for that check. Public signature placeholders are inert.
Only the protected host can establish real backend/authentication premises.

## Integrated read-only interfaces

The following spells the integration contract, including the application and
surface routes. It is not a tested support
matrix. Pending or unsupported profiles must fail closed, never fall back to
historical code, accept a nil required binding or credit an old receipt.
Replace `recovery` with the separately built `recovery-verify` only for admitted
read-only commands.

```text
recovery words SOURCES LENGTHS LINKED CODE SITES
recovery target SOURCES LENGTHS EXE MAP ORIGINS
recovery compare SOURCES LENGTHS
recovery um16 SOURCE BINARY
recovery w1 SOURCE WASM
recovery m2 PROFILE SOURCE CODE
recovery check PACKAGE [PLAYER-OR-CLIENT.TRC]
recovery check SOURCES LENGTHS LEGACY-DIRECTORY
recovery check-bound SOURCES LENGTHS INPUT.TRC PACKAGE [PLAYER-OR-CLIENT.TRC]
recovery source-bound TARGET SOURCE PRODUCT [--job JOB] [--image IMAGE] [--plan PLAN] [--module MODULE]
recovery generations compiler.trc FOLDER1 FOLDER2 [FOLDER...]
recovery generations-bound SOURCES LENGTHS INPUT.TRC FOLDER1 FOLDER2 [FOLDER...] [--binding PLAYER-OR-CLIENT.TRC]
recovery compare-packages SOURCES LENGTHS INPUT.TRC LEFT RIGHT [PLAYER-OR-CLIENT.TRC]
recovery source-v2 SOURCE
recovery syntax SOURCE
recovery migration OLD NEW
recovery kernel-source SOURCE
recovery kernel-correspondence SOURCE EXPANDED
recovery finite-source SOURCE FUNCTION BOUND...
recovery finite-kernel SOURCE EXPANDED FUNCTION BOUND...
recovery graphics SOURCE SPIRV
recovery device-source SOURCES LENGTHS PLAYER
recovery device SOURCES LENGTHS PLAYER APP_PAYLOAD
recovery surface-source SOURCES LENGTHS PLAYER
recovery surface-correspondence SOURCES LENGTHS PLAYER LINKED
recovery surface SOURCES LENGTHS PLAYER LINKED APP_PAYLOAD
recovery surface-predicates SOURCES LENGTHS PLAYER LINKED
recovery surface-witness SOURCES LENGTHS PLAYER LINKED GRAPHICS
recovery surface-trials SOURCES LENGTHS PLAYER LINKED GRAPHICS
recovery application-bound DIRECTORY PLAYER DESCRIPTOR PRODUCT
recovery application-training SOURCES LENGTHS DESCRIPTOR PLAYER LINKED FEEDBACK
recovery application-target SOURCES LENGTHS PLAYER LINKED EXE MAP ORIGINS
recovery application-feedback DIRECTORY PLAYER DESCRIPTOR PRODUCT EDITOR EXPORTED
recovery systems-source SOURCES LENGTHS [JOB]
recovery systems SOURCES LENGTHS JOB RESULT EVENTS [DESCRIPTOR]
recovery systems-compare SOURCES LENGTHS JOB RESULT [DESCRIPTOR]
recovery rv-bundle DIRECTORY
recovery rv-request REQUEST DIRECTORY
recovery derivation PROBLEM GOALS DERIVATION
recovery scope observe CONTRACT SOURCE VALUES
recovery scope batch CONTRACT SOURCE VALUES WORKER MAP
recovery scope guarded CONTRACT SOURCE VALUES WORKER MAP
recovery preview TEMPLATE PROGRAM.WASM HTML
recovery web-rules-source SOURCE
recovery web-rules-guards SOURCE
recovery web-rules-correspondence SOURCE EXPANDED
recovery web-rules-wasm SOURCE EXPANDED WASM MAP SITES
recovery web-module-source APP MODULE
recovery web-module-wasm APP MODULE WASM MAP SITES
recovery web-module-replay APP MODULE WASM MAP SITES RECORDS.TRC
```

`compare`, `systems-compare`, `surface-predicates`, `surface-witness` and
`surface-trials` consume their corresponding binary observation stream on
stdin. Require exact completion/EOF and separately require successful producer
exit; a matching failed run is not a successful build. Preserve the first
source/transport divergence and both process exits.

### Original bindings and applications

Select originals outside the candidate package. Source manifests retain order,
positive exact partitions, complete file pins and earlier-provider/signature
binding. Options are explicit, nonrepeated and target-specific; job absence is
not an implicit null job. Flat original directories have a closed inventory;
normalized, case-folded and physical aliases, linked/nonregular files, surplus
members and original/option paths inside the product are refused. Retain bytes,
identities and inventories through final revalidation. A product cannot become
its own original at the last check. Unselected package checking remains only
where that profile needs no external selected binding.

Device and surface checks require the separately selected complete player;
client checks require the separately selected client descriptor. Nil is not a
player default. `application-bound` selects only the descriptor-named main,
ordered kernels, shader, optional surface guide and explicit player from a
private flat tree, then checks the exact descriptor, partition and complete
package. A payload-only check is not a PE/container check. Surface correspondence
must check the full CPU expansion in the complete selected runtime, not merely
a function count. Surface payload checking also binds the canonical plan,
graphics and predicates; predicates, gameplay witnesses and trials remain
separate required native observations.

Training replays init/bench on reset states, compares original CPU with the
serialized expansion, signed sums and every CPU branch in word order, and
compares the complete canonical feedback record. Mode 1 supplies the original
`trame.training/1` descriptor and captured stdout as FEEDBACK. Mode 2 supplies
`trame.feedback/1` in both descriptor/feedback positions; the launcher separately
checks exact `training matched` plus LF. Counter-bearing or tuned placement,
full map and complete PE remain checked. Counts justify placement only, not a
physical speed claim.

`application-feedback` is read-only checking of a separate development export,
not editor installation, execution, consent or transfer authority. It first
requires the complete original `application-bound` check for target 10 with the
review-capable selected player. EDITOR is independently selected opaque whole
file bytes, 1..2097152 bytes. EXPORTED must equal the original checked PE with
only the exact editor section, plan and service-table changes permitted by
[Optional device editor binding](../../progress/provisional/self-host/compiler-01/work/TARGET.md#optional-device-editor-binding-tramelocal-review1).
Check every byte; an ordinary/unextended product or substituted editor fails.
Keep the original eleven members unchanged. Actual interaction and consent are
separate host/person obligations; this checker performs no image operation.

## Guarantees and limits to retain

- Decode and type every original declaration, cold operation, source site and
  branch. Reconstruct linked bytes, TCODE, sites/origins, maps and complete
  target envelopes independently; do not resolve original names from candidate
  maps or execute candidate native code. Fixed services, headers, imports,
  relocations, unwind records, holes and padding remain checking inputs.
- Original-source execution retains typed results, exact wide arithmetic,
  grants/identity/lifetime, alignment, per-byte initialization, ordered effects,
  transfers, faults and completed logical ticks. Streaming comparison checks
  every event and terminal tuple with bounded storage, not sampling.
- Finite UM16/W1/M2 checking retains all 65536 inputs, cold bytes, full state,
  source paths, outcomes and witnesses. Check every retained M2 proposal and
  every pin/map; original logical return time is not post-execution cost.
  Select a winner only by the declared size/aggregate-cost rule and stable ties.
- Each generation is fully checked against retained external originals before
  comparing every package member, including the canonical manifest. Compare
  2..10 distinct directories; equal wrong output is still wrong. Revalidate
  snapshots and directory closure before reporting agreement.
- UM-S checks cold types/effects and exact linear/dyadic transfers, ownership,
  tasks/channels/cells, selected model/schedule, cancellation, DMA completion
  versus visibility and ordered port observations. A run/2 named invocation
  does not erase the declared main or unused code. Exhaustion is unresolved;
  observed grants/effects do not prove universal refinement or progress.
- Web, compute and graphics checks retain complete source/expansion/target
  bindings, actual-byte replay where specified and explicit private bounds.
  Exact normative HTML/adapter identity is not a proof of JavaScript/DOM or host
  liveness. Vulkan SPIR-V validation is a separate premise; no physical GPU or
  browser behavior follows from this checker.
- Derivations check every inference and exact root under explicit node/work/
  integer bounds; unused or malformed nodes fail and unknown rules remain
  unresolved. A supplied goal list cannot authenticate or completely formalize
  a human objective. Finite-progress analysis needs an independently derived
  complete graph, safety/deadlock/pending-exit checks and fresh fair-witness
  replay; no finite graph discharges unmodeled infinite-state obligations.
- Scope retains the universal original and checks exact capture order,
  multiplicity, restricted maps, membership and fallback. Preview checks exact
  template/substitution transport only, never rendering. Public historical
  vectors, raw trials and library/hardware models are development evidence,
  not live admission authority or physical measurements.

The full runner also retains `freeze`, `reproduce`, `bootstrap`/`produce`,
`events`, `host`, `exercise`, `trials`, `historical`, `libraries` and `hardware`
as development routes. They are not permission to generate products through
the verification-only entry. Fresh outputs are create-new, complete written
bytes are reread, and a partial/failed output must never be treated as a checked
package. Raw trials report observations, not expected-verdict comparisons.
Separate inventory/pair/adversary/closure outputs remain technical and
non-releasing; approval is callback-only, without signing or publication.

## Diagnosis, evidence and delivery

Record the exact frozen revision/diff, generated and embedded inputs, tool
identities, profile/features, command/settings, start/end and stage times,
exit and first failure. Join all jobs. Preserve failing source/stream offsets,
partial-I/O prefixes and negative cases; collect independent failures before a
batch fix and rerun affected checks/dependents. No result transfers to changed
sources or tools. Diagnose uncertain runtime fixes with profiler/debugger
evidence; isolate timings from builds/profilers and do not infer speed from
allocation bounds or event counts.

Unsupported/version/resource outcomes stay unresolved, not passes. Distinguish
EOF/truncation/suffix/divergence from I/O failure, and source faults from host
failures. Source size does not prove generated outputs fit their grants.
Revalidation is not an atomic filesystem lock: callers must protect private,
quiescent inputs and outputs against concurrent writers for the whole run.
See the [trust record](TRUST.md) for retained findings, resource caveats and
historical evidence. After verified delivery keep only current runtime/build,
notices and brief instructions; preserve logs, receipts, controls and scratch
separately. Retirement/cleanup remains lead-owned and bounded by repository
rules, never an implicit action of these instructions.

## Historical C++ instructions and evidence — not current build routes

The complete text is preserved in Git rather than duplicated here. Use a full
clone for offline inspection, or the exact revision links below. Restore any
historical experiment outside the current checkout; never mix its inputs,
checker roots, products or receipts into a current result.

| Record | Exact historical subject |
|---|---|
| Original implementation, build recipes and controls | [Recovery tree at d256b731e7f9cc6537f6160c86b1f401697ec36e](https://github.com/Ryd-rb/Trame/tree/d256b731e7f9cc6537f6160c86b1f401697ec36e/bootstrap/recovery), [README](https://github.com/Ryd-rb/Trame/blob/d256b731e7f9cc6537f6160c86b1f401697ec36e/bootstrap/recovery/README.md), [trust record](https://github.com/Ryd-rb/Trame/blob/d256b731e7f9cc6537f6160c86b1f401697ec36e/bootstrap/recovery/TRUST.md). |
| Immediately prior documentation, full command/ABI descriptions, chronological drafts and negative evidence | [README at 1f9e462c25aea5b45285da14e2905f32942b5b9a](https://github.com/Ryd-rb/Trame/blob/1f9e462c25aea5b45285da14e2905f32942b5b9a/bootstrap/recovery/README.md), [trust record](https://github.com/Ryd-rb/Trame/blob/1f9e462c25aea5b45285da14e2905f32942b5b9a/bootstrap/recovery/TRUST.md), [checker tree](https://github.com/Ryd-rb/Trame/tree/1f9e462c25aea5b45285da14e2905f32942b5b9a/bootstrap/recovery). |

Those records include MSVC commands, historical C ABI layouts, exact private
wire/resource limits, public source/vector identities, manual references and
lead-reported C++-root campaign results. They retain their original scope and
limitations; they neither validate the Trame replacement nor establish parity,
strict producer blindness, protected review, admission or release.
