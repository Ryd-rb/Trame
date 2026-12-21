# 07. Agent interchange and release protocol

M1 uses a file protocol so independently implemented workers can join without a shared compiler library. The [JSON Schema](../interfaces/um1.schema.json) defines the six top-level object shapes. Additional semantic checks below are mandatory. Field names, including camel-case names, and all string tags are case-sensitive. Storage details are local and replaceable. The wire version is 1.

## Transport

Use UTF-8 JSON with no byte order mark, duplicate object keys, invalid Unicode scalars, unrecognized fields or trailing non-whitespace. Numbers in this interface are unsigned integer literals in decimal with no leading zeros except zero itself. Permit only values within the declared field range. Parse integers exactly. Reject excess depth before recursive processing. A pilot receiver supports at least 1 MiB per objective, 4 MiB per ordinary record and nesting depth 128. Large replay streams are separate binary attachments. Resource exhaustion is unresolved. The numerical benchmarking tool has a separate input format.

An Artifact binds a role-local ASCII name, the exact byte count and the lowercase SHA-256 digest of those bytes. The coordinator stores the immutable bytes and their provenance. Fetch by registered reference from the run's approved artifact set. Do not follow a path or URL supplied in a prompt. Recompute lengths and digests before each independent read. Two different encodings have different identities even if semantically equal. Use standard library hashing. A digest identifies bytes. Authority comes from the authenticated role and the write policy of the coordinator's store. A submitted JSON field cannot authorize release.

Keep the six record kinds separate from private artifacts. Require the exact tag for each input port. Old decoders must refuse unsupported versions. A migration records its source, resulting bytes, converter and proof of unchanged meaning. Retain the old record.

| Record | Producer | Required cross-check |
|---|---|---|
| Objective | Human intake | Preserve exact text. Match origin to the intake channel. Resolve a unique parent history without a cycle. An example can never authorize a real release. |
| Contract | Specification agent | Bind objective ID and revision to the immutable snapshot. Validate the expression grammar, all results, effect set and tick bound. |
| Program | Builder or pass worker | Validate every operand and control successor using chapter 02. M1 exchanges program records for the first four stages. |
| Review | Independent critic and coordinator | Bind the exact contract, objective, independent translation, challenge log and clause map. Verify isolation and the alignment result. |
| Request | Coordinator | Rebuild all subject references, require the exact seven ordered stage records and validate the model and evidence inventory. |
| Verdict | Independent checker | Recompute all checks from immutable inputs. Only the checker can issue an eligible verdict. The publisher separately enforces matching release identity. |

### Supporting objects

These attachments have fixed semantics in M1. Use UTF-8 JSON unless a binary representation is specified. Any ID must resolve unambiguously within the referenced run.

- `history` is an ordered JSON array of Objective references from the original root through the current objective. The first has null parent, each next record names the previous ID. Bind human clarifications and the questions that elicited them to the intake log. Preserve the old terms unless the human explicitly supersedes them. A new ID alone does not weaken a guarantee.
- In Review, `independent` references the critic's independently derived Contract. Interpret `start` inclusive and `end` exclusive as byte positions into the current decoded objective text encoded as UTF-8, excluding JSON quotes. Require valid character boundaries and start < end. Claims are pointers to formal clauses or profile rules. Track mappings for earlier clauses separately in the history log. Compare both contracts extensionally and cross-check non-result constraints even if both pass the public examples.
- `challengeLog` is an ordered list of review records with fields `actor, claim, method, witness, finding`. All are strings. An empty witness is allowed when narrative evidence is supplied. Include competing interpretations, rejected mutations and the resolution of each conflict. The release checker inspects only aligned requests. A pre-build stop can use a diagnostic event without a candidate or complete Review.
- `model` references the fixed profile description and its revision. In the first integration run use the exact chapter 02 file plus the profile constants recorded in `tools`. The checker uses its installed semantics and allowlisted model identity. A worker cannot redefine an opcode in an attachment.
- `tools` records immutable references to compiler, generator adapter, runner, proof checker and environment configuration plus model versions, budgets, prompts, seeds and effective permissions. Use a JSON object with these named sections `compiler, generator, runner, checker, environment, policy`, each an Artifact. Keep any credentials outside artifacts.
- Use exactly one record for each stage in the sequence `source preopt postopt target binary circuit faults`. For M1 the first five have a non-null artifact and null exclusion. Binary is raw UM16 bytes. Circuit and faults each have a null artifact and a nonempty profile-specific exclusion matching chapter 05. Reject substitutions even if shaped correctly. An unmodeled required target is blocked.
- `evidence` enumerates immutable references for the generator log, independent challenge results, derivations and tests. The release checker may reconstruct a full finite derivation from the subjects. It never trusts a coverage total. M1 requires the roles `generation-log`, `challenge-results` and `test-plan` as the minimum named attachments. Each role binds exactly one Artifact using the role as its name. Verdict.checker must match tools.checker. Include the actor log and actual budgets, rejected variants with reproducible witnesses, and test-plan domain 0..65535 plus the seven stage dispositions. An empty or missing attachment cannot satisfy a role.

## Replay representation

A StageResult summarizes a replay with a separate immutable stream. Decode a complete M1 stream as exactly 65,536 records in ascending k with no padding or trailing data. All two-byte fields are unsigned little-endian.

| Field | Width | Rule |
|---|---:|---|
| k | 2 | Must equal the zero-based record index |
| result | 6 | Three u16 components in order |
| ticks | 1 | Between 1 and 64 |
| steps | 2 times ticks | Each pair is PC and outcome tag, one pair per logical instruction |

Use tags 0 for next, 1 for a zero branch, 2 for a nonzero branch, 3 for a jump and 4 for ret. Only the last tag may be 4 and it must be 4. Replay the instruction itself to establish the correct label. The stream is deterministic and regenerable. A checker may store it losslessly compressed if the reference identifies the uncompressed bytes.

StageResult `instructions` counts program words, `inputs` distinct completed inputs, `maxTicks` the maximum observed and `paths` distinct sequences of (PC,tag). `edges` is the full nonterminal inventory sorted by PC then numeric tag, with execution count and smallest witness or null. Ret sites are tracked by the terminal tags. A reachable branch to fallthrough still has two labeled edges. Full counts must agree with the stream and the independent decoder.

## State machine and publication

```mermaid
flowchart TD
  A[Record objective] --> B[Blind formalizations]
  B --> C{Meaning resolved?}
  C -->|Ambiguous| D[Ask human]
  C -->|Contradictory| E[Stop with witness]
  C -->|Yes| F[Freeze contract]
  F --> G[Generate private candidate]
  G --> H[Check all subjects]
  H -->|Repairable| I{Budget left?}
  I -->|Yes| G
  I -->|No| J[Unresolved]
  H -->|All checks closed| K[Independent replay]
  K -->|Mismatch| L[Block and diagnose]
  K -->|Match| M[Publish exact bytes and evidence]
```

A frozen request binds one verification attempt. Revisions and retries receive fresh identities. A diagnostic contains a stable lowercase code, human-readable detail and a required input field set to null when no input is available. For example, `contract.result` carries the smallest failing k, expected triple, observed triple and stage. Other initial codes include `intent.ambiguous`, `intent.contradiction`, `review.missing`, `subject.mismatch`, `coverage.dead`, `coverage.gap`, `ticks.exceeded` and `proof.open`. Before a Request exists use the same diagnostics in a stop event with objective reference, status and diagnostic array.

An eligible verdict requires five complete StageResults in the same order, all references resolved, all intents and checks satisfied, and no outstanding diagnostics. In that case `released` names the exact binary Artifact approved for publication. Otherwise it must be null. The publisher checks the verdict against the current immutable request and authenticated checker. Apply [the admission protocol](18-packages.md), including private scoring and both stop controls for a trial, before the atomic installation. On cancellation, publication failure or any mismatch, no partial success is visible. The program image contains no mandatory verifier, trace buffer or proof payload.

The command is `tramec`. An M1 Trame source file has extension `.trame` and stores a Program object. Other profiles have distinct root tags and decoders. Archive a generated candidate as an immutable subject in the private store. The following local commands are implementation contracts. The included Node utilities are fixture tests, separate from these future commands.

| Proposed command | Success | Non-success |
|---|---|---|
| `tramec build OBJECTIVE --profile UM16 --out DIR` | Run the complete autonomous pipeline, write approved bytes and evidence as one package | Return only diagnostics and a run reference |
| `tramec replay PACKAGE` | Reconstruct the entire decision without a model session | Name the first mismatch or missing dependency |
| `tramec run PACKAGE K` | Validate package and input, print a JSON triple plus logical ticks | Refuse unauthenticated, altered or out-of-range input |
| `tramec analyze RUN --scope SCOPE --out REPORT` | Produce a scoped analysis under the M1+ companion protocol | Withhold unsupported claims and return diagnostics |
| `tramec explain RUN` | Render scoped claims, costs, unresolved items and smallest known witnesses | Identify missing records |

Exit codes for build or replay are 0 for success, 2 for a human question, 3 for an objective contradiction, 4 for invalid evidence or failed checks, 5 for unresolved or unsupported work and 6 for internal or storage failure. Never return success merely because a local candidate exists. Hardware-specific evidence or UM-S changes require a new protocol profile. Version 1 accepts UM16 only.

## External analysis interface

The [scope companion](../interfaces/scope.schema.json) declares proposed bindings. Resolve each named Artifact against the immutable run store. The composition record describes source precedence, typed correlations and the final argument mapping. The enforcement record must identify a checked capture or dispatcher. A declaration alone proves no invariant. [Chapter 10](10-external-inputs.md) specifies how to validate the evidence. Keep these records separate from the version 1 Request. The separate [specialization request and verdict](18-packages.md) define the production extension. The [public exchange](16-m1-exchange.md) binds every ordinary M1 role and shows the mandatory rejection of an example.
