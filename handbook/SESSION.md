# Persistent work and recovery

The persistent lead can resume from the project directory even when all conversational memory is gone. Keep this folder in durable project storage. The coordinator is a local Node.js utility. It cannot keep a process alive, start agents, authenticate a reviewer or issue a release.

## What to preserve

- Keep the entire project together. Preserve implementation changes, dependency lockfiles, all progress events, decision records and evidence. Keep private challenges, credentials, personal database contents and model secrets out of the project. Refer to protected evidence by opaque identifier.
- The frozen design has its own `SHA256SUMS`. The top-level `KIT-SHA256` covers delivered files, including original starter sources. `--pristine` checks the original starter files too. Use that option only on an unchanged extraction. For routine work use `node session.mjs start` or `node session.mjs status`. Project activity must never be written to the reference subtree.
- Use one writer for the ledger. Other workers only change their assigned output directory. Reviewers should independently reproduce the relevant checks in an isolated copy. If version control is available, retain deliberate checkpoints of project state. The coordinator never runs a commit, reset, push or automatic cleanup.
- The starter toolchain was tested with Node 24, Rust 1.98.1 and Cargo 1.98.1. Use a host with a functioning linker. Record any other tested version. Archive checks require no dependency fetch. Later approved dependencies must be pinned. Offline environments can use independently reviewed local implementations or preinstalled sources.

## Revision procedure for 1.2 or 1.3 to 1.4

On an unused kit, start directly in 1.4. On an existing project, run status in the old tree and checkpoint any active work there. Preserve the old working directory, its changes and journal. Extract 1.4 beside it in a new directory. Never replace the old design or copy its event files into the new revision. Each event binds the task graph and design manifest of its own release.

Verify the new baseline before moving work. Compare old and new task briefs and record a migration note with both release identities and the old evidence references. Bring forward implementation changes in dependency order after claiming each task. Check diffs against the starter files, rebuild, retest, update evidence and obtain independent review before accepting work in 1.4. Carry forward prior contributors in the new evidence. Retain all old checkpoints for replay. A prior acceptance is useful evidence and does not automatically close a new work order. A genuine change to an approved program objective remains governed by the human authority rules.

## Work cycle

Run from the root of the extracted project. Labels use letters, digits and hyphens. IDs come from [the task graph](../design/tasks.json). Quote notes with spaces.

| Command after `node session.mjs` | Effect |
|---|---|
| `status` | Reconstruct the queue and check submitted and accepted task contents against their recorded digests. |
| `brief ID` | Return exact scope, chapters, cases, owned path, prerequisites, downstream consumers and current checkpoint. |
| `claim ID OWNER` | Take a ready task. Every integration prerequisite must be accepted. Separate tasks can be active simultaneously. |
| `checkpoint ID "work and tests" "next action"` | Save a short factual handoff for an active worker. |
| `block ID "reason" "retry when"` | Pause one task and continue other feasible work. |
| `unblock ID "next action"` | Resume a blocked task after the blocker clears. |
| `transfer ID NEWOWNER "next action"` | Reassign active or blocked work without changing its current status. |
| `submit ID` | Validate evidence fields and bind a snapshot of the task tree for review. |
| `accept ID REVIEWER progress/reviews/REPORT.json` | Bind an independent review to the submitted files and unlock downstream work. |
| `reopen ID "reason"` | Return the task and downstream consumers to pending. Preserve files and history. Reclaim and recheck in dependency order. |
| `history [ID]` | Show all journal events, optionally just those affecting the named task. |

A typical first session might use the following commands at the relevant points. The note is illustrative. Substitute observed results.

```sh
node session.mjs brief wire
node session.mjs claim wire astra-wire
cargo test --locked --offline --manifest-path implementation/wire/Cargo.toml --target-dir .trame-build/wire
node session.mjs checkpoint wire "Integer bounds tested. Record parser remains open." "Add a duplicate-key regression with an escaped key."
node session.mjs status
```

## Provisional work during a blocked dependency

When a dependency cannot yet be accepted, continue independent work against labeled development fixtures. For example, a pending human objective for the blind trial need not delay a prototype of a browser backend. The following manual reservation is the claim for this provisional work alone.

1. Read `node session.mjs brief ID`. The lead reserves a fresh `progress/provisional/ID/ATTEMPT/` directory. Before editing, create `claim.json` there with task, owner, attempt, blocked prerequisites, fixture identities, current design manifest digest and the proposed scope. Check existing claims first to avoid duplicating work.
2. Keep the experiment in the reservation's `work/` subdirectory. Save successive `checkpoint-0001.json`, `checkpoint-0002.json` records beside the claim with owner, changes, commands and results, evidence locations, limitations, blockers and next action. Use no hidden evaluation data. On restart check these reservations alongside journal status.
3. Keep the official task pending while prerequisites remain open. After they clear, claim the task through the coordinator, review and transfer useful changes to the task's owned directory, and record all provisional contributors in its evidence. Rebuild, test real dependencies and obtain independent review. Reference the prior checkpoints. Provisional results grant no acceptance or release authority.

## From task completion to review

1. Place an `evidence.json` record in the task's owned directory. Use [the example structure](evidence.example.json). Set task and owner exactly. Summarize the change and include nonempty check commands and results. Account for every assigned case by ID. Include limitations and any cases whose remaining portion belongs to a later work order. Never report an unrun test as passed.
2. In `evidence.json` add a `contributors` array of contributor IDs whenever someone beyond recorded owners contributed, including earlier revisions, provisional work and other workers. Keep traceable implementation and tests under the task path. Run `submit` only after meeting the task's scoped completion rule. Every file path and byte counts, including files or directories named `target` or `.git`. Keep scratch builds in `.trame-build/` at the project root. Do not use symbolic links.
3. A separate reviewer reads `node session.mjs brief ID`, reproduces the relevant behavior and checks the diff and negative cases. Write a fresh [review record](review.example.json) to `progress/reviews/REPORT.json`. Use a unique filename stem of letters, digits, hyphens and underscores beginning with a letter or digit, up to 96 characters. Copy the exact numeric `state.submission` and string `state.tree` values into the corresponding report fields. Record the task, reviewer, summary, actual commands and results and an array of limitations. Set `decision` to `accept` only on a successful review. Never store a blind trial's answer key here.
4. Record the successful review with a command such as `node session.mjs accept wire independent-reviewer progress/reviews/wire-001.json`. The lead uses a stable identity for each person or worker. The journal excludes every recorded owner, transferee and declared contributor to this task across reopenings, ignoring letter case. Distinct names alone cannot establish independence. Acceptance binds the exact review bytes. If a change is needed, preserve the rejected report, use `reopen` and obtain a fresh review after resubmission.

The ledger checks basic record structure, not the truth of conclusions. It coordinates work orders. The actual verified language requires its own independent proof and publication pipeline.

## Interruptions and recovery

Events live in `progress/events/00000001/event.json` and subsequent numbered directories. Each contains the design identity, sequence, prior digest, operation, details and checksum. The writer flushes a private pending record before renaming its directory. An interrupted write can leave a `.pending` directory. The reader ignores it and resumes from the last committed record. Never copy a partial event into the sequence. Use local storage with atomic directory renames and durable backups.

Every coordinator command except help checks the frozen design files against their manifest and the manifest against `KIT-SHA256`. On an unexpected design file, changed byte, checkpoint gap, checksum failure or unexpected version, inspect the tree and backups before resuming the ledger. Restore the original reviewed design from the matching archive while preserving changed work separately. Never overwrite a surviving journal with the empty one from the ZIP. A checksum detects ordinary corruption and cannot authenticate a reviewer or reveal a complete rollback. If another agent changed a submitted tree or its review report, inspect the change and recover the original reviewed content or reopen the affected work. Preserve counterexamples and existing user edits. A design upgrade requires an explicit ledger migration and dependency review.

For each restart read [the standing instructions](../AGENTS.md), reconstruct status and inspect the active task's files and recent checks. Resume the next substantive action. New work should not erase a blocked item. Record the last known successful revision, exact failure, missing capability and what can proceed independently.

### Manual fallback

If Node.js or filesystem semantics prevent automated coordination, use [the task graph](../design/tasks.json), [the workstream map](../design/workstreams.json) and [the acceptance cases](../design/acceptance.json) directly. Record dated, append-only notes under `progress/` with task ID, owner, prerequisites, edits, commands, results, next action, blockers, reviewer and references. Reconcile those notes with the tool before using automated dispatch again. Missing automation cannot authorize a release or justify abandoning other work.
