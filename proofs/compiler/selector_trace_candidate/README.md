# Whole pure selector trace proof candidate

P38 untrusted standalone `!s2` construction, not a checker or evaluator.
Frozen source base: `6080ea2d874b780df47a1633ca994de011b37029`.
No protected source changes, peer/generator imports, trusted rules or release
authority. This worker has not built, run, measured or replayed these files.

## Exact public shard contract

One eligible function per shard, exactly two ordered roots `f<N>.total`,
`f<N>.unique`. D contains only interleaved typed input pairs S0,T0,S1,T1,...;
paired sorts match. H contains exactly their equalities in oldest-pair order,
with the corresponding exact de Bruijn depths. There are no result variables,
register hypotheses, assumed output equations or assumed trace match.

The nonempty source tuple L and target tuple R are the independent producer's
fully substituted trees: every step result, including unused results, then
all returned values in order. Separate recursive inlining and typed uses are
the independent source-to-tree boundary. T is the complete ordered Tuple sort.
The candidate checks that the two received formulas are exactly:

```text
total  = some T (and (eq v0 lift1(L)) (eq v0 lift1(R)))
unique = all T (all T
           (imp (and (eq v1 lift2(L)) (eq v0 lift2(R))) (eq v1 v0)))
```

The notation above is explanatory, not an alternate input format. Actual
records use the installed compact grammar. The source expression may use
only source input variables; missing/out-of-scope symbols reject. Replacing
all source inputs with their paired target variables must produce the exact
received target tuple, including every repeated operand and observable.
Changed target constants, missing trace entries or reordered results are not
accepted as equivalent. No evaluation or convenient rewrite repairs a target.

Nonemptiness is enforced for trace tuple and Tuple sort. Supported public
pure terms are Bool constants, variables, exact z/n/word literal data,
uint/sint/wrap, succ/toZ, eq/lt/le/add/sub/mul, and/or/imp, ite, tuple and get.
Unknown symbols, map effects, quantifiers or binders inside trace trees reject
rather than being silently generalized. The lift/replacement constructors
operate only on this binder-free expression grammar; the known outer proof
binders are built explicitly. Literal meaning and all exact term types remain
obligations of the separately trusted kernel, not a new local type/evaluation
oracle. Input sorts are Bool/Nat/Int/Word or bounded nonempty Tuple sorts.

## Proposed derivation

Start with `L=L`. For each input pair, emit its exact `hyp` and a contextual
`subst` on the **whole tuple**. The substitution predicate lifts L and the
current tuple by one, replacing every occurrence of that source variable
with its fresh depth-zero placeholder. Repeated operands are replaced
simultaneously. All other variables shift, so nested lifted expressions do
not capture the placeholder. The final tuple must equal R structurally.
Even an unused input equality is consumed by its valid constant-context
substitution; no emitted proof nodes are intentionally orphaned.

Existence chooses the actual source tuple L as witness. Pair reflexivity
`L=L` with the derived `L=R` using `andI`, then `someI`. This is a concrete
witness with no assumed result equation, not an implication from an
unrealizable trace-match premise.

Uniqueness reuses `L=R` after two `lift` steps. Under precisely the stated
trace-equation conjunction, `hyp`/`andL`/`andR` expose the two trace values.
Contextual substitution converts the source trace equation to equality with
R, derives symmetry of the target equation using reflexivity/substitution,
and composes them by substitution. `impI` discharges only that conjunction;
two `allI` nodes discharge only the fresh trace variables. The original input
relations remain unchanged. No general result equality is assumed.

For n input pairs the construction proposes `16+2*n` nodes and two roots:
`1+2*n` congruence nodes, two existence nodes, thirteen uniqueness nodes.
This describes construction, not checker acceptance. Read-only P01 factories
provide literals/sequents/node records; their byte proof package and legacy
LF serializer are not called. No inference/checker/evaluator modules enter
the standalone manifest.

## Ownership, binding and files

```text
r_st_candidate(c, problemRaw, goalsRaw) -> owned derivationRaw
selector_trace_candidate.exe PROBLEM GOALS NEW_DIRECTORY
selector_trace_candidate_controls.exe PROBLEM GOALS
```

Inputs are borrowed, preserved exactly and never consumed. Output is fresh
owned storage; caller drops it. Completed parsers, proof storage, digests and
serialization buffers are cleaned on ordinary raised failures. Partial
allocation failures inside reused constructors retain their foundation's
behavior; exhaustive allocation-fault cleanup has not been demonstrated.

The problem allows 1..512 distinct ordered artifact roles, excludes circular
problem/derivation/verdict roles and premature goals, and must end with the
exact received goals length/computed digest. The new derivation computes its
problem reference from the original full problem bytes. No supplied hashes,
proof material or verdicts are accepted as CLI arguments. Other referenced
subjects are not reopened/authenticated here: the independent extractor and
integration owner bind those source/tool/metadata identities.

Only after complete generation does a fresh directory receive unchanged
`problem.trc`, unchanged `goals.trc`, canonical `derivation.trc`. New proof
records have minimal legal quoting, byte-sorted keys, single separators,
no trailing LF. Process receipts have LF framing, `status candidate` and
`released ~`. File writes/flush/close and stdout completion errors are fatal
to the run. Partial output is not an accepted candidate. Existing files are
never overwritten, and this tool does not delete leftovers.

Bounds: 256 KiB problem, 4 MiB goals/derivation, exactly two goals, at most
64 typed input pairs, trace/sort arity 1..128, Tuple sort nesting <=16,
expression depth <=100, 4,000,000 arena data values. Compact depth 128 and
host memory limits still apply. The local controls reserve four bytes below
the problem cap for legal-whitespace variants. Over-budget cases must remain
explicitly open in the independent inventory; no function, intermediate,
return, hypothesis or hard case may be pruned to fit a shard. These limits
are not measured runtime or peak-memory claims.

## Build and independent replay

Freeze source, quoted-path manifest, complete ordered dependency closure,
startup identity and settings. Copy the manifest-selected relative files to
a separate private scratch tree, with this standalone manifest only at its
`bootstrap/host/tools.trc`. Never replace the original source manifest.
The host grammar requires quotes around every relative `.trame` path;
this is separate from generated proof-record canonicalization. Each program
selects its own command entry. No embedded self-pins. From the scratch root,
use the absolute separately trusted startup executable, not PowerShell's
`start` alias:

```powershell
& $Start build selector_trace_candidate $Candidate
& $Start check selector_trace_candidate $Candidate $CandidateInputPin
& $Start build selector_trace_candidate_controls $Controls
& $Start check selector_trace_candidate_controls $Controls $ControlsInputPin
```

Check every exit immediately. Each check needs its own program-specific
**input pin**, obtained from its build receipt and independently bound to
the frozen manifest/ordered-source closure, not the product digest or the
other program's pin. The independent obligation emitter must run against the
original source repo, not scratch's replacement manifest. Use its supplied
per-function public problem/goals exactly, preserving every inventory entry:

```text
selector_trace_candidate.exe SHARD/problem.trc SHARD/goals.trc NEW_CANDIDATE_DIRECTORY
selector_trace_candidate_controls.exe SHARD/problem.trc SHARD/goals.trc
recovery-verify derivation CANDIDATE/problem.trc CANDIDATE/goals.trc CANDIDATE/derivation.trc
```

Require complete receipts, every exit status, exact final artifact identities
and separate checker result `format trame.derivation-result/1`,
`status checked`, `released ~`. A build/control/candidate receipt is not
proof acceptance. No private generated proof artifacts are checked in.

## Controls and unverified evidence requirements

Local controls exercise external public input repeatability, nonshared output
handles, mutation/drop isolation, no final LF, missing binding, malformed and
unsupported freshly bound goal records, and successful recovery after input
failures. A local positive data fixture has a selector with repeated operands
and a returned operand, requiring correct single/double lifting over the
whole nonempty tuple. A second positive fixture covers 128 components in
both tuple terms and their Tuple sort, preserving every component through
the witness and uniqueness construction. The matching projection-index
limit is 0..127; input-pair, nesting, file and storage caps are unchanged.
Four freshly bound negative fixtures change a target
observable, insert a missing symbol, empty the trace Tuple, or use the wrong
source-variable depth. Synthetic minimal problem references in these controls
carry no source authority. They are data controls, not an independent oracle.

Three legal-whitespace problem variants use reproducible input-seeded
pseudorandom choices (not security randomness); their derivations must differ
because received problem identity differs. The final original generation must
still reproduce the original output. No control evaluates or accepts proof
steps. External integration must additionally cover:

* Missing/extra arguments, missing/malformed/oversized inputs; no output
  directory on input rejection. Existing directory/file sentinels must be
  unchanged. Unsafe/reparse paths and missing parents fail safely.
* Randomized well-typed public trees with repeated operands, all eligible
  input types, no-input constant functions, nested/lifted selectors, all
  observable positions, and unused intermediates retained by the extractor.
* Freshly rebound wrong targets, reordered/dropped trace elements, missing
  symbols, empty Tuple, out-of-scope variables, altered sorts, missing or
  additional input/result hypotheses, incorrect outer quantifier structure,
  wrong ordinal/root order, and capture at existential/universal depths.
* Separate checker refusal of wrong hyp/subst premise, shifted variable or
  substitution predicate, wrong witness, missing andI/impI/allI step, assumed
  result equation, stale reference, wrong root or context, and orphan node.
* Two fresh positive destinations, exact original subject copies, identical
  canonical derivations and independent replay of both exact final products.
  Old derivations must reject against changed exact problem bytes; newly
  generated variants must replay those exact changed subjects instead.
* Isolated file creation/write/flush/close, zero/error/invalid-count stdout
  write and final flush faults; allocation failure at each owned lifecycle
  boundary. Short positive writes must complete. Preserve failed subjects,
  diagnostics and private leftovers, but never accept partial output.

No above campaign has been run by this worker. Integration must retain actual
commands, frozen input/tool identity, status and diagnostics, and recheck exact
final artifacts after fixes. The independent source-to-tree bridge, complete
function eligibility/open inventory, typed semantics, kernel/checker and
host/startup remain explicit trust/unfinished gates. This work proves no
execution, fault, allocation, timing/cost, whole-compiler or release claim.
