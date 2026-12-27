# Bounded CBOR

Use [headers and strings](../binary/cbor.trame) with [UTF-8](../text/utf8.trame). Add the [iterative scanner](cbor_scan.trame) to check one entire value, including its children. No object constructors, schema loading, side effects outside caller buffers or implicit decoding of trailing values.

This is a **subset** of [RFC 8949 §3](https://www.rfc-editor.org/rfc/rfc8949.html#section-3) chosen for [deterministic encoding](https://www.rfc-editor.org/rfc/rfc8949.html#section-4.2.1). All lengths are definite and all integers and lengths use the shortest representation. Arguments use network byte order. No tags, indefinite lengths, floating point, break, undefined or other simple values.

| Major | Argument |
| --- | --- |
| 0, 1 | Unsigned integer or mathematical `−1 − arg`. All 64 argument bits are available; no conversion through a signed host type. |
| 2, 3 | Number of raw or strict UTF-8 bytes, not characters |
| 4, 5 | Array length in items or map length in pairs. Map keys must be unsigned integers in strictly increasing order. |
| 7 | 20 false, 21 true, 22 null |

## Choose the boundary

Counts, offsets and arguments are `u64`, major is `u8`, status `s` is `u16`. Start at byte `i` of `p`, exclusive limit `n`. Input is read-only. Offsets are **absolute**, not lengths.

* `cbor_head(p,n,i) → s, major, arg, after` checks only the header. `after` points past the argument, even when a claimed string or array would not fit.
* `cbor_token(p,n,i) → s, major, arg, after, end` additionally checks the full body of a byte or text string and validates text. Borrow the string at `[after,end)`. Otherwise `end = after`; this does **not** check children.
* `cbor_skip(p,n,i,w,d,budget) → s, end, count` checks one complete value. For a document require `end = n`; for a sequence resume at `end`. Count includes each container header, key and value. Supply disjoint, aligned, initially uninitialized scratch `w` of `d` frames, three `u64` words each. A nonempty array or map needs one frame until its last child completes. Empty containers need none. Used scratch contents are unspecified, including on refusal; unused suffix is untouched. No recursion. A huge map count is neither doubled nor used to allocate storage.
* `cbor_write_head(q,c,major,arg) → s, need` emits the minimal header only. The caller must supply bodies, counts and key order consistently.
* `cbor_write_bytes(p,n,q,c,text) → s, need` emits the header and `n` bytes, validating UTF-8 when `text` is true. Both writers take disjoint output `q` of capacity `c` bytes, append no terminator and leave output untouched on refusal.

Status 0 succeeds. Refused reads return zero in every other field. For writes, `need` is exact on success or short capacity and zero otherwise.

| Status | Meaning |
| --- | --- |
| 1 | Missing input. A string must fit before any body byte is read. |
| 2 | Insufficient output or nesting space |
| 3 | Invalid metadata: start beyond limit, `24*d` or encoded length not representable in `u64` |
| 4 | Unsupported or malformed input, nonminimal header, invalid key type/order, or invalid text |
| 5 | Token budget exhausted |

Metadata comes first. The scanner charges before looking for a token, checks the token before key type/order, then checks depth before descending. It stops at the first failure without reading ahead to estimate completeness. Unsupported initial bytes need no argument. Writers check the profile or representable size, then capacity, then text. Memory access faults are not parse statuses.

Example: `a2 01 82 21 f5 18 2a 63 e2 82 ac ff` encodes a map with keys 1 and 42, whose values are an array `[-2,true]` and the euro sign. Starting at 0, depth 2 and budget 7 suffice. The result is `(0,11,7)`: the last byte `ff` is **not** part of the map. A single-document reader rejects the surplus.

[Native caller](../../bootstrap/verify/cases/cbor.trame) · [independent controls](../../bootstrap/recovery/trame/library_cbor_controls.trame) (`library-cbor stdlib`).
