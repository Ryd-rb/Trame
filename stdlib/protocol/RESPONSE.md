# HTTP/1.1 response boundaries

Select [response.trame](response.trame) for bounded, read-only framing. Supply [http.trame](http.trame) and [chunks.trame](chunks.trame) in that order. [Select only the status line or header](../SELECTION.md#select-one-operation-across-modules) to omit the chunk decoder. No transport, connection state, decoding of content, allocation or I/O.

This deliberately small ASCII subset follows the [status line](https://www.rfc-editor.org/rfc/rfc9112.html#section-4), [code range](https://www.rfc-editor.org/rfc/rfc9110.html#section-15) and [body-length rules](https://www.rfc-editor.org/rfc/rfc9112.html#section-6.3). It refuses protocol switches, tunnels, close-delimited bodies and some valid messages. It is not a general client, forwarder or policy for reusing a connection. A refusal is never permission to guess a boundary.

## Input and results

Use a read-only byte span `p,n`, starting at offset `i`. Offsets are absolute, ends exclusive. `limit` is the exclusive **header** bound, not a byte count. Status `s` and HTTP `code` are u16, `mode` and `kind` are u8, all other numbers u64. Mode must identify the corresponding request: 0 ordinary, 1 HEAD, 2 CONNECT.

* `http_status_line(p,n,i,limit) → s,code,begin,end,next`. Require exactly `HTTP/1.1`, one space, a three-digit code 100–599, one space **even for an empty reason**, then any raw line text and CRLF. Borrow the reason at [begin,end), including any additional whitespace. Resume at next.
* `http_response_head(p,n,i,limit,fields,mode) → s,code,body,kind,length,count`. Parse through the first blank line. Count nonblank fields, at most fields. Return the offset just after the header as body. No body bytes need be present. Kind 0: no body. Kind 1: exactly length bytes, including a possible zero. Kind 2: chunked. Length is zero for kinds 0 and 2.
* `http_response(p,n,i,limit,fields,mode,cap,wire,frames) → s,code,body,kind,end,total,count,parts`. Additionally require a complete framed message. End is the next unread byte. Count still counts fields; total is the decoded body size; parts counts nonterminal chunks only. Cap bounds payload bytes, wire bounds **all bytes after the header** including framing, frames bounds nonterminal chunks. Neither cursor reads inside payloads. Validate access before using them.

Example: with ordinary mode, `HTTP/1.1 200 OK\r\nContent-Length: 3\r\n\r\nabc!` returns a body starting at 38, end 41, total 3 and leaves the exclamation mark untouched. With HEAD, the same header ends the response at 38, even with zero body quotas. An informational response such as 103 also stops at its own header. Continue with the same request mode for the next response. Bound the total number of messages and retries separately.

## Strict subset and order

1. Invalid mode (for the two message calls) or start above n or limit gives 3 before access. Follow the [request line reader and field grammar](HTTP.md#strict-rules-and-refusals): for each header byte check the limit (5) before input availability (1), use CRLF, accept printable ASCII and horizontal tabs, and acquire a whole line before checking its detailed syntax (4).
2. After a valid status line refuse 101 or a 2xx reply to CONNECT with 6, without parsing fields. The line-only call does not apply request policy.
3. For each nonempty field check syntax, then field quota (5), then semantics. Compare field names without ASCII case. Ignore fields other than Content-Length and Transfer-Encoding for framing. Reject **any** second occurrence across those two names, or either on 1xx or 204, with 4. Require a single decimal u64 for length (leading zeros allowed, no list or sign), else 4. Require exactly `chunked` without ASCII case after trimming surrounding spaces and tabs for transfer coding, else 6.
4. At the empty line, HEAD, 1xx, 204 and 304 have kind 0. Allowed framing metadata does not consume any body quota. Otherwise require a length or chunked coding, else 6.
5. For a fixed body, check both byte quotas (5), then remaining input (1). For chunks apply the [chunked reader](CHUNKS.md#read-headers-and-skip-payloads) to body with the absolute bound min(body + wire, 2⁶⁴−1); require the terminal marker without extensions or trailers.

Success is 0. Every ordinary refusal clears the other results. Only 1 indicates an incomplete input; retain the prefix or restart the current line or chunk with unchanged bytes and remaining quotas. Memory faults remain faults. Linear work per attempt in header and framing bytes, constant scratch.

[Native caller](../../bootstrap/verify/cases/response.trame) · [independent controls](../../bootstrap/recovery/trame/library_response_controls.trame).
