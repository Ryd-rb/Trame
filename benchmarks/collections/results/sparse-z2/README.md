# Windows x64 file-service memory · 26 December 2026

The [sparse adapter](../../../../progress/provisional/self-host/compiler-01/work/TARGET.md#sparse-workspace-file-adapter-only) reduced median peak working set by **95.2%** and peak private commit by **99.9%**. The new Trame executable had a lower median on both metrics in each of the 99 comparisons with the existing Rust control.

| Median of case medians, MiB | Original Trame | Sparse Trame | Rust rerun |
|---|---:|---:|---:|
| Peak working set | 71.52 | 3.43 | 5.38 |
| Peak private commit | 545.50 | 0.53 | 1.74 |

The one-page PE data section holds a pointer. The single-threaded adapter still reserves 538.4375 MiB of **virtual address space** to preserve its offsets and limits. It commits 4 KiB pages as needed, including buffers handed to Windows, and discards scratch initialization marks on each pure invocation. Unlike the old 544 MiB image section, the reservation is not a commitment of RAM or paging space.

Across the 99 cases, Trame's median private commit ranged from 0.51 to 1.52 MiB. For instance, a 512-element deque used 0.54 MiB and the 512-element AVL tree used 0.58 MiB. These are whole-process peaks, **not collection storage**. Rust uses the same shared comparison executable as [the original experiment](../self-host-z2/README.md), with a C++ driver and a 1 MiB preallocated buffer. Different startup costs, runtime libraries and storage policies matter here. This does not compare the memory use of the compilers, isolate a language effect or establish total committed program bytes under chapter 8.

## Elapsed time

Rust was faster in **99 of 99** cases. In a separate run from 08:47:05 to 08:50:47 UTC, each row had 40 alternating pairs (7,920 invocations, all outputs checked). Median of the within-row median Trame/Rust time ratios: **183.2×**. Timing uses the interval between the two 24-byte reads in the parent, excluding setup, warmup and process launch. Short control times are sensitive to pipe wakeup; substituting the internal Rust-side clock gives **155.8×**. Neither comparison estimates a speed change from the previous build.

| 512 elements | Trame ns/op | Rust ns/op |
|---|---:|---:|
| Deque | 145.83 | 0.97 |
| Min-heap | 779.28 | 4.75 |
| Hash map | 8,289.81 | 92.84 |
| AVL | 4,455.81 | 25.45 |

The same case shuffle and order rules below apply. No memory instrumentation in the timing run. The two time columns are separate medians, not the numerator and denominator of the paired ratios. `paired_qpc_ratio` uses the Rust-side clock. Private `mem26/speed1` CSV SHA-256: `3495635a4975f98ece29c3af95a51bebb5c349e6da5b0420e1304d46960cfab6`.

## Reproduction and limits

- Windows 11 build 26300, Ryzen AI Z2 Extreme. [Workloads](../self-host-z2/rows.tsv) by row ID, including original requests, rounds, operation counts and checksums. [Build identities](builds.tsv) use the same library, client and adapter sources as [before](../self-host-z2/builds.tsv). Only the executable and manifest changed in each eleven-member package. Guest code from RVA 0x5000 onward matched byte for byte.
- [Results](rows.tsv): working set (`ws`) and private commit in bytes. Use [Windows process counters](https://learn.microsoft.com/en-us/windows/win32/api/psapi/ns-psapi-process_memory_counters_ex) `PeakWorkingSetSize` and `PeakPagefileUsage` on a retained process handle after exit. Check against the warmup marker and reject missing or decreasing peaks. Six blocks in each run, fresh process per invocation, one warmup then the full batch. Python 3.14 random seed 1376, fresh permutation of IDs 0–98 per block, Trame first for even block + ID, Rust first otherwise. All 1,188 processes per memory run passed exit, result and peak checks. Memory runs were separate from speed measurements; the rerun overlapped unrelated verification work.
- [Compiler revision](https://github.com/Ryd-rb/Trame/commit/72fdb74bd99b5917ee5b4bb8e213153acf6d12b7), [campaign and failures](../../../../progress/provisional/self-host/compiler-01/checkpoint-0066.json). C3 and installed compiler SHA-256 `724eb596432e5bd31e8bb33112ac6dbe674e785adacdb9543855abcc4af69c51`. All 14 independently checked C3 builds matched their replays and installed exports. Rust control SHA-256 `68cceb25eb533aead3badbb43f0a0d8d30a9447212ad41972ea483b1768e7e09`.
- Private evidence: `cpu-fe09/mem-0508/full1` (original), `mem26/ready1`, `mem26/ram1` and `mem26/installed1`. Original and rerun memory CSV SHA-256: `747ea73ba505b21d78491b66abeb900c6c0cfeeee38dc898b2b24412cab4fa5f` and `454376f64ccfef100fc796338728e2b1257b927381ba4b5d2089ac6c778b06f7`. The external benchmark drivers are not dependencies of the Trame toolchain.
