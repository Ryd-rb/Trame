# Numbers development checks

Owner `sol-lib2`. Scope is only `stdlib/numbers/`. The parent lead owns integration, durable project records, commits and cleanup. The implementation is the 31 scalar functions in `scalar.trame` and 16 word functions in `bits.trame`. No generator, native algorithm import, service import, source extension or collection implementation supplies these functions.

Tested host: Windows PowerShell, rustc 1.98.1 (48a229cea 2026-09-01), cargo 1.98.1 (797e8a9bc 2026-08-05). Dependency: `trame-systems-ir-provisional` at `../../../progress/provisional/systems-ir/typed-02/work`, version 0.1.0 with its transitive dependencies retained in `checks/Cargo.lock`. Checks use an explicit manually listed signature registry. Every execution decodes the actual `.trame` bytes, selects the requested development entry, validates using `Machine::new`, supplies empty allocation and effect maps and runs with a 30,000-step bound.

## Commands from repository root

```powershell
$env:CARGO_BUILD_JOBS='3'
cargo fmt --check --manifest-path stdlib/numbers/checks/Cargo.toml
cargo test --locked --offline --manifest-path stdlib/numbers/checks/Cargo.toml --target-dir .trame-build/stdlib-numbers
cargo test --release --locked --offline --manifest-path stdlib/numbers/checks/Cargo.toml --target-dir .trame-build/stdlib-numbers
cargo clippy --locked --offline --manifest-path stdlib/numbers/checks/Cargo.toml --target-dir .trame-build/stdlib-numbers --all-targets -- -D warnings
cargo test --locked --offline --manifest-path stdlib/numbers/checks/Cargo.toml --target-dir .trame-build/stdlib-numbers every_source_conditional -- --nocapture
cargo run --locked --offline --manifest-path stdlib/numbers/checks/Cargo.toml --target-dir .trame-build/stdlib-numbers --example checked_mul -- 7 9
cargo run --locked --offline --manifest-path stdlib/numbers/checks/Cargo.toml --target-dir .trame-build/stdlib-numbers --example checked_mul -- 18446744073709551615 2
```

The initial lockfile was produced with `cargo generate-lockfile --offline --manifest-path stdlib/numbers/checks/Cargo.toml`. Builds used only `.trame-build/stdlib-numbers`. Tests do not write files. This worker performs no build-output cleanup, ledger updates or Git mutations.

## Observed results on 2026-12-22

Final formatting check passed. Strict Clippy passed for all targets with warnings denied. The final debug suite passed 10 tests with zero failures in 98.40 seconds. The final release suite passed the same 10 tests with zero failures in 11.09 seconds. Both doc-test runs completed with zero tests and zero failures. These elapsed test times are development command evidence and supply no physical performance comparison.

The example success result was `!1 (format trame.numbers-example/1 success + value 63)`. The overflow example returned `!1 (format trame.numbers-example/1 success - value 0)`. Targeted conditional inventory passed with 104 distinct outcomes covering both outcomes of all 52 source `if` sites. Outcome identity includes function, site and Boolean, including separate outcomes with a common successor.

The differential cases include 38 deterministic representative unsigned values, 1,444 input pairs, signed minima and maxima, zero divisors, signed division overflow, arithmetic overflow and underflow, exact and rounded division, invalid alignment, invalid clamp ranges, integer square boundaries, huge power exponents at bases zero and one, rational interpolation with maximal numerator components, factorial overflow, invalid logarithm domains, rotations modulo 64, zero bit positions, all 256 mask-width inputs, full and empty fields and invalid offsets, widths and packed values.

Independent expected results use Rust checked and saturating arithmetic, wide mathematical arithmetic, standard word operations and square root, a binary gcd algorithm distinct from the source Euclidean division loop, and signed-delta interpolation distinct from the source weighted numerator. Expected results are compared with returned tuples from executing the actual Trame functions. The static negative cases reject the generic source header, wrong entry argument types and a deliberately incorrect declared contract signature.

During development strict Clippy rejected a manually guarded reference division. The reference now uses Rust `checked_div`, and strict Clippy passed. The first conditional inventory failed because its witness set lacked the false product-success outcome of `checked_pow`. Adding `3^41` supplied that concrete overflow witness. The conditional test then passed. No implementation bytes were changed for either finding.

## Exact source identities

SHA-256 of `scalar.trame`: `7154accab3ad95216668beaa4231460d1479a2c5e4f9471e6f20633ad9998b3f`.

SHA-256 of `bits.trame`: `2c41bc4fb66f8cecdc4c2f6c970345196c34fbc26b18a7d201cc9c9fcdf0658f`.

## Validation boundary

These are public deterministic regression checks through one provisional evaluator and a Rust expected-result path. All source conditional outcomes have concrete witnesses. This inventory does not establish exhaustive feasible-path coverage or universal arithmetic safety. Signature records have no immutable artifact authority or checked pre/postcondition proofs. No separately isolated reviewer, independent production evaluator, hidden trial, target ABI refinement, compiler self-hosting, complete final-byte certification or physical speed, memory or energy measurement is supplied. The parent lead must retain these limits when integrating the resource.
