# Checked collection workloads on the Ryzen AI Z2 Extreme

## What was measured

Both sides run in the same Windows x64 process. The [temporary native backend](../../../../bootstrap/native/README.md#borrowed-record-and-column-graphs) lowers typed Trame to checked Rust. The Rust controls, workload generators and Trame library sources stay fixed. The measurements cover these development executables on one host. They establish elapsed time only. Neither compiler verification, energy consumption, peak memory nor a live trial follows from these results.

The host runs Windows 11 Home build 26300 on an AMD Ryzen AI Z2 Extreme with 8 cores and 16 logical processors. The toolchain is rustc 1.98.1, commit `48a229ceaefd4985c50990b14116b6d856af0985`, LLVM 22.1.8, target `x86_64-pc-windows-msvc`. The [release profile](../../Cargo.toml) enables optimization level 3, thin LTO, one codegen unit, overflow checks and debug information at level 1.

The [238 closest comparisons](../7945hx/README.md#ten-new-collections) use the previously defined algorithm or storage controls for ten collections. The full 512 include additional controls and 20 earlier structures and interfaces. Each row has three excluded warmups and 20 alternating pairs. Compute Trame time divided by Rust time within each pair, then take the median within the row, the median across repeats for that row, and finally the median across rows. Every row has equal weight. Below 1 means Trame took less time. For changes in absolute time, divide each side's batch time by the operation count before taking medians across pairs and repeats. Compare the resulting times for each row and summarize the row ratios.

## First repeated comparison

The [first paired archive](records.zip) compares `f190da5` and `c3bdb48` with the ordinary release profile. The host experiment then compares untrained and trained builds of `c3bdb48`. Profiles apply to the entire executable. Neither side gets a private compiler flag. SHA-256 of the archive is `58897ee72e9da56f9b7c5add26834a7d79c9965e67c2ea432941713babdd191c`.

| Rows | Starting release | First optimized release | Host CPU | Host CPU with training |
| --- | ---: | ---: | ---: | ---: |
| All 512 | 5.158× | 2.635× | 2.734× | 1.833× |
| Closest 238 | 4.993× | 2.314× | 2.411× | 1.748× |
| Wins by median paired ratio, all 512 | 7 | 11 | 13 | 55 |
| Wins in every repeat, all 512 | 7 | 8 | 12 | 53 |
| Closest wins in every repeat | 0 | 0 | 0 | 16 |

For the closest 238, the median of optimized divided by starting Trame time per operation was 0.542. Rust's corresponding ratio was 0.981. Trame improved on 228 rows. The most consistent absolute reductions were in interval trees (0.317), B+ trees (0.367) and red-black trees (0.371). Across all 512 rows, Trame improved on 465. On the 261 rows with identical schedules across all eight standard runs, the Trame time ratio was 0.591 and the Rust ratio was 0.998.

The 16 consistent wins with training were nine indexed heap and seven interval tree workloads. The Rust controls also changed with training. The median time ratio on the closest rows was 0.775 for Trame and 1.075 for Rust. For the 60 Robin Hood map controls the Rust ratio was 1.344. Treat these paired results as measurements of two builds, including layout effects.

The vector regression from development was absent in this release comparison. Trame time per operation rose on both deque, FIFO and bitset sizes. Their median ratios were 1.924, 1.559 and 1.730 respectively. The standard executable grew from 2,102,272 to 2,271,744 bytes. The two host executables were 2,297,344 and 2,477,568 bytes.

The three excluded warmups and every measured pair are part of the fixed harness protocol. The 12 recorded processes followed the preselected order A B B A B A A B for standard builds and A B B A for host builds. Each check of unrelated build activity looked for Cargo, rustc and Clippy every two seconds. Eleven processes overlapped other builds at one or more checks. The untrained and trained host comparisons have only two repeats per build. Neither experiment establishes how a quiet or different machine would behave.

## Reproduction

To recalculate the tables, run `python -B compare.py` from this directory. Use `python -B compare.py --csv` to export the observations for every row in every repeated run. Each archive contains the full timing records, build and run identities, control digests and receipts from the original executable and its peer. The [analysis script](compare.py) verifies the archive digest, executable and schedule bindings before summarizing. Replaying a workload still requires its original executable.

Use clean checkouts at the commits listed in `runs.tsv` and a separate output directory for each build. Preserve each executable before changing flags. The default comparison uses the release profile unchanged on both sides.

```powershell
$flags = @('--manifest-path','benchmarks/collections/Cargo.toml',
    '--bin','trame-collections-bench','--release','--offline','--locked')
cargo build @flags --target-dir .trame-build/collections-bench
$exe = '.trame-build/collections-bench/release/trame-collections-bench.exe'
& $exe --check
& $exe --probe
```

The separate host experiment uses `--target x86_64-pc-windows-msvc` and `--target-dir .trame-build/collections-prof`. Its binary is one level deeper under the target triple. Each setting applies to the combined executable, including the Rust controls.

1. For the instrumented build, set `RUSTFLAGS` to `-Ctarget-cpu=native -Cprofile-generate=ABSOLUTE_DIRECTORY -Cllvm-args=-vp-counters-per-site=64`. Use a fresh directory. Set `LLVM_PROFILE_FILE` inside it for one `--train` invocation only. The harness changes the sizes and seeds, rejects overlap with every timed size, and runs both sides in both orders. Merge only that invocation's counters with the toolchain's `llvm-profdata merge`.
2. Build the untrained host variant with `-Ctarget-cpu=native`. For the trained variant append `-Cprofile-use=ABSOLUTE_PROFILE_FILE`. Verify `--train`, `--check` and `--probe` on both. Never time the instrumented build.
3. Finish compilation before timing. Use `--sample NEW.trc` in the order recorded in `runs.tsv`. Each sample must replay with its own executable using `--replay NEW.trc`. With the other executable of that experiment, run `--schedule-check ORIGINAL_EXE NEW.trc`. This checks the recorded round counts, results and logical ticks even when independent calibration chose different batch sizes.

## Earlier development runs

The [exploratory records](exploration.zip) have SHA-256 `f5560fc67aac31c832d81bae64881b327a8156ca7245fc9671ea0c429289d8e4`. Other compilation overlapped these single runs. They guided changes and are excluded from the repeated comparisons. Each has a successful exact replay and the same 512-row controls digest. The first two also cross-checked each other's schedules.

| Runtime source | All 512 | Closest 238 | All wins | Closest wins |
| --- | ---: | ---: | ---: | ---: |
| `f190da5` starting point | 5.092× | 4.798× | 5 | 0 |
| `82ae0f0` record borrow | 4.193× | 3.976× | 9 | 0 |
| `2087713` disjoint buffers | 3.286× | 3.124× | 11 | 0 |
| `fd1ceba` bounded instruction costs | 2.630× | 2.480× | 26 | 7 |

The initial LLVM instruction profile used the untimed correctness workload. It counted 1,807 functions and 91,452 blocks. The hottest generated blocks by count included `robin_map.place` (7,532,220), `gap_after` (7,431,600), `seek` (2,788,294), `patricia.descend` (1,492,030) and `indexed_heap.sift_down` (1,148,048). Counts measure execution frequency. The merged profile digest is `3b6caf11c66676b15dd178932b4945099c4f8522cff3dbaf4f863a70ec987236`.

CDB disassembly with matching private symbols showed repeated address and budget checks inside record walks. In the fourth build the inlined vector loop loaded region permissions at each operation and retained an out-of-line fallback that took the whole machine. Both vector sizes rose above ten times the Rust time. This motivated keeping short single-buffer accessors on the previous inline path. The profile used for diagnosis was excluded from training.
