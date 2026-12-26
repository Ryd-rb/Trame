# Record and tagged union layouts

Use [these three functions](aggregate.trame) to plan **byte offsets**, not to create values. Select them [by name](../SELECTION.md). No allocator, native ABI, type inference, ownership, indexing service or hidden table. No function reads payload bytes or performs stores.

For the two layout calls, supply parallel arrays of sizes `p` and alignments `a`. Both are borrowed, initialized, naturally aligned, readable arrays of n u64s. They may alias. An alignment must be a power of two in 1…2⁶³. Sizes need not include tail padding. The enclosing base must be aligned to the returned alignment. A calculation cannot grant memory access.

Except for pointers and the first result `s:u16`, all quantities are u64. Success is 0. On ordinary failure **all** other results are zero. Missing required memory still faults.

## Products: all fields

`product_layout(p,a,n,k) → s,offset,total,align`

Start at zero. At each field in order, round the current end up to its alignment, take that offset, then add its size. This includes zero-sized fields. The result gives the offset of field k. Use **k = n** for the unpadded end instead. The aggregate alignment is the maximum field alignment or 1 for an empty product. The total is the end rounded up to this alignment, ready as an array stride.

| Field k | Size | Alignment | Offset | End |
|---|---:|---:|---:|---:|
| 0 | 3 | 1 | 0 | 3 |
| 1 | 5 | 4 | 4 | 9 |
| 2 | 0 | 8 | 16 | 16 |
| 3 | 9 | 2 | 16 | 25 |

For k = 4 this gives (0,25,32,8). An empty product with k = 0 gives (0,0,0,1). To compute **all** offsets in one pass instead of querying n times, accumulate [individual extensions](LAYOUT.md#place-a-record-or-reserve-a-region) and pad once.

## Sums: one active alternative

`variant_tag(n,w,t) → s,width` chooses an unsigned tag for n alternatives numbered from zero. Request w = 1, 2, 4 or 8 **bytes**. With w = 0 choose the smallest such width that represents every tag: 256 alternatives fit one byte; 257 need two. The count must be positive and the requested width sufficient (3); then check t < n (otherwise 1). This scalar operation accepts counts through 2⁶⁴−1 and does constant work.

`sum_layout(p,a,n,w,t) → s,offset,total,align` applies that rule. The tag starts at byte 0 and is aligned to its width. All alternatives start at the **same** payload offset: the maximum of the tag width and every alternative alignment. This is also the aggregate alignment. Add the largest alternative size to the offset and round up to this alignment. The example table, interpreted as four alternatives with w = 0, gives (0,8,24,8) for every valid tag. Even inactive alternatives affect the stride.

Specify the tag's [byte order](../binary/README.md) separately. Never transmit uninitialized padding or inactive storage. These calls do not guarantee that the tag matches a live value.

## Validation and bounds

1. Both layout calls reject n > 2⁶¹−1 with 3. Then k > n gives 1 for a product; a sum checks the tag as above. No arrays are accessed on these refusals.
2. Invalid alignment gives 3 even after an oversized intermediate result. A final total outside u64 gives 4. A valid early field does not excuse a malformed late field.
3. One pass, O(n) work and constant extra space. Each product step adds less than 2⁶⁴ + 2⁶³, so even the maximum count and final padding fit u128. For a sum the common offset suffices because every smaller power of two divides it.

Compare [Rust's representation rules](https://doc.rust-lang.org/reference/type-layout.html) for field order and alignment, [C++ variant](https://eel.is/c++draft/variant.general) for managed lifetimes and [Python struct](https://docs.python.org/3/library/struct.html#byte-order-size-and-alignment) for explicit byte order. Do not equate any of these layouts by default: for instance, Python does not automatically add final record padding.

[Native caller](../../bootstrap/verify/cases/aggregate.trame) · [independent controls](../../bootstrap/recovery/trame/library_aggregate_controls.trame) (`library-aggregate stdlib`).
