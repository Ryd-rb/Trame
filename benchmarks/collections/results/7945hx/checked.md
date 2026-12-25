# Checked loops on the Ryzen 9 7945HX

## Trame versus Rust

**Trame took about five times as long as Rust** on the 238 closest comparisons in the two current loop runs. Rust led all 238 in each of the six processes below. Across the wider set of 512 comparisons, Trame won 6, 6, 6, 8, 9 and 8 rows respectively. The six current wins were against naive bit scans and simple interval scans.

Each cell gives the median Trame time divided by Rust time, calculated within each of 20 alternating pairs first, then by row and finally across rows. Every row has equal weight. A value of 1× means equal time. The ten named rows use only the [closest Rust controls](README.md#ten-new-collections).

| Collection | Rows | Current e2 | Current e3 | Ordinary f2 | Ordinary f3 | Trained f1 | Trained f4 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| All | 512 | 5.10× | 5.12× | 5.10× | 5.32× | 3.47× | 3.54× |
| Closest | 238 | 5.04× | 4.95× | 4.90× | 5.14× | 3.28× | 3.42× |
| robin_map | 60 | 6.26× | 6.28× | 6.33× | 7.12× | 5.32× | 5.03× |
| bplus | 12 | 5.49× | 5.27× | 5.33× | 6.28× | 4.95× | 5.70× |
| red_black | 8 | 6.21× | 6.17× | 6.13× | 7.20× | 6.30× | 7.32× |
| indexed_heap | 40 | 3.48× | 3.44× | 3.45× | 3.52× | 2.28× | 2.52× |
| patricia | 30 | 3.02× | 2.81× | 2.77× | 3.10× | 2.21× | 2.75× |
| rollback_dsu | 10 | 5.18× | 5.13× | 5.03× | 4.78× | 3.75× | 3.72× |
| adjacency | 14 | 5.27× | 5.43× | 5.43× | 5.57× | 3.15× | 3.38× |
| rank_select | 30 | 3.89× | 3.90× | 3.89× | 4.22× | 3.55× | 3.53× |
| interval_tree | 18 | 4.55× | 5.11× | 4.55× | 5.73× | 4.68× | 4.52× |
| monotone_queue | 16 | 5.48× | 5.54× | 5.58× | 5.76× | 2.27× | 2.28× |

The four f runs form a [separate profile-guided experiment](#separate-profile-guided-experiment). Training affected both languages. These ratios cannot isolate its effect on Trame. Run [`collections 7945hx`](../report.trame) from the repository root to reproduce the table from the [two archived batches](#records-and-replay). The Trame reader checks the ZIP hashes, matches workload identities and uses exact fractions until display.

## Changes within Trame

Across 257 workloads with identical schedules, the median change from the linked VOLA build to the two current loop builds was **31.8% less Trame time per operation**. Seven took longer. Versus the intermediate scan build, the same comparison on its own matched subset instead gave a **3.7% increase**. The Rust controls still led all 238 closest comparisons for the ten new libraries in each current run. The two naive bit scans and four simple interval scans at 512 entries favored Trame. See the [original comparison](README.md#ten-new-collections) for the controls.

These are development timing measurements from 2026-12-22 on one Windows x86-64 host with 32 logical processors. No core isolation, frequency lock or thermal control is assumed. The [method](../../README.md#what-ran) retains 20 alternating pairs per row after three warmups. Each process calibrated its own repetition count. Never extrapolate the tick count from a different number of repetitions. In 29 cases the tick rate varied with the schedule. Churn can change arena order between rounds.

## How to read the comparisons

Per row and process, divide the raw Trame times by the operation count, then take the median. For repeated processes take the median of those medians for that row. Divide the new value by the old value and summarize the resulting ratios by their median across rows. The Rust column uses the same calculation on the other half of the pairs. A value below one means lower time. Count a Trame win over Rust separately when the median of the 20 within-pair Trame/Rust ratios is below one. This distinction matters when either program or control changes.

Match structure, Rust control, size and workload. The stricter subset also requires identical rounds, operations, result digest and total Trame ticks across **all** listed processes. A matching subset can favor specific workloads. Keep the full set alongside it.

| Old → new, 512 rows each | Trame ratio | Rust ratio | Trame lower | Identical schedules | Trame lower there | Trame ratio there |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| linked199 → fields199 | 0.658 | 1.000 | 491 | 361 | 347 | 0.658 |
| linked199b → fields199b | 0.665 | 0.999 | 481 | 349 | 330 | 0.663 |
| linked → scanall | 0.656 | 0.999 | 469 | 339 | 312 | 0.658 |
| linked → current-e2,e3 | 0.678 | 1.001 | 491 | 257 | 250 | 0.682 |
| scanall → current-e2,e3 | 1.035 | 1.000 | 182 | 272 | 93 | 1.037 |
| early-e1,e4 → current-e2,e3 | 0.993 | 0.999 | 296 | 226 | 137 | 0.992 |

The early/current order was A B B A. It includes both sift recognition and the indexed frontier change. Heap medians moved from 20.43 to 17.62 ns per operation at 32 entries and 27.09 to 28.06 at 512. The 1.99.1 processes are labeled 199. All other comparisons here use 1.98.1. Different commits affect layout and other code. No one change can account for a whole-process delta by itself.

## Separate scan controls

These processes contain 16 vector and 16 weighted rows at four sizes. In the first mirrored runs, vector first-match improved all 16 rows (median ratio 0.463) while the weighted loop lost 15 (1.442). Rust's original value zip read distances eagerly. In eight processes ordered value, reference, index, range and back, the state-first Rust range loop lowered all 16 Rust medians relative to value zip (median ratio 0.470). That stronger control is retained.

| Weighted rows only, two processes per variant | Trame ratio | Rust ratio | Trame lower | Identical schedules | Trame lower there |
| --- | ---: | ---: | ---: | ---: | ---: |
| range-b2,b3 → direct-b1,b4 | 0.743 | 1.025 | 16 | 11 | 11 |
| scalar-c1,c4 → direct-c2,c3 | 0.799 | 1.036 | 13 | 5 | 3 |
| direct-d2,d3 → bound-d1,d4 | 1.271 | 1.002 | 4 | 7 | 4 |

The direct Trame loop compares state before distance and carries the absolute index. The scalar control disables that recognition. The truncated-slice variant helped some dense rows but lost 12 across the full set. Scalar and grouped code both remain subject to the same fuel, rights and tie rules. Use the scan example for these streams, including its own replay and `summary --scans FILE`.

## Separate profile-guided experiment

Both variants use [c64c398](https://github.com/Ryd-rb/Trame/commit/c64c398fef6d65b0df945340b5bbbff700c9b3e8), Rust 1.98.1 and LLVM 22.1.8 on x86_64-pc-windows-msvc. The mirrored order selected before timing was trained, ordinary, ordinary, trained. Across all 512 rows the trained Trame median ratio was 0.846 with 401 lower and 111 higher. On 150 identical schedules it was 0.870 with 111 lower and 39 higher. The Rust ratios were 1.042 and 1.061. Both languages ran in the same trained binary. The two heap sizes regressed by 10.1% and 24.0% on the full comparison. Rust led 503 and 504 rows in the trained processes. The ordinary processes also differed, including both heap comparisons. Keep profiling optional.

To reproduce, build the release binary with the locked manifest, offline Cargo, explicit target `x86_64-pc-windows-msvc`, thin LTO, one codegen unit, overflow checks and `cargo rustc ... --bin trame-collections-bench -- --emit=asm,link`. Use a fresh directory per experiment. Keep separate binary copies.

1. For the instrumented build set `RUSTFLAGS` to `-Cprofile-generate=ABSOLUTE_RAW_DIRECTORY -Cllvm-args=-vp-counters-per-site=64`. A first attempt with default capacity exhausted value profiling counters. Discard its profile. Require clean diagnostics.
2. Run `--train` once. The harness substitutes distinct odd sizes `(n/2 + n/4) | 1` using integer division, rejects overlap with every measured size, changes the resulting input seeds and exercises both sides in both orders. The 512-row controls digest was `ddd9fa63df5a1d258de78417774a653c7ac71c251cc1c95c134acb40094d96a3`.
3. Merge only those counters with the toolchain's `llvm-profdata merge`. This profile covered 1,789 functions and 90,752 blocks. Profile SHA-256 was `8a779ad57d1c3d1271d674b437bad185424a249a545a61f05cec9aae8320557c`.
4. Build once with flags cleared and once with `-Cprofile-use=ABSOLUTE_PROFILE_FILE`. Check training receipt, `--check` and `--probe` on both. Time the normal workloads separately. Never time the instrumented build. Both executables verified all four schedules, 2,048 rows per executable, including 888 distinct schedules.

## Records and replay

| Archive | Contents | SHA-256 |
| --- | --- | --- |
| [Checked loops](checked-loops.zip) | 33 raw streams, source controls, manifest and 37 schedule receipts | `1d89f93cd8251a00f246a9ed1fd2c6f0cf920237061d0b932988768245c831b1` |
| [Four earlier streams](vola.zip) | vola, vola199, linked, linked199 | `3403f23b2f83b821be278ef9e3a2e5092961709f711ac111a4415a974221f0d7` |
| [Paired profile](paired-profile.zip) | Four raw streams, training receipt, manifest and eight schedule receipts | `a04dd7ba5ed7c7c903e396c2912199ec877c684f4b899610343ade66c564b358` |

The first two archives together cover 7,424 rows from 13 full and 24 scan processes. Rechecking the actual recorded rounds covered 929 full schedules and 76 scan schedules. Each manifest gives process times in UTC, source tree, executable and sample hashes. For a source with a plus sign, apply the named experimental patch to the stated commit. The `168dd4f+scans` control adds only `benchmarks/collections/examples/scans.rs` from `764d924`. The control patches are historical inputs. They are outside the build. No compiled binaries are distributed.

Use `--replay FILE` on the retained original executable. For a cross-build check use the corresponding new executable with `--schedule-check ORIGINAL_EXE FILE`. It reads the original executable only to hash it. For different compilers also pass `--from-rustc VERSION` with the full version string independently verified for the original build. Exact replay rejects this override. A schedule receipt checks the complete envelope, operations, digests and ticks. Neither replay mode proves elapsed time. These records establish no peak-memory, energy, assembly or live-trial result.
