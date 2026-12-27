# Read a message catalog

Use [catalog lookup](translations.trame) with an **explicit byte span**. No ambient language, filesystem search, cache, interpreter, translation service, allocation or write. The results are slices of the supplied catalog. Keep it alive and unchanged, and interpret the returned bytes according to a separately established encoding. If a translation needs formatting, review and bound the [message grammar](../text/MESSAGE.md) independently.

## Choose a path

* For one request on new bytes, `mo_translate(p,n,key,k,form,entries,budget) → s,start,end` validates the whole index and then searches. A validation refusal does not inspect the query.
* For many requests on the **same immutable bytes**, run `mo_validate(p,n,entries,budget) → s,count,charged` once. Only on success call `mo_lookup(p,n,key,k,form) → s,start,end` repeatedly. This path checks the header and the descriptors it uses, but does **not** check global order or unrelated rows again. A hit or miss cannot certify an unvalidated or mutable catalog.
* To examine an individual field, select just the [binary operations](mo.trame) below. They do not need a locale database or the search procedures.

Here p and key are pointers, n and k are byte lengths, s is u16 and the remaining integers are u64. All spans are half-open with absolute offsets from p. Success is **0**, even for an empty translation. Nonzero status clears all other result fields.

| Status | Meaning |
|---|---|
| 1 | No such key, or a requested low-level row or field is absent. |
| 2 | The key exists but that translation form does not. |
| 3 | Invalid low-level table or range arguments. |
| 4 | Malformed data or an unsupported catalog profile. |
| 7 | Row count or declared string lengths exceed the supplied quota. |

No automatic fallback: pass catalogs in the caller's preferred order and try the next **on a key miss**. Do not silently hide malformed data, budget refusals, empty hits or a missing form. The key is the exact byte string through but not including the original's first NUL. For a context use `context`, byte 4, then the message ID. A singular query for an entry with plural text uses only that initial ID. Include no trailing NUL in k. An embedded NUL in the query cannot match. A zero-length key can return metadata; **never evaluate it**. Supply the zero-based form number yourself. No plural expressions are executed.

For example, the [catalog caller](../../bootstrap/verify/cases/translations.trame) looks up `file` against an original containing `file`, NUL, `files`. The translation is `f`, NUL, `fs`. Form 1 returns the two bytes of `fs`; form 2 fails with status 2. A hit for `menu`, byte 4, `Open` is separate from any unqualified `Open`.

## Revision-zero profile

This is a subset of the [GNU MO format, §10.3](https://www.gnu.org/software/gettext/manual/gettext.pdf#page=141), not [Python gettext](https://docs.python.org/3/library/gettext.html) or a validator for translated prose. Accept either byte order and unaligned data. Require a 28-byte header, magic 0x950412DE, revision zero, and separate original and translation tables in either order. The tables start at or beyond byte 28, have the same number of 8-byte descriptors and fit the catalog. Ignore the optional hash hints and never traverse hash buckets. Empty tables can share a position.

Validation first checks the header and then the entry quota. For each row, check the original and translation descriptors in that order. Both strings must begin at or after the later table end, fit in the catalog and have their final NUL. Charge both declared lengths before examining that key. The charge includes embedded separators, excludes both final terminators and counts every use of a shared span. The keys must be strictly increasing in unsigned lexicographic byte order. A shorter proper prefix sorts first. Two originals sharing the same initial key are rejected even with different plural suffixes. Translation text, character encoding, internal form count, optional hints and gaps are not validated.

The row check takes constant scratch and work proportional to the row count plus the inspected original bytes. It can reject a row for malformed bounds or a missing terminator before reporting its byte quota. The payload quota is a bound on **declared lengths**, not on CPU time or physical reads. Lookup halves its remaining row range every probe, starting at floor(count/2), scans the probed key for its first separator and compares bytes. Only a hit examines a translated row, through the requested form or the end of the translation.

## [Binary operations](mo.trame)

* `mo_header(p,n) → s,count,original,translated,little:bool`. For n < 28, return 4 without access. Otherwise use only the first 20 bytes (magic, revision, count and the two table offsets as u32).
* `mo_entry(p,n,table,count,index,little:bool) → s,start,end`. Before access require a u32 count and u32 table offset in [28,n] and room for count descriptors, else 3. Index ≥ count returns 1. Read only the chosen u32 length and u32 offset, plus the required byte at end if in range. Reject a missing or nonzero terminator with 4. This operation alone does not require the string to follow both tables.
* `mo_form(p,n,start,end,which) → s,lo,hi`. Require start ≤ end ≤ n or return 3 before access. Zero-based NUL-separated field in [start,end); exclude the delimiter. Empty input contains one empty field. Leading, repeated and trailing separators keep their empty fields. Stop after the chosen delimiter or at end without reading a terminator there.

Pass actual grants for all bytes examined. Missing rights, bad storage and false capacities that cause an access fault are not parse errors. Input and query may share readable bytes. [Binary caller](../../bootstrap/verify/cases/mo.trame) · [Provider choices](../PROVIDERS.md).
