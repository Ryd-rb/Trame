# Windows x64 after the Trame-only cutover

**Trame took longer on all 99 rows** by median paired elapsed time against each of Rust, C++ and handwritten x64 assembly. This exploratory run used the migrated `tramec-native.exe` for all four [native collection clients](../../../../progress/provisional/self-host/compiler-01/work/cases/library) and ten other library procedures. Short control timings were sensitive to the clock boundary. A second calculation using internal control timers reduced the overall ratios to 170×, 168× and 184× respectively, without changing the direction of any row.

| Workload group | Rows | Trame / Rust | Trame / C++ | Trame / asm |
| --- | ---: | ---: | ---: | ---: |
| collections | 36 | 193.3× | 187.5× | 228.9× |
| bits | 5 | 1,810.9× | 1,768.7× | 967.3× |
| bitset popcount | 2 | 7,154.3× | 7,148.3× | 3,478.9× |
| scans | 32 | 212.6× | 359.8× | 184.7× |
| prefix/page | 24 | 173.3× | 167.7× | 103.9× |
| All rows | 99 | 209.0× | 212.0× | 223.8× |

These are medians of the row ratios, not totals or a claim about a language. Each row uses the median of 40 within-block ratios for identical work. **Higher than 1 means Trame took longer.** The four collection clients at 512 elements illustrate the scale (median nanoseconds per logical operation, including the client's result checks):

| Client | Trame | Rust | C++ | asm |
| --- | ---: | ---: | ---: | ---: |
| FIFO deque | 150.95 | 1.01 | 0.76 | 0.28 |
| Min-heap | 765.96 | 4.22 | 8.85 | 4.77 |
| Hash map | 8,538.23 | 99.34 | 98.32 | 98.93 |
| AVL map | 4,779.53 | 27.20 | 21.94 | 34.27 |

## What this covers

- 36 rows: the original `trial_work` bodies for a wrapping FIFO deque, min-heap with peek, open-addressed map with replacement/deletion and an AVL map with rank, select and lower bound. All [nine campaign sizes](../../../../bootstrap/verify/library.trame), from 1 to 512. Preallocated storage; resets are timed. The controls implement corresponding algorithms for these valid inputs, not general replacements for the Trame libraries. Layouts differ: the AVL controls specialize to descending insertions and maximum-key deletions, without Trame's dense node relocation.
- 5 rows: 4,096 mixed words × 32 for population count, trailing zeros, bit width, bit reversal and byte swap. Two more rows count set bits in 64 and 4,096 words, using 131,072 words per batch instead of the former 2,097,152.
- 32 scan rows: first-match and weighted frontier selection at four sizes, four distributions each. 24 prefix/page rows: whitespace scans with scalar and packed controls (8 rows repeat the Trame workload for the alternate control) and mixed upper/lower bounds on B+ pages. The [historical examples](https://github.com/Ryd-rb/Trame/tree/38d482a31bf9d7e7791bc1f37767c46226208dfe/benchmarks/collections/examples) supply the workload definitions, not the binaries. The scan/page digest resets per round; round results are added modulo 2⁶⁴.

**Not a rerun of the [512 historical comparisons](../z2/README.md).** Those used another driver, workloads and a checked-Rust lowering. The old Rust callbacks into that backend do not run against standalone Trame executables. The remaining structures need new drivers and matched controls. This does not measure compiler construction, the old planner or tracer, model-only CPU regions, tokens or GPU work.

## Timing and checks

2026-12-25 21:22:57 to 21:30:13 UTC on one Ryzen AI Z2 Extreme (8 cores, 16 logical processors), Windows 11 Home build 26300. Builds and profilers were excluded; normal affinity, power policy and background load were not controlled. No trimming or replacements.

Each side ran alone in a fresh process with the same request. After setup and one complete warmup round it wrote a 24-byte record to stdout, ran the batch and wrote the result record. The three controls appended 16 bytes of internal timer data. The parent timed **between the two 24-byte reads** with a monotonic performance counter. This excludes launch and input setup but includes pipe and scheduling effects. In particular, if the reader wakes late for the first record, it can miss part of the batch and overstate the ratio.

The shortest control-side timer reading was 6.0 µs, versus 2,020.2 µs for the shortest Trame marker interval. No overhead was subtracted. The extra in-process QueryPerformanceCounter (QPC) measurements are a sensitivity check only; Trame's file service has no corresponding clock. They are **not** the denominator of the table ratios. Interpret the direction and scale, not the last digits.

One two-round correctness pass and a full-size pilot preceded the timed run. In each of 40 blocks the 99 rows were shuffled; within a row each pair of languages ran in each relative order 20 times across the run. All 15,840 measured invocations matched the expected warmup and batch operation counts, checksums and exits. This checks these inputs, not equal semantics on errors or identical safety costs. Trame retains the checked native path; the controls do not implement its full fuel, arithmetic and memory contracts. The assembly is a development control, not an independently tuned [chapter 8](../../../../design/spec/08-performance.md) baseline. No calibrated energy or peak committed memory measurements, statistical certification or release claim.

## Audit the result

- [Rows](rows.tsv): matched work, checksum, request SHA-256, median ns/op, interquartile range (inclusive, ns/op) and paired ratios. `T_R`, `T_C`, `T_A` use the common timing boundary. The last three ratios use control-internal clocks only as a diagnostic. Count and bit-operation rows use one input word as one operation; scans and bounds use one query.
- [Blocks](blocks.tsv): raw batch nanoseconds and order (`T` Trame, `R` Rust, `C` C++, `A` assembly). Join by zero-based row ID. For example, divide `trame_ns` by `rust_pipe_ns` in each block, take the midpoint of the two center ratios for that row, then the median across rows. The QPC columns are ticks converted at 10 MHz.
- [Builds](builds.tsv): exact module, client, timing adapter, package and executable identities. Library sources at `fe09ad67076d1a6c369040dcfc4fbc1c909ae2be`, kit from [checkpoint 65](../../../../progress/provisional/self-host/compiler-01/checkpoint-0065.json). Checked export to `windows-x64` verified the original inputs, independent binding, build, recompile and replay. All eleven files per package matched the delivered product and replay. Each timing adapter calls the workload directly in `file_step`; the normal request runner, workspace reset and pure-entry diagnostics are not part of this resident interval.
- Compiler SHA-256 `13887dc6b68250e4b3d13fd28b525ce4f83dd4c682d0c8e30bf285297f7b7c7f`. External controls share one executable, SHA-256 `68cceb25eb533aead3badbb43f0a0d8d30a9447212ad41972ea483b1768e7e09`: rustc 1.99.1 (LLVM 23.1.1, opt-level 3, one codegen unit, panic abort, +popcnt), MSVC 14.44.35207 C++20 /O2 and ml64. The controls can use instructions such as POPCNT that the baseline Trame lowering does not use.
- Full sources for the external experiment, frozen schedule, command logs, source and binary pins and receipts are local under `private/cpu-fe09` (`b1`, `pre1`, `pilot1`, `samples1`), not toolchain dependencies. On that host with the same inputs use Python 3.14 in that directory: `python -B build.py NEW`, then `python -B run.py CHECK check NEW`, `python -B run.py PILOT pilot NEW`, `python -B run.py RUN measure NEW` sequentially with fresh directory names. The TSVs allow recalculation without those private files.
