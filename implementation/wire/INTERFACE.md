# Producer wire interface for Trame 1.5

Decision 0001 replaces all live serialization. The only transport is compact 1. The six semantic ports and exact language guarantees stay intact. The text crate owns the producer syntax. The shared data library converts structural values without a text dependency. The independent language checker has its own parser and evaluator.

A UM16 program starts with !u1, then one instruction per line. Ordinary compact attachments use !1 followed by a space. The !s1 and !w1 forms preserve typed body values and require their own later profile checks. Structural decoding alone cannot qualify a program. No JSON reader or fallback is linked. Historical records are negative vectors only.

The schema in um1.schema.trc is the immutable 1.4 schema vocabulary transcribed into compact values. Its identifiers and constraints are preserved. Public vectors were independently rebound in dependency order to the new bytes. Historical tool references describe the public refusal exercise only. They are never trusted or loaded.

Task `wire` belongs to `implementation/wire/`. The original implementation by `sol-wire` used base `c39c94f`. After the package reader exercise exposed a positional-record counterexample, `astra-lead` reopened and corrected this component at base `8f255fe`. Independent review requires another noncontributor. The independent checker retains its own transport, parser, decoder and evaluator.

Use `parse_record(Kind, &[u8]) -> Result<ParsedRecord, Diagnostic>` at each of the six ports. A mismatched format/version is rejected before interpretation. `ParsedRecord::record()` returns the typed `Record` enum; `raw_bytes()` returns the original bytes, including whitespace, escapes and final newline. `value()` supplies an immutable structural view for clause pointers. `artifact(name)` binds the original bytes; serializing the typed record deliberately creates a different possible identity. `read_record(kind, reference, registered_bytes)` verifies the reference before parsing.

The build script generates six named validator adapters from the compact schema's top-level union. They run the exact declared schema through a bounded-vocabulary interpreter, then convert to typed records. The interpreter supports every keyword/pattern used by this schema; it is not a general schema implementation. Normative data is read from the compact schema; no design evaluator is imported. Contract expressions retain structural terms and compile through `Contract::terms()` into `Expr`/`Predicate`; `ContractTerms::evaluate(k)` uses signed arbitrary-precision integers and lazy conditionals. Parsing a Contract checks the complete u16 domain and returns the smallest out-of-range input. Source tuples deserialize to the 16 explicit `Instruction` variants for the VM and encoder; `Instruction::tuple()` reconstructs their typed meaning. This crate does not decode or emit raw UM16 binary images.

The transport scans size/depth and unsigned decimal number spelling before recursive parsing. A duplicate-aware serde visitor compares decoded keys, including escaped spellings. UTF-8, surrogate validity, BOM rejection and trailing-data rejection are enforced. The limits are 1 MiB per objective, 4 MiB per ordinary record or attachment and 128 nested object/array containers. Contract terms separately permit 255 nodes total and root-to-leaf length 32, including predicates. `Program::validate()` checks every tuple and every control successor, including code after returns. Over-limit diagnostics describe unsupported transport/contract work; callers must preserve unresolved status rather than invent a mathematical contradiction.

Cross-record checks require the actual registered subjects:

- `Artifact::verify(bytes)` checks exact count/digest. Resolve artifacts from the approved run registry, then call this before every read; this crate never follows supplied paths or URLs.
- `validate_history(history, current)` checks the unique root-to-current objective chain. `parse_history_refs` reads its attachment; `Request::bind_subjects` also checks reference identities, history and the aligned review's exact objective/contract bindings.
- `Review::bind_subjects(objective, contract, independent)` checks exact references, UTF-8 byte spans, full-domain extensional agreement and non-result constraints when aligned. `parse_challenges` strictly reads the challenge log's five string fields. Profile-rule/claim resolution and challenge sufficiency belong to alignment and the release checker.
- `Request::bind_model(installed_model, [circuit_reason, faults_reason])` binds the independently installed allowlisted model identity and its exact approved exclusions. Local parsing accepts meaningful nonempty exclusion text because the protocol fixes no universal spelling. **The coordinator/release checker must call this binding boundary with trusted installed constants**; substituted exclusions fail there. For the public UM16 model the reasons are `UM16 virtual instruction semantics only` and `Healthy UM16 model without fault inputs`.
- `parse_tools` checks the six closed tool sections and their Artifact shapes. Verify the tools attachment against `Request.tools` before parsing it. `Verdict::bind_request(request, &tools.checker)` checks the exact request, checker and eligible binary reference. Pass the checker from verified tools and enforce installed checker authority separately.

Request parsing checks seven ordered stages, artifact/exclusion disposition, unique evidence roles and nonempty mandatory role metadata. Verdict parsing checks ordered stage summaries, edge ordering and local count/witness/successor consistency, eligibility completeness and null release for every other status. These checks do not reconstruct replay streams, prove coverage totals, authenticate origin/actors, establish critic isolation, certify model installation, decide human meaning, or grant admission/publication authority. In particular, changing an example's `origin` parses as changed data with a different digest; only authenticated intake can establish actual provenance. `unresolved` remains distinct from `stop` and `reject`, and diagnostics preserve open-goal text and nullable input witnesses. A04 closes at `release`; A28 closes at `trial`.

Validation from the repository root:

```powershell
cargo fmt --check --manifest-path implementation/wire/Cargo.toml
cargo test --locked --offline --manifest-path implementation/wire/Cargo.toml --target-dir .trame-build/wire
cargo test --release --locked --offline --manifest-path implementation/wire/Cargo.toml --target-dir .trame-build/wire
cargo clippy --locked --offline --manifest-path implementation/wire/Cargo.toml --target-dir .trame-build/wire --all-targets -- -D warnings
```

Rust/Cargo 1.98.1 on `x86_64-pc-windows-msvc`. Direct dependencies are exactly pinned (`serde 1.0.228`, `trame-compact 0.1.0`, `num-bigint 0.4.6`, `sha2 0.10.9`); `Cargo.lock` pins the transitive closure. Initial dependency resolution used the registry and downloaded missing num-bigint/autocfg packages; subsequent commands run offline. No hardware/performance, autonomous-trial, publication or independent-review claim is made. Build outputs live only under `.trame-build/wire`, retained for the lead's bounded cleanup. Run the matching test suite for text/Cargo.toml under .trame-build/wire-text. The byte pin for implementation/data is part of the task evidence.

## Reopening after the package reader exercise

Attachment readers reject positional arrays in place of named records. This includes a list whose next challenge has all five strings in the expected order, and nested tool or history references with all three artifact values. The enclosing challenge and history lists remain ordered arrays. See `progress/provisional/release/closure-01/checkpoint-0001.json` for the initial failure.
