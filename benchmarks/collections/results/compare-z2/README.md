# Scalar comparisons on Windows x64

The [new compiler](../../../../progress/provisional/self-host/compiler-01/work/TARGET.md#scalar-operations)
(C) was faster on **98 of 99 rows** than the [snapshot compiler](../snapshot-z2/README.md)
(B, a958d1df). Median paired speedup **1.041x**; 3,219
of 3,960 blocks favored C. Native Rust (R) was faster on **99 of 99**
by a median factor of 47.3. No parity, energy, memory or release claim.

[Rows](rows.tsv) · [Paired blocks](blocks.tsv)

| Ratio | Median | Numerator first | Denominator first | Range |
| --- | ---: | ---: | ---: | ---: |
| B / C | 1.041 | 1.075 | 1.030 | 0.954–1.144 |
| C / R | 47.341 | 49.957 | 42.617 | 2.65–1,895 |

C won 98 rows when B ran first and 84 when C ran first. All 84
of the latter also improved with B first. The other 14 aggregate
wins were order-sensitive. Only `bound` at n=15 regressed overall:
B/C 0.954 (0.963 B first, 0.898 C first), 11 wins in 40 blocks.
The largest gain was sparse `choose` at n=32,768 (1.144x).

## Why this change

Across 14 clients, suspended-thread sampling of B mapped 3,382 of
15,804 guest PCs to LT, EQ or LE; 1,981 compared a local with a
right-hand literal in 0..127. These are sample counts, not cycles.
Rust 1.99.1 on x86_64-pc-windows-msvc lowered the equivalent integer
predicates to width-specific CMP and SETcc, folding a memory operand
and a small immediate. C keeps the site guards, full 16-byte result,
fuel decrement and optional trace. Clearing EAX and EDX before the
comparison gives a canonical result with no post-SETcc extension.

502 sites changed: 267 memory/imm8, 177 local pairs, 41 literal left
operands and 17 larger right literals. Four kept the paired path.
Summed guest bodies shrank from 448,373 to 431,926 bytes. Pointers,
128-bit comparisons and literal pairs still use the full comparison.

## Timing and checks

29 December 2026, Ryzen AI Z2 Extreme, Windows x64. Same clients,
controls, workload shapes and [timer boundaries](../self-host-z2/README.md#timing-and-checks)
as the post-cutover suite, not the historical 512-row checked-Rust suite.
After preflight, shuffle the rows in each of 40 blocks. Randomize all
three legs per row in each even block and reverse the order for the next
block. The private driver used seed 5518821533385854309. Vary trial
counts at fixed capacity for collections; otherwise change word mixes,
keys, frontier data, whitespace or page queries. Identical request bytes
within a block for each row, fresh processes, no answer reuse, no builds
or profiling. All 11,880 measured invocations matched the expected
warmup and batch counts, checksums and exits. No trimming.

The common clock spans the two 24-byte reads; short intervals are
sensitive to pipe wakeup. Rust's internal QPC gives a diagnostic C/R
median of 46.4. Divide batch times per block, take the median per ID,
then the median across IDs. Order columns split by which leg ran
first. Ratios are not computed from the separate median ns/op columns.

| Compiler | Executable SHA-256 |
| --- | --- |
| B | bf342179a283ad3103e1f161704c8dc6b1895550b0664169108df45405b4ecc2 |
| C | 569f58f2ede77d2069eef385f0946d5811e103bd3290c03c6684b2fad18e3645 |

The independent checker admitted C and all 14 clients. Each replay
matched all eleven package members. C0 through C3 and the confirmed
package matched the benchmark compiler package; the installed native
executable matched. Eight changed instruction sequences with updated
manifests were refused at their first divergent byte. For each of i8
and u8, all 65,536 pairs matched widened LT, EQ and LE. Trace bytes
matched B for 3,828 boundary comparisons through 128 bits, pointer
equality, 1,675 valid arithmetic cases, 875 arithmetic faults, mixed
tuples, position and frame-limit faults.
