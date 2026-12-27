# Civil dates and timestamps in ASCII

Import `NAME procedure NAME_contract`. Supply [civil](civil.trame), [clock](clock.trame), then [stamp](stamp.trame). A [date-only selection](../SELECTION.md) needs just civil and stamp. This is a nanosecond subset of [RFC 3339 §5.6](https://www.rfc-editor.org/rfc/rfc3339.html#section-5.6), using the [updated zero-offset interpretation](https://www.rfc-editor.org/rfc/rfc9557.html#section-2.2). No clock, time zone database, locale, leap seconds, annotations or allocation.

| Call | Returns (after u16 status) |
|---|---|
| `date_read(p,n)` | day:i64 |
| `date_write(p,c,day:i64)` | size |
| `stamp_read(p,n)` | seconds:i64, ns, offset:i64, local:bool |
| `stamp_write(p,c,seconds:i64,ns,offset:i64,local:bool)` | size |

Unmarked numbers are u64. Readers take the **whole** initialized input. Status 0 succeeds. Malformed input gives 4 and zero/false results. Inputs of the wrong length (date ≠ 10, stamp outside 20–35 bytes) fail before access. Writers validate values before capacity: invalid fields give 3,0; short capacity gives 2 and the exact size. No stores on refusal. On success write just those bytes without a terminator. Invalid grants or reads are faults. Work is bounded by the format, not a scan of all capacity.

* Dates: `YYYY-MM-DD`, years 0001–9999 in the [civil calendar](README.md#civil-dates). Count days from 1970-01-01. Reject nonexistent dates.
* Stamps: date, T, two-digit hour, minute and second separated by colons, optional dot and 1–9 digits, mandatory Z or signed `±hh:mm`. Accept lowercase t and z. Hours ≤ 23; minutes and seconds ≤ 59. No spaces, implicit offsets, 24:00, rounding or discarded digits.
* `seconds` counts whole seconds since the Unix epoch, rounded toward minus infinity. Add `ns` in 0–999999999. Offset is minutes east of UTC, −1439…1439. To write, add that offset to seconds, requiring a representable local date. It is the **displayed** civil date that must be in range, not necessarily the UTC date.
* `local=false` means the instant is known but the local offset is unstated: Z, z or −00:00 (ASCII minus). The numeric offset must then be zero. All other numeric offsets, including +00:00, give true. Writers use T, uppercase Z for an unstated offset, and an explicit signed offset otherwise. Omit a zero fraction; otherwise trim trailing fractional zeros without losing precision.

For example, `1970-01-01t05:29:59.12000+05:30` yields (0,−1,120000000,330,true). The canonical form is `1970-01-01T05:29:59.12+05:30` (28 bytes). The same instant with zero offset and local=false is `1969-12-31T23:59:59.12Z`.

[Native caller](../../bootstrap/verify/cases/stamp.trame) · [independent controls](../../bootstrap/recovery/trame/library_stamp_controls.trame) (`library-stamp stdlib`).
