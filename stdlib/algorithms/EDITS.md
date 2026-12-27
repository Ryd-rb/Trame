# A deterministic minimum edit script

[edits.trame](edits.trame) maps two u64 sequences A and B to a forward stream of byte actions. Use [distance](SEQUENCES.md#pairwise-comparisons) for only the cost and [band](BAND.md) for a threshold. A script is an alignment, not a self-contained copy of the target.

| Byte | Action | Consume A | Produce B | Cost |
|---|---|---|---|---|
| 0 | Keep equal words | 1 | 1 | 0 |
| 1 | Substitute a different word | 1 | 1 | 1 |
| 2 | Erase | 1 | 0 | 1 |
| 3 | Insert | 0 | 1 | 1 |

From A = [0,5,4,5,9] to B = [5,5,7], one call returns cost 3, start 3, length 5 and writes **[2,0,2,0,1]** at offsets 3 through 7. To retain just the old and new **changed** words with these actions see [patches](PATCH.md). Neither module imports the other.

## Allocate exactly, without invoking the solver

* `edit_storage(n,m) → s,words,bytes,bound`. The two lengths are in u64 words. This root needs no memory. For c = n×m the sizes are m words when n > 0 (otherwise zero), ⌈c/4⌉ bytes and n+m bytes. For the example: 3, 4 and 8. The output window is a conservative bound.
* `edit_script_u64(a,n,b,m,row,words,dirs,bytes,out,cap,limit) → s,cost,start,length`. Give the capacities above or greater; cap is output bytes. Limit counts exactly the n×m comparisons, not ticks. On success write only **[start, n+m)**, length = n+m−start even if cap is larger. Pass the pointer at start and this length to a consumer. The prefix is not initialized by the solver.

Numbers are u64 except u16 status. **0** succeeds. Return **3** if either length or the row capacity exceeds 2⁶¹−1, then **5** for c above u64 or above the supplied limit, then **2** on insufficient space. Clear all payloads and access no memory on refusal. Supply aligned, initialized readable A and B (may overlap); separate disjoint uninitialized read/write row and dirs; separate write-only out. Only required scratch prefixes are used, their final contents unspecified. An empty side needs no inputs or scratch, just space to write the insertions or erasures. Invalid memory can fault.

## Order and bounds

For prefixes of lengths i,j the last step must be diagonal, erase A[i−1], or insert B[j−1]. Take the cheapest predecessor plus its action cost. Break ties in that order **while tracing backward**. For example, exchanging two distinct words uses two substitutions, not a primitive swap. Endpoints on the axes have only one possible incoming direction.

Initialize the boundary row 1…m. During a row update retain the previous diagonal and new left value, with the old row slot still holding the cost above. Store each chosen incoming action in two bits, four cells per byte across row boundaries, and flush the last partial byte. The validated product bounds every flattened position. Row and column prefixes fit by the word bounds; costs never exceed the longer prefix. Trace from (n,m), writing one byte backward and reducing i+j on every step. This needs O(nm+n+m) work and no allocator or recursion.

[Native caller](../../bootstrap/verify/cases/edits.trame) · [independent controls](../../bootstrap/recovery/trame/library_edits_controls.trame) (`library-edits stdlib`).
