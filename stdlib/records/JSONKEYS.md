# Reject duplicate JSON keys by decoded name

[json_validate](JSON.md#whole-document) checks syntax and **does not choose a duplicate policy**. Add [jsonkeys.trame](jsonkeys.trame) when every object must have unique member names. Supply, in order, [UTF-8](../text/utf8.trame), [strings](string.trame), [tokens](token.trame), [document](json.trame) and the key policy. The policy does not need a JSON writer, filesystem, heap or Unicode data tables.

Within each object, compare decoded Unicode scalars, including embedded U+0000. Raw `"x"` and `"\u0078"` are equal. A supplementary scalar and its escaped surrogate pair are equal. No normalization or case folding: precomposed and decomposed spellings can differ. The same key in different objects is fine. This is a deliberately strict choice under [RFC 8259 §4](https://www.rfc-editor.org/rfc/rfc8259.html#section-4) and [§8.3](https://www.rfc-editor.org/rfc/rfc8259.html#section-8.3). It neither replaces the independent wire checker nor authenticates any document.

## Contracts

`p` addresses `n` initialized read-only bytes; keep them stable throughout all passes. Scratch is separate, disjoint, readable and writable, with no initialization required and no contents promised on return. All counts and byte offsets are `u64`; `s` is `u16`. Memory faults remain faults.

* `json_key_space(p,n,stack,cap) → s,at,keys,words` uses `cap` **bytes** of parsing stack. On valid syntax return `0,n,K,D+2K`, where K counts every object member (including repeats) and D is peak open-container depth (including arrays). This does **not** check uniqueness.
* `json_unique(p,n,work,cap) → s,at,other,need` uses `cap` **words** of naturally aligned `u64` scratch. It runs the syntax and size checks itself using the first `cap` bytes for parsing. No earlier sizing pass is required. On success return `0,n,0,D+2K`. On duplicate return **5**, the earliest repeated key's opening quote byte offset, the earliest matching quote in the same object and the same required word count.

Both refuse `n > 2³²−1`; the word call also refuses `cap > 2⁶¹−1`. Return 3 and zero payloads before any access. Next apply the existing [syntax rules](JSON.md): 4 with the offending byte and two zeros for malformed input, or 2 with the opening offset, zero and depth needed for that opening if parsing stack runs out first. After successful syntax checking, a shortage of total workspace gives `2,n,0,D+2K` before duplicate detection. Unused words past the requirement are not touched.

For `{"x":0,"A":{"x":1,"\u0078":2},"\u0078":3}`:
* 41 bytes, peak depth 2, five members, **12 words** required.
* With one word, return `2,11,0,2` at the nested opening. With eleven return `2,41,0,12`.
* With twelve return `5,18,12,12`: the nested repeat comes before the outer repeat. A trailing `!` instead yields `4,41,0,0` with sufficient parsing stack.

## Why this bound

After validation, a colon identifies the preceding token as a key. The pass records the opening byte of its parent and the key itself as a pair of 32-bit offsets in one word. A bottom-up stable merge orders those words by parent, then decoded name, with one more word per key for the alternating output. Equal names keep source order, so scanning adjacent pairs and retaining the smallest second offset yields the requested witness. There is no recursive call stack, hashing or probability of collision.

The syntax and collection passes are linear. At one merge level each comparison reads no more than a constant multiple of the emitted key's byte length plus a constant: matching prefixes have equal scalar counts and at most 12 source bytes per scalar. Each item is emitted once per level. Total work is O(n log(K+2)), with no dependence on object lookup order. Scratch is exactly the advertised capacity bound, not a claim about process memory.

[Native caller](../../bootstrap/verify/cases/jsonkeys.trame) · [independent controls](../../bootstrap/recovery/trame/library_jsonkeys_controls.trame).
