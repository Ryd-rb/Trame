# Correctly rounded square roots

[roots.trame](roots.trame) provides `f32_sqrt(x:u32) → flags:u16,bits:u32` and `f64_sqrt(x:u64) → flags:u16,bits:u64`. Each works directly on raw binary32 or binary64 bits, with no imported math library, rounding-mode dependency, allocation or memory. Pick either width on its own.

| Input | Flags and result |
|---|---|
| ±0 or +∞ | 0 and the original bits, including the zero sign |
| Quiet or signaling NaN, either sign | 0 or 1 respectively, canonical quiet NaN |
| Negative, nonzero and not NaN (including −∞) | 1 and canonical quiet NaN |
| Positive finite | 0 if exact, 16 otherwise; nearest square root at input precision |

Use the canonical NaNs and per-operation flag convention of [binary32](REAL.md) and [binary64](DOUBLE.md). For example, the positive square root of the smallest binary64 subnormal is exactly 2⁻⁵³⁷. The corresponding binary32 case is √2 × 2⁻⁷⁵ and must be rounded.

## Why an integer remainder decides the last bit

Let b be 23 or 52. Normalize x = M × 2^(e−b) with 2ᵇ ≤ M < 2^(b+1). For subnormals this takes at most b left shifts. Split e = 2h + t with t either 0 or 1; the implementation adds twice the bias before halving, so negative exponents also use floor. The result is normal even for the smallest positive input.

The unrounded significand is √A, where A = M × 2^(b+t). A fits 48 or 106 bits, so use u64 or u128 respectively. Begin at r = 2^(b+1), above √A. Set q = floor(A/r). If q < r, replace r by floor((r+q)/2) and repeat. Otherwise stop.

* Each update decreases r by at least 1 and cannot cross below floor(√A): the average with A/r is at least √A and flooring q before this final floor gives the same integer. Thus division always has a positive divisor. Stopping requires r² ≤ A, so the final r is exactly floor(√A).
* For the real-valued update, (r−√A)/(r+√A) is squared at each step. It starts at most 1/3. Flooring can only accelerate progress until the integer floor is reached. After six updates the remaining error, if still positive, is less than one even for binary64, so at most one more update is needed.
* Set R = A−r². Exactness is R = 0. The halfway point squared is r²+r+¼, never an integer. Round up precisely for R > r. No approximate host square root or second rounding is involved.

[Native caller](../../bootstrap/verify/cases/roots.trame) · [independent controls](../../bootstrap/recovery/trame/library_roots_controls.trame) (`library-roots stdlib`).
