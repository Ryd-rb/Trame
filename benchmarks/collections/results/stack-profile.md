# Follow-up on the stack regression

The first inlining change improved many workloads while increasing the measured stack median at 512 elements from 3.50 to 11.98 ns per operation. The stack uses the ordinary vector push and pop. Its caller carries the current length and has exclusive access to one buffer.

A second fixed two-round workload, expanded to include the new indexes and graphs, collected LLVM counters and inlining decisions on Windows x64 with rustc 1.98.1. The source operations used by the stack and their lowering are unchanged from the [inlining run](inline/README.md).

| Observed function | Max block count | Instrumented LLVM cost | Inlining threshold at the stack caller |
|---|---:|---:|---:|
| vector push | 2,176 | 1,615 | 525 |
| vector pop | 2,176 | 1,860 | 525 |

LLVM declined both calls at the stack and vector sites. These are compiler heuristic costs and frequencies, not measured cycle costs. The profile suggests testing inlining at the next caller boundary. The experiment keeps a fixed upper bound on the number of blocks and instructions. It preserves all branch, site, budget, bounds, alignment, initialized-byte and ownership checks. Only the normal release executable will be timed.

## Evidence

Follow [the original counter procedure](initial/profile.md) with a new private destination. In the build command replace `cargo build` with `cargo rustc` and append `-- --emit=asm,link -Cllvm-args=-pass-remarks-missed=inline -Cllvm-args=-pass-remarks=inline`. Capture stderr. Inspect calls from `basic.rs` to `vector::v_push` and `vector::v_pop` and their block counters. Counter builds can change inlining, so treat this as a testable explanation of the regression. No precise CPU attribution follows.

Build, validation, merging and counter extraction exited successfully. The original symbols, executable, merged profile, optimization remarks, raw counters and listing are retained in `private/collection-measurements/expanded-instrumented/profile`. SHA-256 identities follow.

| File | SHA-256 |
|---|---|
| Instrumented executable | `ba09fbbc2c06978899ce08dcb2416797dc729a4d3c3fa1a24af15ffc273e8caa` |
| replay.profdata | `f7ac9bbb3ef6fd043a99ef25c982f46e17cf2fe883b10c60d32335b68146a8b3` |
| remarks.txt | `b33ff48b18abdb6d3972db9998990fb5220436b49be7e8cfb7cc7eb1cf2131cb` |
