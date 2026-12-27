# Counting CSV fields and rows across chunks

Use [csvstream.trame](csvstream.trame) to decide record boundaries and enforce decoded sizes without copying, storing or rescanning a partial field. It follows the [byte CSV grammar](README.md) including arbitrary bytes and doubled quotes. The two scanners never store data. Select the [optional decoder](#decode-one-fragment) to materialize a field incrementally, or `csv_field` for one complete, borrowed slice.

## Example

Split the bytes `x,"a""b` LF `",` CR LF `end,` as follows. Start each chunk at offset 0. Limit each row to five decoded bytes and three columns.

| Chunk | Final? | Action | Carry or result |
|---|---|---|---|
| `x,"a"` | No | More | State 3, size 1; total 1, fields 1 |
| `"b` LF `",` CR | No | More | State 4, size 0; total 5, fields 2 |
| LF `end,` | Yes | Row at offset 1 | 5 decoded bytes, 3 fields |
| Same chunk starting at 1 | Yes | Row at offset 5 | 3 decoded bytes, 2 fields |
| Same chunk starting at 5 | Yes | End of file | No row |

The first quoted field decodes to `a"b` LF. The first row ends in an empty field before CRLF. The second row ends in an empty field at EOF. [Executable example](../../bootstrap/verify/cases/csvstream.trame) · [independent controls](../../bootstrap/recovery/trame/library_csvstream_controls.trame).

## Interface

`p` points to a readable fragment of `n` bytes. Start at `i`; `next` is an offset in **that fragment**, not in the file. Set `last:bool` only when there are no more bytes beyond the fragment. Status `s` is u16, state and delimiter are u8; other numbers are u64. No imports, hidden input or retained pointers.

* `csv_fragment(p,n,i,last,state,size,limit) → s,next,state,size,delimiter`: one field. On success, state is zero and size is the decoded length. Delimiter 0 means EOF, 1 comma, 2 CRLF. An explicit field request at EOF yields an empty field.
* `csv_record_fragment(p,n,i,last,state,size,total,fields,bytes,columns) → s,next,state,size,total,fields`: one row. On success, state and size are zero; total and fields describe the whole row. A blank CRLF row is one empty field. An empty file has no rows. A comma requires another field, even at EOF.

Start each new field or row with zero counters and state. Resume **only** after status 1 by passing back the returned state and counters, keeping the limits and supplying the next fragment. A fragment may be empty. On success, start another row at `next` if needed. Do not retry status 1 on the same bytes or retry indefinitely on empty nonfinal input.

| s | Meaning | next |
|---:|---|---|
| 0 | Complete | Just past separator, or final end |
| 1 | Need another fragment | n |
| 2 | No row at final end (row call only) | n |
| 3 | Invalid metadata; no access | 0 |
| 4 | Invalid CSV | Offending byte, or n for a missing close quote or LF |
| 5 | Quota exhausted | First excess decoded byte, or start of first excess field |

For 2–5 the remaining outputs are zero. No delimiter is reported on 1. Errors are not resumable.

## Decode one fragment

`csv_decode_fragment(p,n,i,last,state,size,limit,dst,cap) → s,next,state,size,delimiter,count` scans a single field as above and writes only the decoded bytes contributed by this fragment. Keep the input stable and disjoint from the writable output. No read permission on the output is required. The extra count is **local**, not the cumulative size.

* On 0 or 1, append exactly `count` bytes from `dst`; nothing else is written. Earlier output is provisional until the whole field succeeds. If the next call fails, this call's bytes are not rolled back.
* Invalid metadata, syntax or quota (3–5) takes precedence. Same error offset, count zero, no write.
* For **this operation only**, 2 means short output. No output access. The count is the exact space needed **here**, next is i, state and size are unchanged and delimiter is 0. Retry the same fragment with enough room. An empty contribution needs no output.

In the example, start at byte 2 of the first chunk. This yields `a` with state 3. The next chunk contributes three bytes: a literal quote, `b`, then LF. Capacity 2 refuses without writing. Retry with 3 and the result is 0 with cumulative size 4, local count 3, delimiter 1.

The decoder validates before copying. The copy loop stops after the known number of decoded bytes. It skips an opening quote only at the start of a field. Each quote in the emitted data stands for a pair of input bytes, except at the beginning of a fragment resumed in state 3: its first half was already consumed. A closing quote never contributes data. [Select](../SELECTION.md) either scanner alone to exclude this second pass and every store.

## Carry and bounds

| State | Meaning |
|---:|---|
| 0 | No byte seen in this field, size = 0 |
| 1 | In unquoted data, size > 0 |
| 2 | Inside quotes |
| 3 | Saw a possible closing quote |
| 4 | Saw CR outside quotes; require LF |

Size counts decoded bytes so far. The second byte of a doubled quote counts, not the first. Total counts decoded bytes in **completed fields only**; fields counts those fields. Bytes and columns are per-row ceilings, limit is per-field. Reject i > n, unknown or inconsistent state, size over limit, fields > columns, a nonzero total without fields, or total + size > bytes. These shape checks cannot authenticate carry. After validation, an untouched row at an empty suffix needs more input or reports EOF, even at zero columns. Otherwise check the column quota before reading the next field; within it, charge bytes in encounter order.

Only the examined prefix from i is read, through the first decisive byte. Missing rights or a false extent can fault. The loop advances after every data byte or separator, never reads a following row and keeps constant scratch. For B supplied bytes and C calls progressing through the stream, work is O(B + C).
