# Seek in UTF-8 by byte position

Use [seek.trame](seek.trame) to place a cut, step backwards or read a scalar at a byte offset. Supply [the strict decoder](utf8.trame). No table, scratch, writes or hidden validation of the surrounding string.

For `Aé🙂Z`, the byte boundaries are **0, 1, 3, 7, 8**. A byte budget of five ends inside the four-byte smile. Cut at 3 to stay inside the budget, or extend to 7 to keep the whole scalar. Starting at 7, the previous scalar begins at 3. Starting at 6, the prefix ends inside a scalar; a reverse step reports an incomplete prefix instead of silently rounding.

## Calls

`p` points to n stable readable bytes. Cursor i, byte positions, lengths and counts are u64. Status s is u16 and scalar x is u32. A cursor greater than n always returns 3 and zero payloads before access.

| Call | Success (0) | Edge (2) |
|---|---|---|
| `utf8_locate(p,n,i) → s,x,start,end` | Read the scalar covering byte i. The range is half open. | i = n: x = 0, start = end = n. |
| `utf8_bounds(p,n,i) → s,lo,hi` | If i starts a scalar, both offsets are i. Inside one, return its start and end. | None: i = n is a successful boundary, even for empty input. |
| `utf8_previous(p,n,i) → s,x,start` | Read the scalar ending **exactly** at i, looking only at the prefix of length i. | i = 0: both payloads zero. |
| `utf8_steps(p,n,i,count,backward:bool) → s,next,taken` | Move exactly count scalars in the chosen direction. | No further step available before reaching count. |

An edge needs no access. Reaching it on the **last requested step** succeeds. A zero-step call checks i ≤ n only; it does not certify alignment. Missing rights or a false extent may fault.

Status 1 is an incomplete legal prefix and 4 means malformed. For these statuses the first three calls return zero payloads. The stepping call returns the cursor and number of successful steps so far on 0, 1, 2 or 4. It does not skip invalid data. The first step must already start at the requested boundary. Use the bounds call first to round an arbitrary byte offset in valid text.

## What was inspected?

A nonempty lookup walks back over at most three continuation bytes to find the candidate lead. A fourth continuation or a missing lead fails. The decoder must accept one scalar at that lead **and** consume the requested byte: in `41 80`, the valid A does not cover the stray continuation. A successful lookup says nothing about bytes before or after its scalar. At n, bounds returns n,n without reading. Use [whole-span validation](README.md) to establish UTF-8 validity; a local cut cannot do that.

A lookup takes constant work, stepping linear work in completed steps plus at most one failed step. Scalar boundaries are not [grapheme boundaries](CLUSTER.md), column widths or locale rules. [Porting map](PORTING.md) · [native client](../../bootstrap/verify/cases/seek.trame) · [independent controls](../../bootstrap/recovery/trame/library_seek_controls.trame).
