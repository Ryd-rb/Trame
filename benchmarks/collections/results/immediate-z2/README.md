# Checked arithmetic with immediate operands on Windows x64

The [new compiler](../../../../progress/provisional/self-host/compiler-01/work/TARGET.md#scalar-operations)
(I) was faster on **84 of 99 rows** than the [comparison compiler](../compare-z2/README.md)
(B, f9b9ed64). Median paired speedup **1.008x**; 2,566
of 3,960 blocks favored I. Native Rust (R) was faster on **99 of 99**
by a median factor of 48.9. No parity, energy, memory or release claim.

[Rows](rows.tsv) · [Paired blocks](blocks.tsv)

| Ratio | Median | Numerator first | Denominator first | Range |
| --- | ---: | ---: | ---: | ---: |
| B / I | 1.008 | 1.007 | 1.010 | 0.974–1.151 |
| I / R | 48.935 | 48.425 | 49.670 | 2.64–1,780 |

I won 81 rows when B ran first and 80 when I ran first; 71 improved
in both orders. The largest gain was `bound` at n=15 (1.151x),
the only aggregate loss in the [previous run](../compare-z2/README.md).
The largest regression was dense `choose` at n=4,096 (0.974x).

Since the overall change was small, we repeated all 40 blocks with
a fresh seed (17521170851979472763). Median B/I was again 1.008x
(1.014 B first, 1.005 I first); 85 rows improved, 51 in both orders.
77 rows improved in both trials, but seven lost in both: heap at 7,
popcount, dense choose at 32, 512 and 4,096, and immediate whitespace
exits at 4,096 and 65,536. Rust still led every row (median I/R 49.4).
The median B/R factors were 48.0 and 49.2 respectively. The paired
gain over B did not reduce the median ratio to Rust in either trial.
These are different comparisons, not ratios of the same medians.

[Repeat rows](repeat-rows.tsv) · [Repeat blocks](repeat-blocks.tsv)

## Why this change

Suspended-thread sampling across the 14 clients mapped 1,674 of
9,804 guest instruction pointers to checked add, subtract or multiply.
841 were at u64 multiplies of a local by eight; 519 were at u64 ±1
or byte +1. These are sample counts, not cycles.

Rust 1.99.1 on x86_64-pc-windows-msvc used a high-bit test and shifts
for checked u64 multiplication by eight, but a 32-bit immediate move,
memory MUL and overflow branch for seven. I uses the latter form for
every u32-sized factor. MUL sets carry and overflow together, so JC
rejects exactly the nonzero high products and success leaves RDX zero.
For an increment or decrement Rust checked the boundary before INC or
DEC. I uses ADD/SUB imm8 and checks the resulting flags. This also
covers other small constants. Site guards, store, fuel, fault order
and trace paths are unchanged.

The 14 clients changed at 144 adds, 77 subtracts and 32 multiplies.
201 of these added or subtracted one, and 19 multiplied by eight.
84 other checked arithmetic sites kept the general lowering. Summed
guest bodies shrank from 431,926 to 425,046 bytes.

## Timing and checks

29 December 2026, Ryzen AI Z2 Extreme, Windows x64. Same clients,
controls, workload shapes and [timer boundaries](../self-host-z2/README.md#timing-and-checks)
as the post-cutover suite, not the historical 512-row checked-Rust suite.
After preflight, shuffle the rows in each of 40 blocks. Randomize all
three legs per row in each even block and reverse the order for the next
block. The first trial used seed 12245511097558923502. Vary trial
counts at fixed capacity for collections; otherwise change word mixes,
keys, frontier data, whitespace or page queries. Identical request bytes
within a block for each row, fresh processes, no answer reuse, no builds
or profiling. In each trial all 11,880 measured invocations matched the expected
warmup and batch counts, checksums and exits. No trimming.

The common clock spans the two 24-byte reads; short intervals are
sensitive to pipe wakeup. Rust's internal QPC gives a diagnostic I/R
median of 45.4. Divide batch times per block, take the median per ID,
then the median across IDs. Order columns split by which leg ran
first. Ratios are not computed from the separate median ns/op columns.

| Compiler | Executable SHA-256 |
| --- | --- |
| B | 569f58f2ede77d2069eef385f0946d5811e103bd3290c03c6684b2fad18e3645 |
| I | 481a40524eef1ab48128ca8ee32963601a8d345cf0ec627368d503b297f737b8 |

The independent checker admitted I and all 14 clients. Each replay
matched all eleven package members. C0 through C3 and the confirmed
package matched the benchmark compiler package; the installed native
executable matched. Ten changed instruction sequences with updated
manifests were refused at their first divergent byte. Traces matched B
for 1,220 successes and 314 faults with local left operands and literal
right operands, including immediate boundaries and fallback widths.
The general arithmetic controls (1,675 successes, 875 faults), 3,828
boundary comparisons, pointer equality, mixed tuples, position and
frame-limit faults also retained their traces.
