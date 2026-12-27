# Civil dates, time of day and durations

These are three [selectable](../SELECTION.md) arithmetic libraries, not a clock service. No tables, allocation, IO, hidden epoch, locale or time zone state. The formats are deliberately distinct:

* A **civil day** is an i64 count of days since 1970-01-01. Calendar operations cover the proleptic Gregorian years 1 through 9999 inclusive (−719162 through 2932896). Months and days start at 1.
* A **timestamp** is an i64 count of seconds from that same epoch. Each day is exactly 86400 seconds. A supplied fixed offset does not identify a time zone. No leap seconds, DST guesses or clock readings. Supply a [finite transition schedule](ZONE.md) separately for zone conversions. For month arithmetic or known annual rules, see [recurrence](RECURRENCE.md).
* A **duration** is nonnegative, represented by a pair of u64 values, seconds and nanoseconds. One second is exactly 1,000,000,000 ns.

In the tables all other numbers are u64. A trailing `ok` is bool. On refusal `ok` is false and all associated numeric results are zero. Do not treat a zero timestamp as a refusal.

## [Civil dates](civil.trame)

| Call | Returns and policy |
|---|---|
| `leap_year(year)` | bool; false outside the calendar |
| `days_in_month(year,month)` | count, ok |
| `civil_days(year,month,date)` | day:i64, ok; no rollover for nonexistent dates |
| `civil_from_days(day:i64)` | year, month, date, ok |
| `iso_weekday(day:i64)` | 1 (Monday) through 7 (Sunday) for **every** i64 day |
| `iso_week_date(day:i64)` | week year, week number, weekday, ok |
| `iso_week_days(year,week,weekday)` | day:i64, ok; reject absent week 53 or dates outside the calendar |

For example, 2021-01-01 belongs to 2020-W53-5; 2021-W53-5 does not exist. Week 1 contains January 4. Each week belongs to its Thursday's year. The calendar begins on a Monday and ends on a Friday, so the anchor Thursday always lies inside it. The inverse rejects the unsupported weekend after 9999-12-31.

For conversion, move January and February to the end of the preceding year. A March-based year has five-month blocks of 153 days and its leap day is last. Count the multiples of 4, excluding multiples of 100 unless divisible by 400. The inverse uses 146097-day cycles, then centuries, four-year groups and years. Clamp the final quotient at 3 for the extra day at the end of a cycle or four-year group. No iteration over years or months.

## [Unix seconds and clock fields](clock.trame)

| Call | Returns and policy |
|---|---|
| `unix_split(seconds:i64)` | day:i64, second of day; floor division, even at i64 minimum |
| `unix_join(day:i64,second_of_day)` | seconds:i64, ok; validate the **final** result and second of day < 86400 |
| `hms_seconds(hour,minute,second)` | second of day, ok; require hour < 24 and both other fields < 60 |
| `hms_from_seconds(second_of_day)` | hour, minute, second, ok |
| `offset_seconds(seconds:i64,minutes:i64)` | seconds:i64, ok; add 60 × minutes, require −1439…1439 minutes and a representable result |

`unix_split(-1)` gives `(-1,86399)`. To display an instant at UTC+05:30, add 330 minutes, then split into day and time. Separately check the civil conversion. A timestamp can fit even when its midnight does not, hence the widened intermediate in `unix_join`.

## [Exact durations](duration.trame)

Each returns `(seconds,nanos,ok)` in normalized form. Only `duration_normalize` accepts nanosecond fields ≥1,000,000,000. Refuse invalid inputs, negative results and seconds overflow. No saturation or float conversion.

| Call | Operation |
|---|---|
| `duration_normalize(s,n)` | Carry every whole second in n, including when n is u64 maximum |
| `duration_add(s1,n1,s2,n2)` | Checked sum with at most one fractional carry |
| `duration_sub(s1,n1,s2,n2)` | Checked difference with at most one borrow |
| `duration_mul(s,n,factor)` | Multiply by a u64, including zero |
| `duration_div(s,n,divisor)` | Divide by a nonzero u64, rounding down to the nanosecond |

Multiplication handles seconds and nanoseconds separately. The u128 seconds product plus its carry is less than `2^64 × factor` for a positive factor. Division first divides whole seconds, then divides the remaining exact nanosecond count. This avoids overflow from forming the entire scaled product in nanoseconds. All procedures have fixed bounds independent of field values.

## Scope and checks

Compare [Python datetime](https://docs.python.org/3.15/library/datetime.html), [C++ civil calendars](https://eel.is/c++draft/time.cal), [Java LocalDate](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/time/LocalDate.html) and [Rust Duration](https://doc.rust-lang.org/stable/std/time/struct.Duration.html). These are selected arithmetic capabilities, not API or range compatibility. [Independent controls](../../bootstrap/recovery/trame/library_control_main.trame) and the [native caller](../../bootstrap/verify/cases/time.trame) exercise boundary and round-trip cases. They are not exhaustive proofs.
