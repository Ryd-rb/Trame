# Change a word range in place

[Splice](splice.trame) operates on a caller's existing **slice of u64 words**. No container, ownership transfer, allocation, hidden temporary array, byte copy loop or object lifetime operation. For byte movement see [memory](../memory/README.md); for a separate result and reversible edits see [patches](PATCH.md). For ordered removal of one element, the [existing vector](../collections/README.md) already shifts the suffix.

All counts, indices, capacities and elements are u64. Status s is u16. Let M = 2⁶¹−1, the largest word count whose byte length fits u64. Pass aligned storage p with an initialized live prefix of n words. Capacity cap is **in words**, not bytes. No nonzero status reads or writes memory. An invalid grant is a fault, **not** an ordinary refusal, and does not promise rollback.

## Plan before moving

`splice_size(n,cap,first,last,m) → s,needed` replaces [first,last) with m words. In order:

1. cap > M, n > cap or m > M gives (3,0).
2. first > last or last > n gives (1,0).
3. needed = n − (last − first) + m. This is at most 2M, even if a single buffer cannot hold it. Return **(2,needed)** for insufficient space, (0,needed) otherwise.

An empty removed range inserts. An empty replacement deletes. To discard an unneeded tail a caller can simply shorten its live prefix. No case automatically clears stale words.

## Choose a source

* `splice_words(p,n,cap,first,last,q,m) → s,needed` uses that plan. q identifies **separate**, initialized, read-only replacement words. On success move the suffix [last,n) only if its position changes, then copy m words from q. An equal-length replacement never visits the suffix. No access to q for m=0.
* `splice_within(p,n,cap,first,last,lo,hi) → s,needed` takes the replacement from **the original** p[lo,hi), even if it straddles the cut. Check cap and n first. Either invalid range gives (1,0), then use m = hi − lo in the same plan. No access if the intervals are identical, or both are empty.
* In both calls the result is the original prefix, replacement, then original suffix. Only [first,needed) can change; words outside the new live prefix retain their old contents. Keep the old n on failure and use needed as the new live length only on success. Provide read/write access to the affected region for self-replacement, including any relocated source words. No initially unused word is read before being initialized.

Example: in [10,20,30,40,50] replace [1,2) with the original [0,4). The result is **[10,10,20,30,40,30,40,50]**. Capacity 7 refuses with (2,8) and preserves all input. Capacity 8 succeeds without reserving four more words to copy the replacement.

## Keep the length or give up order

* `copy_within_u64(p,n,lo,hi,dest) → s` copies [lo,hi) to dest inside the original n-word slice. Overlap is allowed. Return 3 for n > M, then 1 for an invalid source, dest > n or a span longer than n − dest. Success 0 writes only the target. Empty copies and identity copies have no accesses.
* `swap_erase_u64(p,n,i) → s,left,value` removes one item without preserving order. Return (3,n,0) for n > M, then (1,n,0) for i ≥ n. Success returns (0,n−1,old item i). Replace item i with the last item unless i was last. No write to the last slot. Constant work.

## Bounds and overlap argument

Each nonempty move visits whole words. Use descending order when the destination begins above the source and ascending order otherwise. An overlapping destination cannot destroy a source word that is still needed. The last iteration performs no further pointer increment.

Let t = first + m. If t ≤ last, copy the replacement first. Its destination ends before the suffix starts, so the subsequent left shift is safe. If t > last, move the entire suffix right by t − last first. This leaves the original positions below last intact. The replacement consists of at most two runs:

1. Original source positions **below** last, still in place. Move these first.
2. Positions **at or above** last, now displaced by t − last. These start no earlier than t, outside the replacement destination.

This accounts for every relative placement without searching for aliases or materializing a snapshot. All word positions used are below the validated live length or the new length, hence below M. Work after scalar checks is linear in copied replacement words plus moved suffix words. Extra space is constant. [Native example](../../bootstrap/verify/cases/splice.trame) · [independent controls](../../bootstrap/recovery/trame/library_splice_controls.trame). Run `library_cases library-splice-work stdlib` for example source ticks, not native timings.

## Porting differences

| Source operation | Decision here |
|---|---|
| Rust [slice copy](https://doc.rust-lang.org/stable/std/primitive.slice.html#method.copy_within), [Vec splice](https://doc.rust-lang.org/stable/std/vec/struct.Vec.html#method.splice) and [swap_remove](https://doc.rust-lang.org/stable/std/vec/struct.Vec.html#method.swap_remove) | Overlap-safe movement and unordered removal are separate. A splice has a known replacement length; it does not yield an iterator over removed objects. |
| C++ [vector modifiers](https://eel.is/c++draft/vector.modifiers) | No reallocation or destructors. Recompute saved indices at and after the edit. |
| Python [mutable sequences](https://docs.python.org/3.15/library/stdtypes.html#mutable-sequence-types) | Use explicit half-open bounds, not negative indexing, clipping, extended slices or an arbitrary iterable. |
| Go [slices.Replace](https://pkg.go.dev/slices#Replace) | No automatic growth or tail clearing. The caller controls storage and any later clearing. |
