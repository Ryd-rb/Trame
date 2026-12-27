# Shift counts, lost bits and two-word inputs

[shifts.trame](shifts.trame) is a pure scalar module. No imports, storage or allocation. **Count overflow and discarded data are different questions.** Use the procedure whose flag reports the one you need.

Arguments `x,k,high,low` and values below are `u64`. A left shift discards high bits; a right shift fills with zeros. The count can be any `u64`. No underlying shift sees a count outside 0…63.

| Calls | Second result (Boolean) | First result |
|---|---|---|
| `overflowing_shl(x,k)`, `overflowing_shr(x,k)` | **wrapped** = k ≥ 64 | Shift by k modulo 64. Use this value alone for a wrapping count. |
| `checked_shl(x,k)`, `checked_shr(x,k)` | **ok** = k < 64 | Shift by k, or zero on failure. Use this value alone to zero-fill the whole word for a large count. |
| `shl_exact(x,k)`, `shr_exact(x,k)` | **ok** = k < 64 and no set bit discarded | Shift by k, or zero on failure. Reversing the shift recovers x on success. |
| `funnel_shl(high,low,k)`, `funnel_shr(high,low,k)` | **ok** = k < 64 | Shift the 128-bit pair left and return the high half, or right and return the low half. Zero on failure. |

With `x = 2⁶³ + 1` and `k = 1`, left shift gives `(2,false)` for the first row, `(2,true)` for the second and `(0,false)` for the third. For `x = 1` and `k = 64` it gives `(1,true)`, `(0,false)`, `(0,false)`. A checked count is not a checked multiplication.

For the pair `(1,255)`, a right funnel shift by eight gives 2⁵⁶. At zero, a left funnel returns `high` and a right funnel returns `low`. The transferred part uses two shifts in the opposite direction by 1 and 63−k, so the zero-count case never asks the machine to shift by 64. For arbitrary rotations of a single word use [rotate_left and rotate_right](README.md#bits-module).

## Signed distance

`shift_u64(x:u64,delta:i64) → u64` and `shift_i64(x:i64,delta:i64) → i64` shift **left** for a positive distance and **right** for a negative distance. Zero is identity. Left shifts keep the low 64 bits, even for signed inputs. A distance ≥64 gives zero. Right shifts of signed inputs round toward negative infinity: `shift_i64(-7,-2) = -2`. For distances ≤−64 only a negative signed input gives −1; everything else gives zero. Check the bound before negating so even the minimum signed distance is valid.

## Porting

* Rust [u64](https://doc.rust-lang.org/stable/std/primitive.u64.html) distinguishes count-checked, overflowing and unbounded shifts. [Exact shifts](https://doc.rust-lang.org/stable/std/primitive.u64.html#method.shl_exact) were marked experimental at 1.101. [Funnel shifts](https://doc.rust-lang.org/stable/std/primitive.u64.html#method.funnel_shl) reject out-of-range counts by panicking; here they return a failed check.
* C++ built-in [shift operators](https://eel.is/c++draft/expr.shift) require a nonnegative count below the promoted width. The newer draft's [library shifts](https://eel.is/c++draft/bit.shift) define signed distances; do not assume C++23 has those functions.
* Python [integer shifts](https://docs.python.org/3.15/library/stdtypes.html#bitwise-operations-on-integer-types) use nonnegative counts, not signed direction. A Python left shift can grow the integer. Check the count and choose exact or fixed-width semantics explicitly before narrowing.

[Native caller](../../bootstrap/verify/cases/shifts.trame) · [independent controls](../../bootstrap/recovery/trame/library_shifts_controls.trame).
