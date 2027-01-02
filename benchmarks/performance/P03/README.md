# P03: immediate-z2 workload inventory

This is an offline replay of the two published December 29, 2026 Windows x64 experiments on Ryzen AI Z2 Extreme. It is not a new timing run, an LLVM control, or a parity decision.

## Work and provenance

[Inventory](inventory.tsv) enumerates all 99 IDs in original order. For any block, multiply its actual rounds by `ops_per_round` to get its exact timed operation count; the TSV records the observed round bounds in each experiment. `n` is the row's size, not the batch size. The source [builds table](../../collections/results/self-host-z2/builds.tsv) identifies the 14 workload families, modules and earlier client/adapter pins. Its executable and package pins are from the earlier campaign, not from either immediate run.

| IDs | Client/work per round | Variation |
| --- | --- | --- |
| 0–8 | Wrapping FIFO deque, 2n | Trial counts vary at fixed capacity |
| 9–17 | Min-heap with peek, 3n | Same |
| 18–26 | Open-addressed hash map, 5n+1 | Same; replacement and deletion included |
| 27–35 | AVL map, 7n | Same; rank, select and lower bound included |
| 36–40 | Five scalar bit functions, n words apiece | Word mixes |
| 41–42 | Bitset count, n words | Word mixes; 131,072 words per batch at either size |
| 43–74 | First-match and weighted-frontier scans, 32 queries for n≤512, 4 otherwise | Keys and frontier data; four modes per client at each size |
| 75–94 | Horizontal whitespace, one query | Whitespace bytes; full/late scalar and packed Rust controls and immediate exits |
| 95–98 | B+ page bounds, 128 queries | Mixed upper/lower-bound queries |

B is the comparison compiler from `f9b9ed6491993955b0c8b616f6a3895c82550337`, executable SHA-256 `569f58f2ede77d2069eef385f0946d5811e103bd3290c03c6684b2fad18e3645`. I is the immediate compiler from `5ce872d0a4186ae2fea9d7f86c015fec41903091`, executable SHA-256 `481a40524eef1ab48128ca8ee32963601a8d345cf0ec627368d503b297f737b8`. R is the native Rust control inherited by reference from the [post-cutover campaign](../../collections/results/self-host-z2/README.md#audit-the-result) (rustc 1.99.1, LLVM 23.1.1, x86_64-pc-windows-msvc, opt-level 3, one codegen unit, panic abort, +popcnt). That campaign pins its **shared** Rust/C++/assembly control executable at `68cceb25eb533aead3badbb43f0a0d8d30a9447212ad41972ea483b1768e7e09`; the [immediate report](../../collections/results/immediate-z2/README.md#timing-and-checks) identifies the same controls but does not publish a separate immediate-run R binary or driver digest.

Driver protocol as reported: seeds `12245511097558923502` and `17521170851979472763`, 40 blocks each, shuffled rows every block, randomized B/I/R order in even blocks reversed in the following block per ID. Same request bytes within each trio; fresh processes, answer reuse off. Parent clock spans two 24-byte reads after setup and warmup. R's internal QPC is diagnostic only; there is no corresponding I clock. Public blocks retain the realized schedules, rounds, counts and times, not the requests, raw output checks or full driver. Exact request/driver replay and checksum verification are therefore outside this TSV replay.

The [512-row Z2 experiment](../../collections/results/z2/README.md) and [7945HX checked-loop results](../../collections/results/7945hx/checked.md) are historical checked-Rust bridge results with different drivers and boundaries. Neither is an immediate-z2 control. Earlier post-cutover self-host-z2 Rust/C++/assembly timings are standalone native, but are not these trials either.

## Recomputed results

Each entry is the median across 99 per-row medians. To replay a row, take the median of the 40 **within-block** ratios (or the 20 ratios selected by relative order); for ns/op use each side's own batch ns divided by that block's operation count. The even-sized median is the mean of the middle two. Check B/I wins by counting strictly positive B−I batch differences; do not divide separately rounded medians.

| Measure | First | Repeat |
| --- | ---: | ---: |
| B/I, all / B first / I first | 1.00816 / 1.00747 / 1.00951 | 1.00810 / 1.01356 / 1.00499 |
| B/I > 1 rows, all / B first / I first / both orders | 84 / 81 / 80 / 71 | 85 / 82 / 60 / 51 |
| B>I blocks of 3,960 | 2,566 | 2,454 |
| B/R | 47.98387 | 49.21106 |
| I/R, all / I first / R first | 48.93468 / 48.42483 / 49.67002 | 49.41269 / 50.50314 / 45.26043 |
| I/R range | 2.64236–1,779.95831 | 2.65656–1,528.39980 |
| I/R with R's QPC denominator | 45.37703 | 45.68571 |
| I faster than R, paired median rows (pipe or QPC) | 0/99 | 0/99 |
| I<R individual blocks (pipe / QPC) | 2 / 0 | 3 / 0 |

I beat B on 77 rows in both trials. IDs 11, 36, 49, 57, 65, 89 and 94 regressed in both. Bit count remains an especially large loss under either clock:

| ID | Client and size | I/R pipe, first / repeat | I/R QPC, first / repeat |
| --- | --- | ---: | ---: |
| 36 | Scalar popcount, 4,096 words | 1,212.41 / 1,379.08 | 1,074.96 / 1,079.52 |
| 41 | Bitset count, 64 words | 1,224.03 / 1,381.94 | 1,111.75 / 1,094.83 |
| 42 | Bitset count, 4,096 words | 1,779.96 / 1,528.40 | 1,346.94 / 1,334.17 |

## Audit inputs

| Evidence | SHA-256 |
| --- | --- |
| [First blocks](../../collections/results/immediate-z2/blocks.tsv) | `ff766ceb069e7fb5bdd5f0e33109183a161eb0fe32729c2787b21e7389251a79` |
| [First rows](../../collections/results/immediate-z2/rows.tsv) | `57c65ec3962866c2ba6e8eaee0bee5b85d6c8508b9970821cf3cc2133b63902b` |
| [Repeat blocks](../../collections/results/immediate-z2/repeat-blocks.tsv) | `b8eb809a8e2ee100239b290201a3ec413db40f406400df6c858eb1bb2eb331e0` |
| [Repeat rows](../../collections/results/immediate-z2/repeat-rows.tsv) | `18f2fd22862a0ad04cebdd667420b8347da95e3adcca0f0c596e401b8e4970f9` |
| [Prior row identities and work counts](../../collections/results/self-host-z2/rows.tsv) | `09fdafce0df2fbbeaa6b2431fb6e808cd87d66dd4ac82894c5980682c186f62c` |

For each input matrix require exactly one record per (block 0–39, ID 0–98), positive times, exact count per block and a B/I/R permutation reversed in the paired block. Check all 12 numeric output columns for all 198 row records against the raw data at the published precision and the IDs against the prior workload specification. Negative controls cover removed/duplicate records, wrong count, malformed/incorrect order, zero time and a mislabeled row.
