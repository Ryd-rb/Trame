# Order statistics and checked folds

In these modules `p,c,n` means an aligned pointer to u64 words, capacity in **words**, and initialized live length. Require n ≤ c ≤ 2⁶¹−1. Only the live prefix is accessed. Lengths, scalars and payloads are u64. Import `NAME procedure NAME_contract`. All results begin with a u16 status. Invalid metadata (**3**) precedes an empty sample or out-of-range request (**1**). Both refuse **before any access**. Arithmetic overflow (**4**) may read a prefix. All refusals return zero payloads and leave memory unchanged. Missing rights or uninitialized reads are faults, not refusals.

For nonnegative integer frequencies see [weighted observations](FREQUENCY.md). The ordered queries there use read-only slices, not in-place selection.

## [Selection](select.trame)

Supply read/write access. Each success permutes the multiset in place, not stably. Include [sort](sort.trame) first: only `sort_u64` and its dependencies are required. No recursion, heap or caller scratch.

| Function after (p,c,n) | Result and effect |
|---|---|
| `select_nth_u64` (k) | Return the value at zero-based sorted rank k and put it at p[k]. Earlier values ≤ it, later values ≥ it. Require k < n. |
| `partial_sort_u64` (k) | Sort the k smallest values into the prefix. Tail order unspecified. Require k ≤ n. Zero is a no-access success; n selects a full sort. |
| `quantile_u64` (num,den) | Require 0 ≤ num ≤ den and den > 0, even when empty. Return exact floor and **remainder over den** of the inclusive, linearly interpolated quantile. Empty sample refuses. |
| `median_u64` | Same as quantile(1,2). The second word is 0 for an integer or 1 for an extra half. |

Example: for [9,1,1,6], rank 2 is 6, the two smallest are [1,1], the median is (3,1) = 3½ and the upper quartile is (6,3) = 6¾. The quartile denominator is 4, not the sample size.

**Bounds.** A pivot is the median of the two ends and middle word. In a pass, [0,lo) is smaller, [lo,i) equal, [i,hi) unknown and [hi,n) greater. One step consumes the first unknown: swap a smaller word with the first equal (or just advance when there are no equals), advance on equality, or swap a greater word with the last unknown and re-examine its replacement. The pivot occurs at least once. So keeping the strict side containing the rank shrinks the range; the right side subtracts the same offset from its rank and length. Every discarded word remains on its correct side. A budget of 3n bounds the total number of partition probes. Sort only the remaining range if the next pass would exceed that budget. This gives linear partition work, O(n log(n+1)) worst case and O(1) auxiliary words; sorting a selected prefix costs at most O(k log(k+1)) more. The budget is a safeguard, not a measured optimum.

For the quantile, divide (n−1)×num by den to get rank i and remainder r. Select x at i. If r is nonzero, i < n−1; the minimum y of the remaining suffix is the next order statistic even among ties. Divide (y−x)×r by den and add the integer part to x; return the residual unchanged. Both products fit u128, and the result cannot exceed y. No truncation before interpolation, floating point or double rounding.

## [Read-only folds](fold.trame)

No imports. One forward pass, constant auxiliary space. The dot inputs may overlap, including exact identity. All lengths obey the same extent rule.

| Function | Contract |
|---|---|
| `mean_u64(p,c,n)` | Floor and remainder over n. Refuse an empty sample. The exact sum is below 2¹²⁵. |
| `checked_product_u64(p,c,n)` | Start at 1. Refuse the first prefix product outside u64, **even if a later factor is zero**. |
| `checked_dot_u64(p,c,q,d,n)` | Start at 0. Add p[i]×q[i] with both capacities c,d checked before reading. Refuse the first prefix outside u64. |

A prefix about to be extended fits u64, so even the maximum next product plus that prefix is below 2¹²⁸. No intermediate wrap or reassociation. For [2,3,7], the mean is (4,0); the product is 42 and the self-dot is 62.

Use `library_cases library-statistics stdlib` for the [independent contract checks](../../bootstrap/recovery/trame/library_control_main.trame). [Programs](../../bootstrap/verify/library.trame) also builds and replays a [native caller](../../bootstrap/verify/cases/statistics.trame) with the actual modules. These are development checks, not a proof over all inputs or a speed claim.
