# Trame development checkout

**Mandatory testing rule** — [Batch changes before testing](AGENTS.override.md#batch-changes-before-testing). Finish all work that can proceed before running the checks together. Group follow-up fixes the same way. [Run independent verification in parallel](#verification-scheduling) and continue useful work while it runs.

**Standing owner rule** — Minimize the total tokens needed to produce a correct, independently checked result. Apply [Decision 0007](progress/0007-token-efficiency.md) to every change, including Trame code, proofs, agent inputs, responses, diagnostics and retries. Keep every guarantee and exact artifact binding.

Start with [Trame 1.5 source and records](COMPACT.md) and [Decision 0001](progress/0001-compact.md). The owner replaced JSON across every live Trame format. The original delivery and coordinator records remain historical data. Accepted components and current transfer obligations are tracked by the journal. During migration, all reopened components require fresh acceptance. Never issue old JSON records to a current service, silently convert approved inputs or credit an old approval.

This checkout started with the Trame Astra 6.3 archive at commit `c39c94f`. Its SHA-256 is `920ae07dbbbab4fd92b44f3c331a67e99b651f12fd7fd4ff9f7c2eb6d14771dd`. The shipped README describes that starting point. Use the commands below for the current toolchain. Historical review needs a full clone with those objects available.

See [integer compute and device graphs](bootstrap/gpu/COMPUTE.md) for the `!c2` and `!d2` development profile, its Vulkan example, safety limits and checks.

## Resume

Follow [Decision 0004](progress/0004-trame-bootstrap.md) and [Decision 0009](progress/0009-self-hosting.md). Read [ASTRA_PROMPT.txt](ASTRA_PROMPT.txt), [the repository rules](AGENTS.override.md), [AGENTS.md](AGENTS.md), [START_HERE.md](START_HERE.md), [the language guide](design/GUIDE.md) and [the session handbook](handbook/SESSION.md). The lead is the sole journal writer. Use PowerShell 7.5 and Git for current coordination. The coordinator keeps its historical JSON records. Trame inputs and service messages use compact records.

```powershell
git status --short --branch
./tools/Session.ps1 status
./tools/Session.ps1 provisional list
./tools/Session.ps1 brief self-host
./tools/Session.ps1 brief bootstrap-audit
./tools/Session.ps1 dispatch waves
```

The journal is the source of the current task state. Check active ownership, each recorded next action, pending review reports, dependencies and unfinished provisional reservations before editing. Inspect the requested work order with `./tools/Session.ps1 brief ID`. A changed shared source pin requires reopening its consumers just as a changed submitted task does. Prior reports, failed cases, submissions and corrections remain in Git. Never reset a working ledger to the archive copy.

The [compiler source](progress/provisional/self-host/compiler-01/work/README.md), [ordered input list](compiler.trc) and [command inventory](progress/provisional/self-host/compiler-01/work/COMMANDS.md) describe the public development toolchain. Use a draft branch for unfinished work. Keep the independent checker under its own author. Never supply that author with a producer implementation or expected verdict.

`./tools/Project.ps1 sources` checks the compiler and service-free
client lists and their embedded runtime identities. To edit a source set,
keep its dependency order explicit. Use a quoted 64-digit zero digest as
a placeholder for a new module. After reviewing the source changes, use
`./tools/Project.ps1 sources -Refresh` to rewrite stale digests. It binds
the client source and length table first, updates the runtime and client
constants in Trame, then records the complete compiler inputs. Review
and commit these changes together. This operation cannot approve any
bytes and is never part of a build. Independent checker pins and
historical receipts stay under their original authority.

## Verification scheduling

Follow the [parallel verification rules](AGENTS.override.md#run-verification-in-parallel-with-useful-work). Finish the whole batch including affected callers, embedded sources, refusal cases, device bindings and replay. Freeze the revision before building. Run independent checks with distinct writable targets, logs and temporary paths. Keep one writer for each session. Run no automated image checks.

Record the commit and any uncommitted diff, toolchain, profiles, features and input identities with the logs. Inspect the first failures while the other jobs continue. A test-only import fix normally needs the affected test configurations. A changed emitter also needs regenerated products and their consumers checked again. When a binding is uncertain, repeat the affected check. A successful build alone cannot replace replay.

## Reproduce

Start in a clean, private checkout on Windows x64. See [reconstruction prerequisites](bootstrap/verify/README.md) for the separate bootstrap and verifier build, signature verification library and shader validator. Choose a new session name for each attempt. The installed compiler emits Windows executables without an SDK, external linker, Rust, Cargo, Node or LLVM.

```powershell
$run = 'run-' + [guid]::NewGuid().ToString('N')
./tools/Verify-SelfHost.ps1 -Session $run -Mode All -Jobs 2
```

The driver builds the independent tools, then schedules Controls alongside Recovery. It binds the original modules, checks C0 before execution and compares each complete C1, C2 and C3 package and its replay. The verifier consumes execution events in order. Separate controls cover rejected programs and altered outputs. Programs rebuilds real applications. Install depends on the preceding results and repeats the self-build with the installed compiler. Keep the reported installation digest outside the kit.

Use the same session for physical checks after application admission. Device requires a suitable GPU, validation layer and presentation session. Run Measure only after successful device checks and after builds, profilers and competing work have ended.

```powershell
./tools/Verify-SelfHost.ps1 -Session $run -Mode Device
```

```powershell
./tools/Verify-SelfHost.ps1 -Session $run -Mode Measure
```

## Native surface development

Use [checked exports](bootstrap/verify/INSTALLED.md) for standalone CPU and GPU applications. The player runs on Windows x64 with Vulkan. Keep the application, kit, output path and evidence separate. Live authorization and device access are distinct from modeling ports or validating shaders.

## Evidence and reviews

For a submitted work order use `./tools/Session.ps1 review-copy ID REVIEWER` once as the assigned independent reviewer. Reproduce the checks using the copied subjects and a target directory under the review copy's `build` directory. Record the exact commands, limitations and decision under `progress/reviews`. Keep the lead as sole journal writer. Provisional code is private development work in the sense of release status. Use public synthetic cases there and never store a hidden trial input, answer, credential or private customer record anywhere in this repository.

The repository uses byte-preserving Git attributes. Normal pushes go to `origin/main`. Retire only named, regenerable builds after the relevant reports and sources are safely upstream and no writer remains. The bounded cleanup script supports a dry run with `-WhatIf`. Retain unfamiliar paths for diagnosis.

## Repository weight

The owner requires sustained low repository size and file count without sacrificing fidelity, verification or unfinished work. Delegate bounded cleanup to one supporting worker in parallel without slowing Trame implementation. Use no scheduled automations for this work.

Use `./tools/History.ps1 check` to validate the 18 closed provisional attempts offline. Their 244 files are held byte for byte in `progress/closed-01.tar.br`. Add `-WithGit` to check the original Git tar at `c77b70571fe0645120ca7ef65b09e8eef4db9742`, including paths, modes and contents. These immutable reservations appear in `./tools/Session.ps1 provisional list`. New work uses a separate attempt.

## Historical replay

`./tools/History.ps1 export -Destination OUT` reconstructs the original design and browser trees from `c39c94f`. `legacy` exports the pre-migration tree at `79a5362`. `restore -Destination OUT -Selection task/attempt` restores a closed experiment from the pinned archive. All three require a fresh location outside any checkout. Archived code is inert data. No command here installs a compiler, issues release permission or changes a prior approval. The full commits must be available locally for historical review.

The [retention record](progress/retirement.json) binds the reference and original approvals. Only those old submissions may draw retired files from Git for digest reconstruction. New claims, edits and reviews cover their own live files. The final [comparison revision](https://github.com/Ryd-rb/Trame/tree/38d482a31bf9d7e7791bc1f37767c46226208dfe) contains the temporary bootstrap and its checks. Use that exact revision in a separate checkout to reproduce the bridge comparison. Older instructions for Rust and Node in evidence, benchmark reports and the frozen handbook refer to their respective historical revisions.

Reproduce each old result with its exact tested revision, full dependency closure, locks and toolchain. The reservation's `claim.base` gives its starting point. Some attempts use historical implementation dependencies and other archived attempts. See [the retained guide](https://github.com/Ryd-rb/Trame/blob/38d482a31bf9d7e7791bc1f37767c46226208dfe/DEVELOPMENT.md#repository-weight) for that mapping. Keep the archive alongside any source export.
