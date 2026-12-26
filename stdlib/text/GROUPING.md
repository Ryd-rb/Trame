# Grouping unsigned decimal digits

[Grouping](grouping.trame) is a small, explicit formatting policy. Pass the choices to **each call**, without system locale state or implicit tables. Use [UTF-8](utf8.trame) and [unsigned integer width](integer.trame) as providers. For a reader alone the projection needs no integer formatter. Compare [Unicode LDML number grouping](https://www.unicode.org/reports/tr35/tr35-numbers.html) and [Python locale conventions](https://docs.python.org/3.15/library/locale.html#locale.localeconv).

## Policy

* Write canonical ASCII decimal digits, with no sign or leading zeros except `0`.
* Group only if the total digit count is at least `primary + minimum`. Group from the right: take `primary` digits, then groups of `repeat`, leaving one through `repeat` on the left. Each of the three parameters must be 1–20.
* Supply one separator `sep:u32` as a Unicode scalar. No C0 or C1 controls, DEL, ASCII digits or ASCII plus/minus. The separator is encoded as UTF-8. Choose a suitable scalar in the caller: there is no script check, normalization, confusable detection, whitespace trimming or inference from a language tag.

| Value | primary, repeat, minimum | Separator | Spelling |
| --- | --- | --- | --- |
| 12345678 | 3, 2, 1 | U+002C | `1,23,45,678` |
| 1234 | 3, 3, 2 | U+002C | `1234` |
| 12345 | 3, 3, 2 | U+202F | `12 345` (8 bytes) |

## Calls

All sizes and scalar values except status and separator are `u64`. Sizes count **bytes**. Append the four policy arguments in the order above.

* `grouped_size_u64(value,primary,repeat,minimum,sep) → s,need` returns the exact size. At most 20 digits and 19 four-byte separators, so no more than 96 bytes.
* `grouped_write_u64(q,c,value,primary,repeat,minimum,sep) → s,need` writes exactly the sized prefix into `c` writable bytes. It starts at the right edge, requires no prior contents and adds no terminator. A refusal leaves the entire destination alone.
* `grouped_read_u64(p,n,primary,repeat,minimum,sep) → s,value` requires one **complete canonical** spelling in `n` readable bytes. Refuse missing, extra or misplaced separators and a different grouping policy if it produces different text. For ungrouped integer parsing in more bases use the [ordinary readers](README.md) instead.

Status `s:u16` is 0 on success. Invalid policy (3) precedes any access. Short output (2) returns exact `need`. Empty input (1) is distinct from malformed input (4), which includes overflow, truncated UTF-8 and lengths above 96 (refused without reading). All other refusal payloads are zero. Access faults remain faults.

[Native caller](../../bootstrap/verify/cases/grouping.trame) · [independent controls](../../bootstrap/recovery/trame/library_grouping_controls.trame) (`library-grouping stdlib`).
