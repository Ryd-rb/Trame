# Text-safe byte representations

Use [hex](hex.trame), [Base64](base64.trame) or [ASCII](../text/ascii.trame) independently. [Select](../SELECTION.md) just one direction if needed. No imports, locale, heap, static tables, line wrapping or terminators. All lengths are in **bytes**. These are representations, not integrity, confidentiality or authentication mechanisms.

## Whole-buffer codecs

Arguments not marked otherwise are u64. `src:ptr` must supply `n` stable readable bytes. `dst:ptr` is disjoint writable storage of capacity `c`. No alignment beyond a byte. Every call returns `(status:u16,length:u64)`:

| Status | Meaning |
|---|---|
| 0 | Exact length. An encoding/decoding call writes only `[0,length)`; empty input succeeds without access. |
| 1 | Malformed input, zero length. Takes precedence over short output when decoding. |
| 2 | Valid input but short output; exact required length. No source access on a short **encode**. |
| 4 | Encoded size would overflow u64, zero length. No access. |

No output is written on an ordinary refusal. A memory or permission fault is not an ordinary refusal. Sizing and encoding are independent of input contents when deciding space. Decoding validates first; it can inspect the entire input even when `c = 0`.

| Procedure | Meaning |
|---|---|
| `hex_size(n)` | Twice the input size if representable |
| `hex_encode(src,n,dst,c,upper:bool)` | Two digits per byte, high nibble first; true uppercase, false lowercase |
| `hex_decode(src,n,dst,c)` | Even number of hex digits, either case, no separators or prefix |
| `base64_size(n,pad:bool)` | Four bytes per full triple; one or two spare bytes need two or three symbols respectively, four with padding |
| `base64_encode(src,n,dst,c,url:bool,pad:bool)` | Standard alphabet (`+/`) or URL-safe (`-_` if true), with or without `=` padding |
| `base64_decode(src,n,dst,c,url:bool,pad:bool)` | Require the selected alphabet and padding policy exactly |

Use the [RFC 4648](https://www.rfc-editor.org/rfc/rfc4648.html) alphabets, not a permissive transport decoder. No whitespace, ignored bytes, mixed alphabets or nonzero spare bits. Padded input must consist of complete groups of four with exactly the required trailing `=` signs. Unpadded forbids `=` and lengths congruent to 1 modulo 4. For example, `Zg==` and `Zg` encode `f` with and without padding; `Zh==` is rejected because the second symbol has nonzero unused bits. The two bytes `fb ff` give `+/8=` or `-_8=` in the padded variants.

Sizing is O(1): for `M=2^64−1`, hex accepts through `floor(M/2)`, Base64 accepts through `3×floor(M/4)` bytes padded or two more unpadded. Both codecs use O(n) work and O(1) storage. Encoding Base64 appends eight input bits to at most four pending bits, then emits all full groups of six. Decoding appends six to at most six pending bits, then emits a full byte if available. Only the low pending bits matter. Two, three and four final symbols yield one, two and three bytes; a complete decode therefore finishes at a byte-emitting step.

## ASCII, not Unicode case conversion

`ascii_flags(c:u8) → u16` combines all applicable bits. Non-ASCII bytes yield zero.

| Bit value | Class |
|---|---|
| 1 / 2 | Lowercase a–z / uppercase A–Z |
| 4 / 8 | Decimal digit / hex digit |
| 16 | Whitespace: 9 through 13 inclusive, plus 32. Includes vertical tab. |
| 32 / 64 | Printable 32–126 / control 0–31 and 127 |
| 128 | ASCII 0–127 |

* `ascii_lower(c:u8)` and `ascii_upper(c:u8)` return a u8. Only ASCII letters change.
* `ascii_trim(p:ptr,n)` returns half-open u64 indices after removing outer whitespace. All whitespace gives `(n,n)`. Empty gives `(0,0)`.
* `ascii_equal_ignore_case(a:ptr,n,b:ptr,m)` returns bool. Unequal lengths fail without access. Otherwise compare all bytes after ASCII folding, stopping at the first mismatch. NUL is data.
* `ascii_change_case(p:ptr,n,upper:bool)` returns no payload. Supply exclusive read/write rights to the live bytes. True selects uppercase. Bytes ≥128 are preserved; use a different policy for Unicode.

[Independent controls](../../bootstrap/recovery/trame/library_control_main.trame) and a [native caller](../../bootstrap/verify/cases/armour.trame) cover these contracts under the reconstruction campaign. Verification remains specific to the tested inputs and targets.
