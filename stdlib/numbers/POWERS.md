# Periodic bits, exact factors and large powers

[powers.trame](powers.trame) contains independent scalar procedures with no imports, storage or allocation. All numeric arguments and payloads are `u64`.

## Repeat a field

`bit_repeat(x,width) → value,ok`. Width 0 returns zero and false. Otherwise result bit j is input bit `j mod width`. This tiles the **low** field and keeps a partial final copy when needed. Any width ≥64 returns x unchanged, including the largest word. For smaller widths start with a masked field and double the covered length at most six times. No operation shifts by 64. Compare [C++ draft bit_repeat](https://eel.is/c++draft/bit.permute).

Example: `bit_repeat(1,3)` sets bits 0, 3, 6, …, 63. Bits at higher positions in the input do not change this result.

## Check a factor

* `is_multiple_of(x,d) → bool`. For a positive divisor check the remainder. For zero return whether x is zero, as for [Rust u64::is_multiple_of](https://doc.rust-lang.org/stable/std/primitive.u64.html#method.is_multiple_of).
* `checked_div_exact(x,d) → q,ok`. Require a nonzero divisor and no remainder. A refusal returns zero and false. The quotient times the divisor cannot exceed x, so one division and a checked reconstruction suffice. This rejects `(0,0)` even though the multiple predicate accepts it.

## Compute a power

* `overflowing_pow(base,exponent) → low,over`. Return the residue modulo 2⁶⁴ and a Boolean true exactly when the mathematical power is greater than 2⁶⁴−1. The residue alone is the wrapping result.
* `saturating_pow(base,exponent) → value`. Clamp an overflowing result to 2⁶⁴−1.
* For zero and false on overflow use the separate [checked_pow](README.md#scalar-module). All three take 0⁰ as 1.

Exponentiation by squaring processes at most 64 exponent bits, including for the largest exponent. Each word product fits in `u128`. Only square the factor when some exponent bits remain. For base 0 or 1 there is no overflow. For any larger base, overflow of an actually used product, or of a square needed for a remaining power, proves the final answer is too large. Keep that bit even when later modular results become small. For instance, 2⁶³ fits, 2⁶⁴ gives low zero with overflow, and (2⁶⁴−1)² gives low one with overflow.

[Native caller](../../bootstrap/verify/cases/powers.trame) · [independent controls](../../bootstrap/recovery/trame/library_powers_controls.trame).
