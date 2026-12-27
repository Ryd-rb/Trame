# Fixed point and integer rounding

Represent a decimal as a signed 64-bit coefficient and a scale from 0 through 18. For example, `-120500` at scale 4 means −12.0500. Scale is **not** carried in the coefficient. Keep it with the unit (price, weight, duration) and choose a policy at every rounding step. There is no ambient precision, floating point, locale, heap or import. The [module](fixed.trame) can be [projected](../SELECTION.md) down to one operation. See the [native caller](../../bootstrap/verify/cases/fixed.trame).

## Arithmetic

All operations except the writer return `(status:u16, coefficient:i64, inexact:bool)`. The first five compute one exact mathematical value and round **once** to the target coefficient. Inexact means discarded nonzero information, not discarded zeros. Failure always returns coefficient zero and inexact false. Coefficients and divisors are `i64`, scale and mode arguments `u8`.

| Procedure | Value to round |
|---|---|
| `mul_div_i64(a,b,divisor,mode)` | a × b / divisor |
| `fixed_rescale(value,from,to,mode)` | value × 10^to / 10^from |
| `fixed_multiply(a,b,scale,mode)` | a × b / 10^scale |
| `fixed_divide(a,b,scale,mode)` | a × 10^scale / b |
| `fixed_read(p,n,scale,mode)` | parsed decimal × 10^scale |

For multiply and divide both inputs and the result have the **same** scale. Thus multiplying 250 by 105 with scale 2 and ties-to-even returns 262 with inexact true: 2.50 × 1.05 = 2.625. Do not separately round an intermediate product. Signed 128-bit intermediates suffice: the largest absolute product is 2^126 and multiplying by a power of ten uses at most 10^18. The final result must fit a signed 64-bit word. There is no modulo reduction.

## Policies and refusals

The first eight modes correspond to [Python decimal rounding policies](https://docs.python.org/3.15/library/decimal.html#rounding-modes), with explicit parameters rather than a thread context. Integral values never change.

| Mode | On a noninteger |
|---|---|
| 0 | nearest, ties to even |
| 1 | nearest, ties away from zero |
| 2 | truncate toward zero |
| 3 | floor (toward −∞) |
| 4 | ceiling (toward +∞) |
| 5 | away from zero |
| 6 | nearest, ties toward zero |
| 7 | if the last digit after truncation is 0 or 5, round away from zero; otherwise truncate |
| 8 | refuse inexact results |

Status 0 succeeds. An invalid scale or mode returns 3 before any access, then zero denominator returns 1 or invalid decimal syntax returns 6. In mode 8 a noninteger returns 5 before the final width check. A rounded coefficient outside the signed range returns 4. For example, `fixed_divide(-100,300,3,3)` yields `(0,-334,true)`; mode 8 instead yields `(5,0,false)`.

## Text

`fixed_read` reads an initialized, immutable range of `n:u64` bytes at `p`. The entire ASCII input must match `[+-]?[0-9]+([.][0-9]+)?`. No exponent or space. Allow leading zeros and any fractional length; normalize negative zero. A missing integer or trailing dot is invalid. The scanner bounds the retained magnitude with an out-of-range sentinel, but still validates the entire number. For discarded digits it needs just the first digit and whether any later digit is nonzero. This distinguishes ties from values strictly above or below a tie, even after long tails.

`fixed_write(q,capacity,value,scale,trim:bool)` returns `(status:u16,size:u64)`. It emits ASCII with a minus only for a negative value, at least one integer digit, exactly scale fractional digits unless trimming removes trailing zeros, and a point only when fractional digits remain. No terminator. At most 21 bytes. Invalid scale returns (3,0). A short capacity returns (2,required) without stores; capacity zero is a size query. Success writes exactly the indicated bytes and never reads the destination. For −12.0500 the two spellings are `-12.0500` and `-12.05`.

The arithmetic and writer are bounded by word width; reading takes linear time. All use constant auxiliary space. Callers must supply actual byte grants for accessed ranges; declared lengths and capacities do not confer rights.
