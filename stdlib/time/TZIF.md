# Read a finite TZif window

[tzif.trame](tzif.trame) imports only `read_be` from [endian.trame](../binary/endian.trame). It converts selected Unix seconds in a caller-supplied [TZif file](https://www.rfc-editor.org/rfc/rfc9636.html#section-3) to the two arrays used by [zone.trame](zone.trame). Neither routine reads a clock, chooses a zone, grants a file, interprets a path or fetches a database. Pin the zone, edition, exact input bytes and bounds externally. Accept only data you trust to describe the requested interval. Format checks do not authenticate the history.

## Calls

* `tzif_rows(p,n,first,stop,limit) → s,rows` validates and measures without writing.
* `tzif_window(p,n,first,stop,limit,starts,offsets,cap) → s,rows` validates again and emits just the first `rows` words of each output. No prior measure is required.

`p` addresses `n` initialized read-only bytes; keep them stable throughout the operation. `limit` bounds the **entire authoritative transition count**, not just the portion retained. Length, limit, capacity and result count are `u64`. Each output holds `cap` naturally aligned `i64` words. The outputs need no prior initialization and must be disjoint from one another and the input.

`first` and `stop` are signed `i64` UTC Unix seconds. Row zero begins at `first` and uses the type from the last transition **at or before** that second, or type 0 if there was none. Retain every transition strictly inside `[first,stop)`, even one with the same offset. Offsets are signed seconds east of UTC. No intermediate allocation. Work is linear in authoritative timestamps, types, designation bytes and footer length, plus the number of rows emitted. The conversion retains offsets, not DST flags or names.

Pass `starts,offsets,cap,rows,stop` unchanged to [zone_local or zone_candidates](ZONE.md). The [checked caller](../../bootstrap/verify/cases/tzif.trame) reads a constructed version 3 example with transitions outside the signed 32-bit range. It gets starts `[-1000,0,5000]` and offsets `[0,3600,0]`. Local second 2000 has no UTC solution and 6000 has two (2400 and 6000). No implicit choice.

## Accepted subset and refusals

`s:u16` is zero on success. On ordinary failure no output is written and the count is zero unless specified below. In order:

1. **3** for `first >= stop` or `cap > 2⁶¹−1`, then **5** for `n > 2³²−1`, all before byte access.
2. **4** for a bad frame. Accept version 1 (NUL), 2, 3 or 4, zero reserved bytes, no leap records, 1–256 types, 1–65536 designation bytes, each indicator count absent or equal to type count. Check all extents. Version 1 has one 32-bit block and no trailer. In later versions check only the first header and its extent, then a matching header and the authoritative 64-bit block. Require exactly LF, 0–255 printable ASCII bytes, LF as the footer. Its contents are opaque; they are **not** validated as a POSIX rule.
3. **5** for too many authoritative transitions, before decoding those tables.
4. **4** for malformed authoritative data, even outside the requested window. Require strictly increasing times and valid type indices, offsets in −89999…93599, DST and indicator bits in 0…1, UT only with standard (omitted means zero). Designations use printable ASCII or NUL and end in NUL. Empty names and shared suffixes are allowed. Each designation index must be in bounds.
5. **1** for unavailable history. With transitions, require `stop` **at or before** the final transition. That final second itself is not covered; never extrapolate. Without transitions require an absent or empty footer. An exact designation `-00` active during any part of the window also refuses it.
6. **2** for a short destination; return the exact required row count.

Memory faults remain faults. A caller that wants recurring future times, leap adjustments or a larger format profile must use a separate explicit provider. For one independently decoded annual transition, use [recurrence](RECURRENCE.md#decoded-time-changes). This is not a general-purpose validator for the full RFC.
