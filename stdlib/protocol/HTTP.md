# HTTP/1.1 request framing

Select [http.trame](http.trame) to locate a request in an existing byte span. This is a deliberately narrow **ASCII, fixed-length** subset of [RFC 9112](https://www.rfc-editor.org/rfc/rfc9112.html#section-2). There are no sockets, timers, cookies, automatic replies, redirects or credential handling. This is not a complete server or a decision that a request is safe to dispatch. Validate the method, request-target, authority, field semantics and application policy separately. Do not treat agreement with this subset as agreement with another parser.

## Bytes and boundaries

Each call starts with `(p,n,i,limit)`: a read-only byte span of length `n`, absolute start `i` and **exclusive absolute header limit**. Never read before `i`, at or past `n` or `limit`, or past the terminating CRLF of a line being parsed. Offsets and sizes are `u64`, status `s` is `u16`. Start and end pairs are half-open. Memory faults remain faults.

* `http_request_line(p,n,i,limit) → s, method_end, target_end, next`. Require a nonempty [token](https://www.rfc-editor.org/rfc/rfc9110.html#section-5.6.2), one space, a nonempty opaque target of visible ASCII bytes (33–126), one space, exactly `HTTP/1.1` and CRLF. Method is `[i,method_end)`; target is `[method_end+1,target_end)`.
* `http_field(p,n,i,limit) → s, name_end, begin, end, next`. A token immediately followed by a colon, then the field value. Read the name at `[i,name_end)`, the value without surrounding spaces or tabs at `[begin,end)`. A whitespace-only value ends and begins at CR. An empty line returns `(0,i,i,i,i+2)` and ends the header. No continuation lines.
* `http_request_head(p,n,i,limit,fields,bytes) → s, body, length, count`. Parse a request line through the first empty line. Return the body start, declared length and field count. Body need not yet be present. `fields` caps the number of fields and `bytes` caps body length, not header size.
* `http_request(p,n,i,limit,fields,bytes) → s, body, end, count`. Additionally require that the body fits the input (it may extend past the **header** limit). Do not read it. On success resume the next message at `end`; trailing bytes are not consumed.

For fragmented input keep the prefix unchanged. On a short line retry from its start, not after a partial CR. The line calls allow retaining the position after each complete line. The higher-level calls are stateless and rescan the supplied header; bound retries separately. Each complete attempt takes linear time and constant scratch.

## Strict rules and refusals

The line reader accepts printable ASCII and horizontal tabs before CRLF. A bare LF, wrong byte after CR or other control/non-ASCII byte is malformed. Detailed syntax is checked **after** acquiring the whole line. No leading blank lines. Names are compared in ASCII without case. Require one nonempty `Host` with no internal spaces, tabs or comma. That is a framing rule, **not** host validation. Permit at most one `Content-Length`: one or more decimal digits fitting `u64`; leading zeros accepted, no sign or list. Absent means zero. Reject all `Transfer-Encoding`; no chunked or close-delimited body is supported. Other fields have no framing effect.

0 succeeds. All refusals clear every other result. Reject an invalid start (`i > n` or `i > limit`) with 3 before access. Before each required header byte check the limit (5) then available input (1). Malformed or contradictory input gives 4. For a syntactically complete nonblank field, check the field quota (5) before interpreting it. A valid length above the byte cap gives 5. Unsupported transfer coding gives 6. Only 1 means more input could be needed; never reinterpret an error as a successful boundary.

A caller that separately selects a chunked body can use the [bounded chunk cursor](CHUNKS.md). This profile does not select or invoke that decoder. For the other direction, use [response framing](RESPONSE.md).

[Native caller](../../bootstrap/verify/cases/http.trame) · [independent controls](../../bootstrap/recovery/trame/library_http_controls.trame) (`library-http stdlib`).
