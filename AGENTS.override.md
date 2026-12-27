# Trame

[AGENTS.md](AGENTS.md) is the unchanged implementation contract. Read it on entry or recovery with START_HERE.md. Reuse it while current. Preserve its authority, ownership, independent verification, handoff and evidence requirements.

**Optimization default: start with Rust and LLVM.** Before designing a new lowering, read the matching open-source `rustc` and LLVM passes and inspect optimized machine code for equivalent work on the same target. Match Rust's code quality wherever Trame's guarantees allow, then look for ways to beat it. Explain necessary differences. Preserve exact faults, fuel and traces. Verify independently and benchmark fresh, changing inputs in both run orders with answer reuse off.

Plan verification from actual inputs including generated and embedded sources, features, callers, independent checkers and final replay. Check native VM changes standalone and embedded, especially bootstrap/rivo/front.

Freeze each substantial batch. Start independent checks together within CPU and memory limits, likely integration failures first. Isolate writable targets, caches, temp files and logs. Preserve single-thread requirements. Record dependencies or resource limits behind serialization or earlier checks. During verification review, collect evidence or work independently without touching frozen inputs. Isolate timings from builds and profilers.

Log each attempt’s input identity, command, settings, start/end, stage durations, exit status and failure diagnostics. Investigate sustained delays with evidence. Batch fixes. After changes rerun affected checks and dependents. Reuse only results bound to unchanged inputs and tools. Join every job and verify exact integrated artifacts before success, push or cleanup. See [scheduling](DEVELOPMENT.md#verification-scheduling).
