# M1 local artifact broker

This crate implements the storage portion of chapters 07, 16 and 18. The trusted service owns a private SQLite vault and an external 32-byte random key. It uses bundled SQLite with full synchronization, foreign keys, explicit transactions and a unique index on each run, destination and (run, name) pair. A destination is a logical identifier inside this vault. No worker-provided identifier is used as a path. Database schema revision 1 is created only on a fresh file.

## Use from trusted services

1. Use `Broker::create` once in an access-controlled local service directory. Use `Broker::open` with that service's secret for restart and independent connections. Allocate a fresh `reserve(run, destination, mode, epoch)` before work. Never provide a broker, run, database file, secret or publisher to a model process.
2. The coordinator issues `run.workspace(role, input_refs, output_names)` only after authenticating the actor. Both the fixed role ceiling in `src/access.rs` and that narrower grant must permit access. A workspace can read its precise input bindings and write each output slot once. Pass only the resulting approved data copies to a model adapter. Bind its response back to the same capability. No free-form storage access is required.
3. `run.snapshot` reads an exact, duplicate-free list in a single transaction. Every fetch recomputes the signed role binding, length and SHA-256 over the stored bytes. Equal content may occupy distinct role slots. Use `run.binding` for trusted recovery of a previously frozen name. Use separate attempts for repairs. The author and critic cannot see one another's outputs. The builder can see only the contract, semantics, constraints and ordinary regressions. Evaluator secrets never enter the vault. Only redacted trial evidence belongs here.
4. The protected admission service checks authority, meaning, proof, trial and package closure. Call `run.publisher()?.prepare(selected)` with its exact subjects including the manifest. This freezes the attempt privately. Retain the returned ticket in the protected publication log. On `commit`, check the whole immutable view and current trust policy in the required callback. Do not call back into the vault while holding that transaction. The state transition commits once, so a failed gate exposes no output. Recheck a missing installation before retrying. `recover` verifies every selected byte before returning any previous success. `cancel` before commit closes an attempt. After commit it withdraws visibility while preserving evidence.
5. The public lookup returns only a verified copy of a committed installation. The runner must still establish current authority and perform offline replay on these bytes before execution. Keep the approved copy for the actual run.

## Boundaries

The history field identifies archived records. For each translator, grant the exact objective bytes at each `objective.i` and every applicable signed question body at `clarification.i` in the same snapshot. Indices are canonical unsigned decimal numbers starting at zero for objectives and one for questions. Grant only the bindings that intake has authenticated. Alignment and challenge may also receive that context. No translator, builder or challenger has a grant to inspect a sibling draft. The challenger can submit a `mutations` slot for subsequent independent verification.

The host protects the vault, key, policy epoch and audit history. The broker enforces access through actual role-scoped capabilities. It does not sandbox arbitrary native code running with the broker's OS privileges, defend against whole-store rollback, authenticate human prose, inspect an AI's isolation arrangements or implement the release checker's admission logic. Live trials require separately provisioned access controls. The storage tests use disposable keys and opaque synthetic records. Their callbacks simulate a trusted service decision. No externally usable authority is created.

The append-only slot table and transactional publication state avoid a check-then-rename race. The original in-memory `Slot` is retained solely for ephemeral use. No persistent operation relies on it.

## Reproduce

From the checkout root with Rust and Cargo 1.98.1 on x86_64-pc-windows-msvc, run `cargo test --locked --offline --manifest-path implementation/platform/Cargo.toml --target-dir .trame-build/platform` and repeat with `--release`. The lockfile pins all transitive dependencies. A fresh host must provision those crates before offline testing.
