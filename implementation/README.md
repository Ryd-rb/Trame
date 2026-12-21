# First four implementation packages

These are deliberately independent Rust libraries. Each contains a narrow starting primitive and tests for a single work order. All four work orders still require implementation and review. Use [the task definitions](../design/tasks.json) for the actual completion criteria.

| Work order | Existing primitive | Next work |
|---|---|---|
| [platform](platform/src/lib.rs) | A thread-safe, write-once in-memory slot | Add durable storage, provenance, independent role authorization and atomic publication. |
| [wire](wire/src/lib.rs) | Exact bounded unsigned JSON number tokens | Implement full strict producer-side document decoding, schema and semantic checks. |
| [holdout](holdout/src/lib.rs) | Compare a complete ordered 16-bit stream against an injected value oracle | Develop the isolated trial harness. Keep unseen objectives and expected answers outside builder access. |
| [checker-core](checker-core/src/lib.rs) | Validate UM16 image framing and expose four-byte words | Independently decode all opcodes, validate every successor and implement semantic proof replay. |

Run these commands from the **Trame project root**. Use an installed Rust compiler, Cargo, standard library and host linker. The tested toolchain pin is Rust 1.98.1 with Cargo 1.98.1 on x86_64-pc-windows-msvc. Record another toolchain as a separate environment. No automatic toolchain download or package registry is needed for these four starter libraries.

```sh
cargo test --locked --offline --manifest-path implementation/platform/Cargo.toml --target-dir .trame-build/platform
cargo test --locked --offline --manifest-path implementation/wire/Cargo.toml --target-dir .trame-build/wire
cargo test --locked --offline --manifest-path implementation/holdout/Cargo.toml --target-dir .trame-build/holdout
cargo test --locked --offline --manifest-path implementation/checker-core/Cargo.toml --target-dir .trame-build/checker-core
```

The starter baseline is 11 tests. Substitute a writable scratch directory for the suggested target paths if needed. The libraries have no third-party dependencies and no root workspace lockfile. Their boundaries allow independent ownership. The checker must retain an independent decoder and must never link the builder's parsing or evaluation code. Public reference examples remain test data. No library issues certificates, authenticates a person or contacts a model.
