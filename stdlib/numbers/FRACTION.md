# Exact signed fractions

[fraction.trame](fraction.trame) provides runtime signed arithmetic with explicit bounds, no imports, storage or allocator. For unsigned operands up to u64 see [unsigned ratios](ARITHMETIC.md#unsigned-ratios). For a decimal coefficient and a rounding policy use [fixed point](FIXED.md).

Supply a and c as i64 numerators, b and d as u64 denominators. Unreduced inputs are fine. Status is u16. A fraction result is an i64 numerator followed by a positive u64 denominator. All operations are exact; they do not choose an approximation on overflow.

| Procedure | Result after status |
|---|---|
| `fraction_reduce(a,b)` | Lowest terms for a/b |
| `fraction_add(a,b,c,d)` | a/b + c/d |
| `fraction_sub(a,b,c,d)` | a/b − c/d |
| `fraction_mul(a,b,c,d)` | (a/b) × (c/d) |
| `fraction_div(a,b,c,d)` | (a/b) ÷ (c/d) |
| `fraction_order(a,b,c,d)` | Single i64: −1, 0, +1 for less, equal, greater |

**0** succeeds. **3** means an input denominator is zero or the divisor in a division is zero. **2** means the **reduced** result is outside the chosen bounds. Refusals clear every payload. On success zero is always 0/1.

## Bounds

For comparison, each signed cross product fits i128: its magnitude is at most 2⁶³(2⁶⁴ − 1). Compare the products directly without subtracting. For arithmetic, first widen to i128 before taking an absolute value. Keep signs separate from u128 magnitudes. Two cross products may need more than the positive i128 range even when the answer fits. Their sum is at most 2¹²⁸ − 2⁶⁴. For opposite signs subtract the smaller magnitude from the larger. No product of two denominators exceeds (2⁶⁴ − 1)². Divide both magnitudes by the Euclidean GCD before checking the asymmetric signed limits and denominator bound.

For example, adding −2⁶³/(2⁶⁴ − 2) to itself succeeds with −2⁶³/(2⁶³ − 1). Subtracting −2⁶³/1 from zero refuses with 2. Reduction takes logarithmically many remainder steps with constant auxiliary space. Comparison uses no GCD.

[Native caller](../../bootstrap/verify/cases/fraction.trame) · [independent controls](../../bootstrap/recovery/trame/library_fraction_controls.trame) (`library-fraction stdlib`).
