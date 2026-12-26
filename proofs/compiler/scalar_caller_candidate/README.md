# Scalar caller proof candidates (P135) — authoring freeze

Source base `6080ea2d874b780df47a1633ca994de011b37029`. This is an untrusted
`!s2` library/CLI/control program. **No build, execution, generation or kernel
replay has been run by this writer.** Construction scope is not a validation
claim. Only this directory is authored. No independent statement generator,
checker/inference implementation, compiler, host wiring or peer verdict is used.
Public P134 selected goals0..28 were inspected read-only under the authorized
`.trame-build/proof-p134-02/Selected/` path; no generated artifacts are checked in.

## Focused compile correction (P135-02, UNBUILT)

The coordinator reported P135-01 startup rejection at nat.trame byte8792.
Static inspection found missing closing brackets in the scc_e function and the
scc_search projection loop, not an extra final module delimiter. Both are now
closed. Quote/delimiter balance and top-level function placement were inspected
across every owned Trame source, together with the local call/parameter and
Boolean-parameter declarations. This is static review, not a compiler/typecheck,
execution or kernel replay. No proof recipe, goal or limit changed.

## Focused zero-accumulator correction (P135-03, UNRUN)

The coordinator reports P135-02 roots0..19 checked and lifecycle exit0; roots
20..25 refused at the unchanged expression mul(z0,z16). Both interval and Nat
representation planners previously chose the first literal as the multiplier,
misclassifying zero as the coefficient. They now prefer an actual right-side
16/64 coefficient; otherwise the prior left-side coefficient path remains.
Thus zero remains the multiplicand and16 the multiplier, without simplifying
or replacing the selected expression. Existing16/64 recipe and all proof/record
limits remain unchanged. The new revision has not been built or replayed.
Roots26..28 remain mandatory OPEN; no uint/wrap fact is added.

## Exact interface and scope

```text
scalar_caller_candidate PROBLEM GOALS NEW_DIRECTORY
scalar_caller_candidate_controls PROBLEM GOALS
```

`scc_package(c,problemRaw,goalsRaw)` borrows c and immutable input buffers and
returns independently owned refs of exact original problem bytes, exact original
goals bytes and compact canonical trame.derivation/1 bytes without final LF.
Drop with shared `r_sel_package_drop`, which accepts nil. No shared writable
context across concurrent packages is supported.

Every received nonempty bounded shard is attempted in its exact ordered entirety;
any construction failure refuses the whole shard before output-directory creation.
P134's mandatory singleton problems/goals must each be used with their OWN binding.
No automatic splitting, root omission, changed goal digest, selected-site rewrite,
weakened hypothesis list or relabeling of an open gate occurs. Root IDs select
finite byte-witness recipes or the Nat-order construction, not a verdict; final
constructed conclusions must equal the actual supplied B. Independent replay
must still check every root context, premise, argument and original binding.

| P134 roots | Implemented construction path; UNRUN |
|---|---|
|0 Nat nonnegative|Closed Nat induction: zero and one-step linear successor|
|1 Nat addition|Induction over second operand, someE on actual IH, successor witness, someI; outer allI|
|2 Nat order|Nested Nat induction, supplied outer IH instantiated at predecessor, orE and integer transport; no Int excluded-middle assumption|
|3/4 scales16/64|Closed power-of-two composition from the proved Nat-add lemma, doubling represented witnesses; no64-deep successor witness|
|5 byte Nat exact eq|All256 Word8 literals, exact Nat literal witness per byte, closed eval of the actual equality, someI, enum|
|6/7 byte widen/continuation|All256 exact Word8 literals, closed eval of their exact quantifier-free instances, enum|
|8 continuation Nat|Finite modular-difference witness per actual byte; guarded exact order-pair body|
|9..11 seed Nat|Finite represented subtraction witness on exact admitted leads; out-of-guard branches use closed negation, discharged guard and absurd, never a negative Nat witness|
|12 EOF continuation|Closed exact original formula, eval|
|13 hex table Nat|All256 bytes; explicit decimal/upper/lower/sentinel16 witness recipe, closed equality/bound body, enum|
|14 EOF hex|Closed exact original table formula, eval|
|15 index increment|Linear certificate from the actual successful-read inequalities; retains exact u64-maximum literal|
|16..18 UTF8 callers|Chronological interval proofs, recursive Nat sum/scale representation, derived Nat-order decisions transported through E|
|19..25 escape0..6|Same positive-polynomial construction, retaining real zero-digit existential and three decisions|
|26..28 Word32 machine terms|Attempted through generic exact order/bound construction, but symbolic uint/wrap cancellation has no supplied construction; mandatory OPEN|

Rows0..25 describe implemented inference recipes, NOT successful generation or
fit for the selected records. Any additional build, transport, inference or
resource failure remains unresolved and must be reported against its exact root.
No resource exhaustion establishes impossibility. Roots26..28 are not removed
from the mandatory inventory, replaced by mathematical range statements or
accepted on the basis of bounded operands.

## How the constructive components compose

E(a,b) is **two orders**, le(a,b) AND le(b,a), never literal eq. All arithmetic
transport uses lin; no order pair is reinterpreted as equality. The byte-to-Nat
literal equality is separately proved by each closed byte instance. SomeE
introduces a fresh Nat with exactly the opened existential body and lifted
original H; someI supplies an actual Nat expression. No final accumulator
representation, recurrence or desired decision enters a root's assumptions.

Nat nonnegativity, addition, comparison and each doubling lemma are proved in
small closed contexts once per package, then lifted/instantiated/weakened using
installed rules. Comparison's zero cases use proved Nat nonnegativity; successor
comparison uses an actual predecessor disjunction and orE, not an arbitrary
Boolean partition. Doubling scales the two directions of its previously derived
order-pair relation with exact linear coefficients2 and1.

Recursive representation is derived under the original Nat domains with EMPTY
H, before caller bounds are added. Addition introduces the represented left and
right values and a witness from the proved addition theorem, then transports
three two-order relations. Scaling introduces the represented child and a
witness from the proved16/64 theorem. These local contexts have only derived
existential bodies. The completed representation is weakened into the caller's
actual H afterward. This delays large path contexts; it does not change them.

Intervals recursively combine actual contribution bounds, independently derived
Nat nonnegativity and literal16/64 coefficients. UTF8 w2's supplied seed lower2
is retained. Every chronological product/sum bound and final Word32 numerical
ceiling is separately constructed. Decision clauses introduce a represented Nat,
apply the proved Nat order theorem against the exact threshold Nat literal and
transport each actual OR branch with the appropriate direction of E. This
preserves surrogates, overlong values and out-of-range values as decision inputs.

The finite byte recipes propose witnesses only for the public byte/table/seed
schemas. They are not a general evaluator, a second checker, execution of source
AND/OR operations, a sampled proof, or a Word32 enumeration. Each of the256 exact
instances is present in the enum certificate, with its actual original formula.

Source helpers for data/record construction, canonicalization, capture-safe
binder shift/open, and the bounded native-fuel linear-certificate factory are
reused read-only. No storage adapter or cap increase is included. Small literal
recipe arithmetic uses checked u64 sums/products and refuses overflow; symbolic
Nat operands remain unbounded and are represented by constructive theorems,
not restricted to u64 values. The supported multiplier recipes are the actual
caller16/64 cases, not a changed machine-width limit or acceptance constraint.

## Failure profile and controls

On failure stderr records the exact goal ID, construction phase, actual arena
node count, emitted proof-node count, remaining selector work, current term ID,
byte/recipe position and at most512 bytes of the canonical current subterm.
Diagnostic serialization is best-effort; the original failure is re-raised.
Phases20/30/40 identify representation, interval and generic goal construction.
The last term can be an intermediate subgoal; counters are construction-state
observations, not time, peak-memory, semantic or kernel verdicts.

Controls repeat packages and compare independent handles, buffers and bytes;
mutate/drop isolation, exact originals and no-final-LF are checked. Empty,
malformed, missing-pair, duplicate-ID and unsupported goals refuse.32 deterministic
randomized goal-byte mutations must fail the unchanged problem binding. A final
repeat checks recovery after those ordinary refusals. An unsupported baseline
cannot yield a passed controls receipt. These are construction/lifecycle controls,
not proof acceptance or allocator accounting. Process-level missing-file,
existing-output, short read/write, close/flush and allocation-fault injection
remain owner-run requirements; strong recoverable OOM cleanup is not proved by
unchanged shared modules. Abort after resource failure.

Budgets are unchanged:4MiB input/output records,4096 roots, D1024/H2048,
construction/binder depth64, selector32768 nodes, transfer8192 nodes where used,
8M arena nodes,20M selector/proof work and up to32 orders in the linear helper.
No claim is made that every actual singleton fits these ceilings. Pruning keeps
only the rooted transitive DAG and remaps backward references; that cannot rescue
construction exhaustion or emitted bytes beyond the unchanged transport bound.

## Owner build and exact replay

Stage the quoted local manifest and exact source closure in a fresh isolated
scratch tree; select it as scratch bootstrap/host/tools.trc only. Never replace
protected/installed wiring. All candidate modules retain source authority.

```powershell
& $Start build scalar_caller_candidate $Candidate
& $Start check scalar_caller_candidate $Candidate $SCALAR_CALLER_INPUT_PIN
& $Start build scalar_caller_candidate_controls $Controls
& $Start check scalar_caller_candidate_controls $Controls $SCALAR_CALLER_CONTROLS_INPUT_PIN
& $Controls $Problem $Goals
& $Candidate $Problem $Goals $Out
& $Checker derivation "$Out/problem.trc" "$Out/goals.trc" "$Out/derivation.trc"
```

Derive each INPUT_PIN from its OWN program's independently verified build receipt
and exact source/manifest/startup closure. HEAD, source-base pin, binary hash or
the other program's pin is not a substitute. Retain all exact input/tool/product
identities, settings, exits and failures. Require independent exit0 and result
`!1 (format trame.derivation-result/1 released ~ status checked)` for each claimed
root. Attempt all29 exact singleton inputs; keep unresolved roots mandatory.
No actual pin or replay/control outcome is asserted here.

Negative replay should mutate an induction successor premise/binder, existential
witness, enum instance or omit one, seed guard/base, a coefficient/direction of
E, chronological lower bound, comparison threshold, root inventory and goal bytes
against unchanged problem. Semantic mutation requires independently selected new
bindings so a byte-binding refusal is not misreported as inference rejection.

Before creating output, the entire received shard must have a candidate. The
fresh directory receives only unchanged problem.trc/goals.trc and derivation.trc;
all writes are read back, originals re-read and stdout flushed before receipt.
I/O failure may leave unaccepted partial output. Use a private quiescent parent;
these snapshots do not defeat adversarial path replacement. Other problem roles
are structurally retained, not source-authenticated by this generator.

## Mandatory source/native boundaries

P134 contract.trc and applications/capture remain independently required. These
mathematical roots do not prove AND16 lead masks, lex_hex OR16/subw16/cast/add
execution, Word32 wrapping/casts/appends, Word64 index/load correspondence,
byte_at lifetime/rights/initialization/fault/EOF effects, loop counters and CFG
edge substitutions, callee/state/native representation or physical activation.
Every UTF8 width and escape digit count retains its actual path alternatives,
including scan-before-classification fault order, zero digits, EOF, wrong closer,
seventh-digit behavior and invalid scalar inputs that still reach the scalar call.
No numerical bound implies scalar validity. P124 may use Decisions at an actual
Word32 only after the Word/CFG accumulator bridge and exact caller instantiations.
No full compiler/native Post, source equivalence, termination or release follows.
