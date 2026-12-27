# Trame integer numbers library

[Port Rust u64, C++ bit operations and Python int methods](PORTING.md) · [Shift counts](SHIFTS.md) · [Mixed signs](MIXED.md) · [Powers and periodic bits](POWERS.md) · [Multiword slices](LIMBS.md)

The authoritative implementation consists of `scalar.trame` and `bits.trame`, both genuine compact `!s1` UM-S modules. Their functions use integer and Boolean operations, typed block transfers and ordinary nonrecursive calls. They import no services and allocate no memory. The Rust crate in `checks/` is temporary development bootstrap and independent expected-result checking.

This resource owns scalar numbers only. Collections have separate ownership. API names are scoped by the containing module. Every API below is an ordinary function declaration with an explicitly registered development contract.

A checked result is `(value, success)`. Success is Boolean true. On invalid input or overflow every numeric payload is zero and success is false. Tuples such as division return `(quotient, remainder, success)`. No function relies on an implicit exception or caller arithmetic precondition. Bounds below are inclusive.

## Scalar module

The default entry is `checked_add`. Unless shown otherwise, arguments and numeric results are `u64`.

| Function | Inputs | Outputs and meaning |
|---|---|---|
| `checked_add` | a, b | checked a + b |
| `checked_sub` | a, b | checked a - b, failing when a < b |
| `checked_mul` | a, b | checked a * b |
| `div_rem` | a, b | quotient, remainder, success, failing when b = 0 |
| `ceil_div` | a, b | checked ceiling(a / b), failing when b = 0 |
| `round_div` | a, b | checked nearest integer to a / b, exact ties upward, failing when b = 0 |
| `align_down` | a, alignment | checked greatest multiple at most a, any positive alignment |
| `align_up` | a, alignment | checked smallest multiple at least a, any positive alignment, rejecting overflow |
| `min` | a, b | lesser argument |
| `max` | a, b | greater argument |
| `clamp` | x, lo, hi | checked bounded x, failing when lo > hi |
| `abs_diff` | a, b | mathematical absolute difference |
| `midpoint` | a, b | floor((a + b) / 2), including sums above u64 range |
| `saturating_add` | a, b | sum clamped to u64::MAX |
| `saturating_sub` | a, b | difference clamped to zero |
| `saturating_mul` | a, b | product clamped to u64::MAX |
| `gcd` | a, b | greatest common divisor, gcd(0, 0) = 0 |
| `lcm` | a, b | checked least common multiple, zero if either argument is zero |
| `checked_pow` | base, exponent | checked power, 0^0 = 1, all u64 exponents accepted |
| `isqrt` | x | floor square root |
| `signed_min` | i64 a, i64 b | i64 lesser argument |
| `signed_max` | i64 a, i64 b | i64 greater argument |
| `magnitude` | i64 a | exact u64 magnitude, including i64::MIN |
| `signum` | i64 a | i64 -1, 0 or 1 |
| `checked_signed_add` | i64 a, i64 b | checked i64 sum |
| `checked_signed_sub` | i64 a, i64 b | checked i64 difference |
| `checked_signed_mul` | i64 a, i64 b | checked i64 product |
| `signed_div_rem` | i64 a, i64 b | i64 quotient and remainder, success, truncation toward zero, failing for zero divisor or i64::MIN / -1 |
| `lerp` | a, b, t, denominator | checked floor((a * (denominator - t) + b * t) / denominator), requiring denominator > 0 and t <= denominator |
| `factorial` | n | checked factorial, succeeding for n <= 20 |
| `floor_log` | x, base | u8 exponent and success, floor logarithm, requiring x > 0 and base > 1 |

Wide intermediate arithmetic is explicit Trame `u128` or `i128`. The interpolation numerator cannot exceed u64::MAX * denominator on its guarded domain, so its u128 addition is bounded. Integer square root bisects an exclusive upper bound of 2^32 and tests candidates by division. Exponentiation uses at most 64 exponent shifts. Factorial checks its representable domain before multiplication. The logarithm has at most 63 divisions. The checked exponentiation convention includes 0^0 = 1.

## Bits module

The default entry is `popcount`. Words are `u64`, positions and counts are `u8`. Rotation counts range across all u8 values and reduce modulo 64.

| Function | Inputs | Outputs and meaning |
|---|---|---|
| `popcount` | x | u8 number of set bits |
| `trailing_zeros` | x | u8 count, 64 for zero |
| `leading_zeros` | x | u8 count, 64 for zero |
| `bit_width` | x | u8 significant width, zero for zero |
| `first_set` | x | u8 least set bit position and presence Boolean, zero/false for zero |
| `last_set` | x | u8 greatest set bit position and presence Boolean, zero/false for zero |
| `is_power_of_two` | x | Boolean, false for zero |
| `rotate_left` | x, u8 count | rotated word |
| `rotate_right` | x, u8 count | rotated word |
| `reverse_bits` | x | word with all 64 bits reversed |
| `swap_bytes` | x | word with eight bytes reversed, usable for explicit endian conversion |
| `low_mask` | u8 width | checked low-width mask, width 0 yields zero, width 64 yields u64::MAX, larger widths fail |
| `extract` | x, u8 offset, u8 width | checked low-aligned field, requiring offset + width <= 64 |
| `insert` | x, value, u8 offset, u8 width | checked replacement of field with value, requiring offset + width <= 64 and value fitting width |
| `next_power_of_two` | x | checked smallest power at least x, zero maps to one, inputs above 2^63 fail |
| `floor_power_of_two` | x | greatest power at most x, zero maps to zero |

Field positions count from the least significant bit. Empty fields accept offset 64. Empty extraction returns zero. Empty insertion accepts only value zero and returns x. Full-width fields accept offset zero. These cases are handled before shifts. All executed shift counts are below 64. Portable UM-S storage is little-endian. `swap_bytes` provides explicit conversion of the scalar representation without memory or host-endian assumptions.

## Example

The source of `align_up` calls the actual Trame `div_rem` and `checked_add` functions. In its increment block, the compact instruction is:

```trame
[sum [[v u64] [ok bool]] [call checked_add] [a d]]
```

Running `align_up(17, 8)` yields `(24, true)`. Running `align_up(18446744073709551615, 8)` yields `(0, false)`. Running `extract(4660, 4, 8)` yields `(35, true)`. Running `insert(4660, 255, 4, 8)` yields `(8180, true)`.

The [freight client](../../progress/provisional/self-host/compiler-01/work/cases/native/freight.trame) calls `ceil_div`, `checked_mul` and `checked_add` and checks all three success flags. Packing 514 units in boxes of 24 takes 22 boxes. With a price of 3 per box and a fixed charge of 11 the result is 77. The [campaign](../../bootstrap/verify/README.md) checks both the source and the actual native exit code. See [the historical multiplication example](https://github.com/Ryd-rb/Trame/blob/38d482a31bf9d7e7791bc1f37767c46226208dfe/stdlib/numbers/README.md) for the earlier harness. These examples carry no certification, physical performance or exhaustive proof claim.
