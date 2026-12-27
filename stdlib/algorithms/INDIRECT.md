# Stable order without moving the records

[Indirect](indirect.trame) reads a contiguous u64 key column. It never writes to the keys. Use the resulting **zero-based row numbers** to visit any number of parallel columns. Build keys once; no callback, hidden allocation or global comparator. For a strided column or multiple keys choose [stable radix ordering](RADIX.md). [Select](../SELECTION.md) only the roots needed: for example, `rank_at_u64` needs no heap routines or stores.

For keys `[9,3,9,MAX,0,9]`:

| Request | Result |
|---|---|
| Ascending order | [4,1,0,2,5,3] |
| First three descending | [3,0,2], **not** [3,5,2] |
| Key 9 in that prefix | [1,3) |
| Row at descending rank 3 | (5,9) |
| Descending rank of row 5 | 3 |

The comparison is by unsigned key, then by **increasing original position**. Descending reverses only the first part. This is the stable tie rule of [Julia sortperm](https://docs.julialang.org/en/v1/base/sort/#Base.sortperm). Like [NumPy argsort](https://numpy.org/doc/stable/reference/generated/numpy.argsort.html) and [searchsorted with a sorter](https://numpy.org/doc/stable/reference/generated/numpy.searchsorted.html), ordering and lookup are separate operations. Unlike a [partition](https://numpy.org/doc/stable/reference/generated/numpy.argpartition.html), even a truncated result is ordered, with an exact tie break at the cutoff.

## Calls

All calls start with `p:ptr,c,n` (initialized aligned key array, capacity and live length in **words**), end with `desc:bool`, and use `NAME_contract`. All numbers are u64 except status s:u16. Require n ≤ c ≤ 2⁶¹−1. q:ptr is a separate aligned array of u64 indices. Payloads on refusal are zero. Status 0 means success. Actual access faults are not statuses.

| Root | Between n and desc | Result |
|---|---|---|
| `argsort_u64` | q,d | s; write n indices |
| `argpartial_u64` | q,d,k | s; write the first k indices of the full order |
| `rank_at_u64` | i | s,rank of source row i |
| `argselect_u64` | k | s,index,key at rank k |
| `order_prefix_u64` | q,m | s,number of valid indices before the first error |
| `equal_range_by_index_u64` | q,m,key | s,lo,hi in the order vector, not the key column |

1. Reject invalid key metadata, output capacity d > 2⁶¹−1, or input length m > n with **3**. Next, reject a partial count k > n or a single rank/row ≥ n with **1**. Then reject d below the requested output count with **2**. All three checks precede any access. No writes on refusal.
2. Sorting uses precisely the requested prefix of q as read/write storage; it may start uninitialized. An empty output needs no access. For a single input and output write index 0 without reading p. Rank and select have no destination array.
3. For validation or search supply m initialized, readable indices. Validation stops **before** the first out-of-bounds index, duplicate or inversion in the sense that the returned length excludes it. It reads no later index and never uses an invalid index to read a key. A valid shorter vector need not contain the best rows of the whole column. With m=n, strict order and bounds also establish a permutation.
4. Search assumes validation would give m. Results delimit matching keys in q: lo counts strictly better keys and hi counts better or equal keys. A miss returns the insertion point twice. No access for m=0. Binary search rejects an out-of-range index encountered on its path with **3** before using that index. It does **not** check the rest of the vector. Validate untrusted orders separately, then keep both inputs unchanged.

## Why these bounds hold

Complementing each key when descending converts both directions to ordinary unsigned comparisons. The two-part comparison is a strict total order on valid indices.

* Sort the best k with a max heap **inside q**. Seed it with the first k positions. Every better arrival displaces the worst retained row; all discarded rows remain outside the best k. Removing the maximum into each last live slot yields sorted indices. O(n log(k+1)) work for k ≥ 1 and O(1) auxiliary words besides the result.
* Rank counts strictly better rows in one pass. Selection first finds the minimum and maximum transformed keys. Bisect this closed interval at the upper midpoint `hi − ((hi − lo) >> 1)`. Counting keys below it says which half contains rank k. Keep the count below the current low endpoint. At convergence a final scan in original order picks the required equal key. Even over the full u64 domain the midpoint fits and at most 64 bisections are needed. For repeated queries prefer a materialized order. For mutable data see [in-place selection](STATISTICS.md).
* Validation reads at most m positions. Search uses two lower-bound walks with distinct equality rules, O(log(m+1)) comparisons. Neither needs scratch.

[Native composition](../../bootstrap/verify/cases/indirect.trame) and [independent controls](../../bootstrap/recovery/trame/library_indirect_controls.trame) are development checks, not physical speed or release claims.
