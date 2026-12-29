# Local tuple snapshots on Windows x64

The selected compiler (Q) beat the [previous Trame compiler](../staged-z2/README.md)
(B) on **99 of 99 rows**, also in each run order. Median paired speedup
**2.278x**, range 1.196–3.223x. Q was faster in 3,953 of 3,960 paired
blocks. **Native Rust still won all 99**, by a median factor of 50.1
(range 2.90–1,894). Using Rust's internal timer gives 47.3 instead of
50.1. No parity, energy, memory or release claim.

[Rows](rows.tsv) · [Paired blocks](blocks.tsv) · [Target contract](../../../../progress/provisional/self-host/compiler-01/work/TARGET.md#closed-program)

| Comparison | Median | First named leg ran first | Second ran first | Rows above 1 |
| --- | ---: | ---: | ---: | ---: |
| B / V | 1.710 | 1.719 | 1.702 | 99 |
| V / Q | 1.180 | 1.196 | 1.175 | 91 |
| B / Q | 2.278 | 2.280 | 2.269 | 99 |
| Q / Rust | 50.106 | 50.798 | 49.255 | 99 |

V snapshots up to six local arguments in volatile XMM registers before
any destination write. Q also uses a zero-extending MOVQ load for bool
and integers through 64 bits. All stores are full cells. Compared with
V, Q lost on the eight empty and sparse `choose` rows (lowest V/Q
0.958). Each still improved over B. The table compares all three builds
in one run, not measurements from different days.

## Why this change

Suspended-thread sampling of B mapped 8,263 of 21,208 PCs to short
all-local copies on edges and calls. In V, 2,545 of 14,105 mapped PCs
were immediately after a vector load from a slot written by two scalar
stores in the preceding three sites. These are clues, not cycle counts
or proof of a particular stall. Rust 1.99.1 on the same target used
MOVUPS for full cells and scalar loads for low words with zero high
halves. Q keeps the entire parallel assignment in registers, including
cycles and repeated operands, while retaining the original frame and
register guards, fuel accounting and trace calls.

Across the 14 clients, 947 sequences changed (618 edges and 329 calls).
1,216 identity pairs disappeared; 1,198 scalar and 365 full loads
remained on these paths. Summed guest body sizes were 534,488 bytes
(B), 447,175 (V) and 448,373 (Q). Returns, mixed tuples containing
literals and larger transfers still use the staging area.

## Timing and checks

29 December 2026, Ryzen AI Z2 Extreme, Windows x64. Same clients,
controls, workload shapes and [timer boundaries](../self-host-z2/README.md#timing-and-checks)
as the post-cutover suite, not the older 512-row checked-Rust suite.
After preflight, shuffle the rows in each of 40 blocks. Randomize all
four legs per row in each even block and reverse the order for the next
block. The private driver used seed 8656569753729237845. Vary trial
counts at fixed capacity for collections; otherwise change word mixes,
keys, frontier data, whitespace or page queries. Give all legs identical
bytes within each pairwise comparison. Use fresh processes, no answer
reuse, no concurrent builds or profiling. All 15,840 invocations matched
the expected warmup and batch counts, checksums and exits. No trimming.

The common clock spans the two 24-byte reads; short intervals are
sensitive to pipe wakeup. QPC is diagnostic only. Divide the two batch
times per block, take the median per ID, then the median across IDs.
The order columns split by which leg ran first. Separate median ns/op
columns are not used to compute ratios. In the files, base = B,
full = V, narrow = Q and rust = R.

| Compiler | Executable SHA-256 |
| --- | --- |
| B | 4f037aa2f5b43136a865dda095dd99d2f613a41f3472f90c2f9420ee1d264b59 |
| V | 9b948e1954dd59b0c96107131708bd8d1cde7d3c53a0be9da9543b8624cf3a18 |
| Q | bf342179a283ad3103e1f161704c8dc6b1895550b0664169108df45405b4ecc2 |

For V and Q the independent checker admitted the original inputs and
each replay matched all eleven package members. C0 through C3 and the
confirmed package matched the respective benchmark compiler package;
the installed native binaries matched. The checker rejected changed
rotation, guard, call-load and call-store bytes with updated manifests.
Traces matched B for all 873 permutations through six cells, 88 more
repeated-source cases, mixed pointers and signed values, a position
fault and a frame-limit fault. Arithmetic controls also retained the
same traces across 1,675 valid boundary cases and 875 faults.
