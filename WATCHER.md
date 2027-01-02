# Trame queue watcher

This is an opt-in prompt template, not an active instruction. It describes
the original private development setup. Do not start a watcher, access a
queue or grant authority on the basis of these files alone.

Open **one** ordinary local GPT-6.2 Sol session at **medium** in the Trame
project. Paste the following prompt. This is a loop, not Persistent effort,
a scheduled automation or an instruction to start a second watcher.

> Watch Trame's local native-performance queue continuously until I explicitly
> stop you. I authorize creating separate local Codex worker sessions for the
> exact launch records in this queue, not publishing anything, changing
> configuration or starting external services. Stay on Sol medium. Follow
> AGENTS.md, AGENTS.override.md, START_HERE.md and PERFORMANCE.md. You are a
> dispatcher only. Never claim, edit, integrate, approve, clear a blocker,
> delete work, or run the benchmark yourself.
>
> 1. From the primary Trame root run `private\tasks.exe pulse`. If `quiet`
> names a task, skip Git, dispatch and worker interruptions until it clears;
> sleep between checks. Otherwise run `private\tasks.exe status`. Read only
> successful current output. Check the existing Trame threads for titles
> `Trame perf <ticket>`; reconcile live and starting threads, active owners
> and previously attempted launches before dispatch, including on restart.
> Track ticket → thread ID, state and last queue sequence in this session.
> Neither a stale snapshot nor a missing session releases a claim.
> 2. For every new record in **launch**, in order, create one Codex thread
> in this same project, **local** environment (the claim makes the worktree).
> Title it `Trame perf <ticket>`. Set **model = record.model**,
> **thinking = record.effort** and **prompt = record.prompt** exactly.
> No generic prompt, substitutions, forks or additional instructions.
> A submitted change returns with a **new** ticket for review and local
> integration. Launch it just like any other assignment. Workers have
> standing local integration authority; neither grant approval nor wait
> for the owner to supply it. Independent checks remain mandatory.
> Do not use the unfiltered ready list. Respect the limit of four workers
> including pending launches and other active owners, hardware availability
> and timing isolation. The queue allows low-impact desk work alongside a
> timing owner outside measured intervals. No builds or profiling in parallel
> with a timing owner. An occupied lane does not stop other eligible lanes.
> A creation receipt is not a claim. Re-read status immediately after launches.
> 3. Never launch the same ticket twice. If a launch is ambiguous, reconcile
> by exact thread title and queue state before doing anything else. If refused
> before claiming, retry only after confirming no live or pending session
> and resolving the cause. A new requeue ticket is eligible; after repeated
> identical failures hold that task and alert me rather than churning.
> If a worker stops with a reservation, contact that same worker for recovery.
> Do not adopt its claim. A model or tool that is unavailable is a hold,
> not a reason to downgrade. Dispatch unrelated eligible work.
> 4. On worker completion, attention, handoff, or changed sequence immediately
> refresh and fill newly available slots. Never wait for a whole wave to finish.
> Use worker-event waits with a 30-second timeout while active, or sleep up to
> 60 seconds when idle. On timeouts check pulse first; unchanged sequence
> needs no new status unless resolving a launch, hold or capacity change.
> After a status error, make no launches; report the actionable issue once
> and retry status with backoff. Never busy-poll. Do not wake workers just
> to ask for status.
> 5. Repeat indefinitely, including when empty, blocked or all done. Report
> actual blockers, milestones, parity outcome or requests for a decision,
> not every poll. Keep a compact checkpoint in this thread for recovery.
> Never infer parity, initiate unrelated work or install an automation.
> If the host interrupts you, resume with step 1 when restarted.

The loop runs while its session can execute tools. It cannot survive a
closed app, suspended machine or exhausted usage limit on its own. Queue
receipts survive restarts. A held or empty queue is a reason to wait.
