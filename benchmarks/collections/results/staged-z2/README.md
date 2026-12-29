# Checked arithmetic and short transfers on Windows x64

The combined compiler was faster than the preceding Trame compiler on
**99 of 99** rows, also when split by run order. Median of the within-row
median speedups: **1.372x** (range 1.135x to 1.546x). **Rust still led all
99**: median paired Trame/Rust ratio 127.0x; 121.9x with the Rust internal
clock. No parity, energy, memory or release claim.

[Rows](rows.tsv) · [Paired blocks](blocks.tsv) · [Target contract](../../../../progress/provisional/self-host/compiler-01/work/TARGET.md#closed-program)

| Leg | Change | Median speedup vs preceding Trame leg | Rows faster |
| --- | --- | ---: | ---: |
| B | Baseline (unchanged compiler through a3b15b16) | | |
| A | Checked 8/16/32/64-bit add, subtract and multiply | 1.002x | 59 |
| T | A plus short staged transfers on edges, calls and returns | 1.373x | 99 |
| R | [Native Rust control](../self-host-z2/README.md#timing-and-checks) | | |

Arithmetic alone is inconclusive: geometric mean B/A was 1.007x with B
first and 0.997x with A first. It shortened 337 sites. Across the 14
executables, summed guest body bytes went from 519,300 to 509,606 to
534,488. The combined speedup costs code space. A separate suspended-PC
profile of A frequently landed immediately after REP MOVSQ, not a cycle
count. In T, 1,743 copies of up to eight cells use the short form; 23
longer transfers retain REP MOVSQ. This still stages arguments and charges
all source operations.

## Measurement

29 December 2026, Ryzen AI Z2 Extreme, Windows x64. Same 14 clients,
adapters, workload shapes, native Rust binary and [timer boundaries](../self-host-z2/README.md#timing-and-checks)
as the post-cutover suite. Not the older 512-row checked-Rust suite.
Each leg ran alone in a fresh process, with no answer reuse, build or
profiler. Check both the warmup and batch results against independent
operation counts and checksums. Time between the two 24-byte reads;
short intervals are sensitive to pipe wakeup. QPC is diagnostic only.

After preflight, shuffle 99 rows in each of 40 blocks. Randomize all
four legs per row in each even block, reverse in the following block.
All legs get identical bytes within a row and block. Vary full trial
counts at fixed capacity for collections; vary word mixes, key order,
frontier data, whitespace or page queries for the other rows. No samples
discarded. All 15,840 invocations passed. The input schedule uses seed
3074766911371455097; the external drivers are private, not compiler inputs.

To recalculate a speedup, divide the two batch times in each block
(e.g. base_ns / combined_ns), then take the median per ID. The two
order columns split that ratio by which ran first. The ns/op columns
are separate medians, not the numerator and denominator of the ratios.
The last two columns divide combined by Rust using the common boundary
and the internal Rust clock respectively.

| Compiler | SHA-256 |
| --- | --- |
| B | be6e142be3e22589b1c24003d12e5c810345c83aa10fb32f2b4b09fa494e409e |
| A | 3f47a796318e1d81408f8321e437572c9a3e86e1a86fe375ec3be642000c218e |
| T | 4f037aa2f5b43136a865dda095dd99d2f613a41f3472f90c2f9420ee1d264b59 |

The independent checker admitted all benchmark packages against original
inputs. All eleven members matched each replay. For T all eleven compiler
members also matched C0 through C3 and confirmed; the installed native
compiler matched the timed producer. Tests compared 169,137 legal byte
operations with widened arithmetic. Across widths through 128 bits, 1,675
valid boundary cases and 875 faults retained the same traces, including
fault word, code and completed ticks. Earlier controls caught stale
inventory and one-cell sizing expectations. The final run checked all
151 staged bindings and the 1/2/8/9-cell copy sizes.
