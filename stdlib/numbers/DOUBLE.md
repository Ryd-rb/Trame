# Binary64 arithmetic with explicit flags

[double.trame](double.trame) provides four independently selectable routines. Each takes two raw binary64 bit patterns (u64) and returns **(flags:u16,bits:u64)**. It reads no memory and has no imports or floating-point environment. It does use wide integer arithmetic.

| Call | Mathematical operation |
|---|---|
| `f64_add(x,y)` | x + y |
| `f64_sub(x,y)` | x − y |
| `f64_mul(x,y)` | x × y |
| `f64_div(x,y)` | x / y |

Use the [binary32 numerical policy and flag table](REAL.md#numerical-policy) at **binary64 precision**: 53 significant bits, biased exponent 1…2046 for normals, smallest normal 2⁻¹⁰²², smallest positive subnormal 2⁻¹⁰⁷⁴. Round once to nearest, ties even. Preserve signed zero, except exact cancellation gives +0 (−0 plus −0 gives −0). Product and quotient signs are the XOR of operand signs except for NaNs. Flags apply to this result, not a refusal or a sticky register.

* 0 exact (or quiet NaN propagation); 1 invalid, including signaling NaN; 2 finite nonzero divided by zero; 16 inexact; 20 overflow and inexact; 24 tiny **after** rounding and inexact. Invalid operations and all NaN propagation produce `0x7ff8000000000000`.
* 1/3 gives `0x3fd5555555555555` with flag 16. Half the smallest subnormal gives zero with 24. Multiply the smallest normal by the predecessor of 1 and the result rounds up to the smallest normal with 16.
* At the top, the overflow threshold is 2¹⁰²⁴ − 2⁹⁷⁰. Adding 2⁹⁶⁹ to the largest finite value still rounds down to that finite value with 16.

## Integer bounds

For a nonzero finite magnitude use M × 2^(E−3123), with 2⁵² ≤ M < 2⁵³. Normals set E to biased exponent plus 2048. For subnormals begin at 2049, shifting the fraction left and decreasing E until the leading bit appears (at most 52 shifts). Thus 1997 ≤ E ≤ 4094. The extra bias keeps all intermediate exponents positive.

1. Addition aligns the smaller value and preserves a sticky low bit with three extra places. [The same cancellation argument](REAL.md#how-to-audit-the-finite-path) applies: if alignment lost bits, at most one left shift follows subtraction. The extended sum fits 57 bits. Exact cancellation is handled before normalizing the difference.
2. Multiplication forms the full 106-bit product. Shift by 49 or 50 to retain 56 bits, setting the low bit if restoring the shift would lose anything. Set E to E₁ + E₂ − 3071, plus one for the larger shift.
3. Division shifts the numerator by 55 or 56 (the latter for M₁ < M₂). One wide division suffices: the product of quotient and denominator is at most the 109-bit dividend. Compare them to determine the sticky bit. Set E to E₁ + 3071 − E₂, minus one for the larger shift.
4. Shift with sticky again if necessary to the subnormal scale. Round the retained significand using the low three bits; the tie goes up only for odd retained values. For assembly, cap the exponent contribution at 2046 before shifting it by 52. This cap affects only overflowing values. Even with a carry the sum fits u64; clip to infinity before attaching the sign.

These bounds are not an exhaustive proof or a timing result. For raw order, neighbors and classification see [binary64 fields](FLOATING.md); for signed and unsigned integers see [conversions](CONVERT.md).

[Native caller](../../bootstrap/verify/cases/double.trame) · [independent controls](../../bootstrap/recovery/trame/library_double_controls.trame) (`library-double stdlib`).
