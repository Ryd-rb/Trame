# Find a word, run or pattern

[occurrences.trame](occurrences.trame) searches a **bounded cut** of a u64 array. It has no imports, writes, heap or caller scratch. [Select](../SELECTION.md) one root: a single-word lookup does not bring in the pattern engine.

For data 4, 9, 4, 9, 4, 9, 4 and needle 4, 9, 4, the overlapping starts are **0, 2, 4**. Greedy non-overlap keeps **0, 4**. A run of two consecutive 4s is absent. A [gapped witness](SEQUENCES.md) for two 4s succeeds. For byte buffers use [byte matching](../bytes/PATTERN.md), not a pointer cast.

## Calls

All calls begin with `p,n,lo,hi`. The search window is [lo,hi) within n words. Indices returned are **absolute**, not relative to lo. Supply stable readable aligned u64 words only for this window and for any needle. Inputs may overlap. Status s is u16. Use ptr for p and b, bool for flags and found, u64 otherwise. Memory access faults are not ordinary failures.

| Name | Additional arguments | Successful result |
|---|---|---|
| `find_word_u64` | x, back | s, found, position. First x, or last if back. Stop at the first hit in the requested direction. |
| `count_word_u64` | x | s, number of x values. |
| `search_n_u64` | x, k | s, found, first start of k consecutive x values. Stop as soon as the run completes. |
| `match_words_u64` | b, m, overlap | s, first start, last start, count for the contiguous m-word needle at b. Count all occurrences if overlap, otherwise consume each match in full from left to right. |

* **3** and zero/false payloads, before any access: n or m exceeds 2⁶¹−1, lo > hi, or hi > n. The run length k is a count, not a span.
* **0** otherwise. A miss returns hi in every position slot, even backwards, and false or count zero. An empty cut needs no reads. Neither a run nor a needle longer than the cut causes any reads.
* Run length zero succeeds at lo, even when lo = hi. An empty needle occurs at **every boundary**: first lo, last hi, count hi−lo+1 under either policy. Neither case reads inputs.

## Work and storage

A word lookup or count makes at most one pass. The run search tracks the start of the current run. When a different value appears, the next position is the earliest remaining possible start. Stop if that would leave fewer than k words.

For nonempty patterns that fit, use [Crochemore and Perrin’s Two-Way method](https://doi.org/10.1145/116825.116845). The order used during preparation is unsigned; the scan needs only equality.

1. Find maximal suffixes under opposite orders. Keep the later start as the critical cut and the period of that suffix. Check whether this period also fits the prefix.
2. Compare the right part forwards. A mismatch after t matching words on this side advances the start by t + 1 and discards any remembered prefix. After a complete right side, compare the left part backwards, stopping at already known words.
3. When the period extends, advance by it after a complete right side. The overlap of length m minus the period is already known at the next start. Otherwise advance by the longer part, a conservative lower bound on the period, without remembering any overlap. After a successful greedy match always advance by m.

The critical cut justifies the skipped starts. The remembered prefix avoids rescanning long periodic overlaps. Work is linear in the window plus needle lengths, with constant extra words. A scratch-free word search does not imply the same cost as an indexed search over many different queries.

## Cost of overlap

Each cell is one greedy call **/** one overlapping call in logical source ticks. Work includes needle preparation. On the 1024-word alternating case with a seven-word needle, overlap reports **509** matches instead of **128**. On a near miss, the two modes did the same work.

| Words | Needle | Only the last window matches | Alternating | Absent |
|---:|---:|---:|---:|---:|
| 64 | 7 | 2308 / 2308 | 1779 / 2220 | 2187 / 2187 |
| 64 | 32 | 3658 / 3658 | 2763 / 3138 | 3087 / 3087 |
| 256 | 7 | 8068 / 8068 | 6123 / 8076 | 7947 / 7947 |
| 256 | 128 | 14602 / 14602 | 10827 / 12402 | 12303 / 12303 |
| 1024 | 7 | 31108 / 31108 | 23499 / 31500 | 30987 / 30987 |
| 1024 | 512 | 58378 / 58378 | 43083 / 49458 | 49167 / 49167 |

Run `library_cases library-occurrences-work stdlib`. The first case uses all sevens except the last word of each input, a nine. The absent case uses the same needle against only sevens. Alternating inputs start at zero and alternate with the largest u64. The cut starts at 1 between inaccessible outer words. Each call has 4194304 ticks of fuel. Setup, independent direct comparisons and result consumption are outside the counts. These examples do not prove the work bound or predict native time.

For the measured sources, a count selected just three functions (1648 source bytes). The pattern call selected eight (9226 source bytes); neither contained a store. These are source projections, not executable sizes.

[Native caller](../../bootstrap/verify/cases/occurrences.trame) · [independent controls](../../bootstrap/recovery/trame/library_occurrences_controls.trame) (`library-occurrences stdlib`).
