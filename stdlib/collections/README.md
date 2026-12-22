# Caller-owned collections in Trame

Development library: 32 useful operations, implemented in the five readable `!s1`
UM-S sources. All storage belongs to the caller. There are no imports, allocation,
I/O, atomics, hidden metadata or Rust implementation of these algorithms. Each
file is one closed module with reusable internal helpers. `checks/` is temporary
Rust bootstrap and concrete development checking.

All counts, indices, elements, keys and values are `u64`. Status is `u16`.
`p`, `k`, `v`, `q` are typed pointers. Counts measure elements. Scalar
metadata is passed in and returned: the caller must retain the returned metadata.
Zero and `u64::MAX` are ordinary elements.

| Status | Meaning |
| --- | --- |
| 0 | Success, including an existing set element or map key |
| 1 | Empty, absent or index outside the documented operation domain |
| 2 | Full. An existing map value can still be updated at full capacity |
| 3 | Malformed scalar metadata or unrepresentable capacity |

For status 1/2/3 no bytes change, except `find` returns its specified absent index.
Metadata failure is checked before any buffer read or derived pointer. No failure
clears storage. Unused slots and popped/removed trailing slots retain stale bytes.

## Buffers and obligations

Vector, heap, set and map require `n <= c <= floor(u64::MAX / 8)`.
Each pointer grants a live eight-byte-aligned `c * 8` byte range from its current
position. Capacity zero is valid. The pointer must still be a legal live pointer
but no bytes are accessed. Length zero requires no initialized elements. Other
operations read initialized elements in the active prefix or ring positions.
Writes require full exclusive shares of affected bytes. Reads require positive
shares and initialization. Grants are returned and pointers are never retained.

The caller must establish these obligations. Lying about actual
allocation extent, initialization, alignment, rights or established ordering
causes the evaluator to reject that execution. Metadata checks cannot inspect
allocation size or manufacture permission. Calls require external proof of these
obligations before admission. The development tests supply concrete grants only.

The ordered-set prefix is strictly increasing. `lower_bound` accepts any sorted
nondecreasing prefix. The map has strictly increasing keys and two disjoint
key/value buffers of equal capacity. The heap prefix satisfies parent <= child.
The operations preserve these content invariants. The caller establishes them
on entry. Ordinary vectors have no ordering requirement. All arithmetic uses checked operations. Midpoint and ring arithmetic avoid unnecessary sums.

## Vector, stack and ordered set: vector.trame

Inputs start with `(p,c,n)`. Results are `(status,new_n,value)`.

| Function | Further inputs | Successful value / result |
| --- | --- | --- |
| `get` | i | Element at i, requires i < n |
| `set` | i,x | Old element. Replace at i < n |
| `push` | x | x. Append if n < c |
| `pop` | none | Last element. Remove if n > 0 |
| `insert` | i,x | x. Insert at i <= n, shifting suffix right |
| `remove` | i | Removed element. Shift suffix left |
| `find` | x | First matching index. Absent returns status 1 and index n |
| `lower_bound` | x | First index with element >= x, or n. Always status 0 |
| `set_insert` | x | 1 if inserted, 0 if already present |
| `set_remove` | x | 1 if removed. Absent status 1 with value 0 |
| `set_contains` | x | 1 if present. Absent status 1 with value 0 |

Other failures return value 0 and preserve n. Invalid insert index takes priority
over full capacity. Existing set insertion succeeds even when full. Binary
search reads O(log n) elements. Shifting operations use O(n) reads/writes. Others
use O(1), except linear `find`. There is no auxiliary buffer.

For example, begin with capacity 4, length 0 and four caller-owned words:

```
push(p,4,0,9)       => (0,1,9)    active [9]
insert(p,4,1,0,3)   => (0,2,3)    active [3 9]
set_insert(p,4,2,9) => (0,2,0)    active [3 9]
pop(p,4,2)         => (0,1,9)    active [3]
```

## Ring deque/FIFO: deque.trame

Inputs start with `(p,c,n,h)`, where h counts the head slot.
For c > 0 require h < c. For c = 0 require h = 0. Active logical element i is at
`(h+i) mod c`, computed without overflowing h+i. Every operation returns
`(status,new_h,new_n,value)`.

| Function | Further inputs | Successful value / result |
| --- | --- | --- |
| `push_back` | x | Append x. Head preserved |
| `push_front` | x | Prepend x. Head decremented with wrap |
| `pop_front` | none | Remove first element. Head incremented with wrap |
| `pop_back` | none | Remove last element. Head preserved |
| `get` | i | Logical element i < n. Metadata preserved |

All are O(1). Failure preserves h,n and returns value 0. Empty deque head need
not be zero when capacity is positive. Example FIFO with c=2: push 4, push 7,
pop front => value 4 and `(h,n)=(1,1)`. Push 8 wraps into physical slot 0.
subsequent pop front returns 7, then 8.

## Min-heap priority queue: heap.trame

Inputs start with `(p,c,n)`. Results are `(status,new_n,value)`.

| Function | Further inputs | Successful value / result |
| --- | --- | --- |
| `push` | x | x. Sift up from new end |
| `pop` | none | Minimum. Replace root from last slot, then sift down |
| `peek` | none | Minimum. Preserve bytes and n |
| `replace` | x | Old minimum. Replace root and sift down, preserve n |

`pop`, `peek`, `replace` return status 1 on an empty heap. Failure returns value 0.
Equal children choose the left child. Equal values stop sifting. Push/pop/replace
use O(log n) accesses and constant extra scalar storage. Example: pushing 9,3,7
then repeatedly popping returns 3,7,9. One further pop returns `(1,0,0)`.

## Ordered map: ordered_map.trame

Inputs start with `(k,v,c,n,key)` where k/v name separate key/value buffers.
Results are `(status,new_n,value)`.

| Function | Further inputs | Successful value / result |
| --- | --- | --- |
| `get` | none | Value at key |
| `put` | value | Old value for update, 0 for a new key. Insert sorted |
| `remove` | none | Removed value. Shift both suffixes left |

Absence is status 1 for get/remove. A new key at capacity is status 2. Replacing
an existing key still succeeds. Use the returned length (or get before put) to
distinguish insertion from replacement when old value is 0. Search is O(log n),
update O(log n), insertion/removal O(n). Example: put(5,70), put(2,10), put(5,90)
leaves keys `[2 5]`, values `[10 90]`. The last call returns old value 70.

## Bitset: bitset.trame

Capacity c counts words. Require `c <= floor(u64::MAX / 64)`. This bounds both
byte offsets and total popcount. Logical bit i is word `i/64`, bit `i%64`, least
significant bit first. All words read by the operation must be initialized.
Results are `(status,value)`.

| Function | Inputs | Successful value / result |
| --- | --- | --- |
| `test` | p,c,bit | Previous bit as 0/1 |
| `assign` | p,c,bit,value:bool | Previous bit. Set or clear selected bit |
| `toggle` | p,c,bit | Previous bit. Flip selected bit |
| `clear` | p,c | 0. Zero all words without reading |
| `count` | p,c | Number of set bits. No writes |
| `union` | p,q,c | Replace p with p OR q. Number of changed words |
| `intersection` | p,q,c | Replace p with p AND q. Number of changed words |
| `difference` | p,q,c | Replace p with p AND NOT q. Changed words |
| `symmetric_difference` | p,q,c | Replace p with p XOR q. Changed words |

A bit whose word index >= c is status 1, value 0. Bad capacity is status 3,
value 0. Clear/count/algebra admit c=0. Algebra reads both words before writing
p, never writes q, and permits exact alias p=q. Otherwise the two ranges must
be disjoint. Algebra writes every destination word, including unchanged words.
Bit access is O(1), algebra/clear O(c), count O(c + number of set bits).
Example: assign bit 63 and bit 64 in two zero words gives count 2. Toggling
bit 63 returns previous bit 1 and gives count 1.

## Development boundary

The exact typed input/output registry is `checks/src/lib.rs`. Each function has
its own `<function>_contract` name within its closed module. The registry does
not implement full proof predicates or immutable Artifact authority binding.
Internal helpers (`shape`, `slot`, `read`, `write`, and module-specific
`ring_index`, `sift_up`, `sift_down`) require callers that
establish the bounds/invariants above. No API promises a logical tick count.

The `.trame` files are the single source of truth for the implementation.
Rust tests load those exact bytes with `Module::decode`, select the function in
the test-only module, then run the existing bounded evaluator. See
[CHECKS.md](CHECKS.md) for reproduction, limitations and the initial negative
result. Review and integrate these sources under the normal project workflow.
This library has no release or proof claim.
