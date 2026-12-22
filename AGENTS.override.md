# Trame repository rules

Read and follow [AGENTS.md](AGENTS.md) in full. Its implementation contract applies throughout this checkout. This file adds a standing owner requirement while preserving the original handoff bytes.

## Batch changes before testing

After the required baseline and diagnostic evidence, finish all implementation, fixes, optimizations and regression coverage that can proceed within the task before running tests or benchmarks. Do not start a build or test cycle after each edit, file or commit.

When further progress depends on results, run the applicable checks together. Keep timed measurements separate from builds. If a check fails, review the available diagnostics and batch all actionable fixes before rerunning affected checks. Run an earlier focused check only when its result is necessary to continue and record the dependency.

Keep all required verification, independent review and exact final artifact checks.
