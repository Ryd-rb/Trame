# Change floating-point storage width once

[widths.trame](widths.trame) operates on raw unsigned bits. No arithmetic flags, floating-point environment, memory, imports or hidden conversion through another storage format. See [binary16 ↔ binary32](FLOATING.md#binary16-and-binary32) for the other pair and [integer conversions](CONVERT.md) for numerical integers.

| Widen exactly | Narrow to nearest, ties even |
|---|---|
| `f16_to_f64(x:u16) → u64` | `f64_to_f16(x:u64) → u16` |
| `f32_to_f64(x:u32) → u64` | `f64_to_f32(x:u64) → u32` |
| `bf16_to_f32(x:u16) → u32` | `f32_to_bf16(x:u32) → u16` |

Here bf16 has one sign bit, eight exponent bits with bias 127 and **seven** fraction bits. It corresponds to the high 16 bits of binary32 for exactly representable inputs. It is not binary16, whose five exponent and ten fraction bits give a different trade-off. The routines do not assume any specific processor's subnormal or exception policy.

* Preserve the sign, including for infinities and zeros. Use gradual underflow. Overflow starts at the midpoint between the largest finite value and the next power of two.
* For NaNs preserve sign and align the fraction, including the quiet bit, at its high end. Fill added bits with zeros; if truncation would erase the whole nonzero fraction, substitute 1. Do not silently convert signaling to quiet or a NaN to infinity.
* **Avoid double rounding.** The binary64 value 1 + 2⁻¹¹ + 2⁻⁵², bits `0x3ff0020000000001`, rounds directly to half `0x3c01`. Passing through binary32 first loses the last term, giving a midpoint that rounds to `0x3c00` instead.

## Bounds

Binary16 and binary32 widening shifts a subnormal at most 10 or 23 times. Every nonzero finite input fits a normal binary64 value exactly. For narrowing from binary64 let e be the biased exponent, b the destination fraction width and d its bias. Handle nonfinite encodings first. For e below 1023−d−b round to signed zero; above 1023+d round to signed infinity. In between, shift the full 53-bit significand by

```text
52 − b + max(0, 1024 − d − e)
```

This count lies in 29…53. Compare the exact remainder with half the divisor, adding one on a tie only if the retained integer is odd. Add the exponent part after rounding so a carry can cross a binade, the subnormal boundary or the overflow threshold. For bf16 the exponent range is unchanged: shift by 16 and use the same rounding rule, handling NaNs separately. Widening bf16 appends 16 zeros.

[Native caller](../../bootstrap/verify/cases/widths.trame) · [independent controls](../../bootstrap/recovery/trame/library_widths_controls.trame) (`library-widths stdlib`).
