# Independent compact symbolic kernel development interface

Owner: `sol-sk2`; predecessor contributor: `sol-kernel` (`sequent-01`, preserved unchanged). Package: `trame-symbolic-kernel` 0.2.0. This reservation is independent checker development, with no acceptance, trial, physical-performance, selfhosting or publication authority. Review and integration belong to the lead and a separately assigned reviewer.

## Inputs and identity

`TrustedProblem::new(binding, goals)` remains an installed checker-side development port. Its binding is an ordered list of exact resolved dependency bytes. Its independently supplied goals have unique ordered IDs and typed sequents. The producer must never construct this problem or its expected roots. Equality uses exact bytes, including legal alternate spelling and whitespace; decoded equivalence does not authorize identity reuse.

`check_bytes(problem, binding, bytes)` accepts only an ordinary compact `!1 ` derivation body with exactly `nodes` and `roots`. Example shape:

```text
!1 (nodes [[eval [] [] [[] [] +]]] roots [[goal.0 0]])
```

This body example proves only the corresponding independently generated true goal. The full `trame.derivation/1` attachment and authenticated Artifact/problem resolution remain integration gates. This body port must not be exposed as that complete protocol.

`decode_compact` uses `trame-checker-data` and the independent checker-core compact parser. No producer parser/evaluator or JavaScript oracle is imported. The shared `trame-data` tree/Serde adapter has no transport or semantics. Machine-source headers cannot substitute for ordinary records. There is no legacy decoder, importer or format fallback. `tests/fixtures/proof.trc` is a one-time development transcription of the immutable public proof fixture; tests read only the compact successor. Archived fixture bytes remain unchanged.

`check` is the typed in-memory proof-body port. Every node and exact generated root is checked, including strict earlier premises, hypothesis/binder scope, exact contexts, ordered root IDs and full root closure. Unknown inference and explicit resource limits are unsupported/unresolved; malformed known evidence rejects. Failure never proves objective impossibility.

`diagnose_bytes` emits only compact `trame.symbolic-result/1` records with `status`, `detail` and `outstanding` goal IDs. Status is `checked`, `reject` or `unresolved`; this development diagnostic is not a release Verdict. All generated goals remain outstanding after failed checking because this port does not issue partial-proof receipts.

## Checked scope

The predecessor's full chapter 12 inference table remains: hypothesis/weakening/lifting, Boolean logic, quantifiers, equality substitution, projection/selection, functional-map lookup, closed exact scalar/tuple evaluation, affine integer certificates, natural induction and exact word enumeration. Capture is preserved under nested binders. Arithmetic atoms now use canonical compact structural keys rather than host display text. Exact arithmetic never wraps; explicit resource exhaustion leaves the obligation unresolved.

`FunctionalSystem::problem` regenerates successor invariants, successor ranks and enabled-choice formulas from typed functional transitions. The new positive derivation checks all six generated initial, enabled, safety, successor, nonincrease and pulse-descent roots for a Word(8) one-step completion model. Its proof exhaustively instantiates each universal formula over all 256 words, then uses enumeration, lifting and instantiation. Moving back to the active state invalidates its progress root; a changed terminal policy cannot reuse the proof. This is a trusted development model, not decoded UM-S, a temporal translator or actual request-service integration.

`TransitionSchema` preserves all listed alternatives and requires a fixed nonempty natural rank. `FiniteModel` exhaustively explores independently supplied finite transition inventories and the response monitor. A selected request is never reset by later arrivals. Starvation carries a replayable prefix/cycle; safety, deadlock and finite missing responses precede fairness filtering. Every required infinite state needs an admissible fair continuation. `TrustedMonitorProduct` checks already reviewed explicit finite products, not arbitrary temporal syntax.

`CoverageProblem` checks exact leaf roots and uses a trusted independent `Replay` implementation for concrete branch witnesses. Executed paths and additional proof-covered paths remain distinct. All leaves currently need a proof, even when replayed. `MemoryObligations` keeps separation and allocation lifetime separate. A positive full-root control supplies a separate lifetime hypothesis proof; it does not infer a live allocation from arithmetic separation. Omitted, substituted or context-weakened lifetime evidence fails.

## Bounds and controls

Ordinary input: 4 MiB inclusive; compact containers: at most 128 open; proof: at most 100000 nodes; typed expression/sort depth: below 256; decimal literal text: at most 4096 bytes; evaluated integers and affine intermediate coefficients/constants: at most 65536 magnitude bits. An intermediate multiplication can allocate at most twice that bit limit before the result bound rejects it. Finite model, lifecycle product and response product inventories retain the predecessor's 4096-state limits. Larger supported mathematical problems remain unresolved by this configured checker, not false.

Controls include duplicate decoded keys, map/tuple confusion, extension fields, wrong source/version headers, numeric overflow, surrogate escapes, BOM, invalid UTF-8, suffix records, commas, legacy syntax, changed byte bindings, forward/cyclic premises, root omission/reordering/substitution, hidden unused nodes, unknown solver authority, invalid ranks, fairness vacuity and branch witnesses. Size/depth/node/arithmetic limits preserve outstanding goals.

## Reproduction and remaining work

From repository root, set `$env:CARGO_BUILD_JOBS='3'`. Manifest `progress/provisional/symbolic/sequent-02/work/Cargo.toml`:

- `cargo fmt --manifest-path <manifest> -- --check`
- `cargo test --locked --offline --manifest-path <manifest> --target-dir .trame-build/sequent-02`
- `cargo test --release --locked --offline --manifest-path <manifest> --target-dir .trame-build/sequent-02`
- `cargo clippy --locked --offline --manifest-path <manifest> --target-dir .trame-build/sequent-02 --all-targets -- -D warnings`

`evidence/` contains final command logs. Dependencies and transitive versions are locked; num-bigint uses the existing checker-compatible exact pin 0.4.8 instead of the predecessor's incompatible 0.4.6. No network dependency fetch was needed. No cleanup was performed, as assigned.

Pending: complete authenticated derivation attachments and Artifact/problem authentication; actual systems-ir/contract/environment decoding and complete obligation inventories; symbolic assumption compatibility/non-vacuity and named-boundary checks; infinite fairness-counter/monitor translation and continuation selector proofs; actual ownership/device/allocation lifecycle generation; stage/subject integration; normal claim/transfer and independent review. This worker changed only its reserved work tree and dedicated build target, with no Git or coordination-store writes.
