# Initial native instruction profile

The uninstrumented [timing run](README.md) at commit ea7665e had particularly large gaps for sorted-array insert and remove. This profile covers the same executable source, both languages and sizes, using the fixed two-round correctness workloads. It ran separately from timings.

The installed LLVM 22.1.8 compiler instrumentation produced one complete profile. The merged file covers 924 functions, 18,111 blocks and an aggregate instrumented count of 94,333,480. The [frequency summary](llvm-counts.txt) identifies the most frequently executed blocks.

| Function | Maximum internal block count |
|---|---:|
| ordered map slot address | 2,167,572 |
| checked eight-byte read | 2,057,682 |
| checked eight-byte write | 1,730,012 |
| vector slot address | 1,120,340 |
| ordered map read wrapper | 1,112,724 |
| ordered map write wrapper | 1,054,848 |

These counters measure execution frequency. They provide no sample of inclusive CPU time. There is no dropped-event estimate for a counter-based run. The first experiment will inline the small straight-line address and access helpers, preserving all rights, initialization, alignment, time and failure checks. The measured result must come from the normal release build. Larger algorithm changes require separate evidence.

## Reproduction

Use a fresh destination in an isolated PowerShell process. The profile build uses the same release profile as the benchmark, with compiler instrumentation added. The explicit target keeps the host build scripts out of the counters.

```powershell
$llvm = Join-Path (rustc --print sysroot) 'lib/rustlib/x86_64-pc-windows-msvc/bin'
$folder = (New-Item -ItemType Directory -Path 'private/collection-measurements/reproduction/profile').FullName
$env:RUSTFLAGS = "-Cprofile-generate=$folder -Csymbol-mangling-version=v0"
$env:LLVM_PROFILE_FILE = "$folder/target-%m.profraw"
cargo build --manifest-path benchmarks/collections/Cargo.toml --release --locked --offline --target x86_64-pc-windows-msvc --target-dir .trame-build/collections-prof
& ./.trame-build/collections-prof/x86_64-pc-windows-msvc/release/trame-collections-bench.exe --check
$raw = Get-ChildItem -LiteralPath $folder -Filter '*.profraw'
& "$llvm/llvm-profdata.exe" merge -o "$folder/replay.profdata" $raw.FullName
& "$llvm/llvm-profdata.exe" show --topn=22 "$folder/replay.profdata"
```

All build, replay and merge commands passed. The original profiles, executable, matching symbols and full counters remain local in `private/collection-measurements/initial/profile`. The merged profile SHA-256 is `dd3c1314a6b441440c19bfd76e0e8a2c45fee2db3a53c44416155397cc90eb66`. The instrumented executable SHA-256 is `d0b70d98a4ba9e29a5038c573d84a94316d0956c85d4d62d4c6b08c83b747b3e`.
