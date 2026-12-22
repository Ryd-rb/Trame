# Repeated word operations

The [overlapping-move run](README.md) removed much of the cost of the longest shifts. The next profile uses the same guest programs with the new common runner at `c55d99f`. The updated checked backend still charges a tick before each of the seven operations making up a typical indexed u64 helper, in addition to the tick at the calling site.

We replayed all 58 size and counterpart combinations under LLVM instrumentation using [the previous procedure](../stack-profile.md). We also collected the uninstrumented release assembly via `cargo rustc --manifest-path benchmarks/collections/Cargo.toml --release --locked --offline --target-dir .trame-build/collections-bench -- --emit=asm,link` and ran its functional checks. Both runs passed. The two builds have separate executable and symbol identities. Control-flow and inlining changes in the instrumented build can affect instruction counts.

| Function | Largest measured block count |
|---|---:|
| weighted CSR choose | 116,160 |
| AVL seek | 81,903 |
| treap seek | 67,444 |
| ordered map lower bound | 57,912 |
| vector lower bound | 57,912 |
| AVL refresh | 39,743 |

Every function above reads indexed words repeatedly. After direct lowering, the instrumented hash probe and ordered map put had no indirect jumps. The uninstrumented listing still contains many conditional and unconditional jumps, including error paths. A count of instructions beginning with j inside each Windows unwind procedure gives 122 for hash probe, 234 for ordered map put, 220 for sparse table construction and 50 for Fenwick prefix. This is static code size evidence, without cycle attribution. Hash probe also contains a division. The two sparse builds were slower in both runs after the dispatch change.

Test the following two optimizations together. An invocation may establish that every region grants full word reads with no tracked initialization. Writable storage must grant full writes. A successful zero-base checked word access can then account for the entire helper at once. In every other case, execute the original operations starting with their first tick. Separately, group pure, infallible operations with at most one final fallible operation. Keep traced execution scalar and compare failure order, intermediate writes, final ticks and per-iteration observations. Re-evaluate the exact outputs on all 58 rows and report both gains and regressions.

Files are retained locally under `private/collection-measurements/shifts/profile`.

| File | SHA-256 |
|---|---|
| counters.txt | `9535da0318175bb296a414f9990ea7968ea4ce1953e239d1ad177aaf0db0f944` |
| listing.s | `644f6745c7a05e5914ce860c349f4eb2e5814a84afb7f3a60b695f6399477222` |
| normal.exe | `879faca2f3f3c090ebbdf437dcc05d96b7a56246782db29a380d9f0c8a121719` |
| normal.pdb | `b2f6a3abff0f029ecbb85d04ab1c4c2255337cc10c7f048ef3931242fb21019b` |
| normal.s | `dffc3e6f95fc56eae64f1eab8c83b9c446dac7605fcc8323ff1d4c236daa484e` |
| remarks.txt | `4499e234ed96a629bb63617b5fbdbc3c3ef85e5deba73dd89c38ba5fdd708477` |
| replay.profdata | `98f51a2211d4fec8cd7dd08fd7493a863149f740fb1a7d5a15aba08e8966af05` |
| target-2203636843194377270_0.profraw | `8be65d7520131959863926279a85e71ec12d722f9abdec0389fb452ec3091525` |
| trame-collections-bench.exe | `e94b46f2ad619813c1baa768729ecdd06d6f8721e582320ec30b0dd3ffa8ff59` |
| trame_collections_bench.pdb | `aa664ac6e3be018789d2a637884f9d7c0517ed51eaea29ff7df772fba1389115` |
