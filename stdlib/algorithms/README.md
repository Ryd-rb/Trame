# Algorithms on u64 slices

Each [module](../README.md) stands alone: no imports, recursion, dynamic allocation or caller scratch. Use the whole file or [select](../SELECTION.md) specific operations. Import `NAME procedure NAME_contract`. Names without a public row below are private helpers.

The first arguments are `p:ptr, c:u64, n:u64`. The caller supplies naturally aligned live u64 storage, capacity `c` **in elements** and an initialized prefix `[0,n)`, with read access and, for mutations, exclusive write access. Storage and grants are obligations, not inferred from `c`. No element past that prefix is accessed. No access for an empty slice. All operations return a leading `u16` status: **0** success, **3** if `n > c` or `c > 2^61−1`. Invalid shape takes precedence. Refusals return only zero/false payloads and perform no reads or writes. A memory fault is not an ordinary refusal.

| Module / function | Extra u64 | Success payload and effect |
|---|---|---|
| [bounds](bounds.trame) `lower_bound_u64` | x | First index with value ≥ x, or n |
| `upper_bound_u64` | x | First index with value > x, or n |
| `equal_range_u64` | x | Both indices, half-open; equal when absent |
| `sorted_until_u64` | — | First i > 0 with a[i] < a[i−1], or n |
| [sequence](sequence.trame) `reverse_u64` | — | Reverse prefix in place |
| `rotate_left_u64` | k | Move first k elements to the end, preserving order in each part. k > n returns **1** unchanged; k = 0 or n is identity |
| `unique_u64` | — | Return new length after keeping one value from each **adjacent** equal run. Stable prefix; remaining slots below n unspecified |
| `next_permutation_u64` | — | Boolean true and the next distinct lexicographic order, or false and wrap to ascending order (also false for n < 2) |
| [sort](sort.trame) `sort_u64` | — | Ascending in place. No stability promise |

All index/length payloads are u64. The first three require nondecreasing input. They **do not** scan to validate it: call `sorted_until_u64` first if needed. Example: for `[1,3,3,9]`, query 3 gives `(0,1,3)` and query 5 gives `(0,3,3)`. For `[2,2,1,2]`, unique leaves `[2,1,2]`, not `[2,1]`.

## Bounds and verification

* Bisection halves `[lo,hi)`, selecting the first failure of `< x` or `≤ x`. `lo + hi` fits under the capacity guard. The second boundary starts at the first; no `x + 1` overflow. O(log(n+1)) work. The fourth operation is a linear check.
* Rotation reverses two parts and then the whole. Run compaction never writes ahead of its read cursor. The permutation pivot precedes a non-increasing suffix; swap with its rightmost greater value (which exists), then reverse the suffix. These operations are O(n).
* Sorting first tests the ordered prefix. On an inversion, resume insertion from there for n ≤ 16; otherwise build a max heap bottom-up and move each maximum to the shrinking suffix. Sifting moves a hole rather than exchanging both words at each level. Child indices fit even before the range test. Linear on ordered input, O(n log n) worst case and O(1) auxiliary words. The small cutoff is an engineering choice, not a measured optimum.
* Run `library_cases library-algorithms stdlib` for [independent interpreter controls](../../bootstrap/recovery/trame/library_control_main.trame). They include exhaustive short arrays, rank/linear/brute-force oracles, larger patterns, canaries and access faults. The [native caller](../../bootstrap/verify/cases/algorithms.trame) links a bounds subset and two whole modules with the existing request runner under [Programs](../../bootstrap/verify/library.trame). Neither suite proves all paths, establishes speed on another target or authorizes release.
