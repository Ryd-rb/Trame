# Byte patterns and field cursors

[Choose procedures](../SELECTION.md) independently. These two modules have no imports, heap, locale or decoding policy. Indices are byte offsets, including when a byte is zero. Lengths and positions are u64, status is u16. Input prefixes must be readable for the indicated ranges. Supplying a length is not a grant. A fault is not an ordinary refusal.

## [Find first, last and count together](pattern.trame)

`match_bytes(p:ptr,n,from,needle:ptr,m,work:ptr,c,overlap:bool) → (status,first,last,count)`

On success status is 0. Return the first and last **starting** positions and count of matches of `needle[0,m)` contained in `p[from,n)`. No match gives `(0,n,n,0)`. True counts overlapping matches; false takes the earliest match, skips it in full, and repeats. For `ababa` with `aba` at offset 0, true gives `(0,0,2,2)` and false gives `(0,0,0,1)`. Use true for the rightmost match regardless of earlier hits.

Validation order, before **any** memory access:

1. `from > n` or `c > 2^61−1`: status 3 (invalid shape).
2. Empty needle: match at every boundary, including the end. Return `(0,from,n,n−from+1)` or status 4 if the count overflows.
3. Needle longer than the suffix: no match, success.
4. Otherwise, `c < m`: status 2. Supply `m` words of scratch and retry.

All ordinary refusals return zero payloads. Supply `work` as disjoint, aligned, exclusive read/write storage of capacity `c` **u64 words**. No prior initialization is needed; only its first `m` words may change. The two read-only inputs may overlap, including exact identity. For just one byte and no scratch, see [find_byte and rfind_byte](../memory/README.md).

The Knuth–Morris–Pratt table records the longest proper prefix that is also a suffix of each nonempty needle prefix. Each mismatch falls back to a strictly shorter known border without rewinding the input. A complete match resumes at the final border (overlapping) or zero (greedy). Each input byte can increment matched length by at most one, so all fallback steps combined are bounded by the advances. This gives O(m + n − from) work and m auxiliary words, even for long repeated prefixes. A nonempty match consumes at least one new input byte, so its count cannot overflow.

## [Borrowed fields](fields.trame)

All cursors are allocation-free. The caller retains the original buffer and uses the returned indices. Forward cursors read only `[from,n)`, reverse only `[0,to)`, never writing. An offset greater than n returns status 3 with zeros and false. Otherwise status is 0. Each step is linear in bytes examined; empty ranges have no accesses.

| Procedure | Output after status | Rule |
|---|---|---|
| `byte_field(p:ptr,n,from,sep:u8)` | end, next, more | Field `[from,end)` before the next separator. Advance past it, even at the end. Without a separator both offsets are n and more is false. |
| `byte_rfield(p:ptr,n,to,sep:u8)` | start, next, more | Field `[start,to)` after the previous separator. Continue with `to=next` at that separator. Without one both offsets are 0 and more is false. |
| `byte_line(p:ptr,n,from)` | end, next, found | Line `[from,end)` without its CR, LF or CRLF. Continue after the ending. An unterminated tail is a line. Only `from=n` gives `(n,n,false)`. |
| `byte_word(p:ptr,n,from)` | start, end, found | Skip ASCII whitespace (9–13, 32), then take a maximal non-whitespace run. Continue at end. With no word return `(n,n,false)`. |

**Field vs line:** For fields, consume the returned field *before* testing `more`. `a,,` has three fields: `a` and two empty fields. Empty input has one empty field. For lines and words, consume only if `found`. A final line ending does not create an extra empty line. These byte operations do not implement CSV quoting or Unicode word boundaries.

Compare [Rust split_once](https://doc.rust-lang.org/stable/std/primitive.str.html#method.split_once), [C++ string_view search](https://eel.is/c++draft/string.view.find), [Python bytes.partition](https://docs.python.org/3.15/builtins/stdtypes.html#bytes.partition) and [Go bytes.Cut](https://pkg.go.dev/bytes#Cut). The [independent controls](../../bootstrap/recovery/trame/library_control_main.trame) and [native client](../../bootstrap/verify/cases/pattern.trame) check concrete cases, not a proof over all inputs.
