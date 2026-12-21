# Independent checker core

Task `checker-core`; owner `sol-checker`; baseline `c39c94f`. Review is assigned by the lead to a noncontributor. This crate links no producer parser, encoder, VM, fixture evaluator, or JavaScript implementation. Only immutable normative fixture data is included by tests.

## Callable interface

- `parse_contract(raw)` and `parse_program(raw)` accept raw UTF-8 bytes. The local JSON reader rejects duplicate decoded keys, invalid Unicode (including lone surrogates), BOM, signed/fractional/exponent numbers, leading zeros, unknown fields, wrong shapes and trailing data. Decimal numbers remain exact strings until field range checks. Supported transport is 4 MiB and 128 nested containers; exceeding it is unresolved. Contract trees are limited to 255 total nodes and 32 nodes per root-to-leaf path, including predicates. Unknown versions/profiles are unresolved; malformed known forms reject.
- `decode(image)` checks the frame and every instruction word, operand, reserved field, branch target and fallthrough, including words after a return. `CheckedCode` cannot be constructed or mutated outside the crate. `instructions()` exposes immutable instruction fields for downstream inventories and source/binary identity checks. `raw()` preserves the exact subject bytes supplied at either port; Program JSON bytes and binary bytes are separate identities.
- `evaluate(contract,k)` uses signed arbitrary precision integers and evaluates only the selected conditional arm. Final outputs must fit u16. Parsing checks syntax and limits; universal output range validity is established by complete evaluation, not by parsing alone.
- `compare_contracts(a,b)` checks objective/revision, timing and every output at every input. Effects and domain are fixed and checked at parsing. This proves equality of formal records only; authenticated human meaning, clause mapping, guard purpose and critic isolation remain alignment obligations.
- `trace(code,k)` returns the actual ordered triple and `(pc,outcome)` steps, including the return. Outcomes are the chapter 07 numeric tags. Logical ticks equal step count. The immutable checked structure guarantees termination in at most 64 ticks. Word arithmetic wraps explicitly; operands come from the incoming state.
- `replay_with(consumer,code,optional_contract)` enumerates ascending 0..65535, independently checks outputs/time when supplied a contract and streams each checker-produced trace into a fallible consumer. It counts completion only after checks and consumer success. A consumer error propagates without a successful report. This API supports inventory, stream storage, stage correspondence and alignment integration.
- `replay(code)` enumerates without a contract and returns observations; it is not a validity or release decision. `check_finite(contract,code)` requires functional/time checks and all sites/outcomes reached. `Replay::require_coverage` also exposes dead-site/dead-outcome findings for downstream integration. Counts use u32; edges are sorted by PC then numeric tag, including zero-count outcomes with null first witnesses. Return sites and complete path counts are separate.
- `Trace::record(k)` emits the chapter 07 row. `check_stream(contract,code,bytes)` compares every row byte against independent regeneration, rejecting duplicates, omissions, substitutions, truncation and trailing bytes. A complete stream is 65536 ascending rows. The stream digest is SHA-256 of exact uncompressed bytes.

`Diagnostic` separates `Reject` from `Unresolved` and carries code, detail and optional failing input. Exhaustive checks report the first failing input in ascending order. Neither status is objective impossibility. Missing proofs or exhausted search cannot produce a positive result. Diagnostic and summary structs are data, not capabilities; callers must retain the actual checker call result and exact dependency identities rather than trusting a supplied summary.

## Validation and bounds

Run from the repository root:

```powershell
cargo test --locked --offline --manifest-path implementation/checker-core/Cargo.toml --target-dir .trame-build/checker-core
cargo test --release --locked --offline --manifest-path implementation/checker-core/Cargo.toml --target-dir .trame-build/checker-core
cargo fmt --check --manifest-path implementation/checker-core/Cargo.toml
cargo clippy --locked --offline --manifest-path implementation/checker-core/Cargo.toml --target-dir .trame-build/checker-core --all-targets -- -D warnings
```

The 15 tests retain the three original framing regressions and cover all 16 ISA execution vectors and 33 structural rejections, malformed unreachable code, five functional mutants with the specified first witnesses, sixth-mutant missing nonzero at PC 4 despite all sites visited and unchanged results/ticks, all five split-stage stream summaries, duplicate/truncated/forged/trailing streams, exact wide/negative intermediates, selected-arm semantics, timing, strict transport/term limits, and full A71. At A71 input 65535, mathematical `(k+1)<2` returns `[0,0,0]` while the wrapped program returns `[1,0,0]`.

A04 is a component observation: injected consumer budget exhaustion remains unresolved with the remaining goal; release owns the integrated case. A30 and A31 are component observations; inventory owns full integrated closure. Public examples establish no human intake, blind trial, isolation, performance or release authority. This crate does not resolve artifacts, validate Request stage dispositions/exclusions, authenticate a model or actor, enforce OS isolation, check refinements across stages, implement a symbolic proof kernel, or publish. Release/inventory must bind all exact stage subjects, rerun each stage, reconcile traces and independently enforce their remaining gates. Automatic image tests were not created or run. Build products are only under `.trame-build/checker-core`; lead owns bounded cleanup.

Dependencies are pinned: `num-bigint = 0.4.8`, `sha2 = 0.10.9`; all transitive versions/checksums are locked. Tested on Windows x86_64 with Rust/Cargo 1.98.1. No physical performance measurements or broad claims are made.
