# Trame development checkout

**Mandatory testing rule** — [Batch changes before testing](AGENTS.override.md#batch-changes-before-testing). Finish all work that can proceed before running the checks together. Group follow-up fixes the same way. [Run independent verification in parallel](#verification-scheduling) and continue useful work while it runs.

**Standing owner rule** — Minimize the total tokens needed to produce a correct, independently checked result. Apply [Decision 0007](progress/0007-token-efficiency.md) to every change, including Trame code, proofs, agent inputs, responses, diagnostics and retries. Keep every guarantee and exact artifact binding.

Start with [Trame 1.5 source and records](COMPACT.md) and [Decision 0001](progress/0001-compact.md). The owner replaced JSON across every live Trame format. The original delivery and coordinator records remain historical data. Accepted components and current transfer obligations are tracked by the journal. During migration, all reopened components require fresh acceptance. Never issue old JSON records to a current service, silently convert approved inputs or credit an old approval.

This checkout started with the Trame Astra 6.3 archive at commit `c39c94f`. The archive SHA-256 is `920ae07dbbbab4fd92b44f3c331a67e99b651f12fd7fd4ff9f7c2eb6d14771dd`. The delivered README, handbook, coordination program, design, examples and browser workshop are preserved byte for byte. The shipped README describes the starting point. Use the commands below for current progress.

See [integer compute and device graphs](bootstrap/gpu/COMPUTE.md) for the `!c2` and `!d2` development profile, its Vulkan example, safety limits and checks.

## Resume

For the owner's full self-hosting implementation, follow [Decision 0009](progress/0009-self-hosting.md). It defers the verifier below and all build and test commands until the full implementation and its checks are written.

The [compiler draft](progress/provisional/self-host/compiler-01/work/README.md)
and [command inventory](progress/provisional/self-host/compiler-01/work/COMMANDS.md)
live on `draft/self-host` during migration. The [source list](compiler.trc)
is the input to each generation. Use the [reconstruction campaign](bootstrap/verify/README.md)
for the independent path and the optional temporary bootstrap comparison.
Push draft commits to the draft branch. Keep unverified work off the default branch.

Read [ASTRA_PROMPT.txt](ASTRA_PROMPT.txt), [the repository rules](AGENTS.override.md), [AGENTS.md](AGENTS.md), [START_HERE.md](START_HERE.md), [the language guide](design/GUIDE.md) and [the session handbook](handbook/SESSION.md). Honor the owner's current permissions and testing restrictions. In the persistent checkout, run

```powershell
git status --short --branch
node tools/verify.mjs
node session.mjs status
node tools/provisional.mjs list
```

The journal is the source of the current task state. Check active ownership, each recorded next action, pending review reports, dependencies and unfinished provisional reservations before editing. Inspect the requested work order with `node session.mjs brief ID`. A changed shared source pin requires reopening its consumers just as a changed submitted task does. Prior reports, failed cases, submissions and corrections remain in Git. Never reset a working ledger to the archive copy.

## Verification scheduling

Use the [parallel verification rules](AGENTS.override.md#run-verification-in-parallel-with-useful-work) after completing the implementation batch. A single invocation of `tools/verify.mjs` runs the requested groups sequentially. Start independent groups as separate background commands. Check each result before integration.

For native VM changes that affect all four groups, launch the following command in the background. Select only the affected groups for smaller changes. Use `tools/verify.mjs` directly for one group.

```powershell
node tools/verify-parallel.mjs --native --rivo --rebuild --portable
```

The [launcher](tools/verify-parallel.mjs) runs two groups at a time in argument order. It sets distinct Cargo build directories, limits compiler jobs, records elapsed time and exit status under a fresh `private/verification-*` directory and fails if any group fails. Keep the logs with the source identity and split out slow stages for diagnosis. Run `node tools/test-verify-parallel.mjs` to check scheduling, failure propagation and log retention.

For a change spanning the native VM, kernel and RIVO, start the kernel checks too if there is capacity. Use the existing per-component target directories. Check for a shared `CARGO_BUILD_BUILD_DIR` or Cargo configuration before assuming jobs can proceed independently. Keep RIVO's internal job and test-thread limits. Its private replay needs the freshly built and pinned binaries. Do not start a second writer in a target directory.

| Check | Scheduling constraint |
|---|---|
| `--native` | Included in `--libraries` and `--all`. Run the group once. |
| `--rebuild` and `--portable` | Separate targets. Both compile native source through seed manifests. Keep the final byte comparisons. |
| `--rivo` | The front end includes the VM with a Rust path attribute. Use module-relative imports in shared VM tests so the embedded build resolves the same names. |
| `--rv64` | Shares the portable target with `--portable` and the refinement target with `--hardware`. Order these writers. |
| `--surface` | Includes kernel checks. Use the kernel manifest alone for kernel-only changes. Keep required surface integration checks for changes affecting the player. |

Record the commit and any uncommitted diff, toolchain, profiles, features and input identities with the logs. Inspect the first failures while the other jobs continue. A test-only import fix normally needs the affected test configurations. A changed emitter also needs regenerated products and their consumers checked again. When a binding is uncertain, repeat the affected check. A successful build alone cannot replace replay.

## Reproduce

The reference host uses Node 24, Rust 1.98.1, Cargo and the x86_64 Windows MSVC linker. Each Rust component has its own manifest and lock. The independent checker has its own parser and evaluator. Keep every target directory under the root `.trame-build`. On a new machine provision exact dependencies for each manifest with `cargo fetch --locked --manifest-path implementation/ID/Cargo.toml` before using offline checks. Replace ID with the actual directory name.

```powershell
node tools/verify.mjs --baseline
node tools/verify.mjs --rust
node tools/verify.mjs --libraries
node tools/verify.mjs --rebuild --portable --rv64
cargo run --locked --offline --release --manifest-path implementation/exchange/Cargo.toml --target-dir .trame-build/exchange
```

The baseline runner verifies the frozen handoff, checks restart integrity and runs the permitted reference exercises. The owner prohibits automated image and color tests. This runner omits the reference `test-web` and `test-app` suites in memory. It never writes the delivered scripts. Use this scoped runner in place of unfiltered kit startup or preflight commands. The Rust pass runs formatting checks, debug and release tests and strict Clippy for accepted components and their shared library dependencies. It also runs the public exchange regression once its dependencies are accepted. The library pass runs the same checks for the Trame-written standard library, native bootstrap and matched Rust workloads. Timed runs remain separate so compiler jobs cannot interfere. See [measurements](benchmarks/collections/README.md) for reproduction. Use `--all` for the preceding checks, both compiler rebuilds, the RV64I components, the [hardware lab](benchmarks/hardware/README.md) and the [RIVO compiler and independent audit](bootstrap/rivo/README.md). Run the last two separately with `--hardware` and `--rivo`. The private development launcher requires an exclusive working directory under the ignored private tree.

The [closed linker rebuild](bootstrap/rebuild/README.md) runs two generations with host lowering and checks every UM16 product separately. The [portable compiler](bootstrap/portable/README.md) rebuilds the linker and emitter twice in Trame. A second pair of builds adds the Trame source location generator. Each new executable and table must match every checked byte before running. Both paths replay the same public cases. They establish provisional development results only. The `--rv64` flag checks the independent model, selector, refinement and Trame-generated candidates. Run the separate [cross-process replay](bootstrap/portable/README.md#trame-strength-reduction) to retain both versions of each final code package and the complete checks.

The exchange program reconstructs the public fixture, runs the Rust producer and VM and sends exact subjects to the independent checker process. A successful demonstration reports `refusalVerified +`, `status reject` and `released ~`. It cannot approve or publish a program. No public sample, development signer, scoped task review or synthetic score can count as a fresh autonomous trial. The actual procedure is in [the trial handbook](handbook/TRIAL.md).

The default verifier also inspects accepted components, their shared dependencies and public examples for legacy codecs, runtime filenames and incorrect file headers. Run `node tools/check-compact.mjs` to scan all implementation directories, including unfinished work. During migration this broader check identifies pending components. Actual language behavior is checked separately by the Rust parsers, semantic tests and process refusals.

## Native surface development

For a batch of fixes confined to the native backend and its collection users, `node tools/verify.mjs --native` runs the backend, all collection labs and the benchmark checks together. Use it to resume a library pass when the independent standard library and encoder checks have passed and their inputs are unchanged. Both `--libraries` and `--all` already include this group exactly once.

The shared crate checks collect failures from all test executables in a profile with Cargo's `--no-fail-fast`. Formatting, debug, release and Clippy record their own results. Any failure rejects the group. Review all reported failures together before the next batch.

See the [surface compiler](bootstrap/surface/README.md) for standalone Windows applications and the reusable CPU and GPU development profiles. With the Vulkan SDK, run `node tools/verify.mjs --surface` to opt into their offline compiler tests and the clock sample replay. The SDK is separate from the dependencies of `--all`. These checks leave the release gate and work-order journal unchanged.

## Evidence and reviews

For a submitted work order use `node tools/review-copy.mjs ID REVIEWER` once as the assigned independent reviewer. Reproduce the checks using the copied manifests and a target directory under the review copy's `build` directory. Record the exact commands, limitations and decision under `progress/reviews`. Keep the lead as sole journal writer. Provisional code is private development work in the sense of release status. Use public synthetic cases there and never store a hidden trial input, answer, credential or private customer record anywhere in this repository.

The repository uses byte-preserving Git attributes. Normal pushes go to `origin/main`. Retire only named, regenerable builds after the relevant reports and sources are safely upstream and no writer remains. The bounded cleanup script supports a dry run with `-WhatIf`. Retain unfamiliar paths for diagnosis.

## Repository weight

The owner requires sustained low repository size and file count without sacrificing fidelity, verification or unfinished work. Delegate bounded cleanup to one supporting worker in parallel without slowing Trame implementation. Use no scheduled automations for this work.

Closed provisional originals are retained byte for byte in `progress/closed-01.tar.br`, bound to Git snapshot `c77b70571fe0645120ca7ef65b09e8eef4db9742`. `node tools/history.mjs check` verifies the archive offline, including in a source extraction without `.git`; `check --git` additionally compares the entire original Git tar, including paths, modes and contents. The normal verifier includes the offline check. Missing or changed archival bytes stop verification and provisional coordination. Historical reservations are immutable, appear in `node tools/provisional.mjs list`, and cannot be reopened or reserved again. A new experiment needs a fresh attempt and the normal dependency checks.

The scoped `progress/.gitattributes` omits only those 18 closed duplicate directories from source archives: 244 files and 1,335,127 original bytes. It preserves the compact offline archive, live dependencies and all current coordinator records; ordinary Git checkouts and history still contain every original. Before committing the attributes, preview the smaller export with `git archive --worktree-attributes HEAD`. An export of a committed revision uses that revision's attributes. These rules do not shrink clones or the working tree, and the frozen root `.gitattributes` remains unchanged.

To inspect an original, run `node tools/history.mjs restore NEW-EXTERNAL-DIRECTORY TASK/ATTEMPT ...`. The parent directory must already exist, be canonical and outside Git checkouts; the destination must be new. Restoration rejects links, unsafe paths and overwrites and checks every restored byte. These originals are historical inputs, never automatically live dependencies. Keep active provisional dependencies materialized until their reviewed successors replace every consumer.

An original source snapshot is not a historical test replay. Reproduce in a separate external tree with the complete dependency closure, exact tested Git revision, locks and toolchain. The reservation's `claim.base` records its starting point, not necessarily its final tested revision. Archive-local dependencies include `refinement/cuts-01` to `isa-models/rvmodel-01`, `release/authority-02` to `release/closure-01`, `synthesis/repair-02` to `synthesis/direct-01`, and `tasks/transfers-01` to `symbolic/sequent-01`. Several originals also need the historical `implementation/` dependencies. Preserve the matching Git revision or full offline dependency snapshot; a shallow clone or these source originals alone cannot reproduce those dependencies. Keep the archive alongside any source export.

## Coordination during the self-host migration

The draft replacement tools use PowerShell 7.5 and Git. They share the original journal, reviewer exclusions, provisional reservations and byte bindings. Use one writer. The coordinator's JSON stays confined to project management. The compiler and its service protocol use compact records.

```powershell
./tools/Session.ps1 help
./tools/Session.ps1 status
./tools/Session.ps1 brief self-host
./tools/Session.ps1 provisional list
./tools/Session.ps1 dispatch waves
./tools/Project.ps1 all
./tools/History.ps1 check -WithGit
```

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

During transition keep writing with the existing coordinator until the replacement passes the deferred [bulk checks](bootstrap/verify/README.md). Those include a separate project for restart, corruption, stale report and dependency invalidation cases. Never point those cases at real reservations.

`History.ps1 export -Destination OUT` reconstructs the original design and browser trees from `c39c94f`. `legacy` exports the pre-migration tree at `79a5362`. `restore -Destination OUT -Selection task/attempt` restores a closed experiment from the pinned archive. All three require a fresh location outside any checkout. Archived code is inert data. No command here installs a compiler, issues release permission or changes a prior approval. The full commits must be available locally for historical review.

The retention marker is reserved for the verified cutover. It binds the historical revisions explicitly. Only those old submissions may draw retired files from Git for digest reconstruction. New claims, edits and reviews always cover their own live files.
