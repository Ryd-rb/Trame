# Concrete live-cell value candidates (P157)

Untrusted Trame !s2 construction of ordinary `trame.derivation/1` candidates for
unchanged P113/P132 CompactLex.lex_scalar value goals. This is supplementary to
P114-07, not a replacement, acceptance statement or completed invocation proof.
No protected source, independent obligation generator/checker, P114 module or
other candidate directory is changed. No checker, scalar evaluator, transition
interpreter, assumed successful verdict or new inference rule is implemented.

## Exact scope and status

Primary targets are the exact independently supplied singleton roots s21
(ordered-output), s22 (unicode-contract), and s41..48 (all eight witness-run
roots). Dispatch uses their formulas, not those ordinals or root IDs. Every
received root is processed in original order; an unsupported/resource-failed
root stops the WHOLE package. Original four-root fragments and aggregates are
not silently split, filtered or declared successful.

The main domain is the unchanged seven base sorts and fourteen defined State
variables. Value, Bank, Event and State sorts are structurally matched to the
public contract. H is the complete original Def and sufficient fuel. Witness H
additionally supplies its exact Word32 input equality and fuel=6. Nothing adds
readbacks, paired older banks, intermediate values, output facts or safety
hypotheses to an independent root. Desired results are conclusions to prove.

The new spine handles only final output/output-defined observations, without
binders. Roots outside that shape delegate to the frozen P114 strategy; its
limitations/refusals remain. This is useful for retaining prior fragment and
small-root controls, not a promise that another family fits. Events, low-fuel
stopping, frames, existence, uniqueness and existential completion are still
mandatory for the complete original slice. No event-family extension is claimed
in this first batch.

Owner-reported P114-07 evidence: 23/56 singleton roots replayed, plus original
fragment9, with successful lifecycle controls. P114 prefix-6 was 4,177,786 bytes
and ready-5 3,741,342 bytes. Those are PREVIOUS frozen-program measurements, not
new P157 results. Prefix-6 leaves only 16,518 bytes under the existing grant;
this implementation does not append payload proofs to that nearly-full DAG.
No local build/test/control execution or independent replay has been run for
P157. All resource fit, ten target roots, aggregate behavior and regressions
remain unvalidated until owner replay of the exact products.

## Live-cell proof method

`terms.trame` plans small internal observations:

- IP, remaining fuel, profile-fault, invocation-returned and stopped facts;
- one equality of a current-bank cell to its complete tagged Value constructor
  for each still-live key, instead of separate tag and payload assumptions;
- at RETURN, output equality to the expression actually read from slot5, and
  the output-defined field equality.

Count and intermediate output-defined observations are unnecessary for these
value roots and are not carried through every helper. Their omission changes
INTERNAL helper conclusions only. It never removes any original definition,
context, field of the actual State/Step, goal or mandatory obligation.

Liveness comes from actual later readiness expressions on each side, including
RETURN. Full prior cells are retained where needed; old unpaired banks remain
arbitrary. Initialization proves the input cell through the actual complete
ascending puts, including all uninitialized writes. Each operation is proved
against its current bank, with actual destination puts and literal-key lookup
proofs. Later reads do not consult an invented SSA environment or an assumed
successor bank.

The cell syntax template substitutes only projections of already tracked
Value constructors into the actual selected payload expression. It preserves
operators and literals, performs NO scalar arithmetic/comparison/Boolean
execution, and rejects unresolved state dependencies, missing cells, invalid
Value projections and binders. A planned term has no proof authority: the
subsequent ordinary lookup/projection/congruence/substitution derivation must
prove the entire corresponding observation. Any missing evidence is refusal.

`laws.trame` constructs a closed, typed generic priority-selection theorem:

```text
not terminal -> positive-fuel -> actual-IP-and-ready ->
eq (ite terminal old
        (ite positive-fuel (ite actual-IP-and-ready ok diagnostic) stopped)) ok
```

Its complete proof is in the SAME emitted DAG, using branch, equality
substitution and implication/universal introduction/elimination. No arbitrary
Bool split or assumed successful branch is used. Actual guards are derived
from the preceding proved observation and original sufficient-fuel premise.
Every untaken diagnostic/stopped arm remains present in the exact Step term.

Small-context transition laws prove observations on the actual successful tuple
before transporting the WHOLE observation once through the actual defining
State equality. PC literals are abstracted to typed Nat parameters in these
LOCAL laws, with real allI/allE specialization back to the exact received PCs.
This permits a single generic derivation to serve compatible source and target
shapes. Discharged hypotheses, used variables and each specialization's exact
conditional formula are checked structurally by the producer; kernel replay is
still required for inference validity. No received identity is rewritten.

The frozen Boolean Horn factory composes the fourteen actual defining equations
and the proved per-step implications. Large Def is introduced only at the final
original-context application, rather than copied into each readback proof.
Extra witness hypotheses are retained in order as implications, then applied
from the unchanged original H. Final D/H/B must match exactly.

At the observer, symbolic output facts give the independent range predicate by
checked equality transport. Literal uint/word bridges and closed witness
comparisons emit ordinary eval candidates for the separate kernel to check.
Input-dependent Word32 comparisons and Bool operations are NOT run by a local
evaluator. Ordered singleton output uses congruence; the two positive contract
implications need no Boolean excluded-middle or double-negation elimination.

## Library, packaging and ownership

Library entry: `r_cv_prove(q, domains, hypotheses, conclusion)` returns a node
index in the same factory q. It does not modify q's layout, binders or limits.
`r_cv_package(c, problemBytes, goalBytes)` borrows immutable input buffers and
returns three independently owned byte buffers (problem, goals, derivation).
`r_cv_package_drop(nil)` is permitted; consume a nonnil package once. Separate
calls own separate storage and do not borrow their input bytes.

`packaging.trame` is a thin local adaptation of the frozen P114 root loop so it
actually calls the NEW dispatcher. Existing shared emission/pruning/canonical
serialization, exact binding checks and diagnostics remain read-only. It does
not override r_sel_prove or edit any shared adapter. Problem and goals bytes are
copied EXACTLY, not re-encoded. The new derivation uses minimal legal quoting,
byte-sorted map keys, single spaces, UTF8, no BOM and NO final LF. Its artifact
reference binds the exact received problem; problem's final goals reference
must bind the exact received goal bytes. No derived proof files are checked in.

CLI:

```text
concrete_values_candidate PROBLEM GOALS NEW_DIRECTORY
concrete_values_candidate_controls PROBLEM GOALS
```

The CLI refuses an existing output path before generation. A fresh directory is
created only after complete package generation; file writes use existing checked
write/flush/close helpers, and receipt stdout is explicitly flushed. Partial
files after an I/O failure are untrusted. There is no race-hardening or general
recoverable-OOM guarantee; fatal host failure can bypass ordinary cleanup.

Controls repeat five full packages; audit root count/order/IDs/ranges; mutate
outputs and supplied buffers independently; drop/repeat calls; and exercise
missing/malformed binding, an unsupported conclusion and four deterministic
randomized goal-byte binding mutations. Expected invalid-binding refusals are
quiet. Unexpected construction failures retain diagnostics and fail controls.
Receipt remains calls12/packages5/refusals7, status passed, released~. This is
transport/lifecycle evidence, NOT an independent proof checker or leak metric.
Additional local controls cover opaque cell payload selection, missing keys,
invalid projection, binder/state rejection, final-only dispatch, reusable typed
PC abstraction/specialization and a shared closed priority theorem. They are
construction/data controls, not helper-verdict admission.

## Frozen dependencies and unchanged limits

The quoted-path manifest explicitly selects the frozen P114-07 library closure,
prior factory/data/compact helpers and these new modules. P114 CLI/controls are
NOT imported (they define their own main). In particular the persistent data
module is read-only and must retain SHA256:

```text
8164c4e290893ebf754e217bfe2848a7b1adc1cb93bd416070981eb0f33e88b4
```

Use that module INSTEAD OF the legacy r_p data definitions in an equivalent
manifest, never alongside duplicate definitions. Use its public constructors,
copies and accessors; do not mutate published child/sibling/field links or
reuse its arena outside its owning context. Keep parsers, arena/work limits and
factory ownership/lifetimes unchanged. Its persistent construction sharing does
not imply compressed wire references or shared returned byte buffers.

All grants remain installed defaults: 4 MiB records/final derivation, 32768 proof
nodes, 8,000,000 compact arena nodes, 20,000,000 construction/value work, strategy
depth64 and canonical container bound128, with existing selected-root/context
bounds. No cap, rule, binder or machine-value interpretation changes.

Failure-only stderr reuses the bounded concrete-run-profile fields: exact goals
SHA256, active ID/ordinal/root count, phase, actual arena/work/cache/proof-node
counts, retained nodes and exact wire count when completed. exact=0 is NOT a
wire-size measurement. New routine markers: 24 shared priority theorem;
25 initial law; 26 guard selection; 27 whole-observation transport; 28 spine;
29 final observer; 30 original-context application. Nested frozen helpers may
replace the latest marker with their own routine. Profiles are diagnostic
boundary samples, not runtime benchmarks or an allocation trace. No additional
growing profile record is introduced.

## Owner build/check/replay

Freeze the exact local manifest and complete selected source closure. Copy that
closure to private build scratch and this manifest to SCRATCH
bootstrap/host/tools.trc; never replace the original repository host manifest.
Every source path stays single-quoted as required by the frozen host grammar.
Use separately and independently bound program-specific INPUT_PIN values:

```powershell
& $Start build concrete_values_candidate $Candidate
& $Start check concrete_values_candidate $Candidate $CandidateInputPin
& $Start build concrete_values_candidate_controls $Controls
& $Start check concrete_values_candidate_controls $Controls $ControlsInputPin
```

Pins bind each program's actual inputs, not its product hash or Git HEAD.
Check every exit immediately. Run the generated tool against the ORIGINAL
source-repo inputs, not scratch's replacement manifest. For each admitted exact
fragment, use its own exact matching PROBLEM and GOALS (no handmade rebinding):

```powershell
& $Controls $Problem $Goals
& $Candidate $Problem $Goals $FreshOut
& $Checker derivation (Join-Path $FreshOut 'problem.trc') (Join-Path $FreshOut 'goals.trc') (Join-Path $FreshOut 'derivation.trc')
```

Require exit0 AND exact separate status checked; candidate/released~ is not a
proof verdict. First probe cheap fallback s33 and its lifecycle, then s41/s48,
s21/s22, then all s41..48. Preserve all23 P114 singleton passes and original
fragment9 as regressions; original aggregates remain separate mandatory gates.
Do not treat a successful subset or controls receipt as complete-slice closure.

Capture exact input/tool/product/source identities, commands/settings, exits,
raw stderr/stdout, byte/node/arena/work profiles and joined results. Validate
hostile changed IP, readiness/tag, current-bank dependency, destination, operand,
literal bits, output, root order/context/binder, rule premises and missing or
disconnected proof nodes using the separate checker. Preserve file/stdout
short/zero/error-write and flush/close, existing-path sentinel, unreadable input
and denied-parent controls. Unperformed injections remain open evidence gates.

Tool/kernel admission, independent source/whole-CODE binding and symbolic
translation, physical value representation, native ISA/runtime behavior,
provenance, memory/caller validity, reachability, low fuel, terminal freezing,
events/frames and existential run-completion all remain explicit gates. This
work constructs typed value candidates only; it is not compiler correctness,
whole-state safety, hardware behavior or whole-program termination.
