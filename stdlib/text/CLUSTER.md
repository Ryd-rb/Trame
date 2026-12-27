# Stream extended grapheme boundaries

[cluster.trame](cluster.trame) implements the **default extended** cluster rules in [Unicode 17 UAX #29, revision 47 §3.1.1](https://www.unicode.org/reports/tr29/tr29-47.html#Grapheme_Cluster_Boundary_Rules) for **supplied property values**. It has no imports, allocation, Unicode database or locale. It does not decode text, classify code points or verify the provenance of a property stream. It does not compute display columns, glyph counts, word boundaries or normalization.

Decode the text separately. For each scalar, supply one byte using the same Unicode version for all three properties. Preserve its source byte offset separately for slicing UTF-8. Never pass raw UTF-8 bytes as properties.

| Bits | Property | Values |
|---|---|---|
| 0..3 | Grapheme_Cluster_Break | 0 Other, 1 CR, 2 LF, 3 Control, 4 L, 5 V, 6 T, 7 LV, 8 LVT, 9 Extend, 10 ZWJ, 11 SpacingMark, 12 Prepend, 13 Regional_Indicator |
| 4..5 | Indic_Conjunct_Break | 0 None, 1 Consonant, 2 Extend, 3 Linker |
| 6 | Extended_Pictographic | 1 if present, else 0 |
| 7 | Reserved | 0 |

## Calls

Start with state 0. Keep the **returned** state from one chunk to the next, including across empty chunks. A start belongs to its scalar, not to the previous chunk. The first scalar of a new stream starts a cluster. The final boundary of a nonempty stream is implicit; there is no sentinel. An empty stream has zero clusters.

| Call | Returns after status |
|---|---|
| `cluster_step(state,tag)` | next state, start:bool |
| `cluster_count(p,n,state)` | next state, number of starts in these n tags |
| `cluster_mark(p,n,state,dst,cap)` | same; writes exactly n bytes, each 1 for a start or 0 for a continuation |

States and status are u16, tags u8, lengths, capacities and counts u64. Supply n stable initialized readable bytes at p and separate disjoint write-only space at dst. **0** succeeds. **3** means invalid state shape or n > 4194304. **2** means cap < n. Both checks precede access, in that order. **4** means reserved tag bit set or low nibble ≥ 14. Refusals clear every payload without writing. Missing grants or initialization can fault. Store the old state until success.

Examples with decimal bytes:

* `1 2 4 5 6` gives `1 0 1 0 0`. The control pair ends before the three conjoining jamo.
* `13 13 13` gives `1 0 1` even with one scalar per call.
* `64 9 10` followed by `64` gives `1 0 0` followed by `0`. Resetting at the chunk boundary would be wrong.

## What state carries

All rules can be decided from the previous class and a constant-size description of suffixes of the prefix seen so far. The current scalar updates those facts **after** the boundary decision. State is not a permanent serialization format. A well-shaped state is no proof that a prefix actually produced it.

* Except for the initial zero, the low nibble is previous class + 1 (1..14). Bits 4..5 track an Indic consonant followed only by extends and linkers: 0 absent, 1 no linker yet, 2 at least one.
* Bit 6 remembers a pictograph followed by zero or more extending characters. Bit 7 means such a suffix was just followed by a joiner. Bit 8 is odd parity of the trailing regional indicators. Interpret parity only after a regional indicator.
* Higher bits and Indic value 3 are invalid. The rules also give deterministic results for synthetic tag combinations; they do not imply those combinations occur in Unicode.

Work is linear in tags. Marking preflights the input before writing. [Native caller](../../bootstrap/verify/cases/cluster.trame) · [independent controls](../../bootstrap/recovery/trame/library_cluster_controls.trame) (`library-cluster stdlib`).
