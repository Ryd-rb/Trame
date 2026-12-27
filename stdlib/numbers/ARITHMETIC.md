# Exact arithmetic without a numeric runtime

Four independent [selectable modules](../SELECTION.md). No imports, storage, allocation or recursive calls. Unless noted otherwise, inputs and numeric results are `u64`. As in [scalar](README.md), a checked tuple ends in `ok:bool`. A refusal returns false with **all** numeric payloads zero. Check the flag: a zero can be a valid answer. No arbitrary-precision, floating-point, or constant-time guarantee.

For longer chains over borrowed slices see [multiword arithmetic](LIMBS.md).

## [Word operations](word.trame)

| Call | Result |
|---|---|
| `carrying_add(a,b,carry:bool)` | Low word of `a+b+carry`, carry out (`bool`) |
| `borrowing_sub(a,b,borrow:bool)` | Low word of `a−b−borrow`, borrow out (`bool`) |
| `widening_mul(a,b)` | Low word then high word of `a×b` |
| `carrying_mul_add(a,b,c,d)` | Low then high of `a×b+c+d` |
| `mul_div_rem(a,b,d)` | `(q,r,ok)` for the full product divided by `d`. Refuse zero divisor or quotient outside a word. |

The first two flags are **digits, not success flags**. Chain from the least significant limb with false initially. Two modular steps and overflow comparisons account for the incoming bit. For `M = 2^64−1`, `M²+2M = 2^128−1`; neither multiplication loses a bit. The quotient fits exactly when the high word is less than the divisor. A small product uses word division; the wide path computes its remainder as `product−q×d` after a single wide divide.

## [Signed division](division.trame)

Each takes `(a:i64,b:i64)` and returns `(q:i64,r:i64,ok:bool)`. Refuse `b = 0` or `I64_MIN / −1` before dividing. On success `a = b×q + r` mathematically, even if an intermediate would not fit in `i64`.

| Call | Rounding | Example `(−7, 3)` | Example `(7, −3)` |
|---|---|---|---|
| `floor_div_rem` | toward −∞; nonzero remainder has divisor's sign | −3, 2 | −3, −2 |
| `ceil_div_rem` | toward +∞; nonzero remainder has opposite sign | −2, −1 | −2, 1 |
| `euclidean_div_rem` | `0 ≤ r < abs(b)` | −3, 2 | −2, 1 |

For truncation use `signed_div_rem` in [scalar.trame](scalar.trame). Here `div_truncated` is a local helper. Only a nonzero remainder can require a one-unit correction. Its magnitude is strictly less than the divisor's; the correction never negates `I64_MIN`.

## [Counts](combinatorics.trame)

`binomial(n,k)` counts unordered choices; `permutations(n,k)` counts ordered choices, both without replacement. Both return `(value,ok)`. Empty choice → one, `k > n` → zero, exact count too large → refusal.

* For binomials take `s = min(k,n−k)`. If `s ≥ 34`, the count is at least `C(68,34) = 28453041475240576740`. Otherwise use at most 33 exact steps: multiply `C(n−s+j−1,j−1)` by `n−s+j` in two words, then divide by `j` **before** testing the new count. The sequence cannot decrease.
* A falling product with `k ≥ 21` is at least `21!`. Otherwise multiply at most 20 factors. The bounds apply after rejecting an empty choice space.

## Unsigned ratios

[ratio.trame](ratio.trame) accepts unreduced pairs. Each input denominator must be positive. Canonical output is in lowest terms with zero represented by `0/1`.

| Call | Result |
|---|---|
| `reduce_ratio(a,b)` | `(numerator,denominator,ok)` for `a/b` |
| `compare_ratios(a,b,c,d)` | `(order:i64,ok)` for `a/b` vs `c/d`: −1, 0, +1 |
| `multiply_ratios(a,b,c,d)` | `(numerator,denominator,ok)` for the product |
| `divide_ratios(a,b,c,d)` | Same for the quotient; also refuse `c = 0` |

Compare two full-width cross products. For multiplication, reduce each input by Euclidean remainders, then cancel across the two numerator/denominator pairs. Cancellation only removes factors, so previously coprime pairs stay coprime. Check both resulting products for fit. Division validates the original divisor's denominator before using its reciprocal. `(M/2)×(2/M)` returns `1/1`, not overflow. Each product needs at most four word-sized GCDs and constant storage.

[Native client](../../bootstrap/verify/cases/arithmetic.trame) · [independent controls](../../bootstrap/recovery/trame/library_control_main.trame). Concrete checks and these bounds are development evidence, not a proof of the compiler or a release.
