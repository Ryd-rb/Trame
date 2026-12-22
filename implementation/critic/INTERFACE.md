# Blind critic 0.1.0

Owner: sol-c-critic. Prior contributor: sol-critic. Task: critic, claim event 134. Successor: Trame 1.5, compact transport 1 under [decision 0001](../../progress/0001-compact.md). Dependencies are pinned trame-wire, trame-platform and trame-jobs 0.1.0, using `trame_wire::compact`; the lead pins current shared identities before submission. No JSON dependency or live fallback exists.

`CriticAdapter<P: CompletionPort>` implements `trame_jobs::ModelAdapter`. The completion port receives only exact prompt bytes and returns exact UTF-8 completion bytes. It receives no store, resolver, credentials or paths. A closure implementing `FnMut(&[u8]) -> trame_jobs::Result<Vec<u8>>` is sufficient. There is no provider implementation or network code.

The host must run this untrusted adapter under the chapter 17 trusted supervisor. The trait and Rust address-space separation do not enforce a sandbox. The host enforces finite wall time, memory, input/output tokens, tool limits, EOF, model identity, fresh attempts and run accounting. The common coordinator authenticates and seals role-bound outputs. The supervisor must durably retain `attempts()` including failed attempts, raw completions and exact prompts before permitting either translation to be unblinded. In-memory retention alone does not establish crash durability or actual isolation.

`prompt_bytes(job, context, profile)` accepts critic jobs with approved profile ID `um16`; contracts use the unchanged profile spelling `UM16`. It includes the complete ordered objective history, exact role-local references, prior question content, supplied semantics, job identity, model/family/sampling evidence, response shape and caller-pinned prompt revision (development revision `critic-prompt-compact-1`). Compact grammar supersedes the frozen semantics' historical serialization notation without changing its semantic requirements. The context must come from authenticated intake. The generic development port uses explicitly labeled examples and cannot establish authenticated intake.

`parse_completion(job, context, bytes)` rejects malformed records without repair. The response is one unframed ordinary compact record, with no Markdown, and exactly these required fields:

```text
!1 (format trame.critic-response/1 state proposed
 contract (format um.contract/1 profile UM16 revision 1
  objective development-0 input u16 outputs [k 19 3] maxTicks 16 effects [])
 clauses [(objective (name objective bytes 123 sha256 REPLACE_WITH_EXACT_PROMPT_REFERENCE)
  clauses [(start 0 end 70 claims [/input /outputs /maxTicks /effects])])]
 challenges [(actor critic claim /outputs method expectation
  witness '!1 (k 0 outputs [0 19 3] maxTicks 16)'
  finding 'Ordered boundary expectation.')]
 diagnostics [])
```

The illustrative reference and end offset above are placeholders, not executable fixtures. Copy exact references and compute exact UTF-8 offsets from each prompt. Every historical objective has exactly one map in history order. Spans are ordered, non-overlapping, nonempty, at character boundaries and cover every non-whitespace character. Claims resolve to `/input`, `/outputs`, `/outputs/0`, `/outputs/1`, `/outputs/2`, `/maxTicks`, `/effects`, or `profile.um16`. The map checks coverage and pointer validity; it cannot prove the natural-language interpretation is correct.

Proposed responses have a complete total contract, all maps, nonempty challenges and empty diagnostics. Each challenge witness is a string containing a complete ordinary compact record with exactly `k`, `outputs`, `maxTicks` as named fields; a positional array is invalid. The independent mathematical evaluator checks all 65,536 inputs and validates each challenge's ordered results and exact bound. Each declared piecewise arm needs a concrete challenge witness. Unreachable arms are legal contract syntax, but resolving their purpose is outside this adapter: return `unsupported`, retain the terms and report the missing support as unresolved. A proposed answer without sufficient witnesses fails validation; it does not establish contradiction.

Other states are `question`, `conflict`, `unsupported`, `failure`. They require `contract ~`, `clauses []`, `challenges []`, and nonempty diagnostics, each containing explicit `code`, nonempty `detail`, `input` (u16 or `~`), `witness` (an already granted Artifact or `~`). All simultaneous diagnostics are retained. Conflict is an untrusted proposal for independent checking. Model refusal or failed search cannot prove impossibility. Unknown fields, duplicate decoded keys, missing nullable fields, arrays coerced into structs, invalid integers and unknown versions are rejected, including inside the embedded witness string.

Every live text boundary uses the sole shared compact codec, including development stdin/stdout, prompt, completion, witness, contract, clauses, challenges and the length-prefixed reply. Ordinary records start with exact `!1 ` and one value: named maps `(key value ...)`, ordered sequences `[value ...]`, `+`/`-`/`~`, unsigned decimal u64 or strings. Bare strings match `[A-Za-z_.$/@][A-Za-z0-9_.$/@:+-]*`; others are single-quoted with only `\\`, `\'`, `\n`, `\t`, `\r`, `\u{H}` escapes (1–6 hex digits, Unicode scalar). Quoted literal C0 controls, DEL, quote and backslash must be escaped. Space, tab, LF or CR separates adjacent items; container/root edges may contain these separators. No commas, comments, BOM, invalid UTF-8, unsigned overflow, implicit values, normalization, trailing records or alternate transport. Decoded keys are unique at every depth. Limit: 4 MiB inclusive, 128 open containers. Machine output sorts keys by decoded UTF-8 bytes with one space and no final newline. Legal alternate input spellings remain exact in retained raw attempts; artifacts bind newly encoded output bytes. Contract expression grammar remains chapter 02, with compact `[add E E]`, `[sub E E]`, `[mul E E]`, `[if P E E]`, predicates `[le E E]`, `[lt E E]`, `[eq E E]`, 255 nodes total and 32 nodes per root-to-leaf path. No cast or wrap is introduced.

Outputs map `contract` to `independent` (`um.contract/1`), `clauses` to `critic-clauses` (the ClauseHistory array), and `challenges` to `challenge-log` (the wire Challenge array). The adapter constructs a framed `trame.reply/1` bound to the exact job. Every successful Attempt retains these output bytes as well as the raw completion. Use the common coordinator's accepted reply to commit them. Never unblind directly from an unvalidated model response.

`Expectation` and `compare_contracts` implement mathematical integer semantics independently of the wire evaluator; the wire library still validates transport and contract grammar. Comparisons detect ordered output differences over the entire input domain and exact tick-bound differences. Input/effect/profile grammar is validated before comparison. Call comparison only after sealing both readings; this library has no author input port.

`RestrictedControl` is an explicitly deterministic development adapter, with no model authorship claim. It independently parses these bounded grammars:

```text
For every u16 k, return (E,E,E). Finish within T logical ticks.
For every u16 k, if k OP N return (E,E,E); otherwise return (E,E,E). Finish within T logical ticks.
For every u16 k, return (A, A, A) within T logical ticks.
Sort records by unspecified key (NAME or NAME).
Require integer x > N and x <= N.
```

In the first two forms, E is `k`, a u16 decimal constant, or two atoms joined by `+`, `-`, `*`; atoms are `k` or u16 constants. Operators have no implicit precedence. OP is `<`, `<=`, `==`; N is any u16 constant; T is 1..64. Triple components permit surrounding whitespace. In the common third form A is only `k` or a u16 constant. Names in the ambiguity grammar must be nonempty and distinct. The integer conflict grammar parses independent lower/upper constants; lower >= upper produces a mechanically checked conflict proposal. A satisfiable interval stays unsupported, not impossible. Unknown prose and clarification history stay unsupported. No fixture lookup, author artifact or reference oracle participates.

The example pins the exact compact [UM16 semantics](../profile/um16.trc). The frozen chapter includes a worked solution and must never be supplied to a model. Production services must install the approved semantics out of band and verify the job binding before granting access.

Run the stdin-only non-scored example from the repository root.

```powershell
$request = "!1 (objectiveText 'For every u16 k, return (k, 19, 3) within 16 logical ticks.' completion ~)"
$request | cargo run --locked --offline --quiet --manifest-path implementation/critic/Cargo.toml --target-dir .trame-build/critic --example port
```

The exact prompt is stdout. To replay a separately obtained completion, provide the identical `objectiveText` and set `completion` to a string containing the exact raw model compact record, preserving spacing and line endings. Stdout reports `developmentOnly`, `accepted`, and retained `attempts`. The example accepts no paths and never contacts a model. Its generic model metadata explicitly requires the trusted supervisor to retain actual model lineage/settings separately. These examples and shared-workspace worker tests have no live blind trial, independent review, release or scoring authority.
