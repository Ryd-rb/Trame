# Modern Hangul composition

[hangul.trame](hangul.trame) implements the algorithmic part of [Unicode 17 §3.12](https://www.unicode.org/versions/Unicode17.0.0/core-spec/chapter-3/). It needs no imports, lookup tables, allocation or scratch. Each call does a bounded number of arithmetic operations. This is **not** a general normalization pass: the caller remains responsible for decomposition outside these mappings, ordering, blocking, composition exclusions and any compatibility policy.

All operands and payloads are u32 code points. Validate all scalars before matching roles. Status u16 is **0** for a mapping, **1** for no such mapping and **3** for a scalar above U+10FFFF or in U+D800..DFFF. Clear every payload on refusal.

| Call | Returns after status |
|---|---|
| `hangul_split(c)` | Leading, vowel and trailing jamo; zero denotes no trailing jamo |
| `hangul_make(l,v,t)` | Precomposed scalar for the supplied parts, with t = 0 for an open syllable |
| `hangul_join(a,b)` | Primary composition of a leading and vowel pair, or an open syllable and a trailing jamo |

Modern leading jamo are U+1100..1112, vowels U+1161..1175 and finals U+11A8..11C2. U+11A7 is **not** an empty final. Passing zero to the pairwise join is not a request to append nothing.

The 11,172 precomposed syllables start at U+AC00. Each leading jamo selects a block of 588. A vowel selects one of its 21 groups of 28. Slot zero contains the open syllable; the next 27 slots add one final each. Thus the closed syllable U+AC01 splits into U+1100, U+1161 and U+11A8. Joining the first two gives U+AC00 and a second join gives U+AC01.

[Native caller](../../bootstrap/verify/cases/hangul.trame) · [independent controls](../../bootstrap/recovery/trame/library_hangul_controls.trame) (`library-hangul stdlib`).
