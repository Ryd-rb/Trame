# Check a device loan

[loans.trame](loans.trame) checks caller-supplied facts about one transfer or two intervals. It has no imports, I/O, allocation, mutable state or permission effects. The [modeled ports](../../progress/provisional/devices/ports-01/work/INTERFACE.md) explain the distinction between completion, visibility and finish.

This is not a ticket implementation. A trusted owner must actually issue fresh identities and tickets, retain **every** outstanding interval, serialize events, validate observations, enforce grants and revoke access until finish. A copied integer does not prove any of those facts.

Status, grant masks, phases and events are u16. All other numbers are u64. Lengths and positions are in bytes. **0** means success; **1** means insufficient rights or initialized bytes, or a stale ticket; **3** means invalid metadata; **4** means illegal order. On any refusal the returned payloads are cleared. **Keep the old state and loan**; do not install the cleared payloads.

## Before submission

* `loan_span(cap,offset,count,inbound,grants,initialized)` returns status, exclusive end and needed grant. Require a positive range within cap, initialized ≤ cap − offset and only read (1) and write (2) bits. Here initialized counts contiguous initialized bytes **starting at offset**. Inbound true requires write. Outbound requires read and initialization of the entire range. Missing requirements give 1 after the shape checks.
* `loan_conflict(a,first,n,b,other,m)` returns status, conflict:bool, start, end. Use nonzero allocation identities a and b, positive counts and representable exclusive ends, even when comparing distinct allocations. Conflict means equal identities and a nonempty intersection of [first,first+n) and [other,other+m). Return the intersection only on conflict, otherwise two zero offsets. Touching endpoints are disjoint.

## Until finish

`loan_step(ticket,phase,observed,event)` returns status, next phase, still loaned:bool. Require nonzero tickets, phase 1..5 and event 1..6. Check the observed ticket for equality before checking the transition. On success only phase 5 releases the loan.

| Event | From | To |
|---|---|---|
| 1 timeout | 1 pending or 2 cancellation requested | unchanged |
| 2 request cancellation | 1 | 2 |
| 3 normal completion | 1 or 2 | 3 quiescent |
| 4 confirmed cancellation | 2 | 3 |
| 5 visibility established | 3 | 4 visible |
| 6 finish | 4 | 5 finished |

A timeout is only an observation. A completion may win a cancellation race. Neither confirmation nor visibility alone releases the interval. A second finish is invalid.

`loan_prefix(request,actual,inbound,payload,initialized)` checks completion lengths and returns status, initialized prefix after transfer and untouched suffix length. Require request > 0, actual ≤ request and initialized ≤ request. Here initialized is the known **prefix within the request** before transfer. Inbound requires exactly actual payload bytes. Outbound requires zero returned payload bytes and initialized = request. The new known prefix is max(initialized,actual); request − actual bytes are untouched. Other initialization facts outside that prefix are neither created nor discarded. Visibility and finish are separate checks.

All operations take constant space and bounded arithmetic work. [Native caller](../../bootstrap/verify/cases/loans.trame) · [independent controls](../../bootstrap/recovery/trame/library_loans_controls.trame) (`library-loans stdlib`).
