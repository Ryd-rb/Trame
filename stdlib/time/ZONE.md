# Time zone transitions over a finite window

[zone.trame](zone.trame) works on two ordinary arrays. No clock read, implicit local zone, system database, leap seconds, extrapolation or guessed daylight-saving rule. Use [civil dates and Unix seconds](README.md) for decomposition. A fixed numeric offset in a [timestamp](STAMP.md) does not identify a zone.

Choose a zone, an edition of the data and a coverage window outside the program. Pin those choices and the **exact array bytes** alongside the other inputs; keep them immutable for the call. Include the offset already in force at the first covered second. Materialize all changes through the selected window, including any recurring rules. For bounded historical data you can opt into a separate [TZif reader](TZIF.md). The array operations here require neither a file parser nor a database of historical rules.

## Input

The common arguments are `p,r,c,n,stop`. The two read-only spans hold `n` initialized `i64` words each, capacity `c` in words. The starts `p` are strictly increasing UTC seconds. Row `j` covers `[p[j],p[j+1])`; the last row stops just before `stop`. Each `r[j]` is the number of seconds to **add** to UTC, east positive. This profile enforces the recommended [RFC 9636 §3.2](https://www.rfc-editor.org/rfc/rfc9636.html#section-3.2) offset range −89999 through 93599. Offsets need not be multiples of minutes or change every row.

All timestamps and offsets are `i64`. Lengths, capacities and counts are `u64`. Use aligned arrays. Require `1 ≤ n ≤ c ≤ 2⁶¹−1`. Every operation validates the **whole** schedule including rows it will not select. Each uses constant extra storage.

## Choose a direction

* `zone_local(p,r,c,n,stop,utc) → s, local, offset`. At an exact transition use the **new** offset. Addition is checked, not wrapped.
* `zone_candidates(p,r,c,n,stop,local) → s, count, first, last`. Consider every covered UTC interval. Count the exact solutions and return the earliest and latest UTC seconds. Count 0 means no match **in this window** (gap or outside); both times are zero. With one match they are equal. A [fold](https://peps.python.org/pep-0495/) can have two, or even more with unusual supplied tables. Refuse ambiguity in your caller or explicitly pick a policy. The library never shifts a missing time or guesses one side of a fold.
* `zone_offsets(p,r,c,n,stop,t,m,q,a) → s`. Read `m` nondecreasing UTC seconds from `t`; write just the offsets to `q` of capacity `a` words. The disjoint destination need not be initialized. Repeated queries are valid. Check the entire query sequence before writing. A forward cursor visits each transition at most once in the output pass. Total work is **O(n + m)**, not one full scan per query. A single scalar operation takes O(n). Use the batch call when the offset is enough, even if adding it would overflow.

Status `s:u16`: 0 success. Invalid shape or any length/capacity above 2⁶¹−1 gives 3 before access. Short output (`m > a`) gives 2 next. An invalid table gives 4 before queries, including an empty batch. Outside UTC coverage gives 1; scalar local overflow gives 5. For each query check coverage before reporting an inversion (6). Every refusal clears result payloads and preserves destination bytes. Memory faults remain faults.

Example: `p = [-100,100,200]`, `r = [0,30,0]`, `stop = 300`. UTC second 100 maps to 130. Local second 120 is missing; 210 has solutions 180 and 210. Queries `[-1,100,199,200]` yield offsets `[0,30,30,0]`. Second 300 is outside UTC coverage.

[Native caller](../../bootstrap/verify/cases/zone.trame) · [independent controls](../../bootstrap/recovery/trame/library_zone_controls.trame) (`library-zone stdlib`).
