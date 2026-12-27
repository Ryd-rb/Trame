# UTF-8 scalar spans and alignment

[Runes](runes.trame) uses the [UTF-8 codec](utf8.trame). Put the codec before this module and your [caller](../../bootstrap/verify/cases/runes.trame). For a [smaller program](../SELECTION.md), reading one field only needs `utf8_next` and `utf8_width` from the codec (and their local dependencies). Selecting `unicode_space` needs no provider at all.

## Units

Count **Unicode scalar values**, not bytes, grapheme clusters, code units or terminal columns. Return byte offsets so callers can borrow the original representation. For example, the UTF-8 encoding of `A🚀B` has six bytes and three scalars. Slicing after one scalar for a length of one returns the range [1,5), not [1,2). A combining mark counts separately from the preceding letter.

Byte lengths, capacities, counts, cursors and widths are u64. Scalar arguments are u32. All statuses are u16. Status 0 succeeds. As in the [codec](README.md), 1 denotes an incomplete legal UTF-8 prefix, 4 malformed input or a non-scalar argument, and 3 an invalid cursor, alignment or length overflow. Except for the output sizes on short capacity (2), errors return zero offsets, counts and false flags. Use initialized, immutable readable input spans and disjoint writable destination spans; no terminator or hidden allocation. Empty spans need no access.

## Borrowed operations

* `unicode_space(x) → bool` tests the [Unicode 17 White_Space property](https://www.unicode.org/Public/17.0.0/ucd/PropList.txt), the property used by [Rust char::is_whitespace](https://doc.rust-lang.org/std/primitive.char.html#method.is_whitespace). Includes nonbreaking space and line/paragraph separators, not a byte-order mark, zero-width space, surrogate or out-of-range value. No locale lookup.
* `utf8_field(p,n,from,sep) → (s,end,next,more:bool)` scans from a byte cursor. With a separator, borrow [from,end) and resume at next, immediately after the separator. An empty field may follow a final separator. Without one both offsets are n and more is false. Check from ≤ n, then the separator scalar, even at end.
* `utf8_word(p,n,from) → (s,start,end,found:bool)` skips whitespace and takes a maximal non-whitespace run. Without a word return n,n,false. Otherwise borrow [start,end) and pass end as the next cursor. This is whitespace splitting, not linguistic word segmentation.
* `utf8_trim(p,n) → (s,start,end)` removes leading and trailing whitespace by adjusting the bounds; an all-space span returns n,n.
* `utf8_slice(p,n,skip,take) → (s,start,end,total)` uses zero-based scalar positions and mathematical addition. Return the byte offsets at min(skip,total) and min(skip+take,total), plus the whole scalar count. A huge take means to the end, not wraparound.

Fields and words scan only from the provided cursor until the separator or first whitespace following the word, inclusive, or end. A cursor on a continuation byte therefore fails. The preceding bytes and the remaining suffix are not validated. Trim and slice always validate **all** the input, even after the requested subrange.

## Writing

Both operations return `(s,required)` in **bytes**. Use capacity zero to query. Status 2 reports the exact size without stores; no refusal writes. On success write exactly the indicated bytes and never read the destination.

* `utf8_pad(p,n,q,c,width,fill,align:u8)` rejects alignment outside 0–2, then invalid fill, then invalid UTF-8. Add copies of fill to reach a minimum scalar width without truncation. Use 0 for left aligned, 1 for right and 2 for centered with any odd extra fill on the right. Check n plus the encoded padding size in wider arithmetic before capacity. If the total exceeds u64, return (3,0).
* `utf8_reverse(p,n,q,c)` validates before the capacity check. Reverse the order of whole scalar encodings, preserving their bytes. The exact length is n. A scalar ending at offset j in the input starts at n−j in the destination.

Time is linear in bytes examined and written; auxiliary storage is constant. During a write the already validated input must stay stable. Validation and sizing prove the codec calls in the output pass have complete scalar inputs and enough room.
