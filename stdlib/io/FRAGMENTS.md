# Read a record across chunks

[These two cursors](fragments.trame) borrow the current piece without copying it. No allocator, imports, look-behind buffer or fixed maximum record length. To skip a record, simply ignore its pieces. To retain one, choose a size limit and copy pieces **before** recycling their storage. Use a single [field or line cursor](../bytes/PATTERN.md#borrowed-fields) instead when the whole input is already present.

* `until_part(p,n,i,delimiter,state,final)` consumes one delimiter byte.
* `line_part(p,n,i,state,final)` recognizes LF, CR and CRLF, including a pair split across reads.

Inputs: byte pointer p, visible length n and start i as u64, delimiter and state as u8, final as bool. Set final only if there are no more bytes beyond n. Begin with state **0**. States **1** (a record has already supplied bytes) and, for lines only, **2** (CR awaiting a decision) come from earlier calls. They are not byte counts.

## Return and resume

Both return `(s:u16,end:u64,next:u64,tag:u8)`. Take the piece **[i,end)** on 0 and 1, even if it is empty. The part up to next has been consumed. Positions are local to the current chunk. No suffix of the old chunk needs to survive for the scan itself.

| s | Meaning of tag | Next action |
|---|---|---|
| 0 | Ended: 0 unterminated tail, 1 delimiter or LF, 2 CR, 3 CRLF | Emit one record. Call again on this chunk at next with state 0. |
| 1 | Resume state, possibly 0 for an empty chunk | Supply another chunk at its start with state = tag. Can occur only when not final. |
| 2 | 0 | End of input between records. Both positions are n. |
| 3 | 0 | Bad state or i > n. Both positions zero; no access. |

With no ending in the chunk, consume to n. A final unterminated record is emitted only if there were bytes from this or an earlier piece. A trailing ending adds **no** extra record. Empty records between endings do count. For raw delimited input, use [the memory cursor](README.md) instead if the result must include the delimiter.

### Example: CR and LF on different reads

| Chunk | i, state, final | Piece | s, end, next, tag |
|---|---|---|---|
| `ab\r` | 0, 0, no | `ab` | 1, 2, 3, 2 |
| empty | 0, 2, no | empty | 1, 0, 0, 2 |
| `\nc\r` | 0, 2, no | empty | 0, 0, 1, 3 |
| same | 1, 0, no | `c` | 1, 2, 3, 2 |
| `d` | 0, 2, yes | empty | 0, 0, 0, 2 |
| same | 0, 0, yes | `d` | 0, 1, 1, 0 |
| same | 1, 0, yes | — | 2, 1, 1, 0 |

This emits `ab`, `c` and `d`. A resolved CR may emit a record **without advancing** in the new chunk. Do not skip the byte at next. State then resets, so it cannot emit the same CR twice. A final empty chunk can also complete a pending line.

## Cost and boundaries

Grant initialized read access from i only as far as the first ending, plus at most one lookahead byte after CR within n. Pending CR examines only that one byte, if available. Never reads before i. A non-LF lookahead may be examined once more in the next record. No terminator or decoding. A NUL is data unless selected as a delimiter. Byte access faults remain faults. Time over a stream is linear in bytes plus calls; storage is constant. Each scan increment follows an index < n, including the CR lookahead.

[Rust read_until](https://doc.rust-lang.org/stable/std/io/trait.BufRead.html#method.read_until) appends through the delimiter. [C++ getline](https://eel.is/c++draft/istream.unformatted) extracts but does not store it in the character array. [Python binary readline](https://docs.python.org/3.15/library/io.html#io.IOBase.readline) uses LF. [Go ScanLines](https://pkg.go.dev/bufio#ScanLines) recognizes LF with an optional preceding CR. Here you choose arbitrary delimiters or three line endings, and can stream an individual record without accumulating it.

[Checked caller](../../bootstrap/verify/cases/fragments.trame) · [independent controls](../../bootstrap/recovery/trame/library_fragments_controls.trame) (`library-fragments stdlib`).
