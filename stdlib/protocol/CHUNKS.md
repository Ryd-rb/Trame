# Bounded chunk bodies without copying

[These four procedures](chunks.trame) handle **only the body** of a deliberately restricted [RFC 9112 chunked coding](https://www.rfc-editor.org/rfc/rfc9112.html#section-7.1). Choose this profile explicitly, after establishing the coding and body boundary elsewhere. They do not change the [fixed-length request reader](HTTP.md): it **still rejects every Transfer-Encoding**. Never reinterpret its rejection as permission to try a different framing.

Accept one or more hexadecimal ASCII digits (upper or lower case, leading zeros allowed), CR LF, exactly that many opaque bytes, then CR LF. Require a zero-length last chunk with an empty trailer section. No signs, prefixes, whitespace, extensions, trailer fields or alternate line endings. This subset is not a general HTTP receiver or an authorization to dispatch messages.

All arguments and results are u64 except pointers p and q and status s:u16. Sizes and offsets are bytes, end offsets exclusive. Invalid access still faults. No imports, allocation, output buffer for decoded bytes or implicit I/O.

## Read headers and skip payloads

* `http_chunk_next(p,n,i,limit,remaining) → s,begin,end,next` starts at i in a read-only input of n bytes. Limit is the **absolute exclusive** bound on encoded bytes, remaining is a payload quota. Success gives the borrowed payload [begin,end) and the position after its trailing CR LF. Equal begin and end means the complete terminal marker was consumed.
* `http_chunked(p,n,i,limit,byte_cap,count_cap) → s,next,total,count` finds the end of one complete body, the total payload size and the number of **nonterminal** chunks. After each full nonempty chunk check its count against count_cap before accepting it. Decrease the remaining byte quota by its payload length. A complete terminal is mandatory; subsequent bytes are outside the body.

On an ordinary read failure return zero for every payload. Invalid i > n or i > limit gives 3 before access. Check the bound (5) before input availability (1) at each framing byte. Return 4 for malformed syntax or size overflow as soon as detected. After the size line, reject a length above the remaining quota or the remaining encoded bound with 5 before checking payload availability (1). Then check both delimiter bytes in order.

Neither reader looks inside a payload. Supply separate grants before using those bytes. The one-chunk cursor lets a caller retain complete chunks and resume at the next size line. Preserve data, count and byte quotas and bound retransmissions or rescans separately. A complete scan takes linear work in framing bytes and constant scratch.

## Place a frame around existing bytes

`http_chunk_layout(n) → s,begin,total` gives the start of the payload and full encoded size. With d shortest hex digits (one for zero), begin = d + 2 and total = n + d + 4. Reject totals outside u64 with (4,0,0).

`http_chunk_frame(q,c,n)` has the same results. Check for overflow first; short capacity gives (2,begin,total) **without touching q**. Otherwise write only the shortest lowercase size, its CR LF and the CR LF following the n-byte payload. No read permission is required and neither payload nor spare capacity is modified. For zero this emits the complete five-byte terminal marker. Each writer needs at most sixteen digit iterations.

Example: reserve 15 bytes for length 10, place payload in [3,13), frame it, then append the five-byte terminal. The cursor returns (0,3,13,15); the complete reader returns (0,20,10,1). A missing final LF is incomplete at input length 19 with limit 20, but exceeds quota with limit 19.

[Native caller](../../bootstrap/verify/cases/chunks.trame) · [independent controls](../../bootstrap/recovery/trame/library_chunks_controls.trame) (`library-chunks stdlib`).
