# Finish output without replaying it

A provider accepting the last byte is **not** the same as a successful flush. [Choose a flush operation](flush.trame) explicitly. There is no implicit flush on return, error, close or cancellation. A flush never promises persistence on disk or acceptance by another process.

## Flush only

`flush_progress(port,extent,pos,budget) → (s,calls,event)` needs only a `flush_port` provider. Use the [memory implementation](memory_flush.trame) for an unbuffered memory sink: it does not touch the pointer. No reader, writer or copy routine needed. As in [short transfers](PROGRESS.md), port is a pointer, status s and event are u16, other counts and byte offsets u64.

Reject pos > extent with (3,0,0) before checking the budget. Otherwise call the provider up to budget times. Charge each call, keep its last event and **retry only an interruption**. An exhausted budget returns status 2. Zero calls means event 0.

`flush_port(port,extent,pos) → event` should finish buffered output at the supplied position. Specify the sink, required memory and rights and the meaning of completion for any replacement. A retry after interruption or readiness must be valid at that same position. The memory implementation returns 0 for pos ≤ extent, 5 otherwise.

| Provider event | Status |
|---|---|
| 0 complete | 0 success |
| 1 boundary | 1 cannot flush at this boundary |
| 2 interrupted | try again if budget remains, else 2 |
| 3 would block | 5 wait for readiness |
| 4 cancelled | 6 stop |
| 5 or greater | 4 provider failure |

## Write and flush with one shared budget

`write_flush(port,extent,pos,data,request,limit,budget) → (s,done,calls,event)`. Give data the same rights as for [write_progress](PROGRESS.md#call-and-resume). With the memory provider this means initialized input, disjoint writable destination, access only to the actual prefix. A fault is not an ordinary refusal. The per-call byte limit applies to writes, **not** flushes.

1. Perform `write_progress`. On **any** nonzero status, preserve its full result without calling the flush provider. A provider may have accepted bytes even on error.
2. On write success, request a flush at pos + done, with the remaining budget. This includes request = 0, even when the limit is zero. Keep done and return the flush status, combined call count and last event of the entire operation. If the last write used all calls, preserve its event and return **2**, not success.
3. On 2 (budget) or 5 (would block) resume only when appropriate. Advance both pos and data by done and subtract done from request; renew the budget. If done = request, resume with **zero** request, so no bytes are written again. Never keep resubmitting a stalled write, a cancellation or a failed operation as if it were an interruption.

Example: four bytes to a four-byte memory sink, two per write, budget two. Result (2,4,2,1): every byte accepted, no call left for the flush. Resume at position four, request zero, budget one. Result (0,0,1,0). A single call with the original budget raised to three yields (0,4,3,0).

Both loops together issue at most budget calls. Advancing pos is safe by the checked write contract. Calls and done never exceed their remaining allowances. Constant local space; work proportional to provider calls plus the providers' own work. With memory providers, time is linear in calls plus bytes written.

## Select the provider

For the full caller supply [bytes](../memory/bytes.trame), [memory port](memory_port.trame), [progress](progress.trame), [memory flush](memory_flush.trame), [flush](flush.trame) in order. With [single-entry selection](../SELECTION.md), `write_flush` excludes the reader, and `flush_progress` needs just memory flush before flush. Selecting `write_progress` alone never adds a flush. Verify replacement providers independently; a caller cannot undo an effectful operation by checking its status.

Compare [Rust Write::flush](https://doc.rust-lang.org/stable/std/io/trait.Write.html#tymethod.flush), [C++ stream synchronization](https://eel.is/c++draft/ostream.unformatted) and [Python BufferedWriter.flush](https://docs.python.org/3.15/library/io.html#io.BufferedWriter.flush). The explicit provider events keep backpressure and the number of attempts visible without selecting a host exception or stream runtime.

[Checked caller](../../bootstrap/verify/cases/flush.trame) · [independent controls](../../bootstrap/recovery/trame/library_flush_controls.trame) (`library-flush stdlib`).
