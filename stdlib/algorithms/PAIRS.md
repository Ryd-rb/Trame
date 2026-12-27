# Two word streams, one bounded step

Use [pairs.trame](pairs.trame) to interleave, split or select records with a caller-chosen work limit. No imports, allocation, hidden input buffering or write on a rejected shape. [Select](../SELECTION.md) one loop if that is all you need. See [position-only traversal](ITERATE.md) when you need one pair without copying.

## Stop and resume

All lengths and capacities count **u64 words**. The absolute cursor `from`, `next` and the per-call `budget` count **pairs**. Both inputs use the same zero-based pair number. Each output starts at its supplied pointer. Each call returns `s:u16,next,written`; all numeric arguments and payloads are u64 except `mode:u8` and `strict:bool`.

| Status | Meaning |
|---|---|
| 0 | At the end, even if the last item consumed the last budget slot. |
| 1 | More work, paused at budget. No inspection of the next row. |
| 2 | Output too short for the next selected row. No consumption of that row. |
| 3 | Invalid shape or cursor. Return zero payloads before access. |
| 4 | Enforced equal lengths differ. Return zero payloads before access. |

Check 3 first: no word length or capacity above 2⁶¹−1, no unknown mode, no odd interleaved input to unzip, and no cursor above the logical end. For equal-length policies use the **shorter** end for this check. Then check 4, even at zero budget. Otherwise check end, budget, capacity in that order. On 0, 1 or 2 keep the completed prefix, advance outputs past it, and resume with the returned absolute input position, not the output count. Increase the exhausted resource before retrying.

## Calls

* `zip_copy_u64(p,n,q,m,from,budget,mode,fill,out,c)`. Write p[i],q[i] side by side for each pair. Mode 0 stops at the shorter input, 1 requires equal lengths, 2 extends to the longer input, substituting fill on a missing side. Written counts **pairs**, so at most ⌊c/2⌋; an odd spare word stays untouched. Neither side is read unless the entire pair can be written.
* `unzip_copy_u64(p,n,from,budget,a,ca,b,cb)`. Split n/2 interleaved pairs. At pair i copy p[2i] to the next word of a and p[2i+1] to the next word of b. Written counts **pairs**. Stop before a row unless both outputs have room.
* `compress_u64(p,n,q,m,from,budget,strict,out,c)`. Read the selector q[i] **before** the data. A zero skips this pair without reading p[i], even if the output is full. For any nonzero selector, first require output space, then copy p[i]. Written counts **copied words**. Stop at the shorter input, or require equal lengths if strict.

For data [7,11,3,9] and selectors [0,5,0,1], compress from zero with capacity one and budget four. Result (2,3,1), output [11]. Index 2 was skipped without reading the data. Index 3 was not consumed. Resume at 3 with capacity one and budget one: (0,4,1), output [9].

Require natural alignment and initialized read access only for inspected words and write access only for the output prefix. Read-only views may alias. Outputs must be disjoint from one another and the inputs, except that compress may write at p[from] with enough space and separate selectors. In that case the output never overtakes the cursor. Preserve segment boundaries when resuming in place. Invalid access still faults. Constant scratch; work linear in pairs visited, with one additional selector read possible on shortage.

[Checked caller](../../bootstrap/verify/cases/pairs.trame) · [independent controls](../../bootstrap/recovery/trame/library_pairs_controls.trame).
