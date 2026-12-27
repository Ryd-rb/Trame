# Which patterns end here?

Scan **several patterns with one mask lookup per byte**. Split a sequence of 1–64 [byte classes](SHIFT.md) into one or more adjacent, nonempty patterns. The patterns can have different lengths and can repeat. Report all ties, including a match that starts in an earlier chunk. No allocation, callback, rewind or second table.

Set bit *j* of `ends` for the **last** class of each pattern, numbering from zero. The top set bit is the last position in use. Byte *x* matches class *j* if bit *j* of its mask is set. Ignore higher mask bits. Use [match_masks](shift.trame) on the concatenated ranges or supply arbitrary byte sets. To match literals, supply the same concatenated bytes twice as the low and high bounds. A single pattern needs just one end bit.

## Choose a cursor

All numbers except status (u16) are u64. Start at state zero and pass **next** unchanged on resumption with the same masks and partition.

* `match_set_step(mask,ends,state) → s,next,hits` consumes one byte through its mask. No memory, imports or table in this [projection](../SELECTION.md).
* `match_set_next(table,cap,ends,state,p,n) → s,next,used,hits` takes pointers to the 256 aligned mask words and n input bytes. Capacity is in words. It stops at the **earliest end**, not the earliest start or longest match. When hits is nonzero, used is the count of bytes consumed **through** the matching byte. Otherwise used = n. An empty chunk preserves state. Only the consumed input and the corresponding words are read. Input spans can overlap. There are no stores.

Success is 0. Check in order before access: 3 for zero ends, invalid state or capacity above 2⁶¹−1, then 2 for capacity below 256 (even for an empty chunk). On refusal, every payload is zero. Missing access remains a fault. State may set only nonfinal positions within the pattern sequence. This structural check cannot authenticate a previous call.

## Read the result

Each set bit of hits is a **final position**, not an ordinal. To identify a hit bit *j*, [mask_rank](../algorithms/PERMUTE.md) on (ends,j) gives its zero-based pattern number. Its first class follows the preceding end, or starts at zero if none. Subtract the pattern length from the checked **stream** end offset to recover the start; never subtract from a chunk-local offset alone.

Example: `aba`, `ba`, `a` and another `ba` give `ababaaba`, ends = 180 (bits 2, 4, 5 and 7). The masks for a and b are 181 and 74.

| Input offered | Incoming state | Used | Next | Hits | Meaning |
|---|---:|---:|---:|---:|---|
| `?baba` | 0 | 3 | 1 | 176 | Both copies of `ba` and the one-byte `a` |
| `b` | 1 | 1 | 74 | 0 | Three prefixes remain active |
| `a` | 74 | 1 | 1 | 180 | All four, including `aba` across calls |

Advance the input by used. Retain next for overlapping matches. Set state to zero after a hit if the policy is to discard **all** overlapping starts, including those of other patterns. That policy is not the same as running independent greedy scanners.

## Why segments stay separate

Bit j of state means a nonempty proper prefix ending at j matches a suffix of the consumed stream. Shift to extend, and also begin at position zero and just after every end except the last. Intersect with this byte's mask. The final positions give hits; remove them from next. No final bit is ever shifted into a neighboring segment. This preserves the prefix invariant by induction, including for adjacent one-byte patterns. With all final positions excluded, having any bit above the last is equivalent to state being at least ends. Zero ends admits no state.

[The scanner](multimatch.trame) computes the start mask once per call. Six right shifts with increasing distances and unions cover all bits through the highest end; intersect that cover with the prospective starts. No shift count reaches 64. Each consumed byte needs a constant number of word operations independent of the number of patterns. Each nonempty successful call advances at least one byte, so resuming at every hit still takes linear work. Only the scalar state spans chunks. [Native example](../../bootstrap/verify/cases/multimatch.trame) · [independent controls](../../bootstrap/recovery/trame/library_multimatch_controls.trame).

Run `library_cases library-multimatch-work stdlib` to see checked calls on different inputs. The checker reports logical source ticks, not native execution time.
