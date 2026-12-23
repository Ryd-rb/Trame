# Trame repository rules

Read and follow [AGENTS.md](AGENTS.md) in full. Its implementation contract applies throughout this checkout. This file adds standing owner requirements while preserving the original handoff bytes.

## Batch changes before testing

After the required baseline and diagnostic evidence, finish all implementation, fixes, optimizations and regression coverage that can proceed within the task before running tests or benchmarks. Do not start a build or test cycle after each edit, file or commit.

When further progress depends on results, run the applicable checks together. Keep timed measurements separate from builds. If a check fails, review the available diagnostics and batch all actionable fixes before rerunning affected checks. Run an earlier focused check only when its result is necessary to continue and record the dependency.

Keep all required verification, independent review and exact final artifact checks.

## Run verification in parallel with useful work

- Plan the affected checks from the diff before starting the batch. Include embedded source files, generated code, features, direct callers, independent checkers and final replay. Cargo metadata alone misses source inclusions. For native VM changes, check both standalone and embedded builds, especially `bootstrap/rivo/front`. Start likely integration failures in the first wave.
- Once the complete batch is ready, freeze the inputs and launch independent checks in the background together. Bound concurrency by available CPU and memory. Give concurrent jobs separate writable build caches, targets, temporary files and logs. A shared Cargo build directory can serialize distinct targets. Preserve required single-thread settings inside a job. Record specific dependencies or resource limits that require serialization.
- Keep working during verification. Review the exact diff, arrange independent review, examine results as they arrive, prepare evidence or advance independent work in isolation. Never edit inputs under a running check. Wait only when the remaining work depends on its result. Keep benchmarks free of competing builds and profilers.
- Keep a separate log per attempt. Record source identity, commands, settings, start and end times, elapsed time and exit status by stage. Keep failure diagnostics. Distinguish build, test, lint and replay time where measured. Investigate sustained delays with evidence.
- Collect independent failures together. After a fix or upstream change, compare exact inputs and rerun the affected checks and their dependents. Reuse a pass only when its input and tool bindings still match. Run final artifact checks against the actual integrated outputs. Join every required job and verify its exit status before reporting success, pushing or cleaning up.

See [verification scheduling](DEVELOPMENT.md#verification-scheduling) for shared targets and examples.
