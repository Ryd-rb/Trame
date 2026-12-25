# Untrusted opcode proof candidates

This standalone Trame producer consumes independently supplied **problem**
and **goals** bytes. It neither selects accepted obligations nor translates
source or reads the independent obligation author's implementation. The
separate read-only derivation checker remains the only inference authority.
Nothing here proves the entire compiler, scanner, native translation, or
release eligibility. There are no checked-in generated certificates.

## Public contract and strategy

The P02 public contract selects 36 goals, in this order:

1. `ums.opcode.refinement.0`: with domain `[[Word 64]]` and no hypotheses,
   `DN(eq F(k) M(k))`, retaining separately derived source/spec expressions.
2. `ums.opcode.known.0` through `.15`: domain `[[Word 64]]`, hypothesis
   `P_i(k)`, positive conclusion `eq F(k) word8(V_i)`.
3. `ums.opcode.unknown.0`: the same domain, hypothesis `U(k)`, positive
   conclusion `eq F(k) word8(0)`.
4. `ums.opcode.coverage.0`: the same domain, no hypotheses, `DN(C_0(k))`.
5. `ums.opcode.witness.0` through `.16`: closed non-vacuity conjunctions.

Here `P_i(k) = eq k word64(K_i)`, `N_i(k) = imp P_i(k) -`,
`U_0 = +`, and `U_(i+1) = and U_i N_i`. `C_16 = U_16` and
`C_i = or P_i C_(i+1)`. Independently extracted table order also defines
`M_16 = word8(0)` and `M_i = ite P_i word8(V_i) M_(i+1)`.
`F` is the separately supplied fully substituted typed source expression,
not replaced with `M`. The candidate contains no mnemonic/key/opcode table.
The original exact source and its frozen dependencies are the obligation
producer's and owner's responsibility, not inferred from a candidate.

`DN(B) = imp (imp B -) -` has B's truth value for every admitted two-valued
Bool valuation. This semantic equivalence does **not** install a
**double-negation elimination** inference: this producer never infers B
from DN(B), and does not change any positive known/unknown/witness goal.

Candidate construction uses only existing rules:

- Closed quantifier-free witnesses get `eval` candidates; no evaluator or
  inference-checker implementation is imported or called by the producer.
- `hyp`, `andL`/`andR`, and `branch` select the supplied typed selector arms.
  A different literal guard is refuted by two key equalities, `subst`,
  closed `eval` of the literal disequality, and `impE`/`impI`. Actual literal
  inequalities and types are checked later, never assumed successful.
- `refl` and typed `subst` compose/symmetrize equalities, reducing either
  side's selector chain without equating F and M by construction.
- For coverage, suppose `not C`, derive each `not P_i` by disjunction
  introduction and implication, assemble the **exact supplied** U (including
  its initial `+`), inject U into C, derive false and discharge `not C`.
- For refinement, independently derive each case implies `eq F M`; combine
  those implications using `orE` into `C -> eq F M`. Compose that with
  `DN(C)` to derive only `DN(eq F M)`. Case lemmas use small contexts and are
  weakened only at joins, instead of carrying the full negated refinement
  through every selector step.

Syntactic memoization reuses earlier same-context candidates; it never marks
one checked. Every supplied goal ID, order, domain, hypothesis and conclusion
is retained as a root statement. The producer's schema/strategy checks are
not an independent obligation catalogue, type checker or acceptance test.
Even a false or ill-typed ground goal can produce an invalid `eval`
candidate: the independent checker must reject it. Unsupported open shapes
and exhausted limits fail rather than omit a goal, assume it, or truncate.

## Library ownership, bounds and framing

```text
r_oc_package(c, problemRaw, goalsRaw)
    -> owned refs[exactProblemCopy, exactGoalsCopy, canonicalDerivation]
r_oc_package_drop(package)
```

Inputs are borrowed, must be valid byte buffers and immutable during the
call, and remain owned by the caller. Outputs do not borrow inputs, parsers,
the temporary arena, or each other. Drop a returned package once; nil-drop
is permitted. Ordinary captured construction state is cleaned on failure.
As with the existing factories, parser/context/buffer constructors do not
provide a proven strong recoverable-OOM guarantee. Resource failure ends the
CLI; do not continue a library session after it. Fatal host writes can exit
without running normal cleanup.

The producer checks that the problem is a nonempty list whose final exact
`goals` reference binds the received goals' byte count and SHA-256. It binds
the complete received problem bytes into the derivation's `problem`
reference. It does **not** replace source references, recompute source
correspondence, or validate other files referenced by the problem. The owner
must independently validate their frozen identities and the trusted checker.

Per call: each received record is at most 4 MiB; at most 256 roots, 128
initial domain/hypothesis entries, strategy/syntax depth below 64, 8,192
proof nodes, 8,000,000 temporary arena nodes and 20,000,000 instrumented
strategy/cache visits. These are construction guards, **not** measured
allocation/time bounds or guarantees that every allowed input fits. The
unchanged native host's allocation limit and compact parser depth 128 also
apply. The work counter does not count every primitive/structural-comparison
operation. Canonical serialization is bounded to 4 MiB and must complete
before the CLI creates its output directory. Any capacity failure is a
refusal, not a smaller proof. Kernel transport/node/work budgets still need
independent replay against the actual artifact.

New derivation bytes use existing canonical atom/number/map serialization:
one ASCII space, byte-sorted map keys, shortest legal quoting, no BOM or
trailing LF. The received problem/goals are copied **unchanged**, including
any permitted alternate input spelling or framing. The P01 serializer's
special LF termination is not used for a new derivation. Source/Markdown
files use LF only. The standalone host manifest retains mandatory single-
quoted relative source paths under the existing host grammar; it is not a
new proof record. Its path-quoting requirement does not change canonical
proof serialization.
Stdout receipts have an LF terminator as process framing, not as part of a
hashed subject record.

## Standalone build and owner-run verification

Do not change any protected host manifest. Copy the exact source paths
selected by [manifest.trc](manifest.trc) into a fresh private scratch tree,
including the read-only P01 factories. Copy this manifest **only** to the
scratch tree's `bootstrap/host/tools.trc`. Freeze its ordered source closure,
separately trusted startup identity, settings and program-specific pins.
Use an absolute trusted startup path, not PowerShell's `start` alias:

```powershell
# Working directory: the private build scratch root.
& $Start build opcode_candidate $Candidate
& $Start check opcode_candidate $Candidate $CandidateInputPin
& $Start build opcode_candidate_tests $Tests
& $Start check opcode_candidate_tests $Tests $TestsInputPin
```

Check each exit immediately and retain build/check receipts. Bind each input
pin independently to its frozen ordered source closure; it is not the
product hash or Git HEAD. `$CandidateInputPin` belongs only to
`opcode_candidate`; `$TestsInputPin` belongs only to `opcode_candidate_tests`.
Changing this manifest invalidates both former input pins. No installation
or release is performed.

Run the independent obligation tool **against the original frozen source
repository**, never against the scratch tree's substituted host manifest.
Use its public `obligations emit GOALS_NEW PROBLEM_NEW` interface; this
producer takes those received files as-is. From the original repository,
with all paths below absolute, new, and in private scratch:

```powershell
& $Tests $SelectedProblem $SelectedGoals
& $Candidate $SelectedProblem $SelectedGoals $Out
& $Checker derivation (Join-Path $Out 'problem.trc') (Join-Path $Out 'goals.trc') (Join-Path $Out 'derivation.trc')
```

`$Out` must be absent with an existing private parent. Require each exit 0,
the full LF-framed `trame.proof-generation-test/1` record (`calls 9`,
`packages 5`, `refusals 4`, `status passed`, `released ~`), and the candidate
receipt (`trame.proof-generation/1`, `status candidate`, `released ~`). The
candidate receipt is **not** a proof verdict. Require the exact separate
checker result `!1 (format trame.derivation-result/1 released ~ status checked)`
and exit 0. Never infer success from process launch, partial receipt text or
this design. Coverage/refinement are open until that replay succeeds.

The test program makes five successful packages and four ordinary
changed-goal binding refusals in one process. It compares all output bytes,
mutates/drops new packages while retaining the original, checks distinct
handles/backing storage, and mutates returned subject copies to check that
inputs remain unchanged. It measures
neither allocation leaks nor OOM recovery, and is not a checker or an
injected-host-fault harness.

The owner should also batch these controls, retaining exact input/product
and checker identities, byte counts/hashes, commands, settings, start/end,
failures and timings. Do not edit frozen inputs during verification:

- Two fresh candidates must have identical derivation bytes; output problem
  and goals must equal the received files byte for byte. Independently audit
  new derivation canonical framing, all 36 exact ordered roots, full closure,
  backward references and measured byte/node counts before final replay.
- Refuse missing/extra CLI arguments, unreadable/oversized/malformed inputs,
  changed goal bytes under the original problem, wrong final reference,
  existing output directory/file, and missing/unsafe/denied parent. Retain
  sentinel bytes in preexisting paths and require them unchanged.
- Exercise late stdout failure, including final flush itself; file creation,
  zero/error/invalid-count writes, flush and close failures must give nonzero
  exit, even if a candidate receipt or complete files were already emitted.
  Short positive writes alone must be completed. An isolated fault harness
  is required; report missing injection coverage as pending, not passed.
- Independently mutate completed derivations: a closed witness, root order,
  selector/substitution premise, discharged context, or problem digest must
  reject. Missing nodes/roots and detached unused nodes must also reject.
- Independently supplied syntactically valid but unsupported strategy,
  too-large construction/output, and false/ill-typed goals must never get a
  checked verdict merely because generation succeeded. Allocation/resource
  failures have no candidate acceptance authority. Diagnose sustained delays
  with profiler/debugger evidence before requesting runtime fixes.

No build, test, public-goal generation or kernel replay was run by this
implementation task. No successful coverage/refinement verdict is claimed.
