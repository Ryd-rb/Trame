# UM16 identity encoder

Task `encode`, compact-only successor by astra-lead at event 117. Retains the earlier work by sol-wire. This crate writes only `implementation/encode/`. Its sole production dependency is accepted `trame-wire =0.1.0` by path. It imports no checker, VM or JavaScript evaluator. Independent review belongs to the lead or another noncontributor.

`emit(&trame_wire::Program) -> Result<Vec<u8>, Diagnostic>` validates all tuple operands, instruction count and successors, then emits the exact chapter-02 header and four-byte instruction words. It handles all sixteen opcodes and explicitly emits reserved zero fields and little-endian immediates/count. Program structs constructed by synthesis receive the same complete validation as parsed sources. This API returns private candidate bytes and establishes no contract correctness or release authority.

`IdentityPipeline::new(raw_program_bytes)` reads a `.trame` Program through the accepted strict wire reader and performs M1 identity passes. It preserves the exact initial bytes, including horizontal spacing, CRLF or LF and the presence of a final newline, at `source`, `preopt`, `postopt` and `target`. The fifth named subject is the encoded raw UM16 `binary`. Each stage has its own role-local Artifact name, even when its bytes share storage. Circuit and faults have null artifacts and the two fixed UM16 exclusions. Other profiles and arbitrary commands/effects are rejected before lowering.

`subjects()` returns five immutable `Subject` values with `stage()`, `reference()` and `bytes()` accessors. `stages()` returns the seven wire `Stage` dispositions suitable for `Request.stages = pipeline.stages().to_vec()`. `binary()` and `source()` provide ergonomic access to the exact final bytes and parsed original. There are no mutable accessors, filesystem operations, storage writers, replay claims or publishing callbacks.

`Model::um16()` identifies the exact bundled frozen chapter-02 UTF-8 bytes under role `model`. Its applicability is healthy virtual UM16, no delivered circuit and no modeled fault inputs. `Model::bind(reference, installed_bytes)` verifies the reference and rejects all content differing from those supported model bytes. `IdentityPipeline::with_model` accepts that checked model binding. The coordinator must authenticate installed-model authority and include its profile constants in tools; a self-consistent Artifact alone cannot establish authority. This encoder does not support physical targets, UM-S, WebAssembly or alternate model revisions.

`require_identity(before, after, destination_stage)` requires both typed instruction identity and raw transport-byte equality at preopt/postopt/target seams. A reordered return tuple, an equivalent instruction substitution, whitespace reserialization or a hidden change after a return fails this identity contract. A new source spelling can start a fresh pipeline under a new source identity; no existing binding transfers to it.

`IdentityPipeline::from_subjects(model, [source, preopt, postopt, target, binary])` imports externally stored stage bytes only after exact comparison with a freshly constructed identity pipeline. `verify_subjects` rechecks the five supplied bytes; `Subject::verify` checks count/digest and exact bytes individually. Call these on registered store bytes immediately before independent consumption or staging. An altered executable byte, truncated payload, trailing byte or source rewrite invalidates the binding at its named stage. Rechecking an earlier copy does not protect a later unverified read: the platform/release layer must retain immutable storage and enforce the final publication transaction.

`bind_request(&Request)` validates the seven-stage Request layout, binds the model and exact two exclusions via the wire installed-model seam, and compares every disposition/reference against the pipeline. Request objective/review/evidence/authority closure, checker replay, each stage's input ledger, all result/tick/outcome obligations and publication admission remain independent responsibilities. No replay or coverage credit is transferred by identity alone.

Acceptance scope: A06 is closed at `systems-release`; here observable commands/effectful profiles are rejected rather than silently lowered into UM16's empty effect model. A29 closes at `release`; this crate detects altered registered bytes and preserves exact dependencies, but cannot independently stop an unauthorized storage writer or install files atomically. Public split bytes remain a public fixture, with no autonomous-run or publication authority.

Reproduce from the repository root:

```powershell
cargo fmt --check --manifest-path implementation/encode/Cargo.toml
cargo test --locked --offline --manifest-path implementation/encode/Cargo.toml --target-dir .trame-build/encode
cargo test --release --locked --offline --manifest-path implementation/encode/Cargo.toml --target-dir .trame-build/encode
cargo clippy --locked --offline --manifest-path implementation/encode/Cargo.toml --target-dir .trame-build/encode --all-targets -- -D warnings
```

Tested with Rust/Cargo 1.98.1 on `x86_64-pc-windows-msvc`. The accepted compact decoder reads the immutable expected data. The lockfile pins all transitive dependencies; all dependency resolution and checks for this task ran offline. Build products are bounded to `.trame-build/encode` and retained for lead cleanup.

## Compact revision

Only the !u1 program form is accepted. An ordinary compact attachment or a historical JSON program cannot substitute for source. The program and test records under implementation/wire/vectors preserve the public machine semantics. See progress/0001-compact.md.
