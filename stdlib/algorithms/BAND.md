# Exact edit distance up to a threshold

[band.trame](band.trame) is an alternative to [full-grid edit distance](SEQUENCES.md#pairwise-comparisons) for callers who need to know whether two sequences are within k edits and want the exact cost if so. Each insertion, deletion or substitution costs one. No primitive swap. No allocation, imports, recursion or edit script.

All lengths, capacities, costs, thresholds and budgets are u64. Status s is u16. All refusal payloads are zero. No access is made on preflight failure. Faults remain faults.

* `edit_band_plan(n,m,k) → s,words,cells`. Reject n or m above 2⁶¹−1 (3), then length difference greater than k (1). Empty input needs zero words and zero comparison cells. For two nonempty inputs the scratch count is min(min(n,m)+1, 2k+1), evaluated mathematically. Count exactly the prefix pairs (i,j) with 1 ≤ i ≤ n, 1 ≤ j ≤ m, |i−j| ≤ k. A count too large for u64 gives 5.
* `edit_within_u64(p,n,b,m,q,d,k,limit) → s,cost`. Supply two read-only initialized u64 arrays p,b (may alias) and a disjoint, initially uninitialized read/write scratch area q of capacity d words. All naturally aligned. Reject n,m,d above 2⁶¹−1 (3), excessive length gap (1), short scratch (2), and finally too many cells for limit (5), in that order. Empty comparisons require no memory, including the nonempty side. Otherwise, scratch through words is unspecified after comparison. Return the exact distance with status 0 if at most k; otherwise return (1,0).

For n=m=128 and k=2, the plan requires 634 cells and 5 scratch words. The full-grid procedure uses 16,384 cells and 128 words. These are comparison and storage counts, not a time measurement. With a wide band the full-grid version can use one **less** scratch word. Neither cell count includes initializing the boundaries.

## Why the band is sufficient

At every prefix pair along an edit path, the absolute difference in lengths is bounded by the edits spent so far. A path costing at most k therefore never leaves the band. Scores above k can be replaced by a single larger marker because all increments are nonnegative. For k greater than both lengths, clamp the working radius to the larger length: the whole grid fits and no exact distance can exceed it.

After the length-gap check the omitted interior cells form two triangles. For side length x, put t=max(0,x−k); the triangle has t(t−1)/2 cells. Subtract both counts from n×m in u128. This avoids overflow even when the complete grid exceeds a word but the admitted band fits.

Use the shorter input as columns. The band's left edge stays still or moves right one column per row. Write the new row from slot zero. At each step the old cell above is either in the same slot, one slot ahead or outside the band. Save it before overwriting for the next diagonal. When the left edge advances, the old first slot supplies the first diagonal. The right edge grows by at most one, so newly exposed slots are never read uninitialized. Work is O(1 + cells), constant space beyond the planned row.

[Native caller](../../bootstrap/verify/cases/band.trame) · [independent controls](../../bootstrap/recovery/trame/library_band_controls.trame) (`library-band stdlib`).
