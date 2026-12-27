# Select a JSON value by pointer

Use [pointer.trame](pointer.trame) with an existing document, not a path on disk. Two independent entry points: one writes a single pointer token, one resolves a path and returns a borrowed value span. No tree, heap, numeric conversion, URI decoding or file access.

## Encode one token

`pointer_token(p,n,dst,cap) → s,bytes`. Select only the [UTF-8 reader](../text/utf8.trame) and the encoder. Input is a **raw** UTF-8 token. Write a slash, then its bytes, replacing each `~` with `~0` and each `/` with `~1`. The empty token produces `/`. Concatenate successful outputs to build a multi-step pointer. Do not pass an already escaped pointer or a quoted JSON string.

Lengths and capacity here are bytes. Return 3 and zero before access for `n > 2⁶³−1`; 4 and zero on malformed UTF-8; 2 and exact required bytes if the output is too short. No stores on refusal. On success return 0 and the length written; no terminator or spare bytes written. The disjoint destination need only be writable.

## Resolve a path

`json_pointer(p,n,path,k,work,cap) → s,kind,start,end,detail`. Supply the [unique-key providers](JSONKEYS.md) and this module. Read the document at `p` (n bytes) and the pointer at `path` (k bytes). Inputs must be initialized and stable. Supply separate, aligned, readable and writable scratch of `cap` **words** as for [json_unique](JSONKEYS.md#contracts). No initial scratch contents required. All lengths, capacities and offsets are `u64`; `s:u16`, `kind:u8`. Memory faults remain faults.

Use the [RFC 6901](https://www.rfc-editor.org/rfc/rfc6901.html#section-3) string form, strict UTF-8. An empty path selects the root. A nonempty path begins with a slash. Each slash introduces one token, possibly empty. Decode `~0` and `~1` once: `~01` represents the name `~1`, not a slash. A percent sign is just a percent sign. Neither a JSON string literal nor a URI fragment is accepted as an alternative representation.

Object lookup uses decoded scalar equality, not case folding, normalization or numeric equivalence. Arrays take zero-based ASCII decimal indices with no leading zero except `0` alone. No append, negative or signed index. For `{"a/b":[{"~1":1},"x"],"":false}`, `/a~1b/0/~01` selects `1`, `/a~1b/1` selects `"x"` and `/` selects `false`. A token `01` can name an object member but cannot select an array element.

Success returns 0, the [opening token kind](JSON.md#token-cursor), the exact half-open byte span `[start,end)` in **the document**, and zero detail. No surrounding whitespace. Include the closer on a container and both quotes and original escapes on a string. Failure clears kind and both span offsets. Apply these checks in order:

1. 3, detail 0 for `n > 2³²−1` or `cap > 2⁶¹−1` before access.
2. 6, detail the bad pointer byte offset, including a bad initial slash, the beginning of a malformed UTF-8 unit or an invalid tilde escape. Check the **whole** path first.
3. Check syntax and uniqueness of the **whole** document, including unrelated branches. 2 gives the needed workspace (depth for an early parsing shortage); 4 the syntax error position; 5 the later duplicate quote position.
4. 1 with the **slash offset in the path** of the first unresolved token for a missing key, invalid or absent array index, or attempted traversal through a scalar.

The lookup pass advances through tokens, skips unselected subtrees by balanced delimiter counts and never restarts from the root. It takes O(n+k) work **in addition to** the whole-document key check. Keep the original document unchanged while using the selected span.

[Native caller](../../bootstrap/verify/cases/pointer.trame) · [independent controls](../../bootstrap/recovery/trame/library_pointer_controls.trame).
