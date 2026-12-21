# Public M1 exchange integration regression

Owner/contributor `sol-vm`, lead integration reservation `implementation/exchange/`, base `9d1b3b2`. This is common integration code, not a new task-graph work order or a production release supervisor. Accepted dependencies are producer `trame-wire`, `trame-vm`, and `trame-encode` version 0.1.0; the independent inventory process was accepted in event 36 / commit `006ac7c` during this assignment. Independent review of this integration remains lead-owned.

Run the demo from the repository root:

```powershell
cargo run --locked --offline --manifest-path implementation/exchange/Cargo.toml --target-dir .trame-build/exchange
```

The demo builds `trame-inventory` through its own locked offline manifest into `.trame-build/exchange/checker`, then invokes that explicit development executable with the documented `TRINV1` stdin frame. An explicit trusted development binary may instead be supplied with `-- --checker ABSOLUTE_PATH`. Neither mode discovers a tool from fixture content. The three historical JavaScript tool attachments are compiled in as inert exact bytes and never evaluated, imported or run. The integration crate imports no checker implementation or inventory library.

Standard output is one concise `trame.exchange-regression/1` JSON report: 30 roles, five stages, 65,536 inputs per stage, checked numerical verification, `status: reject`, diagnostics `intent.example` and `review.missing`, and `released: null`. Exit zero means the regression and its required refusal passed. It is not a successful build/release exit under the future production `tramec` protocol. No candidate executable bytes appear in the report or are written by this crate.

`FixtureRegistry::reconstruct()` constructs the thirty role objects independently from immutable fixtures, producer identity encoding and fresh per-subject VM replay. Its private object map has no mutable public accessor. `Role::named` selects only the closed role inventory; `read(Role)` returns immutable bytes. The registry follows references from the verdict, checks every length/digest, rejects cycles/missing/surplus/unknown roles, and verifies all six record kinds through the accepted wire interface. It checks request/review/history/contract bindings, complete independent contract agreement, exact clause spans and resolved claim pointers, challenge witnesses, model/constants/exclusions, tool bytes and all provenance/evidence attachments. Public intake provenance is a fixed fixture premise, independent of JSON origin fields. No API accepts a user-supplied authorization flag.

The public source must preserve its exact raw bytes. The encoded binary must match the frozen 40-byte expectation. Each source/preopt/postopt/target/binary subject independently produces a complete stream; all five frozen StageResults are checked in full. Every stream is checked by the VM and by a split-specific row expectation covering every result, PC, outcome, tick and input, including the 2048/2049 boundary at offset 43,029. The five functional challenge witnesses and coverage-only PC 4 nonzero absence are reconstructed from the immutable mutations.

`run_public(checker_path)` first validates this fixture closure, then sends the exact immutable contract/independent/stage copies to the independent process. It requires successful exit, matching response bindings/run, all five exact StageResults, byte-identical fresh streams, complete matching disk/stdout results and exactly the six expected regular output files. Process I/O runs on separate threads; the child has a 30-second execution deadline and bounded stdout/stderr reads. Missing or failed process evidence never produces a success report. This is development process separation, without an OS sandbox, restricted credentials, memory limit or hidden-trial isolation claim.

Negative tests include twenty semantically forged records with recomputed dependency hashes (including false eligibility naming the actual binary), six rebound raw/model/tool/stream forgeries, stale-byte and closure changes, detailed stream faults, truncated/trailing frames and no-replace output behavior. Fully consistent boundary and coverage-only candidate mutations are encoded across all five stages and independently rejected by the actual checker; the boundary witness is 2048 and the coverage finding is `coverage.outcome` at PC 4's nonzero label.

Reproduce validation:

```powershell
cargo fmt --check --manifest-path implementation/exchange/Cargo.toml
cargo test --locked --offline --manifest-path implementation/exchange/Cargo.toml --target-dir .trame-build/exchange
cargo test --release --locked --offline --manifest-path implementation/exchange/Cargo.toml --target-dir .trame-build/exchange
cargo clippy --locked --offline --manifest-path implementation/exchange/Cargo.toml --target-dir .trame-build/exchange --all-targets -- -D warnings
```

All dependencies are exactly versioned, with the offline-generated lockfile pinning their closure. No live objective, autonomous generation, authenticated human intake, blind critic, actual release authorization, protected package, admission, publishing, performance, native hardware, browser or UM-S claim follows. The immutable public verdict is checked as a regression expectation; the numeric checker does not consume objective/policy records and cannot issue publication eligibility. A real release supervisor remains future work. Build/checker artifacts and private streams are retained only under `.trame-build/exchange` for lead-owned bounded cleanup. No other resource, session ledger, Git state, UI or secret data was written or used.
