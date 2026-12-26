# URI references as borrowed byte ranges

[Generic RFC 3986 grammar](https://www.rfc-editor.org/rfc/rfc3986.html#appendix-A), **not** a browser URL parser. No scheme-specific policy, resolution, normalization, decoding, network access, DNS or allocation. In particular a generic authority can be empty, its host can be arbitrary registered-name text and its port can be empty or out of range. Apply the relevant application's rules separately.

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
