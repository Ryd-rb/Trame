# Trame

[AGENTS.md](AGENTS.md) is the unchanged implementation contract. Read it on entry or recovery with START_HERE.md. Reuse it while current. Preserve its authority, ownership, independent verification, handoff and evidence requirements.

**Trame AI SDK:** For writing, debugging or testing Trame, open
[sdk/SKILL.md](sdk/SKILL.md) first (Codex skill `$trame`). Read only the
cards for this task. For tests use [testing](sdk/cards/testing.md);
`trame-ai test sdk/examples --coverage` runs the example with the SDK
CLI. If absent from PATH, check for a reviewed local build at
`private/Trame-AI-1.2/trame-ai.exe` or see [SDK setup](sdk/README.md).
Use current compact source, not
the historical JSON examples or retired build commands. This is separate
from implementing the compiler or accepting work orders.

**Graph first for all Trame development agents.** After required startup reads,
use the [local graph](DEVELOPMENT.md#local-model-context) before broad searches.
The lead checks the shared snapshot once per revision or changed input set
(`private\graphify.exe check private\graphify-out`), builds a fresh one if
missing/stale and gives workers the path. Start with `search` or `query`
(1024 bytes); use exact language terms such as `for`, `>>>` or `lowering`
for concept results. Follow `links` and `show` only for relevant IDs. Check live
sources for edits, untracked work and verification. Graph hits are hints,
not authority. If unavailable, incomplete or outside your permitted scope,
use scoped source reads instead. Never give a whole-repo snapshot to an
isolated checker, blind reviewer or worker restricted to a subset of files.

**Optimization default: start with Rust and LLVM.** Before designing a new lowering, read the matching open-source `rustc` and LLVM passes and inspect optimized machine code for equivalent work on the same target. Match Rust's code quality wherever Trame's guarantees allow, then look for ways to beat it. Explain necessary differences. Preserve exact faults, fuel and traces. Verify independently and benchmark fresh, changing inputs in both run orders with answer reuse off.

Plan verification from actual inputs including generated and embedded sources, features, callers, independent checkers and final replay. Check native VM changes standalone and embedded, especially bootstrap/rivo/front.

Freeze each substantial batch. Start independent checks together within CPU and memory limits, likely integration failures first. Isolate writable targets, caches, temp files and logs. Preserve single-thread requirements. Record dependencies or resource limits behind serialization or earlier checks. During verification review, collect evidence or work independently without touching frozen inputs. Isolate timings from builds and profilers.

Log each attempt’s input identity, command, settings, start/end, stage durations, exit status and failure diagnostics. Investigate sustained delays with evidence. Batch fixes. After changes rerun affected checks and dependents. Reuse only results bound to unchanged inputs and tools. Join every job and verify exact integrated artifacts before success, push or cleanup. See [scheduling](DEVELOPMENT.md#verification-scheduling).

- Before committing to the public repository, follow [the privacy checks](CONTRIBUTING.md).
  Use a public alias and GitHub noreply address. Keep personal contact details,
  account names, machine paths and unsanitized logs out of new changes and Git metadata.
