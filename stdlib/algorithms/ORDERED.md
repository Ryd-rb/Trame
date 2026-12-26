# Ordered slices

The three modules have no imports, hidden storage or recursion. [Pick](../SELECTION.md) a root such as `set_union_u64`; this keeps the shared walk but not the other public operations. A caller supplies storage and rights. A scalar capacity is not proof of either. A fault is not an ordinary refusal.

## Two inputs

Write `A` for `(a:ptr,ca:u64,n:u64)`, `B` for `(b:ptr,cb:u64,m:u64)`. Each input is a naturally aligned u64 array with an initialized readable prefix. The inputs may overlap, including exact identity. Each length must fit its capacity and all capacities (including output) must be at most `2^61−1` **words**. Invalid shape always takes precedence: return status 3 with zero/false payloads before any access. Only the live prefixes are read. Success has status 0. Status type is u16.

### [Sorted multiset operations](multiset.trame)

Both inputs must be **nondecreasing**. Check with [sorted_until_u64](README.md) if needed. These operations do not recheck ordering. The following calls take `(A,B,dst:ptr,c:u64)` and return `(status,length:u64)`. Supply a disjoint, aligned, writable output with capacity `c` words. Only `[0,length)` is written. On short output: status **2**, exact required length, no writes. A zero capacity can thus query size. Both a size query and a refusal may read inputs.

For each key occurring `x` times in A and `y` times in B:

| Function | Output multiplicity | Sufficient capacity |
|---|---|---|
| `merge_sorted_u64` | x + y | n + m |
| `set_union_u64` | max(x,y) | n + m |
| `set_intersection_u64` | min(x,y) | min(n,m) |
| `set_difference_u64` | max(x−y,0) | n |
| `set_symmetric_difference_u64` | absolute difference | n + m |

`includes_sorted_u64(A,B)` returns `(status,bool)`: true iff A has at least B's multiplicity for **every** key. For A = `[1,2,2,7]`, B = `[2,3,7,7]`, the union is `[1,2,2,3,7,7]`, intersection `[2,7]`, A−B `[1,2]`, symmetric difference `[1,2,3,7]`, and inclusion is false.

A two-cursor walk consumes at least one word each iteration. For multiset algebra, pair equal keys; emit a pair once for intersection/union and discard it for differences. In a merge, equal keys consume only the left item so both survive. The comparison never subtracts keys. The output count is at most `n+m < 2^62`. A sufficient capacity takes one pass. Otherwise first count without writing and only repeat if the result fits. O(n+m) time and O(1) auxiliary words.

### [Comparisons and partition](compare.trame)

No sortedness requirement.

* `compare_slice_u64(A,B)` → `(status,order:i64,prefix:u64)`. Compare unsigned values lexicographically; −1, 0, +1 mean less, equal, greater. The common-prefix length is the first mismatch or the shorter length. On a shared prefix the shorter slice sorts first.
* `starts_with_u64(A,B)` and `ends_with_u64(A,B)` → `(status,bool)`. Empty B matches. Longer B fails. Neither case reads a word.
* `partition_lt_u64(A,pivot:u64)` → `(status,boundary:u64)`. A needs exclusive read/write access. Reorder in place, keeping the multiset. The prefix before the boundary is strictly below the pivot, the suffix is not. Not stable. Opposing scans shrink the unknown interval at each step, swapping only out-of-place pairs.

Comparison work is bounded by the shorter length; partition is linear. All three kinds use constant space.

## [Stable sorting with observable ties](stable.trame)

`stable_sort_pairs_u64(p:ptr,capacity:u64,n:u64,scratch:ptr,slots:u64) → status:u16`. Counts are now in **pairs**: two consecutive u64 words `(key,payload)` at offsets 0 and 8, stride 16, alignment 8. Payload can be an original index or an application value. Supply disjoint read/write arrays; initialize the first `n` input pairs. Neither array is accessed past `n`. Scratch need not start initialized and its used prefix is unspecified afterwards.

1. Return 3 before access if `n > capacity` or either capacity exceeds `2^60−1` pairs.
2. Fewer than two pairs succeed untouched. Otherwise `slots < n` returns 2 before access, even if already sorted.
3. Return 0 with keys ascending and equal-key payloads in **original order**.

An ordered input takes one key scan. On an inversion, merge consecutive runs of widths 1, 2, 4, …, alternating the two buffers. Each merge takes the left element on equality; induction on run width gives stability, including a final short run. Only copy back if the last pass finished in scratch. Run endpoints are clipped at `n` and both doubling and address calculations fit under the capacity guard. O(n log n) worst-case work, `16n` caller scratch bytes and O(1) local storage. For single words without scratch see [sort_u64](README.md).

[Native requests](../../bootstrap/verify/cases/ordered.trame) exercise composition, multiplicities and stable pair associations. [Independent controls](../../bootstrap/recovery/trame/library_control_main.trame) use value counts and original positions. These are development checks, not a stability proof for a backend or a physical speed measurement.
