# Locating the cost of updates and branches

The [20-structure baseline](README.md) had 58 slower medians. At size 512 the sorted map needed 1,552 ns per operation in the sorted-vector comparison. This result prompted a native LLVM counter capture on the same host and harness, using commit `3df1a0e` and the [counter and assembly procedure](../stack-profile.md). The instrumented check completed successfully across all workloads. It counted 173,710,452 block visits over 955 functions. Maximum counts and the listing identify places to experiment. They do not measure cycles. The instrumented build can also change inlining, register allocation and code layout.

| Trame function | Largest block count | Indirect jumps in instrumented function | Stack allocation in bytes |
|---|---:|---:|---:|
| ordered map put | 267,684 | 4 | 632 |
| vector set insert | 267,684 | 2 | 408 |
| ordered map remove | 261,916 | | |
| vector set remove | 261,916 | | |
| AVL put | 23,115 | 1 | 232 |

The same listing showed 10 indirect jumps for hash map probe and 11 for weighted CSR Dijkstra. Counts include the inlined bodies. First test direct branches and loop-carried tuples for reducible graphs, then guarded overlapping copies for contiguous shifts. Keep the general block dispatcher for unsupported graphs. Keep scalar execution whenever an access, arithmetic, alias, trace or fuel condition prevents grouping. Record deviations in either direction and check exact steps per round for each compiler change.

The following files are retained locally under `private/collection-measurements/avl/profile` with SHA-256 identities.

| File | SHA-256 |
|---|---|
| trame-collections-bench.exe | `72e7ac0d57a156caf5bfaa59ccad54463460ad8cd3f2a8219fa40b8289afcc08` |
| trame_collections_bench.pdb | `65aa57b638068f2b8500815d4d755bf62d3020b764fbb0dd146c4f21cea9868c` |
| target-2202146761190951990_0.profraw | `0237911124e33e54c37757d52b5a293b22d3dc4eebd7a0f2cac092fe65a171e2` |
| replay.profdata | `de5430b460d592b44c2db64d6dc69356644207b73df0e154716f3d84687650b8` |
| counters.txt | `6be671588e23d07f202082df63a4a8e75b54ea156a5cfe66365140bc224e8375` |
| remarks.txt | `b3de3cfe03472197da79a00b1e9341183fcbe67c4287af2ea7a62efbb3d8611b` |
| listing.s | `a345a2d1f69bce1bc88e9f4b3e4b40e7349d4e2436eab2ff0817b7c366280cf1` |
