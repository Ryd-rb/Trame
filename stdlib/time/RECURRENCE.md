# Months and annual rules

Use [civil](civil.trame) then [recurrence](recurrence.trame), or [select](../SELECTION.md) just one operation. All are scalar and constant-work. No clock, local zone, string parser, database, case table, storage grant or runtime initialization. A [native example](../../bootstrap/verify/cases/recurrence.trame) exercises all six.

**Calendar:** [Gregorian years 1–9999](README.md), 1-based months. Day numbers are i64 days from 1970-01-01. Inputs must be in the calendar unless explicitly noted. All unmarked numbers are u64. Each call ends its results with `ok:bool`. On failure every numeric result is zero and every Boolean false. A day number or timestamp of zero **can** be valid.

## Date arithmetic

* `day_ordinal(day:i64) → year,ordinal,ok` and `ordinal_day(year,ordinal) → day:i64,ok` are inverses. January 1 is 1, February 29 counts, day 366 is invalid in 1900 but valid in 2000.
* `shift_month(day:i64,delta:i64,clamp:bool) → day2:i64,clamped:bool,ok` shifts **directly** by a signed number of months. Require both the original and the target month to be in range. Preserve the day of month if possible. Otherwise refuse, or, only with clamp enabled, choose the last day and set clamped. January 31 + 2 months gives March 31. Two successive clamped one-month shifts in 2024 give March 29 instead. Compare [Java plusMonths](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/time/LocalDate.html#plusMonths(long)).
* `weekday_in_month(year,month,which,weekday) → day:i64,ok` uses ISO weekdays (1 Monday … 7 Sunday). Use which = 1…5 for an actual occurrence, **0 for the last**. In February 2024 the last Sunday is the 25th; the fifth Sunday does not exist. See [C++ indexed weekdays](https://eel.is/c++draft/time.cal.ymwd) and [Python monthrange](https://docs.python.org/3.15/library/calendar.html#calendar.monthrange). No mutable first weekday.

A valid month index relative to January 1 CE is 0…119987. Reject larger absolute deltas before adding, then check the resulting index before dividing. For weekdays, find the first matching offset k in 0…6. In a month of n days the final matching offset is k + 7 × floor((n−1−k)/7).

## Decoded time changes

`rule_day(year,kind:u8,a,b,c) → day:i64,ok` applies one supplied [annual rule](https://man7.org/linux/man-pages/man3/tzset.3.html). Use the year of the rule, not necessarily the year of the resulting UTC timestamp. Reject unknown kinds or fields outside the stated ranges.

| kind | Fields | Meaning |
|---|---|---|
| 0 | a = 0…365, b = c = 0 | January 1 plus a days, **including** the leap day. 365 in a common year gives the following January 1, even for 9999 (day 2932897). |
| 1 | a = 1…365, b = c = 0 | J form, **excluding** the leap day. J60 is always March 1. |
| 2 | a = 1…12, b = 1…5, c = 0…6 | M form. Month, occurrence, weekday. Here **5 means last** and **0 means Sunday**, unlike the general operation above. |

`rule_stamp(year,kind:u8,a,b,c,at:i64,prior:i64) → utc:i64,ok` returns the UTC second **day × 86400 + at − prior**. The rule's year must be valid; the instant may lie outside the calendar. No leap seconds.

* at is signed local seconds from midnight (−604799…604799, the [extended TZif range](https://www.rfc-editor.org/rfc/rfc9636.html#section-3.3.2)). Supply 7200 yourself if the applicable source calls for a 02:00 default.
* prior is the offset **in effect immediately before** the change, **east positive** (−89999…93599), like [zone rows](ZONE.md). Reverse the sign of a west-positive textual offset when decoding. For 2024, M3.2.0 at 7200 with prior −18000 gives 1710054000, March 10 at 07:00 UTC.

This is not a [TZif](TZIF.md) footer parser or a zone prediction. Validate the applicable rules and edition independently. Include adjacent rule years when a transition can cross a window edge. Resolve overlaps, establish the initial offset and order the changes before passing an explicit window to the zone operations. Never silently extend historical data.
