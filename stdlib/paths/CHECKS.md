# Development checks

Owner: sol-paths, assigned by the lead for `stdlib/paths/` only. Dependency:
local `progress/provisional/systems-ir/typed-02/work`, version 0.1.0. No
independent reviewer has approved this development source. The lead owns
review, durable integration and measurement evidence.

Debug and release each passed all six tests on 2026-12-22. Format verification
and strict Clippy with `--all-targets -- -D warnings` passed. No test failures
were observed. The final debug run includes the additional output-effect,
capacity, edge-count-bound and conservative-overflow controls.
No physical measurements or native translation checks were run by this worker.
The lead owns paired Rust/native results and exact final-byte integration.

Host: Windows NT 10.0.26300.0, rustc 1.98.1 (48a229cea 2026-09-01),
cargo 1.98.1 (797e8a9bc 2026-08-05). Exact source SHA256:
`7266b76354324f51d6503ef74d251d64cfb5cf70018a2670516add7bd401e57b`.

From the repository root in PowerShell, use these commands:

```powershell
$env:CARGO_BUILD_JOBS='3'
cargo fmt --check --manifest-path stdlib/paths/checks/Cargo.toml
cargo test --offline --locked --manifest-path stdlib/paths/checks/Cargo.toml --target-dir .trame-build/stdlib-paths
cargo test --release --offline --locked --manifest-path stdlib/paths/checks/Cargo.toml --target-dir .trame-build/stdlib-paths
cargo clippy --offline --locked --manifest-path stdlib/paths/checks/Cargo.toml --target-dir .trame-build/stdlib-paths --all-targets -- -D warnings
```

The dependency is the local typed-02 provisional systems IR crate. The lockfile
pins its transitive dependencies. The source and test inputs require no network.
Tests create no files and perform no image checks. Build outputs belong only in
the explicit target directory above. Cleanup and Git integration are lead-owned.

The six tests cover source/signature validation, independent shortest-path
relaxation and path costs, deterministic ties and zero cycles, explicit overflow,
topological order and cycle diagnostics, and malformed scalar/content/capacity
refusals. [CASES.md](CASES.md) records limits and controls.

The typed registry contains exact signatures with default development contracts.
It does not discharge formal memory, effects, ownership, path-coverage, progress,
target, admission or release obligations. The shared workspace supplies no
independent hidden review. No production authorization is asserted.
