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

The [CompactLex module](lex.trame) provides stateless compact transport 1 body
scanning in typed Trame. Its public entry is
`next_token(source ptr, length u64, offset u64) -> (status u8, kind u8, start u64, position u64)`.
Bind its sole import `byte_at` to the Scan routine and its exact signature contract.
The caller supplies a live initialized readable slice covering `length` bytes from
`source`; the scanner requests no write grant, storage, allocation or device service.
It skips only space, tab, LF and CR. Offsets and spans are byte positions relative
to the supplied pointer. Each invocation has no state carried from previous calls.

| Status | Meaning of position |
|---|---|
| 0 | Token's exclusive end; span is `[start, position)` |
| 1 | End of input after whitespace; start and position equal length |
| 2 | Offset exceeds length; start and position equal the supplied offset; no read |
| 3 | Invalid atom character, singleton suffix or unescaped quoted control |
| 4 | Invalid decimal suffix, leading zero or first overflowing digit |
| 5 | Quoted string reaches the end without a closing quote |
| 6 | Invalid or incomplete quoted escape, including a non-scalar Unicode escape |
| 7 | Malformed literal UTF-8 in a quoted string |

On lexical errors, start is the token's initial byte after skipped whitespace.
Position identifies the rejected byte, exact end for missing input, or the end of
a consumed sequence whose scalar value is invalid. All such positions are at most
length. Kind is meaningful only on status 0; errors may retain a tentative kind.
Never resume at an error position as an acceptance or recovery policy.

| Kind | Token |
|---|---|
| 1, 2, 3, 4 | `[`, `]`, `(`, `)` respectively |
| 5 | Bare string, with the exact compact initial and continuation alphabets |
| 6 | Single-quoted string, including its quotes |
| 7 | Canonical decimal unsigned integer in 0..18446744073709551615 |
| 8, 9, 10 | `+`, `-`, `~` respectively |

Bare strings, decimals and singleton atoms require a following separator, closing
bracket/parenthesis or end. Quoted tokens and punctuation return their own span;
separation is a parser obligation. Quotes validate the five simple escape forms
and `\u{H}` with one to six hex digits, Unicode scalar bounds, shortest literal
UTF-8 encodings and the quoted control restrictions. The routine neither decodes
strings into storage nor returns numeric values. Its `lex_*` functions are internal
helpers: their guarded entry assumptions are established by `next_token`; they are
not independently exposed scanning APIs.

The frontend must separately validate the exact source header (`!s1 ` for UM-S),
transport size, complete-record UTF-8 and syntax, required separators (using the
unskipped gap), container balance/depth, root and suffix rules, decoded duplicate
keys, decoded values, schemas, identifiers and all UM-S semantics and proofs.
A token span grants no complete-record acceptance. Offsets beyond zero assume the
caller has checked the preceding bytes. The scanner can be reused for ordinary
compact bodies but does not recognize UM16's different line grammar.

The [current controls](../../bootstrap/verify/driver-cases.trame) exercise the Trame compiler procedures. Historical integration tests in
[lex.rs](https://github.com/Ryd-rb/Trame/blob/38d482a31bf9d7e7791bc1f37767c46226208dfe/progress/provisional/self-host/encoder-01/work/tests/lex.rs) execute
the actual module with the UM-S interpreter and only the linked `byte_at` helper.
They exercise real source, exact spans, malformed syntax, ASCII classes, Unicode
boundaries and truncation with read-only effect bounds. The Rust compact parser
provides detached positive/negative controls, not a token source. Typed development
contracts and these concrete executions supply no universal proof, independent
certification, self-hosting completion or release authority.

## Decoding validated string spans

[CompactDecode](decode.trame) uses the read-only byte reader. Its callers
first validate complete compact string tokens through `next_token` and remove
both outer quotes from quoted spans. Bare names use their entire token.
They supply positions into the same live read-only allocation.

* `key_scalar(p, end, i)` reads one UTF-8 scalar or complete escape at a
  scalar boundary where `i < end`. The pair gives its code point and the
  next byte offset.
* `key_equal(p, a, b, c, d)` compares the decoded scalar sequences of
  `[a,b)` and `[c,d)` without normalization. It accepts empty spans.
* `key_reserved(p, a, b)` recognizes the decoded names `format` and
  `profile`, including equivalent escaped spellings.

The internal `decode_*` helpers inherit those entry conditions. The
[interpreter controls](https://github.com/Ryd-rb/Trame/blob/38d482a31bf9d7e7791bc1f37767c46226208dfe/progress/provisional/self-host/encoder-01/work/tests/decode.rs)
grant only the validated byte ranges. No string storage is allocated.
