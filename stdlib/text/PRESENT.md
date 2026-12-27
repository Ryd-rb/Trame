# Integer fields with an exact size

[Present](present.trame) prints one integer. For a sequence of literal pieces and fields, use [messages](MESSAGE.md). For bare digits in an arbitrary base from 2 to 36, use [the smaller integer codecs](README.md#unsigned-integers). For separators or a Unicode fill character, choose [grouping](GROUPING.md) or [scalar padding](RUNES.md) separately.

The field contains **sign, prefix, digits** in that order. All counts and raw values are u64. Kind and flags are u8. Positions count bytes. No allocation, locale, precision truncation, terminator or output read. The caller supplies write access to exactly the result span. Access faults are not ordinary failures.

## Select the representation

| Kind byte (ASCII) | Meaning | Optional prefix |
|---|---|---|
| `d` | Interpret the bit pattern as a signed two's-complement i64; print in decimal | not allowed |
| `u` | Unsigned decimal | not allowed |
| `b`, `B` | Unsigned binary | `0b`, `0B` |
| `o` | Unsigned octal | `0o` |
| `x`, `X` | Unsigned hexadecimal, lower or upper case | `0x`, `0X` |

Add one choice from each row. Reject reserved values; flags are a **packed policy**, not five independent switches.

| Bits | Options |
|---|---|
| 0–1 | 0 minus only, 1 plus for nonnegative, 2 space for nonnegative. 3 invalid. Negative decimal always gets a minus. |
| 2 | 0 no prefix, 4 add the prefix, even for zero. |
| 3–4 | 0 spaces before, 8 zeros between sign/prefix and digits, 16 spaces after, 24 center with the odd extra space **after**. |
| 5–7 | Must be zero. |

Use the shortest digit sequence, including one digit for zero. The minimum width includes any sign and prefix. Width zero adds no padding. A wider representation is never clipped.

## Calls

* `word_style(kind,flags) → s:u16,radix`. Success 0 and base 2, 8, 10 or 16. Invalid policy or kind returns (4,0). No imports.
* `word_field_size(raw,kind,flags,width) → s:u16,needed`. Success 0 and the larger of width and the natural field length. Invalid style returns (4,0). Neither style inspection nor sizing has memory effects.
* `word_field(dst,cap,at,raw,kind,flags,width) → s:u16,next,needed`. In order: at > cap returns (3,at,0); bad style (4,at,0); needed > cap − at (1,at,needed). None touch memory. Success (0,at+needed,needed) writes only [at,next). Supply a separate writable byte span.

| Raw | Kind, flags, width | Output (␠ denotes one space) |
|---|---|---|
| 255 | X, 13, 8 | `+0X000FF` |
| 0 | o, 22, 6 | `␠0o0␠␠` |
| 18446744073709551615 | d, 25, 5 | `␠-1␠␠` |
| Same word | x, 0, 3 | `ffffffffffffffff` |

## Work and bounds

For decimal use [u64_width](integer.trame). Convert a negative bit pattern by modular subtraction from zero; even −2⁶³ then has a representable unsigned magnitude. For binary, octal and hex, find the highest nonzero bit by testing progressively smaller upper halves: 32, 16, 8, 4, 2 and 1 bits. Keep the high portion when nonzero, accumulating its displacement, else the low portion. The initial width of one also handles zero. Round up by the number of bits per digit. No table or per-bit division loop.

Emit digits backwards into their final locations, using a shift and mask for the power-of-two bases, a single quotient and its derived remainder for decimal. Natural length is at most 67 (sign, two prefix bytes and 64 binary digits). Check available space by subtraction before computing the final offset. No loop over padding on sizing or refusal, even at maximum width. At most 20 decimal digits or 64 binary digits, plus work linear in actual padding. Constant additional space.

[Select](../SELECTION.md) with the integer module as provider for sizing or writing. The plan excludes parsers and the older writers. [Native field caller](../../bootstrap/verify/cases/present.trame) · [independent controls](../../bootstrap/recovery/trame/library_present_controls.trame) (`library-present stdlib`).

To inspect the cost of sizing and writing fields, run `library_cases library-present-work stdlib` from the repository root with the checked development tool. It first runs the independent controls, then reports individual checked calls. Source ticks count logical work in the checker. They are not native timings or a comparison with another language.
