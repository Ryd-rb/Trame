# Unsigned words and signed displacement

[mixed.trame](mixed.trame) is a scalar module without imports, loads, stores or branches. Use it for numeric displacements such as file positions or table indices, **not** to manufacture pointers or permissions. A representable position may still be outside a region.

The first input `x` is a `u64` word, `delta` an `i64` signed displacement. Operations below refer to the **mathematical** sum or difference. Do not first narrow the unsigned word to a signed value or negate the displacement.

| Calls | Results |
|---|---|
| `overflowing_add_signed(x,delta)`, `overflowing_sub_signed(x,delta)` | Low 64 bits as `u64`, then `over:bool`. True means the result is below zero or above 2⁶⁴−1. Use only the first result for deliberate wrapping. |
| `checked_add_signed(x,delta)`, `checked_sub_signed(x,delta)` | Exact result and `true`, or zero and `false` on overflow. |
| `saturating_add_signed(x,delta)`, `saturating_sub_signed(x,delta)` | One `u64` result clamped to 0…2⁶⁴−1. |
| `checked_signed_diff(x,y)` | Both operands **unsigned**. Return `x−y` as `i64` and `true` if it fits, or zero and `false`. |

For a negative displacement, the word encoding adds a bias of 2⁶⁴. Consequently the ordinary unsigned carry (or borrow) has the *opposite* interpretation from the range error for that operation. For a nonnegative displacement the two agree. The modular operations and flag correction cover even −2⁶³; no signed absolute value or negation is needed. Signed difference uses a representable `i128` intermediate and checks both bounds before narrowing.

For example, `0−(−2⁶³)` succeeds with 2⁶³. To measure displacement, `checked_signed_diff(0,2⁶³)` succeeds with −2⁶³ but swapping those operands fails. Do not confuse these conventions with [two signed operands](README.md#scalar-module) or [a carry digit](ARITHMETIC.md#word-operations).

[Native caller](../../bootstrap/verify/cases/mixed.trame) · [independent controls](../../bootstrap/recovery/trame/library_mixed_controls.trame).
