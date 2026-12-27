# Byte classes across chunks

[shift.trame](shift.trame) matches a sequence of 1–64 byte classes in a stream. An exact byte, a range, an arbitrary byte set and a wildcard each take one position. No backtracking, allocation, decoding, locale or external procedures. For long literals use [match_bytes](PATTERN.md); for variable-length stars see [glob patterns](GLOB.md).

Choose a width `m`. For each byte value `x` a mask gives the pattern positions accepting that byte: bit `j` is set if class `j` accepts `x`, positions numbered from **zero**. Ignore bits above the pattern. You can supply a mask per byte without a table or provide a read-only table of 256 masks. Use [direct entry selection](../SELECTION.md) to omit an unused builder or scanner.

For several patterns in one table, see [simultaneous matches](MULTIMATCH.md).

## Optional range builder

`match_masks(lo,hi,m,table,cap) → s`. Read `m` inclusive bounds from each of the initialized byte arrays. They may coincide; pass the same bytes twice for a literal. For a wildcard use bounds 0 and 255. Write exactly 256 aligned `u64` words to the disjoint readable and writable destination. No prior initialization needed. Higher bits are zero.

The builder validates all ranges, clears the destination, toggles each position bit at its lower bound and just after its upper bound (if below 255), then takes a running exclusive-or over byte values. A bit is active on exactly its inclusive range. This uses O(256 + m) operations and constant additional space, not a nested scan of every byte against every position. An ordinary refusal leaves the destination unchanged.

## Incremental scanning

* `match_step(mask,m,state,overlap) → s,next,hit` consumes one byte via its mask. Both flags are Boolean.
* `match_feed(table,cap,m,state,overlap,p,n) → s,next,first,last,count` consumes `n` bytes at `p` with a read-only table. Initialized inputs, no writes. First and last are **exclusive ends in this chunk**, numbered 1…n. Both zero means no hits. Empty input preserves a valid state and accesses no memory. A nonempty call takes O(n) operations, constant extra space and one mask lookup per byte.

Start with zero. Use the same width, masks and overlap policy when passing `next` to the next call. State bit `j` represents an active prefix of length `j+1` shorter than the full pattern. Each [Shift-And](https://www.cs.helsinki.fi/u/tpkarkka/teach/15-16/SPA/lecture04.pdf#page=9) step shifts the active bits up one position and inserts a fresh start at bit zero. Intersect with this byte's mask. Bit `m−1` now tells whether a match ended here. Retain the lower bits for overlapping hits; for greedy scanning set `overlap=false` to discard them after each hit. Only structurally valid states (less than 2⁽ᵐ⁻¹⁾) are accepted. That check cannot establish where a supplied state came from.

Example: `[a-c] ? [a-c]` with `?` accepting all bytes. Feed `a0` then `b1c2a` with overlaps enabled. The first call gives state 2 and no hit. The second reports end positions 1 through 5, count 3 (hits at 1, 3 and 5). To recover global **starts**, add the chunk's stream offset to each end before subtracting 3; do not subtract from the local end alone. Use checked arithmetic and call the step function when you need every hit. A single greedy call on `a0b1c2a` ends at 3 and 7 only.

## Status

Counts, masks, states, positions and capacity are `u64`, capacity in words. Status `s:u16` is 0 on success. Before any access, 3 for invalid width or state or `cap > 2⁶¹−1`, then 2 for `cap < 256` where a table is used. A reversed range gives 4. Clear all returned payloads on refusal. Memory faults remain faults.

[Native caller](../../bootstrap/verify/cases/shift.trame) · [independent controls](../../bootstrap/recovery/trame/library_shift_controls.trame).
