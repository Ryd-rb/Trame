# Repeat or join byte spans

[pieces.trame](pieces.trame) has no imports. [Select](../SELECTION.md) a size calculation without including any destination access, or repetition without any span-table handling. No decoding, heap, hidden scratch or terminator.

| Operation | Return |
|---|---|
| `repeat_bytes_size(n,times)` | s, length |
| `repeat_bytes(p,n,times,dst,cap)` | s, length |
| `join_bytes_size(n,parts,c,count,k)` | s, length, detail |
| `join_bytes(p,n,parts,c,count,sep,k,dst,cap)` | s, length, detail |

Status s is u16. Lengths, capacities, offsets and counts are u64. Lengths and offsets count **bytes**, except c, which counts **u64 words**. The first 2 × count words at parts are pairs of (start, size) within one span of n bytes at p. Keep all inputs stable. Read-only inputs may overlap, including exact identity. Align parts for word reads. Supply a separate writable destination; no read permission on it is needed.

## Example

From `abc`, take (1,2), (3,0), (0,1), (1,2). With separator `:`, the result is `bc::a:bc`. The two adjacent separators matter: an **empty field** still has a position. A seven-byte destination is not touched. Retry with eight. Reversing the spans, selecting a span twice and referring to overlapping data are all allowed.

## Bounds and failures

Repetition computes n × times in u128. A zero factor means no access, even if the other factor is 2⁶⁴−1. On success write `times` copies of the original input, with no separator.

Joining works in this order:

1. Reject c > 2⁶¹−1 or count > floor(c/2) with 3 before any access.
2. Check each start ≤ n and size ≤ n − start, including for empty spans. Reject the first bad pair with 5 and its **zero-based index** in detail. No later pair is read. An invalid pair takes priority over overflow and short output.
3. Sum the span sizes and add k per gap. Zero spans need zero bytes. There are fewer than 2⁶⁰ pairs, so even the sum of maximal lengths and gaps fits u128.
4. Only after validation and a capacity check, copy the selected spans in order. Separate adjacent spans by the k bytes at sep. No separator reads for count < 2 or k = 0. No data reads for empty spans. Count zero touches nothing.

For both families: 0 means success. Length is exact on success and on 1 (short output). A mathematical result length above 2⁶⁴−1 returns 4. All other payloads are zero except the bad pair index. Ordinary refusals never touch the destination, source bytes or separator. Only the join descriptors may have been read. Missing rights or false extents can fault; a fault is not an ordinary refusal.

Size calculation takes constant work for repetition, linear work in count for joining. Writing adds work linear in the result length and changes exactly that prefix. [Checked example](../../bootstrap/verify/cases/pieces.trame) · [independent controls](../../bootstrap/recovery/trame/library_pieces_controls.trame).

Compare [Rust str::repeat](https://doc.rust-lang.org/stable/std/primitive.str.html#method.repeat), [Python bytes.join](https://docs.python.org/3.15/builtins/stdtypes.html#bytes.join), [Go strings.Join](https://pkg.go.dev/strings#Join) and [C++ join_with_view](https://eel.is/c++draft/range.join.with). Here the result is materialized in a caller-chosen buffer. There is no lazy view or promise of UTF-8 validity.
