# Splitting, initialization and two-ended reservations

[arena.trame](arena.trame) computes byte offsets for a caller who owns one contiguous area. It is not a storage provider. Each operation is constant work, with no imports, loops, allocation, loads, stores or hidden cursor. **No result grants access.** Real bounds, initialization, alignment, disjoint grants, lifetime and retirement of borrowers remain obligations of the caller. Do not mix offsets from different buffers.

All quantities are `u64` except the `write` and `tail` booleans. Each result starts with a `u16` status. Zero means success. On refusal, every payload is zero; keep your previous state. Invalid metadata (3) precedes insufficient space (2), which precedes other refusals. An exclusive end outside the word also counts as insufficient space.

## Use one buffer without accidental overlap

* `span_split(n,at,len,k) → s,mid,end` validates the range starting at `at` in an n-byte buffer and cuts it k bytes in. The parts are `[at,mid)` and `[mid,end)`. A start past n gives 3, a range beyond n gives 2, and k greater than len gives 1. Both end cuts work. Compare [Rust split_at_checked](https://doc.rust-lang.org/stable/std/primitive.slice.html#method.split_at_checked); the return here is not a pair of loans.
* `span_pair(n,a,x,b,y) → s,end_x,end_y` checks two such ranges with starts a,b and sizes x,y. Both starts must be valid (3) and both ranges must fit (2). Any shared byte gives 4. Touching is fine; even an interior empty range never overlaps. Ends are returned in argument order, not sorted.
* `span_prefix(n,used,at,size,write) → s,end,next` assumes the prefix `[0,used)` is initialized. A start or used length past n gives 3, insufficient space gives 2. A nonempty read may not pass used, and a nonempty write may not start past used (1). Empty accesses anywhere in bounds preserve used. Only a nonempty write can extend next to end. **Publish next after the access completes**, not after calculating the bounds. For a short transfer count only the bytes actually initialized.

## Share a scratch buffer from both ends

`arena_plan(cap,lo,hi,base,size,align,tail) → s,start,next_lo,next_hi`

The free interval is `[lo,hi)`, where lo ≤ hi ≤ cap. Require a nonzero power-of-two alignment through 2⁶³. Violations give 3. Supply the base address residue for this alignment; only its low bits participate. This also handles a sub-buffer that starts on an unaligned byte. It does **not** check machine pointer arithmetic.

Among starts ≥ lo with start + size ≤ hi and base + start divisible by align, choose the first for front placement or the last for tail placement. Refuse with 2 if none exists. The front consumes through the end of the new region, including leading padding. The tail consumes from start through hi, including trailing padding. Even a zero-size reservation needs an aligned position. For a simpler aligned-base cursor see [reserve_bytes](LAYOUT.md). Compare [C++ align](https://eel.is/c++draft/ptr.align) and [Zig's allocation choices](https://ziglang.org/documentation/master/#Choosing-an-Allocator).

After checking the size, the allowed starts form the closed interval [lo, hi − size]. The smallest front adjustment is the residue of −(base + lo); the smallest back adjustment is the residue of base + hi − size. Wrapping **only** the residue arithmetic preserves it because align divides 2⁶⁴. Requiring the adjustment to be no larger than the interval width makes both endpoint calculations safe.

`arena_restore(cap,lo,hi,seen_lo,seen_hi,old_lo,old_hi) → s,new_lo,new_hi` compares current bounds to a saved expected child before returning the parent's old bounds. Require lo ≤ hi ≤ cap and old_lo ≤ seen_lo ≤ seen_hi ≤ old_hi ≤ cap (3). A different current pair gives 1. Identical bounds after reuse cannot be distinguished. This is not a generation counter, synchronization primitive or validation of who saved the numbers.

Example: with cap 64, free [1,60) and base residue 3, a 12-byte front request aligned to 8 uses [5,17). A subsequent 9-byte tail request aligned to 16 uses [45,54), leaving [17,45). After retiring **every** use of the tail and its padding, restore [17,60) from that expected child. Repeating the restore with the same expected pair now fails.

[Native caller](../../bootstrap/verify/cases/arena.trame) · [independent controls](../../bootstrap/recovery/trame/library_arena_controls.trame) (`library-arena stdlib`).
