# Positional permutations without enumeration

Use [permute.trame](permute.trame) to place **k distinct positions** chosen from 0 through n−1. Order matters. Equal values at different positions remain distinct, as in [Python permutations](https://docs.python.org/3/library/itertools.html#itertools.permutations). This differs from [advancing a sequence of values](README.md) with repeated keys. The next operation resets at the end, like [C++ next_permutation](https://eel.is/c++draft/alg.permutation.generators). Use [combinations](ITERATE.md) when order does not matter.

Supply [mask.trame](../numbers/mask.trame) before permute, then your caller. Only rank uses `mask_rank`; writing or advancing a choice needs only `mask_select`. No table, allocator, factorial array, recursion or persistent iterator object.

## Choose, partition and resume

All positions, counts and ordinals are u64. p points to c naturally aligned u64 words. Status s is u16. In order, reject c above 2⁶¹−1 or n above 64 (3), k > n (1), k > c (2), before access. k=0 has one empty choice. No operation accesses a word beyond the first k. Ordinary refusals clear payloads and do not write; memory faults remain faults.

* `permutation_at_u64(p,c,n,k,ordinal) → s`. Write the zero-based lexicographic choice. Only write rights required. An ordinal past the last choice gives 1 before any access. Even if the [total count](../numbers/ARITHMETIC.md#counts) exceeds u64, any representable ordinal below the mathematical count works.
* `permutation_rank_u64(p,c,n,k) → s,ordinal`. Read the choice. A duplicate or out-of-domain position gives 4. A valid choice whose ordinal exceeds u64 gives 5. The maximum word itself is valid.
* `permutation_next_u64(p,c,n,k) → s,advanced:bool`. Validate before writing (4 as above), then change p in place. A successor gives true. At the end restore the first choice and return false. A rank too large for one word does not prevent advancing.

For n=4,k=3 the 24 choices begin 012,013,021,023. Ordinal 13 is 203; the next is 210. To process [13,17), start with ordinal 13 and advance three times. Do not visit the previous thirteen choices. Starting at 321 and advancing returns false and leaves 012.

## Bounds and invariants

At index i, there are d = n−i remaining positions. The digit for a position x is the number of remaining positions below x. Rank is accumulated as rank × d + digit, in u128, saturating at 2⁶⁴. Further steps cannot decrease that bound. Continue checking membership even after saturation, so a malformed final element still gives 4.

For an ordinal r, multiply the radices from n−k+1 upward until a product first exceeds r. If no product exceeds it, refuse (empty choice handled separately). The product **before** the crossing fits in u64; the crossing itself needs at most 70 bits. All earlier digits in output order are zero. At the crossing, dividing r by the saved product gives the digit and the remainder is the new ordinal. Divide the product by the next radix to get the next suffix size. Each digit is strictly below its radix, so selecting it must succeed. This proves placement before the first write without multiplying all k factors together.

To advance, free positions from the right until a larger replacement is available. Replace at the rightmost such index using the least larger free position, then emit the lowest remaining positions in order. With no replacement the entire choice is free. This gives the least strict successor or the first choice respectively, without rank arithmetic.

Storage is constant in addition to the k result words. Rank and next take O(k) word work. Direct placement takes O(k + sum of digits), at most O(kn) for n ≤ 64, independent of how many choices precede it.

## Word masks

These operations use u64 throughout and have no imports. Bit 0 is least significant. Unlike a [rank/select index](../rank_select/README.md), they operate on one word.

* `mask_rank(mask,end)` counts set bits below end; positions beyond 63 never contribute. Constant work: combine neighboring bits into counts of pairs, then nibbles, then bytes. Every partial sum inside a byte is at most 8. Multiplication by the word with a 1 in every byte accumulates byte sums modulo 2⁶⁴. Totals never exceed 64, so the top byte is the exact sum, without carry between totals.
* `mask_select(mask,k)` gives the position of the kth set bit (zero-based), or 64 if absent. Clear k lowest set bits or stop at zero. The isolated next bit minus one has one set bit per smaller position; wrapping zero minus one gives all 64 bits. At most 64 removals.
* `mask_compress(value,mask)` packs the selected bits into low positions. `mask_expand(packed,mask)` distributes those low bits back and ignores unused high bits. Both preserve low-to-high order and clear all other positions. Work is proportional to the number of set mask bits, at most 64 steps. Compare [Java Long.compress and expand](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/lang/Long.html#compress(long,long)).

For mask 148 (positions 2,4,7), the rank below 7 is 2. Selecting 2 returns 7. Compressing 132 gives 5; expanding 5 or 13 gives 132.

[Native caller](../../bootstrap/verify/cases/permute.trame) · [independent controls](../../bootstrap/recovery/trame/library_permute_controls.trame) (`library-permute stdlib`).
