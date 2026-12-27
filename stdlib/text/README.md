# Text primitives

Use the [byte cursor contract](../binary/README.md#byte-cursor-contract-also-used-by-text). Dependencies are explicit: signed integers use unsigned integers, and transcoding uses the two scalar codecs. No tables, allocator, host text runtime or locale. For example, [choose](../SELECTION.md) `validate_utf8` to exclude the encoder and all integer conversions. See the [combined client](../../bootstrap/verify/cases/codecs.trame).

[Port text operations](PORTING.md) · [Round a cut or step backwards](SEEK.md)

## [Strict UTF-8](utf8.trame)

* `utf8_width(x:u32) → u64` gives 1–4, or 0 for a non-scalar.
* `utf8_next(p,n,i) → (u16,u32,u64)` reads one scalar. `utf8_put(p,c,i,x:u32) → (u16,u64)` writes one. The final index is in **bytes**. Read returns 1 for an incomplete legal prefix and 4 for malformed available bytes. `e0` is incomplete, but `e0 80` already fails. Writes reject a non-scalar before checking space.
* `validate_utf8(p,n) → (u16, valid_bytes:u64, scalar_count:u64)` validates the whole span. Even on error, both counts describe the complete valid prefix. The byte count points at the **start** of the first invalid or incomplete scalar. For `61 c3 a9 f0 90` return `(1,3,2)`; retain the final two bytes for the next chunk. Empty input succeeds with both counts zero.

Only shortest representations of U+0000 through U+10FFFF excluding U+D800–U+DFFF. Leads C2–DF need one continuation, E0–EF two, F0–F4 three. Restrict the first continuation after E0 to A0–BF, ED to 80–9F, F0 to 90–BF and F4 to 80–8F. All other continuations must be 80–BF. This excludes overlong forms, surrogates and excess values before interpreting a partial suffix. Noncharacters, NUL and a byte order mark are ordinary scalars. No replacement, normalization, case folding, grapheme or display-width policy.

At most four byte accesses per scalar. Validation reads each examined byte once and uses constant storage. Each accepted scalar advances the offset by at least one, so the scalar count never exceeds the byte count.

## [Unsigned integers](integer.trame)

For signed interpretation, prefixes and padding as a single field, see [integer presentation](PRESENT.md). To combine fields and literal bytes, use [indexed messages](MESSAGE.md).

* `parse_u64(p,n,i,base) → (u16,u64,u64)` consumes the longest leading run of ASCII digits in base 2–36. ASCII letters of either case mean 10–35. Leading zeros are allowed. No whitespace, sign, separators or radix prefix. Stop **before** the first non-digit. In base 16, `0xff` consumes only `0`. Require `next == n` separately for whole-field parsing. No digits returns 1. Overflow returns 4, not a shorter successful parse.
* `format_u64(p,c,i,base,v) → (u16,u64)` writes minimal lowercase digits, including one `0` for zero, without a terminator. It counts digits first and writes backward only when the entire field fits.

For the maximum word `M`, precompute `q = M / base` and `r = M − q × base` once. Accept a digit `d` only when `v < q` or `v == q` and `d ≤ r`. Thus both checked multiply and add fit. Parsing is linear in bytes examined, including any leading zeros. Formatting needs at most 64 digits, constant storage and no temporary string; the same quotient supplies the next value and the digit remainder.

[Independent controls](../../bootstrap/recovery/trame/library_control_main.trame) run under `library-codecs stdlib`. Checked examples and branch observations are not proof for every input.

## [Signed integers](signed.trame) and field sizing

* `u64_width(base,v)` in [integer.trame](integer.trame) and `i64_width(base,v:i64)` in `signed.trame` return the exact byte count for formatting or 0 for an invalid base. Zero needs one byte. The largest possible width is 65 for signed minimum in binary.
* `parse_i64(p,n,i,base) → (u16,i64,u64)` accepts one optional ASCII `+` or `-`, unlike [C++ integer from_chars](https://eel.is/c++draft/charconv.from.chars). As with [Rust from_str_radix](https://doc.rust-lang.org/stable/std/primitive.i64.html#method.from_str_radix), signs count only when followed by digits. Unlike Rust we return the next offset for continued scanning. Same digit grammar as unsigned. `+f!` at base 16 returns `(0,15,2)`; `-0` parses as zero. No digits (including a lone sign) returns 1. Reject overflow with 4. Even after a sign, failures leave the cursor at the original start.
* `format_i64(p,c,i,base,v:i64) → (u16,u64)` writes a minus only for a negative value, then unsigned digits. It reserves a byte if necessary but commits the sign only **after** success. Failure to fit a number leaves even its sign byte untouched.

The signed module uses the unsigned one. Parse the magnitude with the unsigned limit, then enforce 2⁶³ for negatives and 2⁶³ − 1 otherwise. Negate in a wider signed type before narrowing. No absolute value of the signed minimum in its own type. Parsing may examine through the first terminator or unsigned overflow; formatting is bounded by the word width.

## [Strict UTF-16](utf16.trame)

**Byte** offsets, not code-unit offsets. `big:bool` selects big endian when true, little endian otherwise. Unaligned is fine. Never infer byte order, insert a terminator or strip a signature. U+FEFF is data.

* `utf16_width(x:u32) → u64` gives 2 or 4 bytes, 0 for a non-scalar.
* `utf16_next(p,n,i,big) → (u16,u32,u64)` and `utf16_put(p,c,i,x:u32,big) → (u16,u64)` follow the single-scalar byte cursor contract.
* `validate_utf16(p,n,big) → (u16,valid_bytes:u64,scalar_count:u64)` reports the complete prefix as for UTF-8. A high surrogate alone does not count.

Follow [Unicode D91](https://www.unicode.org/versions/Unicode17.0.0/core-spec/chapter-3/) and the [pair arithmetic](https://www.rfc-editor.org/rfc/rfc2781.html#section-2). A scalar above FFFF minus 10000 (hex) fits 20 bits. Add its upper ten bits to D800, its lower ten to DC00, in that order. The first unit must not be a low surrogate; after a high surrogate the second must be low. Reject even an incomplete unit with 4 when its available high byte makes it impossible: `dc` alone is invalid in big endian, but incomplete (1) in little endian. No replacements, allocation or lookup tables. At most four byte loads or stores per scalar.

## [Resume conversion](transcode.trame)

`utf8_to_utf16(p,n,i,q,c,j,big)` and `utf16_to_utf8(p,n,i,q,c,j,big)` return `(status:u16,src_next:u64,dst_next:u64)`. Supply disjoint input `[i,n)` at `p` and output `[j,c)` at `q`. Byte order applies only to UTF-16. Supply both codec modules before the adapter. [Project](../SELECTION.md) one direction to omit reverse conversion, validation and unrelated encoders.

1. Bad offset: return `(3,i,j)` before access. If input is exhausted, succeed even with zero output room.
2. Decode one scalar first. Stop for incomplete (1) or malformed (4) input **before** checking output space. Stop with 2 if a whole valid scalar would not fit.
3. On every return both cursors describe exactly the committed prefix. **Earlier scalars remain written.** No part of the unconsumed scalar is written. Retry at those cursors after extending a partial input or providing more output. Treat 1 at final EOF as truncation; more input cannot repair 4.

Example: `41 f0 9f 98 80` to big endian in five bytes returns `(2,1,2)` with `00 41` written. Extend the capacity to six and resume at `(1,2)`: `(0,5,6)`, adding `d8 3d de 00`. Time linear in examined bytes, constant extra space. The [checked client](../../bootstrap/verify/cases/unicode.trame) round-trips signed digits and retries at a surrogate pair. Run `library-unicode stdlib` for [independent controls](../../bootstrap/recovery/trame/library_unicode_controls.trame).
