# Guarded full PC-preservation candidates

Untrusted producer, source base `6080ea2d874b780df47a1633ca994de011b37029`.
Only this folder is owned. Frozen prior producer libraries are reused read-only;
no checker, evaluator, rule, budget or protected source is changed. P151 is not
a dependency. No derivation/verdict/receipt is imported as a theorem.

## Exact interface

The quoted-path `manifest.trc` selects:

- `pc_guarded_candidate PROBLEM GOALS NEW_OUT`
- `pc_guarded_candidate_controls PROBLEM GOALS`

Consume ONE exact independently supplied singleton per invocation. Supported
IDs, in mandatory order, are `pc-guarded-preservation-` followed by:

0. `stutter`
1. `terminal`
2. `internal-return`
3. `call`
4. `go`
5. `if-true`
6. `if-false`
7. `ordinary`

Every root keeps the exact original fifteen domains and twelve hypotheses,
including both pop laws and both independent full operational Next equations.
B is `imp G Inv(A,Snext,Tnext)`: the exact original source guard and entire
eleven-leaf invariant, including BOTH done decisions and whole quantified
live-stack relation. Both IF polarities remain distinct, even if labels match.
No target guard, reduction or successor fact is assumed. The unguarded parent,
leaf-only variants, altered contexts, guard/ID mismatch and other inputs refuse.

`model.trame` reconstructs and compares complete D/H/B, not only dimensions or
IDs. The exact Nat legality literal comes from the independent input; its
inventory/source interpretation is not supplied by producer recognition.
The final problem Artifact binds exact raw goals as `goals`. Both input files
are copied unchanged. Canonical derivation output binds the real raw problem
count/digest, has no final LF and contains the complete retained support DAG.
The output directory must be absent. Unsupported, incomplete or over-budget
construction refuses before creating it; no partial candidate is published.

## Ordinary-rule construction

The original CALL body in `call_proofs.trame` is unchanged. Its five-domain
explicit-post theorem derives saved resume legality/mapping, caller/destination
coupling, the bounded map-update push, transported target push index and every
other invariant field from a small positive packet. It is closed, specialized,
reapplied and transported to named successors inside the actual checked DAG.
The supervisor reported its P213-02 exact replay at 1,709,807 bytes, 494 reachable
nodes and 532 links. That prior report does not validate this changed package.

`case_proofs.trame` constructs the other seven branches directly, not by
projecting from an oversized attempted whole parent. A real instantiated
structural guard-transfer proof derives the target guard from current invariant
components, opcode equality and active fault/halt/IF data coupling. Each side's
actual priority tree is reduced independently, with genuine exclusions and
polarity proofs. IF tuple PCs are reduced separately on both sides.

Stutter transports the entire current invariant through both whole-state
reductions: stack, tick and all observations remain present. Other cases form
one shared, smaller context containing only positive original facts/current
components actually required by the branch, plus the two DERIVED guards.
These are proof-local hypotheses, all discharged and reapplied from original
D/H by ordinary implication/weakening rules; none is added to a root.

Under that context, each branch proves all eleven normalized explicit-post
leaves and restores tuple projections, including binder-aware stack predicates.
Internal RETURN replays Nat successor injectivity and BOTH independent pop
laws, deriving pop-depth equality, the popped related frame and narrowed stack
relation once and reusing that proof for PC/depth/restoration/stack fields.
Terminal retains both flags, outer-return, conditional output and tick; its
output selection uses explicitly replayed Nat/Word8 decisions and guarded ite
logic, not arbitrary Boolean splitting. GO, both IF arms and ordinary advance
use their original applicable edge laws. No map distributivity, supplied
post-invariant, physical state interpretation or unchecked helper is assumed.

The thin complete post-invariant is discharged/reapplied once, then both whole
state equalities transport it to the original named successors. All required
ancestors are emitted through ordinary installed rules in this same DAG.

## Accounting and controls

Limits remain 4,194,304 bytes, 32,768 retained nodes, 131,072 construction nodes
and unchanged kernel/work grants. The earlier 450 KiB CALL engineering target
is not an acceptance/refusal threshold. Exact live-ancestor renumbering and
canonical byte counting include all support, applications, D/H/B, references,
arguments, separators, roots and problem binding before output serialization.
The per-field scratch grant remains 64 KiB; incomplete or over-grant accounting
refuses without an oversized output buffer. Final emitted size must match it.

Stderr `trame.pc-guarded-generation-profile/1` retains exact rule/phase byte
attribution, arenas, nodes, links and bounded ring diagnostics. Vector order:
count, bytes, rule, references, arguments, D, H, B, syntax. CALL retains phases
40..85. Additional phases: 100 local libraries; 101 actual guard transfer;
102 thin packet; 103 unified pop proof; 110..120 individual normalized leaves;
121 complete-post discharge/reapplication; 122 independent reductions;
123 named-successor rebound; 90 final retained preflight. Existing reduction
helpers additionally mark their actual priority stages. Diagnostic input with
no specified input is `~`, never the M1 65536 sentinel printed as an input.

Controls repeat positive generation into separate owned buffers, check complete
repeatability, mutation/drop non-aliasing and accounting, then reject malformed
and missing bindings, eight deterministic randomized stale bindings and sixteen
rebound semantic/context variants. These include original parent, missing Inv,
swapped Next equations, either removed pop law, lost CALL frame coupling,
opcode-only/neighbor/target/cover guards, missing leaves, altered domains and
added decidability/target-guard premises. Rebinding preserves all non-goals
Artifacts and recomputes goals binding so refusal reaches profile selection.
Controls are not a replacement checker or proof verdict.

## Independent validation

Use a separate integration subject with this local manifest installed only as
its scratch host manifest, independently trusted startup and verifier binaries:

~~~powershell
& $Start build pc_guarded_candidate $Candidate
& $Start check pc_guarded_candidate $Candidate $CandidateInputPin
& $Start build pc_guarded_candidate_controls $Controls
& $Start check pc_guarded_candidate_controls $Controls $ControlsInputPin
# Repeat for EVERY I=0..7, each with a fresh NewOut:
& $Candidate $ProblemI $GoalsI $NewOut
& $Controls $ProblemI $GoalsI
& $Verify derivation "$NewOut/problem.trc" "$NewOut/goals.trc" "$NewOut/derivation.trc"
~~~

Use each program's own independently computed INPUT_PIN from its frozen build
receipt, not HEAD, source base, executable digest or the other program's pin.
Check every exit, preserve positive artifacts, repeat into a second fresh output
and compare exact files. Reusing an output path must refuse without modifying it.
Compare the CALL derivation with the prior pilot for unchanged input bytes.

Kernel negatives in scratch copies: mutate a retained push/pop lookup index,
Nat coefficient or saved caller field; change an IF selected polarity or one
operational reduction reference; change terminal output/flag transport; change
one final named-successor conclusion. Require rejection. Append LF to goals
without rebinding and require binding rejection. Do not overwrite positives.

No author-side build, Trame execution, lifecycle, test, fit measurement or new
kernel replay was performed. Static shape/arity/encoding inspection is not proof
validation. Every new branch remains pending exact independent replay and fit.

## OPEN

Eight separately checked guarded implications would still not be a replay of
the unchanged unguarded P138/P151 parent. That parent, P126 history induction,
finite table/actual-PC interpretation, application substitution, physical stack/
state/pointer/alias representation, native outcomes/payload/events, observation
bridge, ownership/validity, exhaustion/fault/charge/commit and progress remain
separate OPEN gates. No runtime, release or whole-compiler claim follows.
