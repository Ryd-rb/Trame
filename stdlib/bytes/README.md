# Bounded scanning

The [Scan module](scan.trame) implements five routines directly in Trame. Each takes `(source ptr, length u64, cursor u64)`. Bind a live, initialized byte slice of at least that length. All accesses are read-only. Byte positions are zero-based. The [UM16 compiler](../../progress/provisional/self-host/encoder-01/work/encoder.trame) is its first client.

| Function | Returns |
|---|---|
| `byte_at` | A u16 byte or 256 at or beyond the end |
| `skip_horizontal` | Cursor after consecutive spaces or tabs |
| `line_end` | Success and next cursor for LF, CRLF or exact end of input |
| `decimal16` | Success, next cursor and u16 for canonical unsigned decimal. Rejects overflow, missing digits and leading zeros |
| `short_word` | Next cursor and the first five lowercase ASCII letters or digits packed into a u64 after a leading byte 1 |

A caller must check the delimiter after a prefix. A failed parse never licenses a buffer access or an implicit conversion.
