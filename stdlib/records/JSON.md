# JSON without a runtime

Parse borrowed bytes. There is no tree builder, name table, allocator, recursion, implicit input stream or numeric conversion. Keep exact numeric lexemes. The grammar follows [RFC 8259](https://www.rfc-editor.org/rfc/rfc8259.html) with **strict Unicode scalar values**, including within escapes. There is no leading BOM exception. A syntax check does **not** make a document suitable for a particular application or give it authority. Do not use this as a replacement for the project's independent wire, proof or package checks.

Supply the modules below in order; import `NAME procedure NAME_contract`. All lengths, capacities and offsets are u64 **bytes**. Readable input is initialized on [0,n). A separate writable destination or read/write stack must be disjoint from it. Missing grants or invalid reads are faults rather than refusals. Results start with a u16 status. Success is **0**, exhaustion **1**, insufficient storage **2**, bad metadata **3**, malformed input **4**. Cursor i > n gives 3 and zero payloads before access.

## [String operations](string.trame)

Supply [UTF-8](../text/utf8.trame) first. A [selected](../SELECTION.md) reader uses only `utf8_next` and `utf8_width` and their callees, not the writer. Unquoting also needs `utf8_put`. Output calls return exact required size on success or short capacity. They validate before writing, never append a terminator, never touch spare capacity and leave the destination unchanged on failure.

* `json_string(p,n,i) → (s,next,bytes)` expects the opening quote at i, stops after its matching closing quote and reports the decoded UTF-8 length. No trailing delimiter is required here.
* `json_unquote(p,n,i,dst,c)` has the same result and decodes that single string. A short buffer returns 2, the success cursor and the required length, even when c is zero.
* `json_quote(p,n,dst,c) → (s,at,bytes)` validates raw UTF-8 and produces a string **including both quotes**. Require n ≤ 3,074,457,345,618,258,602 so 6n+2 fits u64; otherwise 3,0,0. On success or short output at=n. Preserve non-ASCII bytes and slash. Escape backslash and double quote, use short forms for backspace, tab, LF, form feed and CR, otherwise lowercase four-digit hex for controls U+0000 through U+001F.

Readers accept the usual short forms including escaped slash, four-digit hex escapes in either case and supplementary characters encoded as high/low surrogate pairs. No unpaired surrogate, raw control or malformed UTF-8. On 4, return the offset of the invalid unit's **first byte** and zero length: the opening backslash for a bad escape or pair, i for a missing opening quote, n for a missing closing quote after complete units.

## [Token cursor](token.trame)

Supply the string reader. `json_token(p,n,i) → (s,kind:u8,start,end)` skips only space, tab, CR and LF. Repeat from end on success. Tokens borrow [start,end), including any quotes.

| Kind | Meaning |
|---|---|
| 1, 2 | Open and close array |
| 3, 4 | Open and close object |
| 5, 6 | Colon and comma |
| 7, 8 | String and number |
| 9, 10, 11 | true, false and null |

Punctuation consumes exactly one byte. Other tokens must end at punctuation, whitespace or n. Literals are lowercase. A number is an optional minus, zero or nonzero-leading decimal integer, optional dot and digits, then optional e/E with optional sign and digits. Each present group of digits must be nonempty. No rounding, digit limit, exponent evaluation, NaN or Infinity. Exhaustion gives (1,0,n,n); on 4, kind=0, start is the token start and end the offending position, possibly n. String errors use the unit convention above. Tokens alone do not validate nesting or ordering.

## [Whole document](json.trame)

Supply the token cursor. `json_validate(p,n,stack,cap) → (s,at,depth)` recognizes a single value with optional surrounding whitespace. It checks matching delimiters, string keys, colons, commas and completion. **Duplicate names are legal syntax** and remain distinct tokens. For unique names in every object, add the [decoded-name policy](JSONKEYS.md) before using them as keys.

* Success: at=n and depth is peak open containers. Scalars alone need no stack.
* Malformed: 4, lexical error position or unexpected token start (n for premature end), peak depth so far. Lex each token before interpreting it.
* Insufficient stack: 2, offset of the first otherwise legal opening that would exceed cap, and depth required for **that opening** (cap+1), not the document-wide maximum.

One byte per open container, initially uninitialized. Each push saves the continuation needed after the nested value. Only a matching close pops a previously written byte. A comma changes state from optional end to required next member. No bytes above the peak reached are accessed, but used scratch is unspecified even on error. With cap 1, `{"a":[1]}` returns (2,5,2); with cap 2 it returns (0,9,2). `[1,]` returns (4,3,1).

Scanning is linear. String emission makes a second pass after the sizing/validity check. Run `library_cases library-json stdlib` for the [independent checks](../../bootstrap/recovery/trame/library_control_main.trame); the [native caller](../../bootstrap/verify/cases/json.trame) checks nesting, a short stack, error offset, exact exponent bounds and a surrogate-pair round trip.
