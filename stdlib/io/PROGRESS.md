# Bounded short transfers

A successful provider call need not fill a buffer. A call reporting EOF may still have delivered the last bytes. Charge **each** provider call to an explicit budget, retain progress on errors and never retry indefinitely. These are [direct procedure calls](../algorithms/WALK.md), not a new stream type or an OS grant.

Use [bytes](../memory/bytes.trame), [memory port](memory_port.trame), [progress loops](progress.trame) and a [caller](../../bootstrap/verify/cases/progress.trame), in that order. Or [select](../SELECTION.md) `read_progress` and supply only a reader. Its exact closure is the `pull_bytes` import, `io_decide` and `read_progress`. The [alternate reader](../../bootstrap/verify/cases/port_interrupt.trame) and [retry caller](../../bootstrap/verify/cases/interrupt.trame) need no writer and no memory-copy library.

The conventions borrow [progress before errors from Go](https://pkg.go.dev/io#Reader), [retryable interruption from Rust](https://doc.rust-lang.org/std/io/trait.Read.html#method.read_exact) and [nonblocking distinctions from Python](https://docs.python.org/3.15/library/io.html#io.RawIOBase.read). All positions, extents, sizes, counts and budgets are u64. Status and event are u16. Events report the provider's observation; statuses tell the caller what to do next.

Need a provider to drain buffered output? [Write and flush](FLUSH.md) keeps the last accepted byte distinct from completion. For incoming records see [streamed fragments](FRAGMENTS.md).

## Call and resume

`read_progress(port,extent,pos,data,request,limit,budget)` and `write_progress` with the same arguments return `(status,done,calls,last_event)`. The port and data are pointers.

1. Reject pos > extent or pos + request beyond u64 with (3,0,0,0), even for an empty request. Otherwise a zero-length request succeeds without any calls. A zero budget for nonempty work yields (2,0,0,0).
2. Pass the entire remaining request to the selected provider at byte positions pos+done and data+done, with the original extent and per-call limit. Count even an interrupted or blocked call. Process the provider result with `io_decide`. Return on every outcome except 2; retry 2 only if budget remains.
3. On return, **done is already transferred**, including positive progress reported alongside a terminal event. Last event is zero when no calls occurred. For a resumable request, advance both byte positions by done, subtract it from request, then give a fresh budget. Never resubmit the completed prefix. A fatal error or cancellation is not a request to resume.

Example: five bytes, limit two, budget two. A memory read yields (2,4,2,0). Resume with pos=4, data advanced four bytes, request=1 and budget=1. The final result (0,1,1,1) means success **and** end of input. The [memory cursor](README.md) instead offers an all-or-nothing capacity check when the whole transfer is already available.

## Policy without a loop

`io_decide(remaining,count,event) → (status,take)` has no imports. A zero remaining request or count above remaining is a provider contract error (8,0). Otherwise take=count. Apply this table in order:

| Event or condition | Status |
|---|---|
| 4: cancelled | 6 · stop |
| 5 or greater: provider failure | 4 · stop |
| count = remaining | 0 · complete |
| 1: EOF or full | 1 · short at boundary |
| 3: would block | 5 · wait for readiness |
| 2: interrupted, or 0 with progress | 2 · more work |
| 0 with no progress | 7 · stop, do not spin |

## Provider contracts

Implement `pull_bytes(port,extent,pos,data,want,limit)` or `push_bytes` with the same arguments, returning `(count,event)`. Report at most want, covering only a contiguous prefix. The provider owns its meaning of port and limit. Give it only the memory and rights it requires. A count check cannot undo a write by a bad provider; verify replacements independently.

The memory provider pulls from port at pos into data, or pushes from data to port at pos, without resizing or filling gaps. Bad position returns (0,5), then empty request (0,0), then boundary (0,1), then zero limit (0,3). Otherwise transfer min(extent−pos,want,limit), reporting event 1 if that reaches the end, else 0. Only those bytes are touched. Grant initialized read access to the source and write access to the disjoint destination. The proved count bounds satisfy the [copy contract](../memory/README.md); the limit is not a permission.

The loop uses constant additional storage and at most budget calls. With the memory provider its work is proportional to calls plus transferred bytes. No scheduling, waiting, allocation, implicit flush or clock reads.
