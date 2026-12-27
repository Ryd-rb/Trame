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

## Replace a bounded number of matches

[Select](../SELECTION.md) `replace_bytes_size` to count and size without an output loop. `replace_bytes` includes sizing and copying but does not need the public match summary. Both are in [pattern.trame](pattern.trame).

```text
replace_bytes_size(p,n,needle,m,k,limit,work,c)                      → status,length,count
replace_bytes(p,n,needle,m,replacement,k,limit,work,c,dst,cap)       → status,length,count
```

Take the **first** `limit` disjoint matches in `p[0,n)`, or fewer if exhausted. Each match consumes m original bytes and contributes the k replacement bytes. Never scan inserted data. A zero limit leaves all bytes intact. A zero k deletes matches. The empty needle matches before each **byte** and once at the end, including on empty input. Its count is min(limit, n+1) in mathematical integers. Use 2⁶⁴−1 to allow up to that many matches.

| Source | Needle | Replacement | Limit | Result | Count |
|---|---|---|---:|---|---:|
| ababaaba | aba | X | 1 | Xbaaba | 1 |
| ababaaba | aba | X | 9 | XbaX | 2 |
| ab | empty | X | 2 | XaXb | 2 |
| ab | empty | X | 3 | XaXbX | 3 |

In order:

1. Reject c > 2⁶¹−1 with status 3. If 1 ≤ m ≤ n and limit > 0, require c ≥ m or return 2. Neither refusal accesses memory.
2. Count the matches. If the exact result length `n − count × m + count × k` exceeds u64, return 4. Status 2, 3 or 4 clears both payloads.
3. On the writing call, return 1 if cap is short. Report the exact length and count, with no destination or replacement access. This call does not partially fill an output.
4. Status 0 returns length and count. The writing call fills exactly `dst[0,length)` without a terminator. It does not read the destination.

The three stable inputs may overlap. Supply separate output and separate aligned scratch as for matching. Scratch is needed only in step 1's nontrivial case. Its first m words may change even if the output is too short or length overflows. Sizing needs no replacement pointer. When no scratch is required, sizing needs **no memory access**. A scan can stop once the last allowed match ends. Copying can still need the rest of the source. It reads no replacement if count or k is zero.

Each call builds at most one prefix table. The writer reuses it after sizing. Resuming at the end of each hit keeps searches disjoint; on empty needles the boundary number advances even though a hit consumes no input. Removed bytes are bounded by n, and the sum of n and the product of two u64 maxima fits u128. Worst-case work is O(n + m + output length), including deletion and empty-needle insertion. [Checked client](../../bootstrap/verify/cases/replace.trame) · [independent cases](../../bootstrap/recovery/trame/library_replace_controls.trame).

**Porting:** [Python bytes.replace](https://docs.python.org/3.15/builtins/stdtypes.html#bytes.replace) offers a similar count limit. [Rust str::replacen](https://doc.rust-lang.org/stable/std/primitive.str.html#method.replacen) operates on text and accepts more patterns. [C++ string::replace](https://eel.is/c++draft/string.replace) edits a specified span rather than searching for occurrences. With an empty needle, [Go bytes.Replace](https://pkg.go.dev/bytes#Replace) uses UTF-8 sequence boundaries. Here insertion may split a multibyte character. Use nonempty, valid UTF-8 needles, replacement and input when preserving UTF-8 is required.

## [Borrowed fields](fields.trame)

To assemble selected spans or repeat data, see [repeat and join](PIECES.md).

All cursors are allocation-free. The caller retains the original buffer and uses the returned indices. Forward cursors read only `[from,n)`, reverse only `[0,to)`, never writing. An offset greater than n returns status 3 with zeros and false. Otherwise status is 0. Each step is linear in bytes examined; empty ranges have no accesses.

| Procedure | Output after status | Rule |
|---|---|---|
| `byte_field(p:ptr,n,from,sep:u8)` | end, next, more | Field `[from,end)` before the next separator. Advance past it, even at the end. Without a separator both offsets are n and more is false. |
| `byte_rfield(p:ptr,n,to,sep:u8)` | start, next, more | Field `[start,to)` after the previous separator. Continue with `to=next` at that separator. Without one both offsets are 0 and more is false. |
| `byte_line(p:ptr,n,from)` | end, next, found | Line `[from,end)` without its CR, LF or CRLF. Continue after the ending. An unterminated tail is a line. Only `from=n` gives `(n,n,false)`. |
| `byte_word(p:ptr,n,from)` | start, end, found | Skip ASCII whitespace (9–13, 32), then take a maximal non-whitespace run. Continue at end. With no word return `(n,n,false)`. |

**Field vs line:** For fields, consume the returned field *before* testing `more`. `a,,` has three fields: `a` and two empty fields. Empty input has one empty field. For lines and words, consume only if `found`. A final line ending does not create an extra empty line. These byte operations do not implement CSV quoting or Unicode word boundaries.

Compare [Rust split_once](https://doc.rust-lang.org/stable/std/primitive.str.html#method.split_once), [C++ string_view search](https://eel.is/c++draft/string.view.find), [Python bytes.partition](https://docs.python.org/3.15/builtins/stdtypes.html#bytes.partition) and [Go bytes.Cut](https://pkg.go.dev/bytes#Cut). The [independent controls](../../bootstrap/recovery/trame/library_control_main.trame) and [native client](../../bootstrap/verify/cases/pattern.trame) check concrete cases, not a proof over all inputs.
