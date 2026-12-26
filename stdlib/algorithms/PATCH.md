# Apply or reverse a u64 patch

[patch.trame](patch.trame) separates an [action stream](EDITS.md) from its old and new values. Use a stream produced by the minimum-cost solver **or supply your own**. The module has no imports. It neither finds an alignment nor proves that the supplied one is minimal. Applying a patch does not require either original sequence separately from the source passed to that call.

Read the actions in forward order for **both directions**. Substitute is a real change, not a second spelling for keep.

| Byte | Before | After | Append to old | Append to fresh |
|---|---|---|---|---|
| 0 keep | consume A | equal B | — | — |
| 1 substitute | consume A | different B | A word | B word |
| 2 erase | consume A | — | A word | — |
| 3 insert | — | produce B | — | B word |

For A = [1,2,3], B = [1,4,5,6] and actions [0,2,1,3,3] the two payloads are **[2,3]** and **[4,5,6]**. Inverse application consumes B, swaps old with fresh, and swaps erase with insert, producing A. If the last input is 7 instead of 6, inverse application refuses *before any output*. But changing the first input to 9 instead of 1 simply carries 9 through: **only changed positions are guarded**. Bind the entire base independently if exact version identity matters. This format is neither atomic publication nor authentication.

## Interface

The script `ops,k` is k bytes. Supply other spans in aligned u64 words. All lengths, capacities and counts are u64. Read inputs must be stable and initialized and may overlap. Give each output disjoint write-only storage separate from all inputs. Only the exact result prefixes change. No scratch, allocator, version store or ambient effects.

* `patch_shape(ops,k) → s,n,m,d,r`. Count source words, target words, old words and fresh words from the table. Reject k above 2×(2⁶¹−1) with **3** before reading; otherwise any unknown action gives **4**. These are counts, not a guarantee of addressable storage.
* `patch_capture_u64(a,n,b,m,ops,k,old,dc,fresh,rc) → s,d,r`. Require the actual n,m for this stream and at least d,r words of capacity. Validate keeps and substitutions before emitting old and fresh.
* `patch_apply_u64(src,n,ops,k,old,d,fresh,r,inverse,dst,cap) → s,written`. Give exact payload lengths, not capacities. For inverse=false, src must have the original source length and dst must fit the target. For inverse=true interchange those lengths, **not the arguments**. Check the word consumed by every substitution or removal against its recorded value. Reject equal old and fresh values in substitutions. Copy keeps and supply replacements and additions from the result-side payload.

Status s is u16. **0** succeeds. For both array calls reject any word-span length or capacity above 2⁶¹−1 (**3**), then propagate shape errors, then reject mismatched lengths (**3**), short destinations (**2**) and semantic conflicts (**4**), in that order. Ordinary refusals clear every payload and never store. Invalid accesses remain faults, not refusals. Each call does at most three linear passes over the actions using constant auxiliary space. The size pass bounds every later offset.

[Native caller](../../bootstrap/verify/cases/patch.trame) · [independent controls](../../bootstrap/recovery/trame/library_patch_controls.trame) (`library-patch stdlib`).
