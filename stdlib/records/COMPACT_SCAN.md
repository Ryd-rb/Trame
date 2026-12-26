# Inspect a canonical compact record

Use [UTF-8](../text/utf8.trame), [compact text](COMPACT_TEXT.md) and [compact_scan.trame](compact_scan.trame) in order. Select the operations you need. A decimal field reader alone needs no text codec. The scanner never constructs a value tree or invokes the compiler.

This is the **machine-emitted subset** of [compact transport 1](../../progress/0001-compact.md#compact-transport-1). It deliberately rejects some legal user spellings. It is not a replacement for schema, authorization, signature, package or independent checks. It does not read programs or other transport versions.

## Example

```text
!1 (a [7 + (x ~)] b '9')
```

The example is 24 bytes **without a newline**. With three scratch words:

1. `trc_document` returns (0,6,2,3): map, two fields, peak depth three.
2. Starting at byte 3, `trc_field` with the one-byte token `a` returns (0,6,17). The half-open interval contains the entire array.
3. `trc_at` at 6 with index 2 returns (0,11,16), the nested map. To look for `x` next, pass n = 16 and i = 11. Keep the original buffer stable.
4. The value of b is text, **not** a number. The same bytes without the apostrophes would have another kind and another identity.

## Operations

All positions, lengths, counts, capacities, depths and unsigned values are u64; status and kind are u16. Start offsets and end offsets are absolute **bytes** within the input. All input spans are initialized and readable. Use disjoint, eight-byte aligned, read/write scratch w of cap u64 words. No initialization required. Scratch contents are unspecified afterwards, including on refusal. A scalar needs no scratch.

| Call | Returns after status |
|---|---|
| `trc_document(p,n,w,cap)` | kind, immediate count, peak nesting; requires the exact `!1 ` header followed by one complete canonical value, no suffix |
| `trc_span(p,n,i,w,cap)` | kind, end, immediate count, peak nesting of one value at i without a header |
| `trc_at(p,n,i,w,cap,index)` | start, end of the zero-based immediate child of an array at i |
| `trc_field(p,n,i,w,cap,q,m)` | start, end of the value for the exact canonical text token at q, length m, in the map at i |
| `trc_uint(p,n,i)` | integer and end of the maximal decimal run at i; no header |

Kinds: 0 null (`~`), 1 false (`-`), 2 true (`+`), 3 unsigned integer, 4 text, 5 array, 6 map. Count is zero for a scalar, the number of array children or the number of map **pairs**. Depth is the maximum number of simultaneously open containers, including the root if applicable.

Use `trc_document` for a framed record. Other calls read a prefix at the supplied position without skipping whitespace or requiring a following delimiter. The two lookup calls validate the **entire** enclosing value even when an early child matches. On success no key, separator or following token belongs to the result. For a quoted key, supply the encoded token with its apostrophes, not decoded bytes.

## Rules and limits

* Maximum 4 MiB per input; 0 ≤ cap ≤ 128. Oversized input, capacity above 128 or i > n gives status 3 before access. For field lookup validate the query key after these checks but before inspecting the map. Missing access or initialization can fault.
* At an opening container in value position, depth already 128 gives 4. Otherwise exhausting scratch gives 2 before descent. Scratch exhaustion says nothing about the unseen suffix.
* Use exactly one space between adjacent items (including a key and value), none inside the ends of a container. No leading zero on a multi-digit number; reject overflow. Keys are canonical text in **strictly increasing decoded UTF-8 byte order** with no normalization. Repeated, descending, non-text and noncanonical keys fail at every depth.
* Malformed input, a noncanonical spelling, a wrong container kind or a missing required value gives 4. A valid container without the requested child gives 1. Success is 0. Every ordinary refusal clears the payloads.

One scratch word per open container remembers whether it is an array or a map and, for a map, the previous key offset. Only adjacent keys need to be compared. A lookup can make a second pass over immediate children; child ranges are disjoint. Matching canonical keys compares encoded bytes only after a length match. Total work is linear in the supplied bytes with no recursion proportional to nesting.

[Native caller](../../bootstrap/verify/cases/trcscan.trame) · [independent controls](../../bootstrap/recovery/trame/library_trcscan_controls.trame) (`library-trcscan stdlib`).
