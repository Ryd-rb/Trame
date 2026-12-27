# Choosing what to include and what to run

[Select a source closure](SELECTION.md) first. Then compare the work done on **your inputs**. A smaller source, fewer source ticks and a smaller native program are three different objectives. A successful size check is not a time bound.

These are examples from the independent UM-S evaluator. Each number counts logical source ticks in **one complete call** with fuel 1,000,000. Setup, independent answers, consumption and reporting are outside the counts. No native timing, energy, worst-case bound or cross-language ranking follows. Run the commands from the checkout with the checked development `library_cases` tool. They run the corresponding controls first. Compare only the same sources and evaluator.

## Just one number?

Both first rows emit the same twenty digits: the maximum u64. Use [one field](text/PRESENT.md) when there is no template to interpret. With [messages](text/MESSAGE.md) the caller may supply a literal template or reorder and repeat fields. The two tick columns are **separate** calls. Each writer checks its own input, so do not add the first column unless the caller also asks for sizing.

| Input | Output bytes | Size ticks | Write ticks |
|---|---:|---:|---:|
| Unsigned decimal field | 20 | 163 | 507 |
| Single field in a template | 20 | 297 | 932 |
| Six fields with separators | 87 | 1762 | 5107 |
| Binary field | 64 | 95 | 1035 |
| Uppercase hex field | 16 | 95 | 363 |

Use `library_cases library-present-work stdlib` with raw all ones, flags and width zero, kinds u, b and X. In `library_cases library-message-work stdlib` take raw0 all ones, patterns 1 and 4: `{0}` and `{0},{1},{2},{0},{1},{2}`. The other values are the maximum u64 and 3. Sizing power-of-two fields does not need to generate the individual digits.

## Match several patterns together

[One mask scan](bytes/MULTIMATCH.md) can return every tie. The table has 256 mask words; building it is **not** included. One bit per class position, 64 bits total. Here every class accepts only A. Start at state zero with 130 bytes. Each call stops at the first matching **end**, not after all occurrences.

| Layout | Bytes consumed on all A | Ticks on all A | Ticks on all zero |
|---|---:|---:|---:|
| One length 1 | 1 | 56 | 3412 |
| Two length 2 | 2 | 82 | 3412 |
| One length 64 | 64 | 1694 | 3412 |
| Sixty-four length 1 | 1 | 56 | 3412 |

Run `library_cases library-multimatch-work stdlib`, scenarios 0 and 1, ends masks 1, 10, 2⁶³ and 2⁶⁴−1. All-zero input consumes the entire buffer without a hit. For two length-two patterns both end bits are set together on the second A. If you already have the masks, the scalar step needs no table load.

## Plan dependencies or explain one?

[Feature graphs](packages/FEATURES.md) use up to 64 rows. Plans compute the full closure, including denied dependencies. Explanations visit entire distance levels until all shortest parents of the target are known. A readiness test checks all selected nodes, not just the first runnable one.

| Graph | Plan ticks | Explain ticks | Distance to 63 | Ready ticks |
|---|---:|---:|---:|---:|
| Chain | 3745 | 4511 | 63 | 4382 |
| Star | 3745 | 915 | 1 | 4382 |
| No edges | 910 | 920 | absent | 4382 |
| Two shortest parents | 1045 | 1020 | 2 | 4382 |
| Cycle | 3745 | 4511 | 63 | 4382 |

Run `library_cases library-features-work stdlib` at n = 64, profiles 0–4. Plan and explain start at vertex 0. Only the root is allowed in the plan: all but the edgeless graph report a denial. Readiness uses **all** vertices selected and none complete. The cycle reports a stall; it is not permission to start any task.

## Edit a live slice

If order is irrelevant, [swap erasure](algorithms/SPLICE.md) touches at most two words. If order matters, replacing seven words with seven others leaves the suffix in place. Inserting a borrowed range may require moving that suffix **and** copying the surviving source.

| Operation at length 130 | Result length | Ticks |
|---|---:|---:|
| Size an insertion of seven at 65 | 137 | 16 |
| Insert seven from separate storage at 65 | 137 | 629 |
| Erase [65,72) in order | 123 | 511 |
| Replace [65,72) with seven separate words | 130 | 92 |
| Insert the original [123,130) at 65 | 137 | 672 |
| Replace [0,3) with the original [123,130) | 134 | 1168 |
| Remove item 65 by swapping in the last | 129 | 22 |

Run `library_cases library-splice-work stdlib`, cases 0–5 and 8. The size and growing cases allow 137 words. No table of positions or shadow copy is passed to the implementation.

See also [few queries versus a sorted batch](algorithms/COLUMNS.md) and [word search profiles](algorithms/OCCURRENCES.md).
