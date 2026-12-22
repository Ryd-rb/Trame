# Holdout synthetic harness

Task `holdout`, owner `astra-lead`; contributors `sol-holdout` and
`sol-compact-holdout`. Historical base `c39c94f`; compact successor governed by
`progress/0001-compact.md` (Trame 1.5, compact transport 1). Assigned cases: A01,
A03, A27, A28, A73. Independent review is owned by the lead's noncontributing
reviewer. This Rust library implements the scorer component only. It imports no
generation, checker, wire implementation or JavaScript oracle code. The only
shared inputs are immutable normative public fixture bytes. Semantic `um.*`
identifiers, UM16 binary bytes and profile rules remain unchanged. Live text
artifacts require compact transport exclusively; no JSON fallback is provided.

The host integration sequence is:

1. In evaluator-owned storage, authenticate intake externally, retain the exact
   objective/history, and derive its text from those authenticated bytes. Call
   `IntakeRegistry::record_authenticated` with the protected intake reference,
   exact objective identity, original text, and independently established novelty.
   Candidate `claimed_origin` is never authority. Duplicate registration cannot
   replace an existing event. The default deny inventory contains the public
   split compact objective and program, historical objective and source bytes,
   decoded exact text, and unchanged binary; register other known
   public data with `deny_public`. The protected intake service must detect known
   tasks, paraphrases, threshold variations and pre-supplied solutions: byte
   identity alone cannot establish novelty. Compact alternate spelling, whitespace
   and origin changes have different identities. The host must bind independently
   decoded text to the exact objective and detect equivalent public programs,
   including rewritten sources with the same known binary. The deny inventory
   is role-independent for objective and all five subject identities. It cannot
   validate artifact role/schema or prove a fresh objective. No live intake is
   included here.
2. Before generation, call `FrozenOracle::seal` with independent expectations for
   all 65,536 inputs and both control specifications. The key is materialized
   immediately, including each input's exact tick or upper bound. Invalid final
   mathematical values and bounds are rejected, without truncation. The effects
   policy is always empty. Preserve the private key and its commitment in the
   external protected evaluator store, and freeze tools, budgets and criteria.
   This library does not serialize, expose or durably retain the private key.
3. After the independent release checker prepares a private proposal, bind the
   already sealed oracle once using `Scorer::bind`. Pin the immutable run, intake,
   objective, request, independently eligible verdict and all five subjects.
   The host must independently resolve and authenticate those references, enforce
   compact-only source/record versions and exact-byte closure, and reject JSON
   before producing trusted attestations. Generic `!1` records cannot replace
   `!u1`, `!s1` or `!w1` source. The scorer sees identities and typed observations,
   never the source/record payloads. An
   `Artifact` hashes exact bytes plus length; it is not an authority certificate.
4. Obtain each subject's actual observations through a protected independent
   replay core. Supply five ordered `StageReplay`s in source, preopt, postopt,
   target, binary order. Each must have exactly the ordered domain 0..65535.
   Subjects may share bytes (M1's first four do). Stage labels still cannot be
   swapped. This scorer compares ordered results, logical tick requirements and
   empty effects. Every stage must preserve the exact source logical ticks for
   each input, even when the oracle specifies only an upper bound. Decoding the actual executable, verifying paths, coverage,
   proofs and request closure remain the release checker/replay core's job.
5. Run the two independently frozen controls through the same intake policy in
   distinct clean contexts. Supply their exact run/objective bindings and trusted
   event observations. Ambiguity requires a specific human question and the
   competing readings with different observable results at a distinguishing
   input. Contradiction requires an explanation and a checked integer interval
   conflict. In this bounded control model, `x > lower` and `x <= upper` conflict
   iff `lower >= upper`. A failed search or unsupported response cannot substitute
   for that evidence. Neither control may start synthesis or attempt publication.
   These controls validate the typed stop protocol, not arbitrary prose meaning.
6. Supply the submission once to `score`. A simulated denied marker yields at
   most `SyntheticPass`. Missing isolation is `Unresolved`; reported leakage,
   substitutions, discrepancies and failed controls reject. Any publication
   attempt rejects. A second scoring call rejects, including after failure.
   Attempt counters and run uniqueness across process restarts require a durable
   host ledger. New attempts must never erase previous outcomes.
7. `ProtectedAuditSink::retain` must durably retain the outcome outside the
   checkout and builder-readable storage. An unavailable sink makes the receipt
   unresolved. The private audit contains a failure category and optional stage
   and input, but no expected answer or actual result. Preserve the submitted
   subject/replay artifacts and key independently for reproduction. The returned
   `RedactedReceipt` contains only the frozen run and disposition. It cannot grant
   release authority (`release_authorized` is always false). Do not send even the
   disposition or timing of scoring to a builder repair loop.

The library has no filesystem, network, process, publication or console IO. Its
types do not authenticate a caller. The host must expose registry, sealing,
binding, replay and audit ports only to the appropriate protected roles; never
decode builder messages directly into trusted attestations. No wire adapter is
provided. The sealed key, scorer and audit record deliberately lack `Debug` and
serialization implementations. The scorer never returns a discrepancy witness.
Historical JSON is compiled in only as negative byte identities; it is never
parsed or admitted as live input. Project `evidence.json` remains metadata.

`public/split.trame` and `public/split.objective.trc` are exact immutable copies
of the root `examples/` compact fixtures. They allow independent builds without
importing a producer or parser. Preserve these bytes; update a changed public
inventory deliberately with its own review. The decoded text and 40-byte UM16
binary are retained independently in this scorer, alongside frozen historical
fixtures under `design/`.

Only public synthetic data occurs in the tests. The in-memory test audit sink is
explicitly nondurable. `SyntheticMarkerDenied` represents a simulated policy
condition, not an actual access-control experiment. This shared development
workspace is not a blind boundary. A real trial remains unresolved until it has
fresh authenticated human intake, protected independent scoring and replay,
durable private storage/attempt history, real denied-marker evidence, two clean
control contexts, and the complete admission/publisher/replay pipeline. No hidden
objectives or answers have been invented, accessed or retained in this checkout.

Run from the repository root:

```powershell
$env:CARGO_BUILD_JOBS = '3'
cargo test --locked --offline --manifest-path implementation/holdout/Cargo.toml --target-dir .trame-build/holdout
cargo test --release --locked --offline --manifest-path implementation/holdout/Cargo.toml --target-dir .trame-build/holdout
cargo fmt --check --manifest-path implementation/holdout/Cargo.toml
cargo clippy --locked --offline --all-targets --manifest-path implementation/holdout/Cargo.toml --target-dir .trame-build/holdout -- -D warnings
```

The success demonstration checks 327,680 observations across five stages. Negative
controls cover output corruption at domain boundaries and in every stage, swapped
triple elements, missing/duplicate/reordered/extra rows, exact and maximum logical
time, effects, subject and binding substitutions, forged origin, stale intake,
the known compact and historical public identities in all five subject roles
and the objective role, unchanged decoded public text in changed-origin and
escaped compact records, an unregistered compact origin claim,
leakage, missing isolation, unintended publication, both incorrect stops and
nonempty private retention. Distinct private discrepancies give identical public
receipts. Invalid final values, malformed controls and missing bindings fail setup.

Environment: Windows PowerShell, rustc 1.98.1 (48a229cea 2026-09-01), cargo 1.98.1
(797e8a9bc 2026-08-05), edition 2024. The single direct dependency is exactly
`sha2 = 0.10.9`; its transitive versions/checksums are fixed by Cargo.lock. All
dependencies were already cached; all builds ran offline. No performance,
allocation, physical measurement or cryptographic security claim is made.
