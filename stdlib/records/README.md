# CSV fields

[Read one field](csv.trame) without copying. [Select](../SELECTION.md) `csv_field` alone to exclude the encoder, decoder and **all stores**. No imports, implicit dialect detection, encoding, trimming, number conversion, header or file handling.

This byte-oriented profile follows the [RFC 4180 separators and quoting rules](https://www.rfc-editor.org/rfc/rfc4180.html#section-2), **not** its restricted text alphabet. Data can include NUL and non-ASCII bytes. Outside quotes, a comma separates fields and CRLF ends a record. No bare CR or LF. An opening quote must be the first byte. Inside, commas and line breaks are data. Double a quote to include it. After the closing quote only a separator, CRLF or final end is legal. Unlike [Go encoding/csv](https://pkg.go.dev/encoding/csv), this profile preserves embedded CRLF exactly. No special treatment of blank records or leading spaces.

## Borrow or decode

`csv_field(p,n,i,final:bool) → (status:u16,end,next,size)` scans from `i` in a stable readable byte span. Offsets and counts are u64. No reads before `i` or after a recognized delimiter. On success (0), `[i,end)` is the original field **including** any quotes, `size` is its decoded byte count, and `next − end` gives the action:

| Difference | Delimiter | Continue |
|---|---|---|
| 0 | final end | stop |
| 1 | comma | read another field at `next`, even if empty |
| 2 | CRLF | finish this row; start another only if there are more bytes |

An explicit field request at final end returns an empty field. A file reader can choose zero records for an empty file by not making that request. `a,` has two fields. `a` followed by CRLF is one field, not two. A comma in `"a,b"` never ends the field.

* `i > n` → 3 without access. A known syntax error → 4, even with more input expected. All nonzero statuses give three zero payloads.
* With `final=false`, return 1 for a possible but incomplete field, including a closing quote or CR at the buffer end. Retain the **whole field** and retry from `i`. With `final=true`, an unfinished quoted field or CR is malformed. A closed or ordinary field can now end without a delimiter.
* To materialize exactly one complete field, call `csv_decode(p,end,i,q,c) → (status:u16,size)`. Pass **end**, not next. A separator outside quotes inside that range is an error (4), even with short output. Invalid start (3) and malformed input (4) report size zero.

## Encode

* `csv_size(p,n,force:bool) → (status:u16,size,quoted:bool)` counts the bytes needed for `[0,n)`.
* `csv_encode(p,n,q,c,force:bool) → (status:u16,size)` writes one field without separator or terminator. Quote if forced or if the field includes a comma, CR, LF or double quote. Each literal quote adds one byte, the wrapper adds two. Like [Python minimal quoting](https://docs.python.org/3.15/library/csv.html#csv.QUOTE_MINIMAL), the decision depends on content. Force quoting for an explicit empty field.

Both encoding operations reject `n > 2^63−2` with 3, size zero and (for sizing) false before access. Thus `2n+2` fits u64. Decoding can only shorten the field. Output `q` must be disjoint, writable for capacity `c`; no read permission needed. Short capacity → 2 with exact required size. Inputs can be read even then. No stores on ordinary refusal; on success change only `[0,size)`. A false extent or missing right is a fault.

Each call uses constant scratch and takes linear time in examined bytes. The scanner advances one byte per step except for CRLF lookahead. Decoding and encoding validate or size before the writing pass. Repeatedly resubmitting an unfinished field one byte at a time can cost quadratic work. Bound the field size and retry with geometric growth, or supply a complete record. Use the separate [fragment and row cursors](CSVSTREAM.md) to count and validate with constant carry instead of resubmitting input.

See the [numeric and multiline client](../../bootstrap/verify/cases/csv.trame). [Independent controls](../../bootstrap/recovery/trame/library_csv_controls.trame): `library-csv stdlib`.
