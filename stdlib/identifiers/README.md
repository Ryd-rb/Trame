# Identifiers and URI component bytes

Use [UUIDs](uuid.trame) and [percent encoding](percent.trame) separately. Each depends only on small procedures from [hex](../binary/hex.trame). [Selecting](../SELECTION.md) `uuid_layout` alone requires **no provider or memory**. None of these operations generates an identifier, opens a connection, interprets text or resolves a path.

All lengths, counts and halves are u64. Status is u16. Use stable initialized readable bytes `p[0,n)` and disjoint, exclusively writable `q[0,c)`. No special alignment or output read rights. On success (0) a writer changes exactly `[0,size)`, no terminator. On short output (2) it gives the exact required size. Malformed input (1) or invalid length metadata (3) returns zero payloads. Ordinary refusals make no stores. A missing grant is a fault, not a status. Space usage is constant apart from the supplied spans.

## UUIDs

* `uuid_read(p,n) → (status,hi,lo)` accepts exactly 36 ASCII bytes in [RFC 9562 text form](https://www.rfc-editor.org/rfc/rfc9562.html#section-4): 8-4-4-4-12 hex digits, either case. Other lengths fail with 1 before access. No braces, URN prefix, whitespace or undashed input. The first 16 digits form the high word, most significant digit first; the rest form the low word. No native GUID byte swapping.
* `uuid_write(q,c,hi,lo,upper:bool) → (status,size)` produces exactly this spelling. Choose uppercase letters with true, lowercase with false. Always 36 bytes.
* `uuid_layout(hi,lo) → (nibble:u8,variant:u8)` returns bits 15–12 of `hi` and the class of the leading bits of `lo`: `0` → 0, `10` → 1, `110` → 2, `111` → 3. Class 1 is the standard layout. Interpret the nibble as a version only in its appropriate layout. All bit patterns, including nil and max, are data. There is no validity or uniqueness test.

Example: `01234567-89ab-4def-8000-000000000001` gives words `0123456789ab4def` and `8000000000000001` in hex, with layout `(4,1)`. The reader consumes exactly 32 nibbles on success. A left shift appends four bits only after the digit and position have been checked.

## Percent encoding

| Operation | Result |
|---|---|
| `percent_size(p,n,plus:bool)` | status, encoded size |
| `percent_encode(p,n,q,c,plus:bool)` | status, encoded size |
| `percent_decode(p,n,q,c,plus:bool)` | status, decoded size |

Encode a **single component**, not an entire URI. Only the [RFC 3986 unreserved set](https://www.rfc-editor.org/rfc/rfc3986.html#section-2.3) stays literal: ASCII letters, digits and `-._~`. All other bytes become uppercase `%HH`, including slash, percent, plus, NUL and non-ASCII. With `plus=true`, space instead becomes `+`, as in [Python quote_plus](https://docs.python.org/3.15/library/urllib.parse.html#urllib.parse.quote_plus). Use the same policy for decoding.

For `a+b /%` the two spellings are `a%2Bb%20%2F%25` and `a%2Bb+%2F%25`. Decode once: `%252F` becomes `%2F`, not a slash. A raw plus becomes a space only under the plus policy. All other literal bytes pass through. Require two hex digits after every percent; accept either case and escapes of unreserved bytes. This is not a canonical URI validator.

Encoding and sizing reject `n > 6148914691236517205` (maximum word divided by three) with 3 before access. Decoding only shrinks or preserves length. Both writers scan first for exact size, so even zero capacity cannot hide a malformed escape. Each step consumes at least one byte, no more than the remaining extent. The writing pass uses the same stable input; total work is linear.

[Native composition](../../bootstrap/verify/cases/identifiers.trame) · [independent controls](../../bootstrap/recovery/trame/library_identifiers_controls.trame) (`library-identifiers stdlib`).
