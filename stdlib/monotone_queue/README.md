# Streaming leftmost minimum

This provisional closed UM-S module accepts one unsigned sample at a time.
It starts returning minima on the first sample. Width counts samples.
The result is the pair (absolute sample index, value) with the least value,
breaking ties by the least index. For width 3, input `4,1,1,6,2` yields
`(0,4),(1,1),(1,1),(1,1),(2,1)`. The first 1 wins through index 3.

## Calls

| Operation | Inputs in order | Results in order |
|---|---|---|
| `reset` | c, w | status, h, n, next |
| `push` | p, c, w, h, n, next, value | status, new_h, new_n, new_next, min_index, min_value |
| `peek` | p, c, w, h, n, next | status, min_index, min_value |

Status is u16, p is a pointer and all other fields are u64. Let MAX be
18446744073709551615. Supply 1 <= w <= c <= 1152921504606846975,
h < c, n <= w, n <= next. At next = 0 both h and n must be zero.
The physical head is h, and n counts candidates, not samples received.

* Status 0 succeeds. Reset returns three zeros after status even on invalid
  dimensions. A successful reset discards the old logical contents. It has
  no pointer and never clears memory. Retain c and w until another reset
  and retain every returned h, n and next after success.
* Peek returns status 1 when empty. It leaves the window unchanged and
  requires only the head's two readable words when nonempty.
* Invalid scalars take priority, with status 3 before any payload access.
  Push also returns 3 when next = MAX. Peek can still inspect the last
  window. Failed pushes preserve h, n, next and all bytes. On any nonzero
  status both minimum fields, where present, are zero.
* A successful push takes index i = next, increments next and includes
  [max(0, i - w + 1), i]. Indices stop at MAX - 1. Both 0 and MAX are
  ordinary values. Space is guaranteed so no operation returns status 2.

## Caller storage and effects

At the current offset of p, supply a live, eight-byte-aligned array of
2*c u64 words. Physical slot j contains the little-endian index at byte
16*j and value at byte 16*j + 8. The caller must establish the actual
extent including any prefix, alignment, disjoint ownership and grants.
A scalar check cannot establish memory rights or authenticate prior contents.
Only states produced by a reset and the subsequent successful pushes, or
states satisfying the same invariants, are supported.

Read effects and positive shares cover the initialized words read. Push
may inspect the outgoing candidate's index, live tail values and the
surviving minimum. It stores precisely one pair, requiring exclusive
shares and write effects there. A first push needs only writes. Unused
slots may be uninitialized. Removed slots remain stale until overwritten.
No pointer is retained. Evaluator faults, including insufficient fuel,
are outside the status protocol. Discard the private run on a fault,
which can occur partway through a pair of stores.

## Why the head suffices

In logical order the candidates are exactly the samples in the window
with no strictly smaller later sample. Initially the list is empty.
Indices increase and values are nondecreasing. When the window advances,
at most one old index can leave. Only the head can have that index.
For i >= w test against i - w, guarding the subtraction. Earlier arrivals
have no expiry. Dropping the oldest sample cannot bring back a dominated
sample because its later dominator is still present whenever it is.
The tail loop removes precisely the suffix larger than the new value.
Each removed sample now has a strictly smaller, later witness. Equal
values stay, and appending the new sample restores the characterization.
The front therefore gives the earliest minimum, including on plateaus.

Before appending, there are at most w - 1 surviving indices. A full
all-equal window expires one head and can reuse exactly that slot when
c = w. For logical offset k < c, compare k with c - h. Use k - (c - h)
on wrap and h + k only when it is below c. The capacity bound makes
all slot byte offsets representable. The guarded next increment cannot
wrap. Internal helpers require these bounds from their callers.

Each successful push inserts once. A candidate can leave only once,
at either end. Every tail-loop iteration either removes a candidate or
stops, so m pushes from reset take O(m) total deque work. One push can
remove w - 1 tails after an expiry, taking O(w). Peek and reset take
O(1). The only storage beyond the caller's ring is a constant number
of scalars and bounded nonrecursive frames. There is no import, hidden
array, allocator or implicit history.

See [CHECKS.md](CHECKS.md) for reproduction and limits. The source and
typed signature registry are provisional development material.
