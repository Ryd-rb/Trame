# Native performance queue

**Development snapshot.** See [scope and replay limits](benchmarks/performance/README.md).
The delegation and launch instructions below describe the originating
local project only. This branch grants no permission to start jobs,
modify a checkout or publish work. Use a separate, explicitly authorized
local controller, not an existing queue or the public main branch.

First match or beat **both** tuned rustc and an independently optimized LLVM
implementation on Windows x64. The development-tool and language track
is queued **behind PARITY**, never alongside unfinished runtime work. This is runtime,
not compiler speed or universal superiority. The [last published comparison](benchmarks/collections/results/immediate-z2/README.md)
was 0/99 against Rust, about 49× median elapsed time. There is no independent
LLVM number yet. This queue is a way to test and improve that result, not a
prediction.

## Dispatch

Use [the watcher prompt](WATCHER.md) in one ordinary GPT-6.2 Sol medium
session. From the clean primary checkout on local main:

```text
private\tasks.exe status
private\tasks.exe brief P01
```

**Only launch records are invitations.** Each includes an exact model, reasoning
effort, ticket and short prompt naming one task. The [graph](PERFORMANCE.trc)
is in dependency order. Each task carries an action, write scopes, resource
and interface reservations, acceptance, required check IDs and a reason for
its model choice. No automatic fallback. These are engineering allocations
by reasoning risk, not a price quote or a measured optimum.

| Worker | Runtime tasks | Best use |
|---|---:|---|
| GPT-6.2 Sol medium | 8 | Repeatable runs, evidence inventory, scheduling inputs |
| GPT-6.2 Sol high | 22 | Profiling, test selection, harnesses and bounded analysis |
| GPT-6.3 Astra high | 15 | LLVM control design, compiler changes, review and statistics |
| GPT-6.3 Astra xhigh | 6 | Live ranges, guard proofs, loops, vector exits, mutable maps and remaining hard losses |

The watcher is extra. It never works on a claim. This local adaptation uses
one trusted checkout, not a remote queue branch. There is no automatic
publication, service, session launch by the CLI or release authority.
Coordination is separate from the frozen design, the implementation journal,
provisional claims, the developer build queue and protected UM16. A ticket
does **not** transfer their ownership. These counts are for the initial
51 tasks; each later task has its own routing in the graph.

**Standing delegation.** The owner and integration lead authorize every
granted worker to perform its scoped local work, arrange independent
verification, commit and fast-forward through the queue. No separate
authorization, confirmation message, lead signature or human review is
needed. This includes scoped development changes under compiler-01 on
the worker's branch, not ownership of existing worktrees, staged drafts
or the formal ledger. Do not wait on people for normal queue work.
Do not waive checks, claim a trial, push, publish or change external systems.

## Worker

1. Read the root instructions and [development guide](DEVELOPMENT.md).
   Run the **exact** `private\tasks.exe next ID TICKET` from your launch once.
   A stale ticket or race returns `NO AVAILABLE NON-CONFLICTING TASKS`; stop.
   For an ambiguous own launch, inspect status and use `recover TICKET`.
   Never recover another worker's ticket. Use the returned base, branch,
   worktree and brief. Run queue commands only from the primary root.
2. Work only inside the returned worktree and scopes. Inspect any handoff,
   verify its branch and exact partial revision before reuse. Check the
   current graph snapshot for this revision, then live sources. Reconcile
   active drafts first. Use the standing delegation above. If an existing
   draft has uncertain ownership, keep it intact and work from pinned main
   without crediting its unverified results. No journal writes.
   Never change a checker you produced inputs for: a separate qualified
   author owns those files within the coordinated change. Give an isolated
   checker only the contracts, public vectors and exact subjects, never a
   repository snapshot, producer source, candidate verdict or secret answers.
   If a reviewer is needed, use the independent dispatch path below,
   not a blocker or permission to self-review.
3. Put the task's reproducible, sanitized deliverable in
   `benchmarks/performance/ID/`. Use compact records, Trame and brief evidence
   references. Keep private experiment sources, raw data, role records and
   handoffs local. No foreign scripts or external compilers in the Trame
   build. For every new lowering first read pinned rustc and LLVM passes
   and inspect equivalent same-target optimized instructions. Explain any
   necessary differences; preserve faults, fuel, sites, ordered effects,
   trace and checked fallback. Never optimize by recognizing a test name.
4. Freeze the full batch. Follow [verification scheduling](DEVELOPMENT.md#verification-scheduling).
   Run independent gates together within CPU and memory limits, likely
   failures first. Isolate logs, writable targets, caches and temporary
   data. Record input and tool pins, commands, settings, start/end, stage
   times, outcomes and failures. Recheck all affected callers, embeddings
   and independent paths on change. Join every job. For code, require
   original-bound replay, negative mutations, full C0–C3 and installation
   replay including all eleven members where affected. No using historical
   bootstrap numbers for this backend.
5. Commit only scoped outputs locally
   under [the privacy rules](CONTRIBUTING.md). If another claim advanced
   main, integrate that main into your branch without force and repeat
   affected checks and review. Bind the current main and exact branch tip.
   For independent technical review, use a separate qualified context
   with no inherited conversation and only the permitted inputs. Do not
   wait for a human. If no such context is available, **submit** below.
   With a real review, proceed immediately through check, merge and complete.
   No remote operation. Report the receipt and stop; never take another task.

### Independent dispatch

* **Author:** after checks, if a separate reviewer is still needed, run
  `private\tasks.exe submit CLAIM FULL_TIP_SHA` once from primary main.
  Keep the clean worktree and branch. Stop. This hands off the exact delta,
  does not accept it, and creates a new launch ticket for the running watcher.
  Never block on routine review or local authorization. A lead reconciling
  a stopped worker's explicit review hold may submit that clean, exact
  blocked tip after confirming the original session ended. Never submit
  incomplete work, an active worker's claim or an unresolved external hold.
* **Reviewer:** a `submission` in your claim means review and integrate only.
  You are the independent reviewer, not a second author; no recursive
  review or lead sign-off. Verify the retained branch name, full SHA and
  scope. In **your new worktree** merge the submitted SHA with
  `git merge --no-edit FULL_TIP_SHA`, retaining both histories. Never
  modify the submitted files or the author's checkout. Verify the exact
  integrated delta yourself, reproducing the task's checks and negatives.
  Use the permitted review boundary, not a full graph for a restricted
  reviewer. In the proof use your new claim, your **ticket** as reviewer,
  current main as base and your merged HEAD as result. Finish through
  check, merge, complete. If rejected, requeue to a new author with
  findings and the actual partial SHA. Do not submit a review for review.
* Another merge or a quiet interval is transient. Wait for pulse to change,
  then reconcile status, merge updated main into your branch if necessary
  and rebind evidence. Do not block or ask permission for contention.

### Receipts and recovery

Use a fresh ignored file in primary `private/` for each proof. Replace
placeholders with exact lowercase Git or SHA-256 identities. Example shape
for P01 (not evidence); include **exactly** the named checks in the brief:

```text
!1 (task P01 claim 'CLAIM' base 'CURRENT_MAIN' result 'BRANCH_TIP'
 reviewer independent-alias review 'review receipt reference'
 checks (ancestry (outcome passed evidence 'ancestry record')
         owners (outcome passed evidence 'ownership receipt')
         blockers (outcome passed evidence 'hold inventory')))
```

```text
private\tasks.exe check CLAIM private\proof.trc
private\tasks.exe merge CLAIM private\proof.trc
private\tasks.exe complete CLAIM
```

`check` validates evidence structure, identity, clean branch, ancestry and
scope, not the truth of a report. A different alias cannot prove independence.
`merge` stages a reviewed receipt **before** a local fast-forward only;
`complete` rechecks integration before freeing successors. On interruption
use the same ticket. With a reviewed receipt and main still at the checked
base, resolve the cause and retry that exact merge. At the result SHA, use
complete only. Otherwise hold for lead reconciliation. No reset, force,
claim timeout or automatic cleanup.

For unfinished work use `requeue CLAIM private\handoff.trc` with
`!1 (progress '...' tested '...' remaining '...' next '...' partial none)`.
Include failures, negatives and the first safe action. A committed partial
requires its quoted full SHA instead of `none`; retain the local task
branch. Preserve uncommitted changes until properly recorded. An actual
external dependency uses `block CLAIM "reason"`; it holds the reservation
until that owner can requeue. Do not retry a refusal without a changed
condition. Retire only owned clean merged inactive work after retaining
evidence. Keep unresolved handoffs and unknown paths.

### Throughput

The queue ranks first attempts, then older returns, using longest downstream
chain and manifest order to break ties. It excludes path, interface and
resource collisions. Four is a ceiling, not a target. Independent V cases
start from the oracle. A and L workers prepare later batches from frozen
inputs while the native writer advances. Shared emitter, manifest and
independent replay updates must integrate coherently; don't race writers.
Run long checks headlessly and prepare evidence or review other frozen inputs
while they run. Reuse evidence only for identical inputs and tools.

Only `desk` work (reading, planning and preparing small records, no builds,
tests or profiling) may overlap a timing reservation. Finish all builds
and calibration work before measurements. Ensure other host activity is
quiescent. Immediately before a timed block group run
`private\tasks.exe quiet CLAIM`; once it succeeds, no launches or Git queue
operations until `private\tasks.exe resume CLAIM`. Always resume on exit,
including failure, using that same claim. Other workers pause local work
during this window. `pulse` reads only the local plan and controller state,
not Git. If interrupted, the original owner can retrieve the receipt with
`recover TICKET` without starting Git. Reconcile the interval before
resuming. Discard contaminated attempts as invalid with evidence, never
silently trim samples. Do not hold quiet during builds, analysis or review.

## Acceptance and repair

* P/B establish independent contracts and measurements. Retain the 99 row
  identities, distributions, held-out variants, whole-file and compute
  clients. Compare equal useful work on one target, ISA, budgets, layouts
  and boundaries. Use a strong native Rust control and a separately authored
  optimized LLVM IR control, not rustc IR counted twice. Retain fast incumbent
  controls; checked-cost variants are diagnostics, not easier replacements.
  No credit for hidden setup, differing work, missing checks or reused answers.
* R/D estimate the removable cost before committing to a strategy. For
  each cell with ratio R above 1 against the faster control, at least
  `1 - 1/R` of current time must be saved. At 49× this is about 98%;
  eliminating a few instructions is not a credible plan. Test the hardest
  bitset, nearest scan and representative map early. Distinguish overhead,
  algorithm, layout, memory traffic and unavoidable observable work.
  N/K batches need a paired delta and counterexamples. Retain reversals
  and regressions; reject a draft without losing the negative evidence.
* Use fresh changing requests with answer reuse off. Register cells, sample
  schedule, calibration and absolute uncertainty before exposure. Use 40
  independent randomized pairs per cell per opponent, 20 in each order,
  no trimming. Same verified candidate across both. Validate every outcome.
  Use a separate, independently reviewed **zero-margin match** rule: count
  only pairs with `Trame + uT <= control - uC` and a positive denominator.
  Require the exact upper binomial tail under p=1/2 to be at most
  `0.05/(3F)` per cell, F counting the complete family including both
  opponents, and median paired ratio at most 1. Strict wins require strict
  inequalities per [chapter 8](design/spec/08-performance.md). Missing,
  uncertain, unsupported or slower cells fail the runtime gate. No averaging
  losses away. Preregister an error budget across repeated confirmations;
  never fish for a lucky repeat.
* F01 commits `benchmarks/performance/F01/cells.trc`:
  `!1 (format trame.cells/1 candidate 'SHA' rust 'SHA' llvm 'SHA' protocol 'SHA' cells [r0 ... r98 file compute ...])`.
  Digests bind complete artifact sets and the exact protocol including
  schedule, fresh inputs and custody. Include every additional registered
  cell. F04 independently recomputes the raw matrix and commits
  `benchmarks/performance/F04/decision.trc`:
  `!1 (format trame.parity/1 registration 'SHA' matrix 'SHA' cells (r0 (rust match llvm win) ...))`.
  Registration hashes the exact F01 file. Both sides of every cell must be
  one of match, win, loss, uncertain or unsupported. The CLI enforces
  coverage and verdicts, not the validity of instruments or underlying
  calculations. Qualified independent review is still mandatory.
* T01 returns one reviewed fix at a time until the tuning matrix clears.
  If final data fail, the PARITY owner uses `repair CLAIM private\handoff.trc`
  from an unchanged checkout with `partial none`. This preserves results
  in Git, reopens T01, invalidates the entire F01–PARITY tail and requires a
  fresh protocol without dropping prior cells. Never expose held-out inputs
  to tuning. If progress stalls, record the concrete obstacle and seek a
  different strategy; never weaken semantics or call failed search impossible.
* Report joules, concurrent peak committed bytes, size and build costs
  separately, including unknowns. Keep the goal against independently tuned
  handwritten assembly on all three physical metrics distinct. Runtime
  parity does not authorize release or change frozen milestones. It unlocks
  the queued development track below.

## After parity: developer feedback and language work

The [Blood examples](https://blood-lang.org/) are design references, not
implementations, dependencies or measured Trame results. First extend
the [existing incremental queue](bootstrap/verify/RECONSTRUCTION.md#incremental-project-builds)
and [IB work](progress/TRAMEC.md). A shared build or a literal-patch hit
is **not** a cached test result. In a 100,000-test project, change one
function body with two reachable test roots: only those two should run in
the warm edit loop. A signature edit also invalidates dependent type checks.
Do not prune by observed coverage alone. Include both old and new semantic
edges, generated code, environments, dispatch, fixtures and policies.
Ambiguity must select a conservative superset, up to all tests. Require
independently checked full-run comparisons and preserve mandatory final replay.

After INC06, use the graph for the remaining features. Keep the public
wire compact, make new semantics separately versioned, and preserve the
independent checker and the distinction between local and protected work.

## Local setup for a new checkout only

Use a verified Windows host starter per [host profile](bootstrap/host/PROFILE.md)
and fresh ignored paths. Build the private tool, check it and its independent
controls, then initialize **once** on clean main. Existing checkouts use
status; never reinitialize to recover a missing or disputed claim.

```text
start build tasks private\tasks.exe
start check tasks private\tasks.exe
start build task_cases private\task_cases.exe
private\task_cases.exe
private\tasks.exe init
```

The plan pin doubles as a process-lifetime exclusive Windows file lock.
The compact state is flushed and atomically replaced under
`.git/trame-performance/`; worktrees live under `private/perf-work/`.
This coordinates cooperating sessions in one checkout, not multiple clones
or untrusted users. The local lead is the sole authority for out-of-band
main or plan changes. Preserve state, unresolved branches and worktrees for
explicit reconciliation; never fabricate a fresh state from absence.

For a queue-only maintenance commit with no active or integrating workers,
the lead may run `private\tasks.exe upgrade OLD_MAIN_SHA` with the checked
new binary. It verifies clean main, the exact single parent and restricted
maintenance paths, old plan and original lock, unchanged ordered task prefix
and worker limit. Every appended task must depend on the previous final
gate transitively. The atomic state update retains existing receipts and
holds; it is not a reset or a way to accept unrelated commits.
