# Independent M1 inventory and process checker

Task `inventory`, owner `sol-checker`, base `bae74f2`; independent review is lead-owned. This crate uses the accepted `checker-core` path dependency for checker-local decoding, exact arithmetic and transitions. It never links producer wire parsing, encoding, VM code or JavaScript fixture evaluators. Tests include immutable fixture data only. Direct dependency versions and all transitive checksums are pinned in Cargo.lock.

## Exact bindings and library ports

`Bindings` is a closed `trame.inventory-inputs/1` object with `run`, `model` (exactly `UM16/1`), `contract`, `independent` Artifact references and the seven ordered `stages` dispositions. Each disposition has exactly `name`, `artifact`, `exclusion`. The first five are `source preopt postopt target binary`, with matching role-local Artifact names and null exclusions. The last two have null artifacts and exact strings `UM16 virtual instruction semantics only` and `Healthy UM16 model without fault inputs`. An Artifact has `name`, `bytes`, `sha256` and is checked against the exact raw copy before decoding. Equal bytes can have different role-local references. Whitespace changes require a new digest. A supplied run string or reference is identity data, never authenticated provenance.

`verify(&Bindings, &[Vec<u8>; 7])` receives contract, independent translation, source, preopt, postopt, target, binary, in that exact order. It independently parses both contracts, compares all inputs and non-result constraints, independently validates all five actual stage subjects including unreachable words, requires exact decoded instruction identity for this M1 pipeline, and replays every input independently in each stage. Each actual trace is checked against the contract and preceding stage, including ordered results, logical steps and ticks. Nonidentity transformations require a future verified refinement interface; they are rejected here.

The returned `Verified` is privately constructed and owns immutable copies. Its `bindings()`, `contract()`, `independent()`, `subjects()`, `stages()`, `evidence()` and `stream(stage)` expose exactly the dependencies and checker-generated evidence needed by release/adversary/refinement consumers. Contracts retain their exact raw bytes through checker-core. Subject access exposes its bound raw bytes and decoded immutable code. Every stage has its own new 8192-byte input bitmap, counts, sites, outcomes, terminal inventory and ordered path ledger. No hit or completion bit transfers between stages. Edges are sorted by PC and numeric outcome tag; the two branch labels remain separate even with the same destination. Counters are u32, and the smallest witness is retained independently of arrival order.

`StageLedger::new(stage, Subject, contract)`, `record(k, trace)` and consuming `finish(stream)` support checked distributed evidence. A record is independently replayed and compared before marking any bit. Rejected observations poison the ledger, preventing ignored errors from later yielding success. Duplicate records return `completion.duplicate`, retain the duplicate identity, and never increment counts. At finalization every bit, site, outcome and terminal must be covered, the stream must match independent regeneration in ascending order, and all claimed observations must have passed. `validate_stream(subject, contract, stream)` checks record framing and consumes all valid records while collecting duplicates, so A31 reports **both duplicate 2047 and missing 2048**. An incorrect/truncated record rejects immediately. A partial M1 stream cannot close the obligation.

The five `StageResult` objects conform to chapter 07: `stage, inputs, instructions, paths, maxTicks, edges, replay`. `StageEvidence` separately retains bound subject, executed paths with counts/first witnesses, site counts, terminal counts/first witnesses and bitmap size. Extended evidence is outside the legacy StageResult. Summary data can be copied or forged by a caller and conveys no authority; release must use a real successful checker invocation with its approved exact inputs.

## Private process interface

Build with `cargo build --locked --offline --manifest-path implementation/inventory/Cargo.toml --target-dir .trame-build/inventory`. The executable is `trame-inventory` (Windows adds `.exe`).

```text
trame-inventory --files BINDINGS CONTRACT INDEPENDENT SOURCE PREOPT POSTOPT TARGET BINARY NEW_PRIVATE_OUTDIR
trame-inventory --stdin NEW_PRIVATE_OUTDIR
```

File paths are explicit trusted invocation arguments. No path or URL in input JSON is followed. Each file must be a regular non-link file and is read into a bounded copy before digest validation; the protected caller owns the containing directories. An input record/file supports 4 MiB. Metadata uses closed serde-derived types with duplicate-field, unknown-field, range and syntax rejection; executable and contract parsing still goes exclusively through checker-core's independent strict reader. The metadata is an internal versioned checker port, not a replacement for any `um.*` record.

The stdin frame is eight ASCII/header bytes `54 52 49 4e 56 31 00 00` (`TRINV1` plus two zero bytes), followed by **eight** records. Each record is a u32 little-endian byte length followed by exactly those bytes. The order is binding JSON, contract, independent, source, preopt, postopt, target, binary. Close stdin after the last record; extra bytes and truncation reject. `transport::write_frame` and `read_frame` provide this framing. Only immutable data crosses this process port. Frame metadata has no authority over the installed machine semantics.

On complete success the checker creates the new caller-selected **private** output directory, using no-replace operations, writes `source-stream`, `preopt-stream`, `postopt-stream`, `target-stream`, `binary-stream` and finally `stage-results.json`, and writes the same JSON result to stdout. The result uses `trame.inventory-result/1`, status `checked`, input bindings, five legacy StageResults and extended evidence. There is deliberately no `released` field or `eligible` status. Exit codes: 0 checked, 4 rejected, 5 unresolved/unsupported, 6 output/storage failure. Failure JSON has nonempty diagnostics and no successful stage results. No output directory is created for semantic/input failure. A storage failure can leave partial files in the caller's private directory; without a successful process exit and matching complete result they are unusable. Existing output directories and files are never replaced. No publication, export, execution or capability-issuing operation exists.

The release supervisor must independently approve the process binary/model identity, authenticate the run/roles, protect input/output directories, bind framing data to its immutable artifact store, enforce time/memory limits, treat process loss as unresolved/internal failure, verify returned stream identities, and apply all remaining admission gates. The checker output does not establish human-intent alignment, critic isolation, live-trial success, current policy or actual OS isolation. No model or secret scoring data was used by these tests.

## Component coverage models

`component::Ledger` supports only installed bounded models: two independent decisions, one Boolean decision, a later alignment guard, and widened unsigned-u8 comparison with 255. It derives feasible paths/outcomes from each model's complete declared domain. `execute` records actual model executions. `prove_class` exhaustively checks path-class membership/totality in that bounded model and records an additional proved class separately from concrete execution. It accepts no solver flag, unchecked certificate or arbitrary semantic callback. Assessments report paths executed, additional paths proved, missing paths, missing concrete outcomes and impossible retained outcomes. Proof never credits a concrete branch hit. The alignment guard identifies the `binary` stage; prior-stage evidence cannot credit its missing unaligned outcome.

These component models exercise A07/A11 completely under their stated finite models and the local A08/A09/A10 distinctions. They are not general symbolic proofs, UM-S execution, physical buffer tests or release evidence. `symbolic` and `systems-release` own the remaining mixed-evidence and real alignment integrations. There is no route from component proof accounting to an M1 completion bitmap: all five M1 stages always replay all 65536 inputs.

## Reproduction and cleanup

```powershell
cargo test --locked --offline --manifest-path implementation/inventory/Cargo.toml --target-dir .trame-build/inventory
cargo test --release --locked --offline --manifest-path implementation/inventory/Cargo.toml --target-dir .trame-build/inventory
cargo fmt --check --manifest-path implementation/inventory/Cargo.toml
cargo clippy --locked --offline --manifest-path implementation/inventory/Cargo.toml --target-dir .trame-build/inventory --all-targets -- -D warnings
```

Tests compare all five exact split StageResults with frozen fixture data, including each 1,249,282-byte stream and SHA-256 `0337230edb0fd851c077027f4146cd653f7deb364a5de3a98e3608ae2bba097f`. They cover cross-stage substitution, new valid-but-different code, changed bytes/digests, exclusions, false traces/tags/results, duplicate+missing inputs, order/truncation, poisoned ledgers, all component cases and actual independent-process success/tamper/no-replace in both input modes. Process fixtures and build outputs remain bounded to `.trame-build/inventory` for lead-owned cleanup. No automatic image tests, private trial, physical benchmark or cleanup was performed.
