# GO / IF transfer proof candidates (P26)

Untrusted, standalone Trame `!s2` construction of ordinary
`trame.derivation/1` candidates from independently selected contextual
obligations. No checker, evaluator, compiler-source translation, site
selection, or machine-value interpretation is implemented here. No
independent producer/checker implementation is imported. Source subjects
remain pinned by their independent authority to compiler revision
`6080ea2d874b780df47a1633ca994de011b37029`.

## Public contract and remaining gates

The P25 public draft is sufficient for implementation. Each unique schema
emits `transfer.HASH.step`, followed by its local nonvacuity goals. With
`M = [Map Nat [Word 128]]`, step domains are `[M M]`, oldest source map S
(`[v 1]`), newest target map T (`[v 0]`). GO hypotheses contain `eq S T`;
IF additionally supplies `or (eq Sg W0) (eq Sg W1)`, **not** branch agreement.
Local operands read the incoming map at their fixed Nat alpha key. Scalar
literal bits remain exact Word128 constants; source/target terms stay
separate. No incremental successor-map update is used for payload reads.

GO compares the complete ordered payload projection. IF compares `Ps = eq
Sg W1` with `Pt = imp (eq Tg W0) -`, compares the selected destination, and
proves each ordered arm payload under its actual positive/negative source
branch hypothesis. Payload tuples retain full destination arity and each
scalar position/typecode/value tuple in the original order; omitted pointer
positions stay explicitly open. Already identical closed agreement fields
are true rather than advertised symbolic refinements.

Nonvacuity domains are `[M]`, hypotheses empty. GO is `some M (eq [v 1]
[v 0])`. IF identifies an explicit witness W with the newly bound map, and
requires canonical guard plus the requested Boolean outcome. A symbolic
witness puts the selected 0/1 word into the free base map at the source
guard key; a matching literal keeps the free map. The original base map has
depth 1 inside `some`. Only possible literal outcomes are emitted; an
impossible literal arm remains open, never credited through contradiction.
These are local witnesses conditional on reaching a site, not reachability.

All supplied roots of a complete assigned shard are processed in their
received order or the entire call fails. P25 owns source/TCODE01 parsing,
the complete selected stream, exact operands/words/labels, first-use schema
order, collision refusal, repeated-site instantiations and every cold-site
coverage row. This candidate reads only problem/goals, not a private shape
registry or reconstructed stream. Independently validate all coverage,
parts and schema subjects and their references outside this producer.

Remaining concrete gates: builds, actual assigned-shard capacity, exact
root/closure audit and separate kernel replay of `.step` and every emitted
`.nv`/`.nv-true`/`.nv-false`. Scalar embedding (zero/sign extension and bool
0/1), source/TCODE01 machine-value interpretation, pointer transport,
source-to-term correspondence, global paths and independent obligation
completeness remain explicit open bridge/trust obligations. No installed
axiom, scanner/whole-compiler/native correctness or release authority follows.

## Candidate strategy

Only ordinary installed rules are emitted:

- Ordered hypothesis selection and conjunction projection (`hyp`, `andL`,
  `andR`), reflexivity, symmetry/transitivity through typed `subst`.
- Recursive constructor congruence: a child equality comes from the exact
  incoming-value premise or another derived equality. Children are replaced
  one at a time in their original positions. Substitution predicates shift
  every outer free variable before introducing the equality witness binder.
  There is no payload sorting, map aliasing, arithmetic evaluation or
  assumption that two different incoming maps denote the same values.
- `ite` reduction with an actual positive or negative contextual guard
  (`branch`). If the target guard differs only by transported inputs,
  congruence first derives its Bool equality with an actual supplied branch
  hypothesis, then `subst` transports that hypothesis. Branch agreement is
  thus derived where possible, not inserted into the root hypotheses.
- IF guard agreement uses `orE` on the **supplied** 0/1 canonicality
  disjunction. Within each case, hypothesis equalities transport source and
  target reads to the selected word through `eq S T`. Every syntactic
  normalization is accompanied by congruence/substitution proofs; a raw
  proof mode prevents recursively assuming the normalization lemma.
- `eval` candidates cover only the bounded closed Bool/Word/Nat/Int literal,
  comparison and Boolean-selector grammar after contextual transport. No
  evaluator is called or implemented. Each such computation is checked by
  the independent kernel; false or malformed closed formulas cannot gain
  acceptance from successful generation alone.
- `proj` handles explicit tuple projections; `lookup` with a reflexive key
  premise handles reads at the exact key just updated in a witness map.
  `someI` uses the explicit witness equality supplied in the existential
  body. The witness is lowered out of that binder only if independent of
  its fresh variable; capture-avoiding opening then produces the exact
  premise. Conjunction and implication introduction preserve contexts.

Congruence supports `tuple`, `read`, `put`, `ite`, `get`, the installed
integer comparison/arithmetic and Boolean constructors, and word
interpretation/wrapping constructors. Constructor tags, operand order,
metadata and arities are preserved. Distinct atoms without an exact
contextual equality stop construction. There is no extensionality, general
store reordering, evaluator, exhaustive search or special inference rule.
Guard-source matching is a bounded syntactic strategy, not
an acceptance test; a matching strategy that cannot finish refuses instead
of assuming the missing equality. An earlier same-context candidate can be
referenced again, but is never marked checked by this program.

The independent kernel must check every node, context, type, substitution,
backward reference, root match and complete root closure. Only an exact
successful replay of the actual final artifact can establish a verdict.

## Library, ownership and limits

```text
r_tc_package(c, problemRaw, goalsRaw)
    -> owned refs[exactProblemCopy, exactGoalsCopy, canonicalDerivation]
r_tc_package_drop(package)
```

Inputs are borrowed byte buffers, immutable throughout a call. Outputs own
independent storage; they do not borrow inputs, each other, parsers or the
temporary proof arena. Nil-drop is allowed. A nonnil package is consumed
once, together with all three outputs; do not reuse/drop its handles again.
The caller retains its context and inputs. Captured state is cleaned on
ordinary refusal. Parser state is captured before driving the existing
compact parser helpers, including malformed-syntax paths. Existing
constructor allocation failures do not carry a proven strong recoverable-
OOM guarantee; do not continue a library session after resource failure.
Fatal host writes may exit without running normal cleanup.

The exact final `goals` Artifact reference must bind the received goals'
byte count and SHA-256. The new derivation's `problem` reference binds the
entire original problem bytes. Other problem roles and original source pins
must be independently validated by the owner; they are not checked here.
The original problem/goals are copied unchanged, even if they use permitted
alternate spelling. New derivations use canonical compact bytes: shortest
legal quoting, byte-sorted map keys, single spaces, no BOM or trailing LF.
Stdout receipts may be LF-framed; that LF is not a hashed subject byte.

Per call limits: 4 MiB each received record and serialized derivation;
4,096 supplied roots; 128 initial domain/hypothesis entries; strategy/syntax
depth below 64; 8,192 proof nodes; 8,000,000 temporary arena nodes;
20,000,000 instrumented strategy/cache visits. These are refusal guards,
not measured time/memory bounds or promises that every allowed input fits.
Structural comparisons and primitive work are not all counted. The native
host allocation bound and existing compact depth limit also apply. No
truncation, reduced goal set or partial proof is returned on exhaustion.
The full candidate is constructed before creating the output directory.

## Isolated build and replay (owner-run)

The local [manifest](manifest.trc) requires single-quoted relative source
paths under the host grammar, independently of ordinary proof-record
canonicalization. Copy its selected exact source closure into private build
scratch and this manifest to **scratch only** `bootstrap/host/tools.trc`.
Never change protected host wiring. Freeze all sources, startup identity,
manifest and settings. From the build scratch root, using absolute paths:

```powershell
& $Start build transfer_candidate $Candidate $CandidateInputPin
& $Start check transfer_candidate $Candidate $CandidateInputPin
& $Start build transfer_candidate_controls $Controls $ControlsInputPin
& $Start check transfer_candidate_controls $Controls $ControlsInputPin
```

Check each exit immediately. Use each program's own independently verified
INPUT_PIN for both build and check; the candidate and controls pins may differ.
Each INPUT_PIN is program-specific and bound
independently to that program's exact ordered input closure, not its product
hash or Git HEAD. Manifest/source changes invalidate the former pins.
Keep the admitted startup/compiler, host adapters and OS as explicit trust
inputs. There is no installation or release step.

The relayed obligation interface is
`transfer_obligations emit|check DEPENDENCIES_SHA256 KIND SELECTED_TCODE01 DIRECTORY`.
`KIND` is mandatory: `selected-product` means a separately supplied actual
product (byte equality does not establish origin); `reconstruction-only` means
reconstruction-only evidence, not separately supplied product evidence. There
is no implicit default or reconstruction fallback. The dependency pin and
selected-stream identity come from the independent producer/owner, never this
candidate.

Run obligation emit/check from the **original frozen subject repo root**,
not a scratch tree's replacement host manifest. Do not fetch a checker from
this manifest. With all paths absolute, and each output directory absent
under an existing private, non-concurrently-mutated parent:

```powershell
& $Controls $Problem $Goals
& $Candidate $Problem $Goals $Out
& $Checker derivation (Join-Path $Out 'problem.trc') (Join-Path $Out 'goals.trc') (Join-Path $Out 'derivation.trc')
```

Require exit 0 for each and the complete receipts: controls use
`trame.proof-generation-test/1`, `calls 12`, `packages 5`, `refusals 7`,
`status passed`, `released ~`; generation uses `trame.proof-generation/1`,
`status candidate`, `released ~`. A candidate receipt is never a checker
verdict. Require the exact separate checker result
`!1 (format trame.derivation-result/1 released ~ status checked)` and exit 0.

Controls construct five repeated packages, compare every output byte,
mutate/drop independently owned outputs, retain an original, and confirm
that mutating returned subject copies does not mutate supplied inputs.
Seven refusal probes comprise a missing library subject, malformed compact
problem, unsupported strategy conclusion and four reproducible pseudo-
random one-byte goal mutations under the original problem binding. The
pseudo-random positions use a length-seeded LCG for repeatability, not
cryptographic randomness or evidence of complete malformed-input coverage.
The unsupported probe is a synthetic local strategy call, not a selected
root or a stored artifact. These controls are not inference validation,
allocation-leak measurement, a fault-injection harness or OOM recovery tests.

Batch remaining integration controls and retain exact input/tool/product
identities, raw stdout/stderr, byte counts/hashes, commands, settings,
start/end, failures and timings before final integrated replay:

- Process the complete assigned shards with independently selected roots;
  repeat fresh generation and compare all files. Audit exact root IDs,
  D/H/B, constructor order, canonical derivation framing, byte/node counts,
  backward references, scope discharge and full root closure.
- Refuse missing/extra CLI arguments, missing/unreadable/oversized/malformed
  records, wrong final binding and unsupported atoms/constructors/budgets.
  Existing output directories/files and unsafe/missing/denied parents must
  fail without changing retained sentinel bytes. No concurrent path-race
  protection beyond existing host checks is claimed.
- Inject file creation, zero/error/invalid-count write, flush and close
  failures and stdout errors including final flush itself. Require nonzero
  exit, even with full files or candidate text already emitted. Positive
  short writes must complete. Missing isolated injection coverage stays
  pending. Partial files only in a newly created output directory have no
  authority. Do not modify the protected host to induce these failures.
- Mutate completed proofs: guard premise/polarity, map equality, operand or
  payload position, destination word, contextual variable/binder, root
  order, problem digest, missing roots/nodes or detached unused nodes must
  not acquire a checked verdict. Changed source/TCODE subjects require the
  independent producer to refuse or produce new obligations, never reuse a
  prior binding by name.

No build, test, obligation generation or independent replay was run by this
implementation task. No successful whole-shard or checked verdict is claimed.
