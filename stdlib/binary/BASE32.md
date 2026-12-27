# Base32 and a bounded chunk planner

Select just the procedures needed from [base32.trame](base32.trame). The module imports nothing. The chunk planner does not depend on a codec and works with [hex and Base64](ARMOUR.md) too. There is no global stream, allocator or hidden residual buffer.

## Strict Base32 and Base32hex

Use the [RFC 4648 alphabets and bit order](https://www.rfc-editor.org/rfc/rfc4648.html#section-6). This is a canonical subset: unlike the [Python decoding options](https://docs.python.org/3.15/library/base64.html#base64.b32decode), no optional whitespace, lowercase or aliases. The `hex` and `pad` arguments are booleans. Lengths and capacities are u64 bytes. All three return status:u16 and length:u64.

* `base32_size(n,pad)`: ⌈8n/5⌉ symbols, or 8⌈n/5⌉ with padding. Calculate in u128 before narrowing.
* `base32_encode(src,n,dst,cap,hex,pad)`: false for A–Z then 2–7, true for the [extended alphabet](https://www.rfc-editor.org/rfc/rfc4648.html#section-7) 0–9 then A–V. Fill unused low bits with zero. Append exactly the required `=` suffix when padded.
* `base32_decode(src,n,dst,cap,hex,pad)`: require that exact format. Padded length is a multiple of eight. Each tail of 2, 4, 5 or 7 symbols needs respectively 6, 4, 3 or 1 pad bytes if padded, none otherwise. No one-symbol, three-symbol or six-symbol tail. The unused low bits in the last symbol must be zero.

**0** succeeds, **1** malformed input, **2** short destination, **4** unrepresentable encoded size. Return the exact length on 0 and 2, zero otherwise. Use initialized stable readable input and separate disjoint write-only output. Change only the returned prefix on success; empty input requires no access. No stores on ordinary refusal; invalid memory can fault. Encoding checks representability and space before reading. Decoding checks impossible total lengths first and validates all syntax before checking space. For example, `MY======` represents one byte; `MZ======` is invalid, even with no room to write.

Encoding appends eight bits to at most four pending bits, then drains groups of five. Decoding validates each digit and the residue first. A valid symbol count leaves fewer than five unconsumed bits after splitting off all full bytes. A second pass appends five bits to at most seven pending bits. Each pass is linear, with constant auxiliary space.

## Stream without implicit state

`armour_window(radix,n,cap,decode) → s,take,produce`. This pure calculation chooses an integral prefix of a **nonfinal** buffer. It neither looks at the bytes nor validates them. Give radix 16, 32 or 64 as u64 and decode as bool.

| Radix | Encoder input → output | Decoder input → output |
|---|---|---|
| 16 | 1 → 2 | 2 → 1 |
| 32 | 5 → 8 | 8 → 5 |
| 64 | 3 → 4 | 4 → 3 |

* Unsupported radix: **3,0,0**. Reserve one byte before dividing n into decode groups (unless n is zero), so a full final group that might contain padding stays with the caller. Hex uses the same conservative rule. No complete processable group: **1,0,0**.
* No room for even one output group: **2,0,output group size**. Otherwise **0** and the largest whole-group prefix fitting both spans. Both products are bounded by the respective arguments.
* Process this prefix with the corresponding **unpadded** codec, so a misplaced pad is never silently accepted. Advance by take and produce only on success. Retain all unconsumed bytes. At end-of-stream call the ordinary codec on the remainder with the requested padding policy. If the consumer needs an all-or-nothing publication, keep earlier output private until that last call succeeds.

For six input bytes `foobar` with radix 32 and 16 output bytes, encode the first five without padding, then the remaining byte with padding. In reverse the planner takes eight of the 16 symbols and leaves the other eight to the final call. The [native caller](../../bootstrap/verify/cases/b32.trame) checks these [standard examples](https://www.rfc-editor.org/rfc/rfc4648.html#section-10) and the [independent controls](../../bootstrap/recovery/trame/library_b32_controls.trame) check both strict alphabets (`library-b32 stdlib`).
