# Compact text tokens

[compact_text.trame](compact_text.trame) reads and writes **strings** in [Trame compact transport 1](../../progress/0001-compact.md#compact-transport-1). It does not reject duplicate map keys or validate a whole document. For a strict machine-emitted value, see [record inspection](COMPACT_SCAN.md).

Supply [UTF-8](../text/utf8.trame) first. Selecting a reader does not bring in the writer. There is no allocation, host parser, locale or automatic normalization. Pointers p and q refer to initialized, readable bytes and can overlap. Supply a separate, disjoint, write-only destination. All positions, lengths and capacities are u64 **bytes**; status is u16. Missing grants or invalid reads can fault.

## Calls

| Procedure | Result after status |
|---|---|
| `trc_text(p,n,i)` | next, decoded byte count, canonical:bool |
| `trc_decode(p,n,i,dst,cap)` | next, decoded byte count; writes the decoded UTF-8 bytes |
| `trc_encode(p,n,dst,cap)` | required size; writes one canonical token for the raw UTF-8 input |
| `trc_order(p,n,i,q,m,j)` | u16: 0 equal, 1 less, 2 greater in decoded UTF-8 byte order |

Start exactly at i or j without skipping spaces. Read one maximal bare word or through its matching closing quote. No suffix delimiter is required. The next offset is the first unconsumed byte. Do not treat a token prefix as a complete field or record. Ordering first validates both tokens (left then right), then compares decoded scalars including any NUL. For well-formed UTF-8 this is the same order as comparing decoded bytes.

**0** succeeds. **1** means cursor at the end before a token. **2** means short capacity: return the same sizes and next offset as success. **3** means any cursor beyond its end or either input over 4 MiB, before access. **4** means malformed or incomplete text. Payloads on errors other than 2 are zero or false. No refusal writes, no terminator or writes beyond the reported length. Encoding may measure more than 4 MiB; the caller must still enforce the complete document budget.

## Spelling

A bare token matches `[A-Za-z_.$/@][A-Za-z0-9_.$/@:+-]*`. Use this form when possible. Otherwise surround the string with apostrophes. Escape backslash and apostrophe with a preceding backslash, and use `\n`, `\t`, `\r` for line feed, tab and carriage return. Other C0 controls and DEL use `\u{...}` with minimal lowercase hex. All other scalar values are literal.

The reader accepts alternate legal spellings: a quoted bare word or a scalar escape with one to six hex digits of either case. It reports whether the **original bytes** were canonical. Surrogates, malformed or overlong UTF-8, raw controls in quotes and unknown escapes are rejected. No substitution or repair.

| Input spelling | Decoded bytes (hex) | Canonical token |
|---|---|---|
| `'A'` | 41 | `A` |
| `'1'` | 31 | `'1'` |
| `'\u{000A}'` | 0a | `'\n'` |
| `'\u{0}\u{7F}'` | 00 7f | `'\u{0}\u{7f}'` |
| `''` | empty | `''` |

Both output operations validate and size before writing. A scalar escape contributes at most four decoded bytes and encoding needs at most six bytes per source byte plus two quotes. Work is linear with constant auxiliary space. Re-encoding changes a noncanonical input's identity. Never transfer an approval to changed bytes.

[Native caller](../../bootstrap/verify/cases/trctext.trame) · [independent controls](../../bootstrap/recovery/trame/library_trctext_controls.trame) (`library-trctext stdlib`).
