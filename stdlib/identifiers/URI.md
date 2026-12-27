# URI references as borrowed byte ranges

[Generic RFC 3986 grammar](https://www.rfc-editor.org/rfc/rfc3986.html#appendix-A), **not** a browser URL parser. Parsing does not resolve, normalize, decode, allocate or perform network access. [Resolution](#resolving-against-a-base) is a separate choice. In particular a generic authority can be empty, its host can be arbitrary registered-name text and its port can be empty or out of range. Apply the relevant application's rules separately.

Supply [IPv4](ipv4.trame), [IPv6](ipv6.trame), [URI](uri.trame) in order, or [select](../SELECTION.md) just the calls needed. The query cursor and port conversion require neither address parser. Import `NAME procedure NAME_contract`. All sizes and offsets are u64 bytes. Input [0,n) is initialized, readable, never modified. Grant and initialization violations are faults. Work is linear with constant scratch. Status (u16) 0 means success, 4 malformed with zero payloads.

### Reference

`uri_reference(p,n) → (s,after,path,query,frag)` checks the **whole** reference, including relative or empty forms. No preliminary trimming. For a success:

* If after > 0, the scheme is [0,after−1), followed by a colon. A colon in the first segment of a rootless reference requires a valid scheme.
* If path > after, skip the two slashes at after: the authority is [after+2,path). This also distinguishes `//` (empty authority) from an absent authority.
* The path is [path,min(query,frag)). No dot removal. A question mark before a hash introduces the query. A hash introduces the fragment.
* query and frag are **delimiter** positions or n if absent. For query < n take [query+1,frag); for frag < n take [frag+1,n). Thus `?#` has two present, empty parts. Never add one to an absent delimiter.

ASCII only. A scheme starts with a letter, followed by letters, digits or `+.-`. A path admits unreserved characters, sub-delimiters, percent triplets, colon, @ and slash. Query and fragment also allow question marks. Unreserved means alphanumeric or `-._~`; sub-delimiters are `!$&'()*+,;=`. The low ASCII membership mask in `ur_literal` contains those sub-delimiters plus hyphen and dot. Each percent triplet requires two hex digits in either case. [Decode](README.md#percent-encoding) **after** splitting, not before.

### Authority and port

* `uri_authority(p,n) → (s,host,end)` takes just the authority **without** its slashes. If host > 0, [0,host−1) is user information followed by @. The host [host,end) includes any surrounding brackets. If end < n, the colon at end introduces port text [end+1,n).
* Registered names allow unreserved characters, sub-delimiters and percent triplets. User information additionally allows colons. A bracketed literal must be [IPv6](ADDRESS.md) without a zone, or IPvFuture: v or V, one or more hexadecimal digits, a dot, then one or more unreserved characters, sub-delimiters or colons. Plain dotted text need not be a valid IP address. Port text is zero or more decimal digits.
* `uri_port(p,n) → (s,port:u16)` is a separate conversion **without** the colon. Empty gives 1,0. Require decimal digits and value ≤ 65535. Leading zeros are allowed. A u32 accumulator checks each extended prefix before the next step.

### Fields

`query_next(p,n,i) → (s,key_end,value,end,next)` is optional **application** framing. Give only the query bytes, without the question mark. It treats all bytes as opaque; no URI validation, percent decoding or conversion of plus to space. Field [i,end) ends before the next ampersand or at n. The first equals sign splits [i,key_end) from [value,end); if absent both key_end and value equal end. Advance past the ampersand if present, otherwise to n. Leading and consecutive separators yield empty fields; a final separator yields no additional field at n. No read beyond the separator. At i=n return 1,n,n,n,n; i>n gives 3 and zeros before access.

Example: `w+1://me@[::1]:00443/a%2Fb?z=&q=a=b#tag` gives (0,4,20,26,35). In the authority `me@[::1]:00443`, the host occupies [3,8). The port converts to 443. Split the query into `z` with an empty value and `q` with value `a=b`.

[Native caller](../../bootstrap/verify/cases/uri.trame) · [independent controls](../../bootstrap/recovery/trame/library_uri_controls.trame) (`library-uri stdlib`).

### Resolving against a base

The optional [resolver](resolve.trame) imports `uri_reference`. Place it **after** the three parsers, or [project](../SELECTION.md) just the raw path helper without parsers. This is a byte transformation. It performs no I/O and does not decide which scheme, authority or location an application may use.

`uri_remove_dots(p,n) → length:u64` compacts one initialized read/write **path**, in place, by the [RFC 3986 dot-segment rules](https://www.rfc-editor.org/rfc/rfc3986.html#section-5.2.4). The prefix of that length is the answer. The remaining bytes up to n are unspecified. Empty input needs no access. Literal single- and double-dot segments have special meaning; `%2e`, `...` and empty segments are not decoded or collapsed. This raw helper does not split a query or a fragment. Pass only the path slice of a parsed URI. Processing a full reference here could change other components.

`uri_resolve(p,n,r,m,q,c,w,d) → (s:u16,length:u64,work:u64)` uses [strict reference transformation](https://www.rfc-editor.org/rfc/rfc3986.html#section-5.2). Inputs p,n (absolute base **without** a fragment) and r,m (reference) are read-only and may overlap. Supply two disjoint buffers, separate from inputs: q,c is write-only output, w,d uninitialized read/write workspace. Lengths and capacities are u64 bytes.

1. Compute work = n+m+1 without wrap. Reject overflow with (3,0,0), then d < work with (2,0,work), before access.
2. Reject invalid base before reading r; reject malformed reference. Return (4,0,work). The same status applies if the normalized path would begin with `//` **without an authority**: [such a spelling](https://www.rfc-editor.org/rfc/rfc3986.html#section-3) would introduce one. A present but empty authority is different.
3. For c below the exact length return (2,length,work). The length of a successful absolute reference is always positive. Thus c=0 can query the required output size. Never write q on refusal.
4. On success (0,length,work), write exactly the result bytes to q, no terminator or tail writes. Only the first work scratch bytes may be used. Treat their contents as unspecified after validation.

For base `http://a/b/c/d;p?q`:

| Reference | Result |
|---|---|
| empty | `http://a/b/c/d;p?q` |
| `?#` | `http://a/b/c/d;p?#` |
| `../g?y#s` | `http://a/b/g?y#s` |
| `http:g` | `http:g` (explicit scheme wins) |
| `//b` | `http://b` (authority replacement) |
| `g?x/../y` | `http://a/b/c/g?x/../y` |

An empty relative path without an authority inherits the base path **as supplied** and keeps its query only if no new query is present. Otherwise merge or replace the path, then remove dot segments. Only the reference contributes a fragment. The extra workspace byte allows a slash between an authority with empty path and a relative path. The path cursor only compacts leftward; a backward scan that pops a segment discards the scanned bytes. Total work is linear, with constant extra space beyond the supplied buffers.

[Native composition](../../bootstrap/verify/cases/resolve.trame) · [independent controls](../../bootstrap/recovery/trame/library_resolve_controls.trame) (`library-resolve stdlib`).
