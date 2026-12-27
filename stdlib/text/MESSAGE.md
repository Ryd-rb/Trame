# Bounded integer messages

Insert explicitly indexed **words**, not expressions, into a byte template. No variable lookup, automatic numbering, attribute access, nested substitutions, callbacks, locale, allocation or I/O. Use a provider for output only after checking the result. A byte template is not a trusted instruction stream.

Example: `{{{1:#06x}}} {0:+d}` with words [18446744073709551614, 15] produces `{0x000f} -2`. Sizing returns (0,11,19). Writing with a ten-byte destination returns (1,11,19) and changes nothing. [Run this example](../../bootstrap/verify/cases/message.trame).

## Grammar

```text
template = (run | "{{" | "}}" | field)*
field    = "{" index [":" format] "}"
index    = "0" | positive
format   = ["<" | ">" | "^"] ["+" | " "] ["#"] ["0"] [positive] kind
positive = [1-9] [0-9]*
kind     = "d" | "u" | "b" | "B" | "o" | "x" | "X"
```

A run is a maximal nonempty sequence without either brace. Pass through arbitrary bytes including NUL. Each doubled brace contributes one literal brace. No whitespace between grammar elements. Index and width must fit u64. Indices start at zero, may repeat and need not be ordered. Without a colon the whole format defaults to unsigned decimal with no flags or minimum width. With a colon, kind is mandatory.

Use the [field rules](PRESENT.md) for signs, prefixes, widths, bases and signed interpretation. Flags encode `<` as 16, `>` as 0 and `^` as 24. Plus adds 1, space 2, `#` 4 and `0` 8. The zero flag **requires** a positive width and forbids any explicit alignment. The prefix flag is invalid on either decimal kind. For example, reject `{}`, `{01}`, `{0:}`, `{0:#d}`, `{0:>04x}` and `{0:007u}`. No dynamic width. Use [word_field](PRESENT.md) when the width is supplied separately.

## Select a token without supplying values

`message_piece(p,n,i) → (s,next,bytes,index,kind,flags,width)`. p points to n stable template bytes, i is a byte offset. Status is u16, kind and flags u8, all other numbers u64. Consume just one token.

* Status 0: advance to next. If bytes > 0, copy [i,i+bytes). A doubled brace has bytes = 1 but next = i+2. Index, kind, flags and width are zero. Otherwise use the field information; no value is read.
* Status 2 for i = n, 3 for i > n (both without access), 4 for malformed syntax including numeric overflow. All leave next = i and other payloads zero.
* A run may look ahead at a brace and a brace may need the following byte. A complete field or escape needs no byte beyond its end. Never inspect beyond n. The cursor does not validate the rest of the template.

## Size, then write

`message_size(p,n,values,count) → (s,needed,at)` and `message_write(p,n,values,count,dst,cap)` with the same results. The pointers p and values can share stable read-only input. The values pointer names count aligned, initialized u64 words. Read only the referenced words. Provide a disjoint writable destination; no destination reads. An access fault remains a fault.

1. Reject count ≥ 2⁶¹ with (3,0,0) before any access. For accepted counts, even the last possible word offset fits.
2. Starting at zero, resolve the first error in token order. Syntax error **4** precedes argument bounds **5**, then total-size overflow **6**. Return **(error,0,token start)**. An invalid or missing field cannot fetch its word. The offending token can also be a literal that exceeds the remaining size.
3. For a complete valid message return (0,total,n). If cap < total the writer returns (1,total,n), even when the last token would fit by itself. A nonzero status writes nothing.
4. On success write exactly [0,total), no terminator. Preparation never calls an output provider. The writer validates the whole template before touching output, then rereads the same stable bytes and words. Do not mutate them between passes.

The bounds check is `token size ≤ MAX − total`. Every accepted token advances by at least one source byte. In the second pass the validated cumulative sizes bound every literal copy and field write by cap. Sizing and refusal take time linear in template length with a fixed maximum amount of integer work per field, even when a width is enormous. Successful writing adds time linear in result length. Constant local space, no token list.

## Porting decisions

* [Rust formatting](https://doc.rust-lang.org/stable/std/fmt/) has indexed arguments and sign-aware zero fill. Here a repeated word can be unsigned hex and signed decimal in the same template, with the type interpretation chosen **by the field**.
* [C++ specifications](https://eel.is/c++draft/format.string.std) distinguish sign, prefix and padding. Compare [formatted_size and format_to_n](https://eel.is/c++draft/format.functions): a short Trame output is never a truncated prefix.
* [Python format strings](https://docs.python.org/3.15/library/string.html#formatstrings) allow names and field traversal. This byte grammar has no object access, conversion hooks or nested formatting. [Go fmt](https://pkg.go.dev/fmt) also offers argument reordering; its explicit positions start at one, not zero.

For a complete caller supply [bytes](../memory/bytes.trame), [integers](integer.trame), [presentation](present.trame) and [messages](message.trame). [Selecting](../SELECTION.md) just the cursor or sizer omits all stores and copy operations. A template with untrusted indices can still select **any** word among the count supplied: expose only values intended for this message.

[Independent controls](../../bootstrap/recovery/trame/library_message_controls.trame) (`library-message stdlib`).

To inspect the cost of sizing and writing messages, run `library_cases library-message-work stdlib` from the repository root with the checked development tool. It first runs the independent controls, then reports individual checked calls. Source ticks count logical work in the checker. They are not native timings or a comparison with another language.
