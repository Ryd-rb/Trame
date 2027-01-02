# Wake, poll and retire a task group

[scope.trame](scope.trame) computes state transitions for a **caller-serialized** scope of up to 64 fixed tasks. Its only import is [mask_rank](../numbers/mask.trame). No host calls, allocation, loops in the selected code, task storage, unwinding, operating-system waits or atomics. Calls neither acquire permissions nor prove completion. A wake is a reason to poll; a cancellation request is not a join.

Use distinct bits for task IDs (including bit 63). Keep a single authoritative state. Serialize signals, decisions and commits of successful results, including signals arriving during a poll. Events from workers must pass through that same ordering point. Do not start workers a second time on concurrent copies of a state. Prevent old callbacks from reaching a reused ID or another scope. Enforce synchronization and the lifetime of storage separately.

## State

Every call begins with `live,running,notified,stop,width`, all `u64`. Each mask after `live` is a subset of it. `width` is 1–64; at most that many tasks may be running. Initialize a group of runnable tasks with `live=notified=members`, `running=stop=0`. Membership can only decrease.

* `scope_ready(live,running,notified,stop,width) → s,eligible,free,joined`. Eligible = notified but not running, even if `free` is zero. Free = width minus the number running. `joined:bool` means **no live tasks**, not merely no running or eligible tasks.
* A live task with neither a running nor a notified bit is parked. If it has both, a wake is already pending for a later poll. A stop request can coexist with any of these states.

## Events

Each takes a **nonempty batch** of IDs `tasks:u64` after the five state arguments, then the indicated Boolean flags. A successful result is `s,live2,running2,notified2,stop2`; keep the same width. Only replace the state on success.

| Call | Effect |
|---|---|
| `scope_start(…,tasks)` | Require all eligible and enough free slots. Mark running and consume the selected notifications. Check permissions and all resource conflicts **before** dispatching any user work. |
| `scope_signal(…,tasks,cancel)` | False: notify even while running, coalescing repeats. True: request stop and notify only newly stopped tasks. Repeated stop requests cannot drive a busy polling loop. Stopped tasks can still be dispatched for cleanup. |
| `scope_finish(…,tasks,done,fail_fast)` | Require all running. End their current polls. False/false is pending: keep any concurrent notification. When done, retire them and clear all their bits. If also fail-fast, request stop for every remaining task, waking those newly stopped. Never retire a sibling as a side effect. |

For a poll that returns pending, arrange a source of further notification before parking. Repeated notifications may coalesce, so record the actual events separately. Report `done` **only** after all uses have ended, including outstanding effects and callbacks that might still use the borrowed storage. Preserve results and errors outside these masks. A pending stop can wait forever if the task does not cooperate. See the [scope, stop and cancellation comparison](../../progress/STDLIB.md).

`s:u16` is zero on success. Refusals zero every result field, including `joined`; **discard these fields**. Precedence:

1. 3 for malformed state, empty event batch, or fail-fast without completion.
2. 1 if any selected task is no longer live.
3. 4 for an ineligible start or finishing a task not running.
4. 2 for a start over capacity. No partial batches.

## Compose with work planning

The [native caller](../../bootstrap/verify/cases/scope.trame) passes eligible bits and free slots to [work_wave](../algorithms/WORK.md#choose-compatible-work). For four tasks, width 3 and the example claims there, it starts mask 11, leaving 4 ready but no slots. A wake for task 0 arrives while running; at pending its bit is still set. Task 3 then fails. Its siblings all receive a stop request but **all three remain live**. Their cleanup can involve more polls. With the last task parked, `eligible=0` does not permit teardown. Only its final completion enables the join.

Choose ID order and fairness outside these calls. Include the resource masks of running tasks and any still-live loans in the planner's busy inputs. Do not release a resource just because the poll yielded. These calls do not provide a mutex, a queue or a preemptive executor.
