# Floating-point encodings without a host floating-point mode

[Binary64 fields and comparisons](binary64.trame) and [binary16/32 conversion](half.trame) operate on unsigned **bit patterns**. A word's most significant bit is the sign. Use [separate byte-order functions](../binary/README.md) for a buffer. No import, memory access, rounding-mode dependency, generated exception, decimal conversion or claim of general floating arithmetic.

## Binary64: inspect, order and step

All inputs and results are u64 unless shown otherwise. All operations take constant work.

| Call | Result |
|---|---|
| `f64_decode(x)` | sign:bool (true for negative), kind:u16, raw biased exponent e:u16, raw 52-bit fraction f |
| `f64_pack(sign:bool,e:u16,f)` | status:u16, bits. With e > 2047 or f ≥ 2⁵² return (3,0); otherwise (0,exact bits), including NaNs |
| `f64_total_key(x)` | Unsigned key for all encodings; no two bit patterns share a key |
| `f64_compare(x,y)` | u16: 0 equal, 1 less, 2 greater, 3 unordered |
| `f64_distance(x,y)` | status:u16, number of adjacent **numerical** steps |
| `f64_advance(x,y,k)` | status:u16, bits after up to k such steps from x towards y |

Decode distinguishes zero (0), subnormal (1), normal finite (2), infinity (3), signaling NaN (4) and quiet NaN (5). For exponent 2047 and nonzero fraction, the top fraction bit distinguishes quiet (set) from signaling (clear). Sign and payload are preserved, not interpreted through a processor's floating-point environment.

Choose equality deliberately. Numerical comparison equates the two zeros and treats **any** NaN as unordered. For deterministic sorting of even NaNs, use the key: complement every bit of a negative value, flip just the sign bit otherwise. This reverses payload order on the negative side, places negative NaNs before negative infinity and puts −0 immediately before +0. Compare [Rust total_cmp](https://doc.rust-lang.org/stable/std/primitive.f64.html#method.total_cmp) and [C++ comparison algorithms](https://eel.is/c++draft/cmp.alg).

Distance and advance reject either NaN with (4,0), even at k = 0. Otherwise status is 0. Include infinities. With S = 2⁶³ and magnitude bits m, the rank is S−m on the negative side and S+m otherwise. Both zeros have rank S. Distances are absolute rank differences, **not absolute numerical errors**. To step one place up or down use k = 1 with target +∞ or −∞. No loop over the gap is needed.

* k = 0 keeps the starting bits. A positive count reaching or passing the target returns the exact target bits, even for the other signed zero.
* A zero reached **on the way** to a nonzero target takes the starting sign. From −2⁻¹⁰⁷⁴ to +2⁻¹⁰⁷⁴, one step gives −0 and two give +2⁻¹⁰⁷⁴.
* Compare [Python nextafter](https://docs.python.org/3/library/math.html#math.nextafter). The NaN refusal and signed-endpoint policy here are explicit; this is not a host call.

## Binary16 and binary32

`f16_to_f32(x:u16) → u32` widens exactly. For a finite nonzero subnormal, shift the ten fraction bits until the implicit leading bit appears, at most ten times. Each shift lowers the exponent by one. All finite half values, even the smallest subnormal, fit exactly in binary32.

`f32_to_f16(x:u32) → u16` rounds finite magnitudes to nearest, breaking ties towards an even last bit. Keep the sign including on underflow to zero. A magnitude of 2⁻²⁵ is exactly halfway to the smallest half subnormal and rounds to zero. At the other end 65504 is the largest finite half; 65520 rounds to infinity. Gradual underflow is not flush-to-zero.

For binary32 biased exponent e in 102…142 and 24-bit significand M, retain M divided by 2 raised to the power max(13,126−e), rounded once. The discarded bits determine less, greater or exactly halfway. Add the exponent contribution **after** rounding so a carry can produce the smallest normal, the next binade or infinity. Smaller exponents underflow; larger finite exponents overflow.

Both conversions preserve infinities. For NaNs keep the sign and align the fraction at its high end, extending with zeros or retaining the top ten bits. If narrowing would lose the entire nonzero payload, use 1 instead, never infinity. This policy preserves every half encoding on a round trip, including signaling NaNs. It is not a rule for arithmetic on NaNs.

Format references: [C++ interchange parameters](https://eel.is/c++draft/basic.extended.fp), [Python struct fields](https://docs.python.org/3/library/struct.html#format-characters). Packing formats do not prescribe this API's overflow or payload policy.

[Native caller](../../bootstrap/verify/cases/floating.trame) · [independent controls](../../bootstrap/recovery/trame/library_floating_controls.trame) (`library-floating stdlib`).
