# IP address values, text and prefixes

These procedures have **no network or name service**. They never resolve hostnames, grant socket access or attach scope identifiers. All values use network significance: the first octet is most significant; IPv6 is two u64 words, high then low. No endian-dependent storage layout. Import `NAME procedure NAME_contract`.

## Exact ASCII conversions

| Procedure | Result after u16 status |
|---|---|
| `ipv4_read(p,n)` | Address (u32). Example: `192.0.2.1` → `0xc0000201` |
| `ipv4_write(dst,c,addr)` | Exact length of shortest dotted decimal |
| `ipv6_read(p,n)` | High and low u64 words |
| `ipv6_write(dst,c,hi,lo)` | Exact length of normalized text |

Lengths and capacities are u64 bytes. Readers take the **whole** initialized input. No whitespace, leading sign, brackets, suffix, port, slash, zone ID or terminator. Status 0 succeeds. Malformed input returns **4** with zero words; sizes outside 7–15 or 2–45 respectively fail before reading. Writers accept write-only storage. On short capacity return **2** with the exact required size and no changes; otherwise write just those bytes. Invalid access or uninitialized reads are faults. No hidden storage, locale or allocation. All work is bounded independently of caller capacity.

* [IPv4](ipv4.trame): four decimal octets 0–255 separated by dots. Reject leading zeros except single `0`, shorthand and other radices. See the [decimal octet grammar](https://www.rfc-editor.org/rfc/rfc3986.html#section-3.2.2).
* [IPv6](ipv6.trame): eight groups of 1–4 hexadecimal digits in either case. One `::` may replace **one or more** zero groups. Strict dotted IPv4 is permitted only as the final two groups. See [RFC 4291 §2.2](https://www.rfc-editor.org/rfc/rfc4291.html#section-2.2). Supply the IPv4 module first; selecting the reader does not require either writer.
* Write lowercase with no leading zeros, compress the **first longest** zero run of length ≥2, and use mixed decimal output only for IPv4-mapped addresses. See [RFC 5952 §§4–5](https://www.rfc-editor.org/rfc/rfc5952.html#section-4). For example `2001:0DB8:0:0:1:0:0:1` → `2001:db8::1:0:0:1`; `::ffff:c000:201` → `::ffff:192.0.2.1`; `::192.0.2.1` → `::c000:201`.

The parser consumes one field or the complete dotted tail per step. Pack the explicit words in order; record the number before the gap separately. On success with a gap, retain the suffix bits and shift only the preceding words up by the number omitted. Handle the all-zero shorthand directly, so no 128-bit shift by 128 is needed. The writer tracks a running zero count and updates its best interval only on strict improvement. A sizing pass precedes any store.

## [Network bits](network.trame)

No imports or memory accesses. Prefix lengths and common-bit counts are u8. A range returns status 0 and **inclusive** endpoints, including the first and last address regardless of interface policy. Out-of-width prefix gives status 3 and all-zero payloads. A /0 covers the entire width. For `192.0.2.129/24` the range is `192.0.2.0` to `192.0.2.255`.

| Procedure | Return tuple |
|---|---|
| `ipv4_range(addr,prefix)` | status, first, last |
| `ipv6_range(hi,lo,prefix)` | status, firstHi, firstLo, lastHi, lastLo |
| `ipv4_common(a,b)`, `ipv6_common(ah,al,bh,bl)` | Equal leading bit count only. Identical values give 32 or 128 |
| `ipv4_mapped(addr)` | hi, lo (no status): 80 zero bits, 16 one bits, then the IPv4 value |
| `ipv4_unmap(hi,lo)` | 0 and the low u32 for exactly that prefix, otherwise 1 and zero |

Range masks use a wider shift operand so both ends of a full-width prefix are defined. The common prefix is width minus the bit length of the XOR; six binary splits locate the highest differing bit in a word.

Run `library_cases library-addresses stdlib` for the [independent checks](../../bootstrap/recovery/trame/library_control_main.trame); the [native caller](../../bootstrap/verify/cases/addresses.trame) links all three modules and round-trips both mixed and compressed representations.
