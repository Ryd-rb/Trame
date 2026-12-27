# Jump to a positional combination

Use [choices.trame](choices.trame) when a worker should start at an ordinal without visiting every earlier combination. Supply [combinatorial counts](../numbers/combinatorics.trame), [iteration](iterate.trame), then choices. Ordered choices with distinct positions use the separate [permutation](PERMUTE.md) module.

The population is **abstract**: n positions 0…n−1. Pick k positions in increasing order without replacement, or nondecreasing order with `repeat=true`. Order is lexicographic on the indices, as in [Python's positional combinations](https://docs.python.org/3.15/library/itertools.html#itertools.combinations). Equal input values do not collapse positions. No input population storage, allocation or factorial tables.

## Calls

* `combination_at_u64(p,c,n,k,repeat,ordinal) → s`. Write the zero-based choice directly to the first k words. No prior contents or read access needed. If the ordinal is outside the mathematical count, return 1 before any access. A count above the word range makes **every** u64 ordinal valid, including the maximum.
* `combination_rank_u64(p,c,n,k,repeat) → s,ordinal`. Read only the first k initialized words. Invalid order or index gives 3 even when an earlier prefix would already put the rank out of range. A valid rank above 2⁶⁴−1 gives 5; that maximum itself is representable. Zero payload on refusal.

All counts and indices are `u64`, the policy is Boolean and `s:u16` is zero on success. Use a naturally aligned u64 array at p with capacity c words. As in [sequential iteration](ITERATE.md#combinations-without-a-container), first reject c above 2⁶¹−1 with 3, then impossible choices with 1 (k>n without replacement, n=0<k with replacement), then k>c with 2. All before access. There is one empty choice even for an empty population. No ordinary refusal writes. A memory fault is not a refusal.

For n=5,k=3 without replacement, rank 5 gives `0,3,4`. Advance that choice with `combination_next_u64` to obtain `1,2,3` at rank 6. At n=2⁶⁴−1 and k=2, ordinal 2⁶⁴−1 gives `1,3` without replacement and `1,1` with it. These calls do not require the entire count, or even n+k−1, to fit a word.

## Counting skipped choices

With r slots left including the current position and the next legal position at least a, let T(x) be n−x−1 without replacement or n−x+r−2 with replacement. Starting with x leaves B(x) = C(T(x), r−1) suffixes. The number of choices before x in this part of the search is

```text
C(T(a)+1,r) − C(T(x)+1,r).
```

A direct subtraction of *saturated* binomials would be wrong. If x>a and B(a) already exceeds the word limit, the skip must overflow. Otherwise evaluate each term as B(y) × (T(y)+1) / r. Both B values fit because they never increase. If T(a) exceeded a word, its nontrivial binomial would already have exceeded one. The product is at most (2⁶⁴−1) × 2⁶⁴, so a u128 intermediate suffices. For x=a the skip is exactly zero regardless of count.

Ranking adds these skips with saturation one past the largest representable rank. Direct placement searches for the greatest x whose skip fits the residual ordinal. Use the first position without a search when its block alone suffices. A zero residual can fill the entire remaining suffix in order. The last slot needs just one addition. Constant auxiliary space, at most 64 search steps per position. Each [binomial](../numbers/ARITHMETIC.md#counts) needs at most 33 product steps.

[Native caller](../../bootstrap/verify/cases/choices.trame) · [independent controls](../../bootstrap/recovery/trame/library_choices_controls.trame).
