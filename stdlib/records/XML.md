# XML character data

For borrowed names, tokens and a separate bounded structural check, see [XML events](EVENTS.md).

Escape raw UTF-8, decode a single reference or decode text once. These are **not** document, DTD, HTML, CDATA, comment, name or namespace parsers. No external entities, recursion, replacement table loading, allocation, whitespace folding or newline conversion.

Supply [UTF-8](../text/utf8.trame), then [XML](xml.trame). A [selection](../SELECTION.md) of `xml_char` or `xml_reference` needs no provider. Import `NAME procedure NAME_contract`. All lengths, capacities and offsets below are u64 bytes. Input [0,n) is initialized and readable. Use separate, disjoint writable output. Invalid access or uninitialized reads are faults.

## Scalars and references

* `xml_char(x:u32) → bool` tests the [XML 1.0 character set](https://www.w3.org/TR/xml/#charsets): tab, LF, CR, U+0020–D7FF, U+E000–FFFD and U+10000–10FFFF.
* `xml_reference(p,n,i) → (s:u16,x:u32,next)` expects one reference at i, including the ampersand and semicolon. Accept exactly the five [predefined names](https://www.w3.org/TR/xml/#sec-predefined-ent) and [numeric references](https://www.w3.org/TR/xml/#sec-references) to XML characters. A numeric reference starts with `&#` and decimal digits, or `&#x` and hexadecimal digits in either case. Require at least one digit. Leading zeros are allowed. Each accepted prefix is at most 0x10FFFF, so even the next base-16 step fits u32. On success return 0, the scalar and the cursor after the semicolon. Do not read the suffix. Bad reference (including i=n): 4,0,i. Position i>n: 3,0,0 before access.

## Text operations

Both return `(s:u16,at,size)`. Validate and size before any store. On success return 0,n,size and write exactly that many bytes without a terminator. On short capacity return 2,n,needed. Malformed input gives 4, the first byte of the bad scalar, reference or forbidden raw sequence, and zero size. Refusals leave output unchanged.

* `xml_escape(p,n,dst,c,attribute:bool)` accepts raw UTF-8 XML characters. Require n ≤ 3,074,457,345,618,258,602 so the sixfold worst case fits; otherwise 3,0,0 before access. Always emit `&amp;`, `&lt;`, `&gt;` and `&#13;` for ampersand, angle brackets and CR. With attribute=true, also use `&quot;`, `&apos;`, `&#9;` and `&#10;` for both quote marks, tab and LF. Do not add surrounding quotes. Other bytes are preserved. Each replacement is packed with the first output byte least significant; emit low bytes first regardless of host endianness.
* `xml_unescape(p,n,dst,c)` accepts UTF-8 XML text with references. Reject raw `<`, raw `]]>` (at its first bracket) and any unrecognized ampersand sequence. Preserve literal CR, LF and quotes. Decode **one level**: `&amp;lt;` gives the four bytes `&lt;`, not a less-than sign. Do not rescan or apply markup rules to substituted characters. No reference becomes longer in UTF-8 than its original spelling.

Both take linear work and constant scratch. For accepted raw characters, escaping with either policy followed by this unescape recovers the original bytes. A separate document reader may have its own normalization rules.

[Native caller](../../bootstrap/verify/cases/markup.trame) · [independent controls](../../bootstrap/recovery/trame/library_markup_controls.trame) (`library-markup stdlib`).
