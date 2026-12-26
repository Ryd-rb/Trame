# Source coordinates and diagnostic events

These modules do not enable tracing, open a sink or format a clock. Select them independently. All byte counts, positions and ordinary numbers are u64. Status s is u16. Input p is read-only UTF-8. Invalid access still faults; a status is not a permission.

## [Source positions](source.trame)

Supply [utf8_next](../text/utf8.trame). Convert from a byte offset to three kinds of logical column, or back to an offset. This makes the choice of column explicit, as in [editor position encodings](https://microsoft.github.io/language-server-protocol/specifications/lsp/3.17/specification/#positionEncodingKind). These are **not** screen cells or graphemes. This profile counts **LF only** as a line break. CR, tab, combining marks, a BOM and NUL are ordinary scalars. Rows and columns start at zero; adapt to the consumer rather than assuming a [language's convention](https://doc.rust-lang.org/stable/std/panic/struct.Location.html#method.column).

* `source_position(p,n,i) → s,row,bytes,units,scalars`. A position i > n gives 3 before access. Decode precisely [0,i). Columns count UTF-8 bytes, UTF-16 code units and Unicode scalar values since the last LF. Incomplete or invalid prefixes give 4, including a cut in the middle of a scalar. No suffix bytes are read.
* `source_offset(p,n,row,column,unit:u8) → s,i`. Set unit to 1 for bytes, 2 for UTF-16 or 4 for scalars. Other values give 3 before access. Return the first matching scalar boundary, including the end or the final empty row after LF. A missing position, including the interior of a scalar, gives 1. Stop as soon as the answer is known. Invalid or incomplete UTF-8 encountered before reaching that decision gives 4. The rest of the input need not be valid or readable.

Every refusal clears all payloads. Counters cannot wrap: row and each column increase by at most the number of input bytes consumed. Supplementary characters count as two UTF-16 units. For `a` followed by LF and `A😀β`, the position just after β has byte offset 9, row 1 and columns 7, 4 and 3. UTF-16 column 2 of that row has no byte boundary. Both conversions take linear work in the scanned prefix and constant space.

## [One explicit event](event.trame)

Supply [UTF-8](../text/utf8.trame), [unsigned decimal](../text/integer.trame) and [JSON strings](../records/string.trame) before event. Only `u64_width`, `format_u64` and `json_quote` are imported directly. The output q is separate, disjoint, writable storage. There is no read of q, trailing terminator or tail write.

`diagnostic_event(level:u8,threshold:u8,code:u32,redact:bool,p,n,q,c) → s,bytes`

1. Require level 0–5, threshold 0–6. Otherwise return (3,0). Larger levels mean higher priority. If level is below threshold, return (0,0) **without reading or writing either span**. Use threshold 6 for off. Compare [checking an enabled level](https://docs.python.org/3/library/logging.html#logging.Logger.isEnabledFor); the choice here is explicit on each call.
2. With redaction, write literal `null` in place of the message, ignoring p and n. The level, code and presence of an event are still visible. Otherwise require n ≤ 3,074,457,345,618,258,599 (3) and valid UTF-8 (4). These failures return zero bytes.
3. Produce the compact JSON array `[level,code,message]` followed by one LF. Both integers are decimal. A public message is encoded by [json_quote](../records/JSON.md), including escaping control bytes. For instance, level 3, code 42 and an a followed by LF give `[3,42,"a\n"]` then LF, 13 bytes. Redaction gives `[3,42,null]` then LF.
4. Insufficient capacity c returns 2 with the exact required length. Pass c=0 to size without writes. Success returns 0 and the byte count. Refusals leave the destination unchanged.

The fixed part uses six bytes plus up to ten code digits. Reserving that space before the JSON call lets it validate and quote directly at the final offset; filling the header and LF then cannot run out of room. The conservative bound keeps 6n+18 representable. Work is constant when suppressed or redacted and linear in message length otherwise. No event-sized temporary.

[Native caller](../../bootstrap/verify/cases/diagnostics.trame) · [independent controls](../../bootstrap/recovery/trame/library_diagnostics_controls.trame) (`library-diagnostics stdlib`).
