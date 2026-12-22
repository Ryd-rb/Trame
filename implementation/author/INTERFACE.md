# Author adapter

This adapter produces a proposal for independent alignment. It consumes only a chapter 17 sealed job, using the [compact successor](../../progress/0001-compact.md) and the existing model, role and authorization requirements.

## Service boundary

`AuthorAdapter<P: CompletionPort, R: Retainer>` implements `trame_jobs::ModelAdapter`. Only the exact bytes of one `trame.author-prompt/1` record reach `P::complete`. It returns one `trame.author-completion/1` record. Both require UTF-8 compact transport 1 and at most 4 MiB. The outer job and reply use the separate four-byte little-endian length prefix.

The supervisor installs a durable immutable retainer. It records Prompt before the service call, RawCompletion before parsing, and ValidProposal before success. A recording failure prevents success. Supervisors also retain service or process failure and usage, enforce total accounting, EOF, time, memory, tools, tokens and model identity, reserve verification resources and isolate both translators until both responses are sealed. The provider API grants no paths, credentials, store access or publishing capability. Production requires separate operating system or service enforcement.

`prompt` pins job, policy, budget and model lineage. Its history string contains the exact references in order. The objectives array contains each corresponding original document once, including the head. The semantics string and authenticated earlier questions also retain exact UTF-8. Decoding the strings recovers byte identities including whitespace and original escape spellings. The history grants come from authenticated intake. The service treats all document text as data. A later revision cannot silently discard earlier requirements.

## Response

All seven fields are mandatory. This complete response requests a human decision.

```text
!1 (format trame.author-completion/1 state question
    contract ~ clauses []
    diagnostics [(code intent.key detail 'Two possible sort keys' input ~ witness ~)]
    ambiguity (question 'Which key should determine the order?'
               readings ['Use timestamp' 'Use name'])
    conflict ~)
```

- `proposed` carries a validated `um.contract/1`, one clause map per objective, empty diagnostics and null ambiguity and conflict. The revision is the history length and the objective is the head id. Validation checks all 65,536 inputs for final range. The two chapter 17 ports `contract` and `clauses` produce `translation` and `author-clauses`. The latter is a standalone compact list.
- Each clause map has shape `(objective REF clauses [(start A end B claims [G ...]) ...])`. Copy the exact reference from history. Ordered nonempty half-open UTF-8 byte ranges in decoded text must have character boundaries, cover all non-whitespace once and never overlap. Claims come from `domain`, `outputs.0`, `outputs.1`, `outputs.2`, `ticks` and `effects`. Independent alignment checks the correspondence, piecewise witnesses, governing contract, timing, domain and effects.
- All other states have a null contract, empty clauses and nonempty diagnostics. Each finding requires code, detail, input and witness. The optional input is a u16 and the optional witness must match a granted Artifact. No output artifacts are produced.
- `question` includes a question and two distinct readings. Both reach the reply and the choice remains open.
- `conflict` requires the entire root objective `Require integer x > A and x <= B.` with A ≥ B. The proof record supplies `exclusiveLower` and `inclusiveUpper` as canonical signed i64 decimal strings. The checker verifies the exact source and the integer implication.
- `unsupported` and `failure` keep the run unresolved. Inapplicable ambiguity and conflict fields must always be null.

Direct callers of `parse_completion` must first retain the exact raw answer. The parser refuses duplicate decoded keys, missing nullable fields, positional substitutions, extra fields, malformed scalars, numeric overflow, invalid encoding and suffix data. No repair or alternate transport is available.

## Deterministic controls

`Restricted::completion` is a rules-only development control over a complete single root objective. It supports explicit distinct lowercase identifiers in `Sort records by unspecified key: FIELD or FIELD.`, the interval proof above and this arithmetic grammar with exact punctuation and spacing.

```text
For every u16 k, return (E, E, E) within N logical ticks.
E := k | canonical unsigned u16 decimal | add(E;E) | sub(E;E) | mul(E;E)
N := canonical decimal in 1..64
```

It declines unsupported prose and longer histories. The same completion checks apply to its recursively parsed expressions. Record this path as rules. An unsuccessful derivation leaves the objective unresolved.

## Development exercise

Run from the repository root in PowerShell.

```powershell
"!1 (objectiveText 'For every u16 k, return (k, 31, 0) within 60 logical ticks.' completion ~)" | cargo run --locked --offline --quiet --manifest-path implementation/author/Cargo.toml --target-dir .trame-build/author --example synthetic
```

Null prints the exact prompt. To exercise the parser, set completion to a compact record or to a string containing the whole response with its header. A string preserves original spelling and malformed text. A nested record is serialized canonically. The compact development report retains the prompt, raw completion text and proposal or parser error. The temporary example store has no real human identity or approval, protected trial, supervisor receipt or publication privilege. A01–A03 require alignment and A27 requires the protected trial.
