# Text primitives

Use the [byte cursor contract](../binary/README.md#byte-cursor-contract-also-used-by-text). These modules do not import each other, tables, an allocator, the host text runtime or a locale. For example, [choose](../SELECTION.md) `validate_utf8` to exclude the encoder and all integer conversions. See the [combined client](../../bootstrap/verify/cases/codecs.trame).

## [Strict UTF-8](utf8.trame)

* `utf8_width(x:u32) → u64` gives 1–4, or 0 for a non-scalar.
* `utf8_next(p,n,i) → (u16,u32,u64)` reads one scalar. `utf8_put(p,c,i,x:u32) → (u16,u64)` writes one. The final index is in **bytes**. Read returns 1 for an incomplete legal prefix and 4 for malformed available bytes. `e0` is incomplete, but `e0 80` already fails. Writes reject a non-scalar before checking space.
* `validate_utf8(p,n) → (u16, valid_bytes:u64, scalar_count:u64)` validates the whole span. Even on error, both counts describe the complete valid prefix. The byte count points at the **start** of the first invalid or incomplete scalar. For `61 c3 a9 f0 90` return `(1,3,2)`; retain the final two bytes for the next chunk. Empty input succeeds with both counts zero.

Only shortest representations of U+0000 through U+10FFFF excluding U+D800–U+DFFF. Leads C2–DF need one continuation, E0–EF two, F0–F4 three. Restrict the first continuation after E0 to A0–BF, ED to 80–9F, F0 to 90–BF and F4 to 80–8F. All other continuations must be 80–BF. This excludes overlong forms, surrogates and excess values before interpreting a partial suffix. Noncharacters, NUL and a byte order mark are ordinary scalars. No replacement, normalization, case folding, grapheme or display-width policy.

At most four byte accesses per scalar. Validation reads each examined byte once and uses constant storage. Each accepted scalar advances the offset by at least one, so the scalar count never exceeds the byte count.

## [Unsigned integers](integer.trame)

* `parse_u64(p,n,i,base) → (u16,u64,u64)` consumes the longest leading run of ASCII digits in base 2–36. ASCII letters of either case mean 10–35. Leading zeros are allowed. No whitespace, sign, separators or radix prefix. Stop **before** the first non-digit. In base 16, `0xff` consumes only `0`. Require `next == n` separately for whole-field parsing. No digits returns 1. Overflow returns 4, not a shorter successful parse.
* `format_u64(p,c,i,base,v) → (u16,u64)` writes minimal lowercase digits, including one `0` for zero, without a terminator. It counts digits first and writes backward only when the entire field fits.

For the maximum word `M`, precompute `q = M / base` and `r = M − q × base` once. Accept a digit `d` only when `v < q` or `v == q` and `d ≤ r`. Thus both checked multiply and add fit. Parsing is linear in bytes examined, including any leading zeros. Formatting needs at most 64 digits, constant storage and no temporary string; the same quotient supplies the next value and the digit remainder.

[Independent controls](../../bootstrap/recovery/trame/library_control_main.trame) run under `library-codecs stdlib`. Checked examples and branch observations are not proof for every input.
