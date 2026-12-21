# Author adapter 0.1.0

Owner: `sol-author`. Output scope: `implementation/author/`. Base at re-claim: `b96c11c5`, event 66. Frozen references: chapters 01, 02, 17. Dependencies are exact `trame-jobs =0.1.0` and `trame-wire =0.1.0`, with pinned serde 1.0.228 and serde_json 1.0.145. Independent acceptance reviewer is assigned by the lead; this worker supplies no independent acceptance. No critic, hidden evaluation data or public solution files were consulted.

`AuthorAdapter<P: CompletionPort, R: Retainer>` implements `trame_jobs::ModelAdapter`. The adapter receives only a sealed context and chapter 17 job; its provider port receives only exact prompt bytes. No network, free-form path, provider SDK, credentials, store handle, authorization handle or tool port is part of this API. A trait is not an operating-system sandbox. The separately trusted jobs supervisor must enforce actual process/service isolation, deadlines, EOF/framing, memory, tokens, tools, global accounting, model identity and reserved verification resources. Retention and immutable response sealing must finish before either translation is exposed to the other role.

`CompletionPort::complete(&mut self, prompt: &[u8]) -> trame_jobs::Result<Vec<u8>>` is a callable, provider-neutral text completion service. Install the callable in a restricted supervised worker. It receives one `trame.author-prompt/1` UTF-8 JSON object and returns one `trame.author-completion/1` UTF-8 JSON object, at most 4 MiB each, with no Markdown or trailing content. This internal service payload is distinct from the four-byte little-endian length-prefixed `trame.job/1` / `trame.reply/1` transport; the common jobs API constructs and validates that outer transport. No live provider is called by this crate.

`Retainer::retain(kind, bytes)` is a supervisor-installed immutable durable append-only sink; an error prevents adapter success. Kinds arrive as Prompt, RawCompletion (before any response validation, including malformed text), and ValidProposal (before success returns). A service failure after the prompt still leaves that prompt; supervision must separately retain service/crash/usage records. Production retention is a host prerequisite, not fulfilled by the development example's stdout.

`prompt(&Job, &SealedContext, &ModelEvidence)` exposes exact prompt bytes for separately supervised model execution. ModelEvidence requires model, version, sampling and lineage strings. Job policy/profile/budget, exact input references and bytes, ordered ancestors and authenticated earlier questions are included. Documents also include readable `utf8`; the byte arrays retain exact identity. Only authenticated intake may create the sealed question grants. Missing authenticated question context must be caught by the intake/coordinator before calling the adapter. Neither the model nor this adapter may infer supersession from prose or a revision number.

`parse_completion(&Job, &SealedContext, raw)` exposes the same parser; callers invoking it directly must retain raw bytes first. Duplicate keys, escaped duplicate keys, unknown fields, wrong object shapes including serde sequence-as-struct coercions, missing nullable members, numeric transport violations and malformed UTF-8 fail without repair. Proposed contracts are wire-validated, bound to the exact head objective and history length, and checked by exact arithmetic over all 65,536 inputs for final u16 range. This producer validation is not an independent evaluator or prose correspondence proof.

## Model response

All seven fields are mandatory, including null values:

```json
{"format":"trame.author-completion/1","state":"proposed","contract":{"format":"um.contract/1","profile":"UM16","revision":1,"objective":"root","input":"u16","outputs":["k",0,0],"maxTicks":64,"effects":[]},"clauses":[],"diagnostics":[],"ambiguity":null,"conflict":null}
```

The empty clauses above only illustrates the field shape; a proposed response with it is invalid. `clauses` must have one `{objective: Artifact, clauses: Clause[]}` for every history entry in order. Each objective Ref must exactly match its role-local history Ref, including ancestor names. Clause spans are UTF-8 byte offsets into decoded objective text, must be nonempty and on character boundaries, cover every non-whitespace byte once, and cannot overlap. Each clause needs at least one supported claim: `domain`, `outputs.0`, `outputs.1`, `outputs.2`, `ticks`, `effects`. Claims are correspondence proposals for alignment; a source span alone does not establish a semantic implication. Profile-imposed assumptions are separately pinned by semantics/prompt evidence. Alignment still checks assertion accounting, piecewise witnesses, source correspondence, equivalent observations, and any governing prior contract.

Proposed requires the contract, complete clauses, empty diagnostics and null ambiguity/conflict. It returns exactly the chapter 17 output ports `contract`, `clauses`, mapped to `translation` (um.contract/1 bytes) and `author-clauses` (the JSON array), plus a matching framed reply. Successful `AuthorAdapter::generate` has already retained that complete proposal; jobs validates/commits it in its own fresh namespace and seals the reply last.

Question/conflict/unsupported/failure require null contract, empty clauses, nonempty diagnostics, no output artifacts. Each finding is `{code: ID, detail: nonempty string, input: u16|null, witness: granted Artifact|null}`. No forged or external witness Ref is accepted.

Question requires `ambiguity: {question: nonempty string, readings: [distinct nonempty string, distinct nonempty string]}` and null conflict. Both readings are added to the retained reply findings. Their validity as an ambiguity remains independently appraised; no reading is selected by the adapter.

Conflict requires null ambiguity and `conflict: {exclusiveLower: canonical signed i64 decimal STRING, inclusiveUpper: canonical signed i64 decimal STRING}`. The sole checked conflict language is the complete root objective `Require integer x > A and x <= B.` with canonical signed i64 A/B and A >= B. The emitted explanation uses an integer implication, not search failure. Signed strings avoid forbidden negative numeric JSON literals. Other purported contradiction proofs are unsupported and cannot become established conflicts here. Unsupported/failure require both ambiguity and conflict null; these are unresolved, not impossibility.

## Deterministic controls

`Restricted::completion(&SealedContext)` is a separate rule-based development path. Attribution must remain rules, not model generation. It parses the complete root objective using this grammar, with exact punctuation and spacing:

```text
For every u16 k, return (E, E, E) within N logical ticks.
E := k | canonical unsigned u16 decimal | add(E;E) | sub(E;E) | mul(E;E)
N := canonical decimal in 1..64
```

Expressions are parsed recursively, not matched to fixture texts or parameter values. Transport/term limits and full-domain output range are checked by the real completion parser. The shared overlap of k and decimal constants is supported independently. The entire statement explicitly uses the UM16 no-effects profile. The control also supports `Sort records by unspecified key: FIELD or FIELD.` (distinct lowercase ASCII letters/underscore identifiers), producing both readings, and the checked integer conflict grammar above. All other prose or multi-entry history is unsupported by this deterministic path; the live service path receives full history. Unsupported syntax or failed range checking never proves contradiction.

## Stdin-only development exercise

Run from the repository root:

```powershell
'{"objectiveText":"For every u16 k, return (k, 31, 0) within 60 logical ticks.","completion":null}' | cargo run --locked --offline --quiet --manifest-path implementation/author/Cargo.toml --target-dir .trame-build/author --example synthetic
```

Stdin is one closed JSON object `{objectiveText: string, completion: null|object|string}`. Null prints the exact prompt object. Supply the returned model response as an object, or as an exact UTF-8 JSON string to preserve whitespace and malformed text. String contents are passed unchanged to the real parser. Object input is reserialized; use a string for raw byte retention. The stdout `trame.author-development/1` record contains prompt, rawCompletion byte array, and proposal or parser error. The example uses a temporary Example-mode store; no caller paths are accepted. It creates no signed human intake, actual supervisor receipt, acceptance, blind-trial score or release authority. Model identity placeholders must be replaced with actual host evidence in a production service. The lead retains external development model records separately.

## Verification and limits

Tests cover parameterized deterministic arithmetic, entire input range, ambiguity readings, checked positive/negative integer interval contradictions, invalid signed encodings, changed revision/head, malformed/unknown/duplicate fields, sequence coercions, missing nullable finding members, byte span gaps/overlaps/Unicode boundaries, scoped witness rejection, raw-before-parse retention, retention failure before service invocation, and exact ordered ancestor/question context. There are no image tests. This work does not close A01/A02/A03 until alignment, nor A27 until a protected live trial. Intake's governing-contract evolution check and independent alignment remain mandatory. No CPU/latency/allocation tuning or uncertain runtime fix was undertaken.
