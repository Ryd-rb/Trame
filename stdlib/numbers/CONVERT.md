# Integers and binary64

[convert.trame](convert.trame) converts 64-bit integers to or from [binary64 bit patterns](FLOATING.md). The floating representation is a u64, not a host float or an integer approximation. These calls perform no memory access, have no imports and use constant work. Select each direction separately.

| Call | Integer type | Direction |
|---|---|---|
| `u64_to_f64(x)` | u64 | Encode |
| `i64_to_f64(x)` | i64 | Encode |
| `f64_to_u64(bits,mode)` | u64 | Decode |
| `f64_to_i64(bits,mode)` | i64 | Decode |

All return **(flags:u16,result)**. Flags 0 means exact. With 16 the result is usable but inexact. If a lossless conversion is required, **insist on zero**. With 1 the input is nonfinite or the rounded integer is out of range; with 3 the rounding mode is invalid. Both refusals clear the result. No saturation or wrapping.

## Encode: round to nearest, ties even

Zero becomes positive zero. The first 53 significant bits fit exactly. For larger magnitudes discard the excess low bits, rounding up past halfway or at halfway with an odd retained significand. Add the biased exponent contribution **after** rounding so carries into a new power of two work.

* 9007199254740993 becomes 9007199254740992. 9007199254740995 becomes 9007199254740996.
* The least i64 is exactly representable. The greatest u64 rounds to 2⁶⁴ with flag 16; decoding that pattern back to u64 fails with flag 1.

The encoder obtains the high bit with six conditional shifts. It widens signed inputs before taking the magnitude, so the least i64 never needs to be negated as i64.

## Decode: choose the policy, then check the range

Check mode before the bits. Use **0** for truncation toward zero, **1** for floor, **2** for ceiling and **3** for nearest with ties to an even integer. For −1.5 these give −1, −2, −1, −2. Both signed zeros give exact integer zero. Tiny nonzero results can round to zero with flag 16.

Apply range checks to the **rounded** mathematical value. For example, −0.5 to u64 with mode 3 gives (16,0), whereas mode 1 gives (1,0). Neither is an exact conversion.

For raw exponent e ≥ 1087, a finite magnitude is at least 2⁶⁴; infinity and NaN also lie in this rejected range of encodings. For 1075 ≤ e ≤ 1086 the exact magnitude is the 53-bit significand shifted left by e−1075. Otherwise divide by a power of two and inspect the remainder. A shift of 54 or more leaves a magnitude strictly below one half, so capping at 54 preserves both rounding and inexactness, including for subnormals.

[Native caller](../../bootstrap/verify/cases/convert.trame) · [independent controls](../../bootstrap/recovery/trame/library_convert_controls.trame) (`library-convert stdlib`).
