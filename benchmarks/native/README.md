# Native compiler development measurements

The [raw results](native-samples.zip) have SHA-256 `0c9d28b379774697451da1d1c859a30bd85bcd5ebd444b14a564c6a2c680d050`. The examples and planner test ran at `eb71000ba19695c0e0d1e83dd2fa80f35ae4721c` on an AMD Ryzen AI Z2 Extreme, 8 cores and 16 logical processors, Windows x86-64 MSVC, Rust 1.98.1, LLVM 22.1.8. The archive identifies the exact example executables. These small host experiments cannot certify generated binaries or establish application performance.

| Plan | Previous ns | New ns |
| --- | ---: | ---: |
| Diamond | 321 | 37 |
| Forward chain, 128 blocks | 49,262 | 401 |
| Reverse chain, 128 blocks | 86,517 | 15,027 |
| Nested, 128 blocks | 1,533,700 | 53,315 |

Each entry is the median of 11 batches. The test compares the previous closure planner and its replacement inside the same optimized test binary. Other tests compare both decisions exhaustively over four vertices, plus larger graphs. This measures the planning phase alone.

The scanner traced the same 191,916 events over a 2,062-byte input with 514 values. Full history had capacity for 262,144 sites. Streaming used a 256-site window. At 80 bytes per site these correspond to 20 MiB and 20 KiB of event payload capacity. Allocator overhead, consumer storage and process peak memory are outside those numbers. One elapsed sample per mode gives no stable timing estimate.

For population count the median of 13 alternating Trame/Rust time ratios was **1.079** at 64 words and **0.504** at 4,096 words. Both used the same deterministic words. Rust summed `count_ones`. Each batch checked the answer and the Trame budget. The 9,413-byte bitset module took 85.5 µs for a grammar scan and 148.3 µs for declaration indexing at the median. Five separate frontend runs also recorded lengths, scratch, logical ticks, result and input/output identities for nine public cases. Their timing columns are historical observations.

## Reproduce

Use the locked checkout and one process at a time. Recover the older revision in an isolated worktree for comparison. The examples require no elevated permissions.

```powershell
$flags = @('--manifest-path','bootstrap/native/Cargo.toml','--target-dir','.trame-build/native-bootstrap','--release','--offline','--locked')
cargo test @flags --test structure planner_timings -- --ignored --nocapture
cargo build @flags --examples
$bin = '.trame-build/native-bootstrap/release/examples'
& "$bin/kernels.exe"
& "$bin/trace_memory.exe" retained
& "$bin/trace_memory.exe" streamed
1..5 | ForEach-Object { & "$bin/frontend.exe" 65 }
```

See [matched collection timings](../collections/results/7945hx/checked.md) for a different processor, controls and full paired records. The [token study](../tokens/README.md) measures a separate cost.
