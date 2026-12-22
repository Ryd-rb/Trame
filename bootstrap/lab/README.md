# One collection on one host

The lab compiles one checked compact module and its Rust comparisons without changing the installed library, runner or registration tables. Use an isolated checkout of a pinned revision. Review the sources before building. Cargo build scripts and tests execute code.

## Run the common control

Use the repository root, an ordinary host linker, Rust with Cargo, rustfmt and Clippy, and Node.js for the repository tools. The tested host used Rust 1.98.1 and Node 24.24.0. Use the same compiler, target and optimization flags on both sides. The Rust [installer](https://rustup.rs/) and [Cargo fetch](https://doc.rust-lang.org/cargo/commands/cargo-fetch.html) are separate from repository access. This project ships source. Environments without approved package access need an existing cache of the locked dependencies.

```sh
node tools/verify.mjs --baseline
cargo fetch --manifest-path stdlib/avl/lab/Cargo.toml --locked
cargo test --manifest-path stdlib/avl/lab/Cargo.toml --locked --offline --target-dir .trame-build/lab-avl
cargo test --manifest-path stdlib/avl/lab/Cargo.toml --locked --offline --target-dir .trame-build/lab-avl --release
cargo run --manifest-path stdlib/avl/lab/Cargo.toml --locked --offline --target-dir .trame-build/lab-avl --release -- --probe
```

The six control rows each execute two rounds with identical Trame and Rust inputs. Each row must match outputs exactly. The probe hashes returned words in little-endian order and then the ordered compact rows with labels, sizes, round counts and logical ticks. It reports the compiler, target, visible thread allowance, pointer width, endianness and selected CPU features. The answer digest excludes machine information, clocks, addresses and binary layout. Empty feature lists are possible on unsupported targets. All probes are local. No identifiers, devices or network calls are needed.

For the original standalone AVL and integrated controls introduced here, the expected digests are respectively `bb5bec28f0b890ccc7710b3c94ce3120c95d2d429716933e053cf12cbb5cc9c0` (6 rows) and `1d62ad8e3b8fd05810efd061b0e85f5705104d36f4ee61b9361bdbade363b901` (58 rows). Use the matching version of the workload. Additional rows or a legitimate change to the workload or guest sites require a fresh comparison. A mismatch merits diagnosis. A match provides a bounded functional control, without establishing binary correctness, hardware attestation or performance equivalence.

## Add a standalone collection

Run `node tools/start-collection.mjs example_name` once for a fresh lowercase name. It copies only [the checks manifest and lock](../../stdlib/avl/checks/) and [the lab manifest and lock](../../stdlib/avl/lab/) with a renamed local package. Without Node, perform the same four text copies and replace every `trame-avl-checks` with `trame-example_name-checks`. Keep external versions and checksums intact. Add files only inside `stdlib/example_name/`.

* Write `example_name.trame` with `!s1` and the matching module name. Keep the actual algorithm in Trame. Use the scalar, single-threaded, closed subset described by [the native backend](../native/README.md).
* In `checks/src/lib.rs`, expose `pub fn source(module: &str) -> &'static [u8]` and `pub fn contracts(module: &str) -> Contracts` as in [AVL](../../stdlib/avl/checks/src/lib.rs). Cover public and helper signatures. Run source-machine comparisons using explicit effects, caller storage and finite budgets. Put additional source tests in `checks/tests/`.
* In `benchmark.rs` define `pub fn cases() -> Vec<Case>`. Use [the AVL workloads](../../benchmarks/collections/src/avl_map.rs) and [the paired interface](../../benchmarks/collections/src/measure.rs). Import `crate::measure::{Case, Input, Outcome, Side, batch}` and `trame_native_bootstrap::{Machine, Region, example_name}`. The file is included as a Rust submodule. Avoid inner attributes and inner doc comments. Each case must have the module name as its structure, a distinct Rust label, useful operation counts and two ascending positive sizes. The lab tests also run 1, 2, 7, 32, 63, 64, 65, 123 and 512. Test small edge cases even if the primary workloads are larger.
* For exact site comparisons add `lab/tests/` tests using the two dev dependencies `subject` and `trame_systems_ir_provisional` with `trame_native_bootstrap`. The [installed comparison](../native/tests/libraries.rs) shows how to verify every visited branch and access. Keep the full trace off only for timings.
* Describe invariants, validation evidence and open limits in `README.md` and `CHECKS.md`. Run `node tools/start-collection.mjs example_name --check` and `node tools/check-compact.mjs`. These check file layout and compact transport. They do not execute guest code.

Test both manifests with `cargo fmt --manifest-path PATH -- --check`, `cargo test` in debug and release, and `cargo clippy --all-targets -- -D warnings`. Add `--manifest-path PATH --locked --offline --target-dir .trame-build/lab-example-name` before the Clippy separator and to each test. Format new standalone workload files with `rustfmt --edition 2024 --check stdlib/example_name/benchmark.rs`. All binaries and test outputs belong outside the tracked source. The central inventory still requires a Rust comparison for each new module. The integrator registers new modules and cases together before merging. Never change that inventory test to hide an unregistered module.

## Measure

Replace avl and lab-avl with the subject and its target directory. Stop other project builds first. Run on available, authorized host hardware without changing system settings. The output path must be fresh. Use one unchanged executable for collection and replay.

```sh
cargo build --manifest-path stdlib/avl/lab/Cargo.toml --release --locked --offline --target-dir .trame-build/lab-avl
.trame-build/lab-avl/release/trame-collection-lab --check
.trame-build/lab-avl/release/trame-collection-lab --probe
.trame-build/lab-avl/release/trame-collection-lab --sample avl-new.trc
.trame-build/lab-avl/release/trame-collection-lab --replay avl-new.trc
cargo run --manifest-path stdlib/avl/lab/Cargo.toml --example summary --locked --offline --target-dir .trame-build/lab-avl -- avl-new.trc
```

Append `.exe` to the executable name on Windows. The sample uses the [same paired protocol](../../benchmarks/collections/README.md), calibrated iteration counts, three warmups and twenty alternating pairs. Keep all outcomes, including regressions and unsupported or interrupted runs. Keep samples and symbols locally with the experiment. Report the exact target, compiler, flags, controls, workload, result digest, sample identity, median, spread, ratio and limitations. A replay verifies deterministic data and logical ticks. It cannot authenticate elapsed time.
