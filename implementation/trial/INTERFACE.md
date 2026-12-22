# M1 replay adapter and public trial regression

The protected host supplies the exact binding of a previously checked UM16 proposal, five ordered stage seals and five read grants. A seal binds the subject, stream length and digest, and the instruction count from the corresponding independent ledger. A digest alone establishes neither authority nor novelty. Resolve each role separately even when storage is deduplicated.

`observations` checks the complete ordered domain, little-endian result triples, ticks, paths, branch labels and targets, every PC, and M1 identity of the five replay streams. Both conditional edges must occur even if they reach the same PC. Only previously verified effect-free UM16 programs qualify.

`Attempt::exercise` requires `replay`. Supply the exact sealed binary and each role's independently obtained checker ledger. The evaluator binds the binary to the final subject, validates every word and recomputes every transition and result from zeroed registers with the input in r0. This separate implementation shares no execution code with the builder or checker. After proving byte identity of all five granted streams, a single execution pass checks all of them. Every ledger must agree on maximum ticks, distinct paths and the full ordered nonterminal edge inventory, including counts and first inputs. For a fixed forward program, two different paths first diverge at a conditional. Only one sets that PC's zero-branch bit and neither can revisit it. Thus the 64-bit path key is exact, even for equal destinations.

The host remains responsible for independent checker approval, immutable role resolution, ledger provenance and irrevocable attempt reservation. The adapter consumes the grants and synthetic scorer even on malformed input. No receipt authorizes a release.

## Local reproducer

Run from the root with Rust 1.98.1 and the locked dependencies available offline.

```powershell
cargo fmt --manifest-path implementation/trial/Cargo.toml -- --check
cargo test --manifest-path implementation/trial/Cargo.toml --target-dir .trame-build/trial --locked --offline
cargo test --manifest-path implementation/trial/Cargo.toml --target-dir .trame-build/trial --locked --offline --release
cargo clippy --manifest-path implementation/trial/Cargo.toml --target-dir .trame-build/trial --locked --offline --all-targets -- -D warnings
```

Three unit and seven public tests passed per profile. They cover all arithmetic opcodes over all inputs, the last possible branch, malformed words after a return, forged results with updated digests, wrong branch labels and ledger discrepancies. The public split example was denied at intake, including when repackaged. An earlier test expected admission of the repackaged example and was corrected to require rejection. The independent inventory checker runs as a separate process with its own locked dependencies. Linking it into the producer test would conflate implementations and their incompatible numeric dependency pins.

All 65,536 result triples and exact ticks agreed with the public formula at each of five stages. Each stream has 1,249,282 bytes and SHA-256 `0337230edb0fd851c077027f4146cd653f7deb364a5de3a98e3608ae2bba097f`. A deliberately false registry assertion could not make it eligible. Tests cover two persisted stop replies, recomputed digests on invalid paths, control breaches, leakage, missing isolation, mismatches and attempted publication.

## Open boundary

These tests use disposable credentials, public fixtures and simulated isolation. A27 remains open. A fresh authenticated objective, independently controlled truth and audit storage, protected author and critic jobs with working access-denial probes, and a one-shot evaluator outside the builder's access are still required. Reserve the attempt before observing private bytes. Quarantine failures and retain only redacted evidence in the shared project. See [the trial protocol](../../handbook/TRIAL.md).
