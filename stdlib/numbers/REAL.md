# Binary32 arithmetic with explicit flags

[real.trame](real.trame) offers four separately selectable integer implementations of binary32 operations. They take raw bits, not decimal strings. They need no floating-point unit, rounding-mode register, imported function, allocator or memory access. Use [separate conversions](FLOATING.md) to widen a binary16 value or narrow a result.

| Call | Mathematical operation |
|---|---|
| `f32_add(x,y)` | x + y |
| `f32_sub(x,y)` | x − y |
| `f32_mul(x,y)` | x × y |
| `f32_div(x,y)` | x / y |

For each call, x and y are u32 and the result is **(flags:u16,bits:u32)**. Flags belong only to that operation. They are **not a refusal code**: the returned bits matter even for an inexact or exceptional result. There is no automatic accumulation, trap or mode switch.

## Numerical policy

Round once to nearest with ties to an even low bit. Use gradual underflow. The sign of a product or quotient is the XOR of operand signs, including for infinities and zeros, except that all NaN results use one canonical encoding, `0x7fc00000`. Negate the sign of the second operand to subtract.

| Flags | Meaning | Example |
|---:|---|---|
| 0 | Exact result, including an exact subnormal; also quiet NaN propagation | Smallest normal × ½ |
| 1 | Invalid operation | 0/0, ∞/∞, 0×∞, opposite infinities added, signaling NaN |
| 2 | Division by zero | Finite nonzero divided by signed zero gives signed infinity |
| 16 | Inexact without overflow or underflow | 1/3 rounds to `0x3eaaaaab` |
| 20 | Overflow (4) and inexact | Largest finite × 2 gives infinity |
| 24 | Underflow (8) and inexact | Smallest subnormal × ½ rounds to zero |

* A NaN input takes priority. Flag invalid if either NaN is signaling, even when the other is quiet. Do not rely on payload preservation in arithmetic.
* An infinity divided by a finite operand, **including zero**, gives signed infinity without a flag. A finite number divided by infinity gives signed zero. An infinite sum or product is exact unless invalid or a finite result overflowed.
* Exact cancellation gives +0, except −0 plus −0 gives −0. A nonzero magnitude that rounds to zero retains its sign.
* Test tininess **after** rounding: the midpoint between the largest subnormal and smallest normal rounds to the smallest normal with flag 16, not 24. A magnitude at the midpoint between the largest finite value and 2¹²⁸ rounds to infinity. Just below that midpoint the inexact result can still be finite.

Compare the [rounding and exception categories](https://docs.oracle.com/cd/E19957-01/806-3568/ncg_math.html) and [exception examples](https://docs.oracle.com/cd/E19957-01/806-3568/ncg_handle.html). These functions specify just the four operations and policy above, not a complete floating-point environment, all IEEE operations or a fused multiply-add.

## How to audit the finite path

For nonzero finite magnitudes normalize the significand M into [2²³,2²⁴) and store a positive exponent E so the value is M × 2^(E−406). For normals E is the biased exponent plus 256; for subnormals begin at 257 and shift left until the leading bit appears, decrementing E for every shift. Thus 234 ≤ E ≤ 510.

Keep three extra places for rounding. A right shift with a sticky low bit sets that bit if any discarded bit was nonzero. A second such shift retains the distinction between an exact midpoint and a remainder strictly above or below it. An oversize shift of a nonzero intermediate contributes only the sticky bit.

1. **Addition.** Align the smaller magnitude. Add for equal signs, shifting right one place if there is a carry. For opposite signs, handle equality first, subtract magnitudes, then shift left to normalize. Alignment by at most three places is exact. A larger alignment can lose information, but then subtraction can require at most one left shift. In that case the sticky approximation of an inexact difference is odd and strictly less than one unit from the true extended difference. After one left shift it lies at remainder 2 or 6 modulo 8, strictly less than two units from the true value. Neither a tie nor exactness can be misclassified. Close cancellation instead uses the exact alignment case.
2. **Multiplication.** The product of two significands is in [2⁴⁶,2⁴⁸), so it fits a word. Shift by 20 or 21 to leave 27 significant bits including the sticky bit. Use E₁ + E₂ − 383, adding one for the larger shift.
3. **Division.** Shift the numerator by 26 bits, or 27 if M₁ < M₂. The dividend fits 51 bits. Divide, setting the low bit for a nonzero remainder. Use E₁ + 383 − E₂, subtracting one for the larger shift.
4. **Rounding.** If E < 257, shift with sticky to the smallest normal scale first. Of the low three bits, values above 4 require an increment and 4 requires an increment only for an odd retained significand. Add the exponent contribution after this increment so carries can cross a binade, normal or overflow boundary.

These bounds explain the implementation. Independent concrete executions are not a proof over all input pairs. Do not infer native throughput from the absence of imports.

[Native caller](../../bootstrap/verify/cases/real.trame) · [independent controls](../../bootstrap/recovery/trame/library_real_controls.trame) (`library-real stdlib`).
