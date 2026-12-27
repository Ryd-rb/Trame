# Read XML events without building a tree

For a known UTF-8 input, choose [name recognition](xmlnames.trame), [one token](xmlevents.trame) or [a bounded structural check](xmldoc.trame). Each builds on the previous layer. A caller can validate the whole document, then walk only the pieces it needs. Keep input stable across both passes.

This is a **subset** of XML 1.0, not a conforming general XML processor. No BOM handling, XML declaration, processing instruction, DTD, external input, user-defined entities, namespaces, attribute defaults, line-ending conversion or normalization. The input must already be complete. A short token at the end is rejected; do not treat a temporarily empty network buffer as the end of a document.

## Recognize a name

* `xml_name_start(x:u32) → bool`, `xml_name_char(x:u32) → bool` test the [XML 1.0 Fifth Edition name productions](https://www.w3.org/TR/xml/#NT-NameStartChar). No imports or tables. The start set includes colon and underscore. Subsequent characters can also include digits, hyphen, period and additional scalar ranges. Values outside those sets, including surrogates, return false. A colon has no special binding here.
* `xml_name(p,n,i) → (s,next)` recognizes a maximal Name. It requires a legal first scalar, then consumes all legal subsequent scalars. Status 0 ends at n or at the first **decoded** nonmember. An invalid or incomplete UTF-8 sequence encountered in that search is an error, even after a valid prefix. The rest of the buffer need not be inspected. Errors leave next = i: 2 at n, 3 past n, 4 malformed. Neither 2 nor 3 reads.

Letter classification folds just the ASCII case bit. A range [L,H] of u32 values can be tested using a **wrapping** difference x − L ≤ H − L: below L the wrapped value exceeds H − L. No dependency on host character tables. [Name caller](../../bootstrap/verify/cases/xmlnames.trame) · [independent cases](../../bootstrap/recovery/trame/library_xmlnames_controls.trame).

## Pull a token

`xml_event(p,n,i,attributes:bool) → (s,next,kind:u8,a,b,c,d)`. Pass a pointer to n initialized bytes and a byte offset i. Here and below s is u16 and all other ordinary counts and indices are u64. No stores. Start outside a tag (attributes false). Pass true after kinds 1 and 3, false after all others. A success (s=0) always advances. Borrow [a,b) and, for attributes, [c,d). Unused positions are zero.

| Mode | Kind | Consume | Borrow |
|---|---|---|---|
| Outside | 1 | `<` then Name, **not** the rest of the tag | Name |
| Outside | 2 | `</`, Name, optional whitespace and `>` | Name |
| Inside | 3 | Required whitespace, Name, optional whitespace around `=`, quoted value | Name and value without quotes |
| Inside | 4 | Optional whitespace and `>` | — |
| Inside | 5 | Optional whitespace and `/>` | — |
| Outside | 6 | Nonempty text up to but not including the next `<`, or to the end | Raw text |
| Outside | 7 | Comment through the first double hyphen, which must be followed by `>` | Body only |
| Outside | 8 | CDATA through the first `]]>` | Body only |

Whitespace here is only space, tab, LF or CR. Attribute values use matching single or double quotes and cannot contain a literal `<`. In values and ordinary text, each ampersand starts a valid [predefined or numeric reference](XML.md#scalars-and-references). Preserve its spelling. Reject raw `]]>` in ordinary text but allow it in attributes. Do not interpret references in comments or CDATA. Check [XML characters](https://www.w3.org/TR/xml/#charsets) throughout. See the [tag grammar](https://www.w3.org/TR/xml/#sec-starttags), [comments](https://www.w3.org/TR/xml/#sec-comments) and [CDATA](https://www.w3.org/TR/xml/#sec-cdata-sect).

On refusal, next = i, kind and all span endpoints zero. Status 3 past n, 2 at n outside a tag, 4 at n inside a tag or on malformed input. No reads at or past n. Names and runs can inspect a following boundary. A completed field or quoted value need not inspect the next token. A successful opener alone proves neither that the tag ends nor that it matches anything.

Example: `<e a="&amp;">x<![CDATA[<]]><!--z--></e >` yields kinds **1, 3, 4, 6, 8, 7, 2**. The first call stops before the space. The second borrows [3,4) and [6,11). The last token ends at 40. [Event caller](../../bootstrap/verify/cases/xmlevents.trame) · [independent cases](../../bootstrap/recovery/trame/library_xmlevents_controls.trame).

## Check structure and bound comparisons

`xml_document(p,n,work,slots,limit,pairs) → (s,at,done,checks,peak)`. Require exactly one top-level element. Match closing names byte for byte. Reject duplicate attribute names on the same tag. Outside the root allow only comments and literal whitespace, not even a reference to a space or an empty CDATA section.

Use a separate 8-aligned scratch span. One slot is **16 bytes**: two u64 offsets of a name in the input. Supply slots < 2⁶⁰, otherwise (3,0,0,0,0) before any access. Slots form a dense stack. Each accepted opening name or attribute writes its `[start,end)` offsets in that order to the next free slot. Only these events write. A seal releases the attribute slots. An empty-element ending also releases its element. A close releases the corresponding opening name. Release does not clear a slot; the next use overwrites it. No prior initialization needed. Scratch may change even on a later failure. Read and write rights are required for used slots; memory faults are not normal refusals.

Return at the first failure. **at** is the start of the unaccepted token, or n at end. **done** counts accepted tokens, **checks** counts charged attribute pairs, **peak** is the largest live slot count for accepted tokens.

1. At n return 0 for one complete root, otherwise 5, including an unfinished opening tag. This precedes checking the event budget.
2. Before another token, stop with 6 when done reaches limit. Otherwise a malformed token gives 4. A mismatched close, a second root or illegal top-level content gives 5.
3. For an opening or attribute name, require a free slot (1). For attributes compare to preceding names on this tag, in source order. Each pair costs one, even for a length mismatch. Before each comparison, stop with 7 if checks reaches pairs. A duplicate costs its comparison and returns 5 without storing the offending name. Closing-tag comparisons do not spend this budget.
4. Commit the token, update peak and advance. No recovery or hidden tree construction.

For `<r a='b' c="&#x9;"><s/>t&amp;</r>` the successive live counts are **1, 2, 3, 1, 2, 1, 1, 0**. Eight tokens, one pair, three slots. With just two slots the second attribute stops at its leading whitespace, before spending a comparison. [Document caller](../../bootstrap/verify/cases/xmldoc.trame) · [independent cases](../../bootstrap/recovery/trame/library_xmldoc_controls.trame).

Scanning is linear in bytes plus the name bytes examined for duplicate checks. Closing names match at most once per opening. A tag with k distinct attributes takes k(k−1)/2 pair checks; choose the budget explicitly. The **pair count is not a byte or CPU budget**. Bound input length as well. Except for the specified slots, all three layers use constant working storage.

## Choose a layer

Supply [UTF-8](../text/utf8.trame), [XML scalars and references](xml.trame), [names](xmlnames.trame), [events](xmlevents.trame) and [document](xmldoc.trame) for the full check. [Project](../SELECTION.md) only the name cursor with UTF-8 or an event cursor without the document checker. No XML writer is needed to validate a document.

Like [Go RawToken](https://pkg.go.dev/encoding/xml#Decoder.RawToken), pulling an event alone does not match opening and closing elements. [Python XMLPullParser](https://docs.python.org/3.15/library/xml.etree.elementtree.html#xml.etree.ElementTree.XMLPullParser) accepts incremental feeds and returns element events. Here each result borrows byte spans, a start tag is split into multiple tokens and the structural check is separate. Neither Rust nor C++ has a portable standard XML parser to invoke implicitly.
