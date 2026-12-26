# Local scalar-step proof candidate

Untrusted `!s2` candidate library/CLI for independently selected P33 local
instruction shards, including sites inside multi-block functions. It does
NOT infer reachability, skip cold code, generate obligations, check proofs,
or establish execution/whole-function correctness. No builds/tests or replay
were run by the original author. Historical authoring base:
`6080ea2d874b780df47a1633ca994de011b37029`.

The current compiler SUBJECT is the exact `compiler.trc` byte stream (33,242
bytes), SHA-256
`d2ee4b6c172ed333afaa41e7fc5d9e0fd550749c73cbf964fdca4fcc646ce487`.
This subject identity is not a candidate-program INPUT_PIN or a new validation
result. Use independently selected/regenerated obligations with their complete
current subject/dependency registration; historical input pins or receipts do
not transfer. The constructor binds the received problem/goals, not the source
relationship. Original authoring claims below remain scoped to their original
inputs. Fresh build/check, controls and kernel replay are still required.

Conversion, logical-step, shift-step and relational DIV/REM obligations also
pair with this CLI. Shared grammar/data helpers do not establish support for
every emitted sequent or import a theorem. Process every complete exact shard;
unsupported construction leaves it unresolved, never partly proved. See the
[index pairing guide](../README.md#native-select-and-scalar-family-step-pairings).

## Commands and ownership

```text
scalar_step_candidate PROBLEM GOALS NEW_DIRECTORY
scalar_step_candidate_controls PROBLEM GOALS
r_ssc_package(c, problemRaw, goalsRaw)
    -> owned refs[exactProblemCopy, exactGoalsCopy, canonicalDerivation]
r_ssc_package_drop(package)
```

Inputs are borrowed, nonnil immutable buffers. Returned package/buffers own
separate writable storage; drop once (nil-drop allowed). Exact problem and
goal bytes, including legal alternate spelling/LF, are copied unchanged.
The final problem Artifact must bind the received `goals` role, length and
SHA-256. The derivation binds the complete received problem bytes and uses
canonical compact with no final LF. Every supplied ID/sequent/root order is
retained. Missing/duplicate/unsupported goals stop the ENTIRE shard before
directory creation. No partial selection, weaker assumptions or automatic
resharding. The candidate does not check other problem-role source bytes or
an inventory absent from its two inputs.

The CLI refuses existing destinations, writes only fresh output files,
reads all three back for exact equality, and re-reads both original inputs
before its candidate receipt. Use a private quiescent directory: repeated
reads do not prove protection against a privileged path-replacement attacker.
File/stdout flush/close failures are nonzero; failed attempts may leave
unaccepted partial files in the newly created directory. Require exit 0 plus
complete `trame.proof-generation/1`, `status candidate`, `released ~`.

## Strategy and public P33 correspondence

The supplied public context has source inputs, target inputs, two Map Nat
frames, Nat index/destination; input/literal/alias correlations and frame
equality are retained exactly. The candidate supports Bool/Int/Nat/Word and
Map sorts; Word widths 8,16,32,64,128; exact decimal literals; eq/ite,
uint/sint/wrap, mathematical add/sub/mul/lt/le, and/or/imp, read/put, and
universal obligations. Width is a STATIC wrap argument, never a proof term.
No division/remainder, pointer, shifts, existential or arbitrary tuple rules.
Grammar guards are not a complete literal-range or inference checker.

Construction uses hyp/reflexive equality, typed subst congruence, symmetry
and transitivity, explicit-false elimination, conjunction projection/introduction, implication and
universal introduction, and lookup hit/unequal-key frame rules. Reverse
non-destination inequalities are derived, not silently reversed. Free
variables are lifted under subst/all binders; assumptions are never added to
selected roots. Earlier variable definitions unfold only toward strictly
older reverse indices. Input correlations may also directly relate integer
interpretations, not just Word variables. Exact-context caching shares DAG
nodes; the reused root-closure serializer prunes unused construction nodes
and renumbers all references. Arbitrary earlier-root context adaptation is
not used by this strategy.

Closed quantifier-free supported formulas receive eval CANDIDATES without
being evaluated here: only the independent kernel can decide their truth.
Open result/definedness/fault equalities are compositional congruence facts.
Guarded result/frame conjunctions and quantified non-destination lookup
facts are supported when their exact supplied predicates/correlations fit
these rules. No arithmetic solver, word approximation, oracle or checker is
implemented/imported. Different semantic lowerings requiring additional
arithmetic lemmas fail unsupported, not proved by matching operation names.

The original authoring delivery preceded the full concrete D/H/B trees and
instantiated full-shape shard catalogue. That historical limitation is not a
claim about current input availability: compatibility with ALL actually
selected shards still requires independent regeneration and complete replay.
In particular, non-equality definedness statements needing arithmetic
reasoning beyond supplied hypotheses, and alternate fault/frame encodings,
may need another explicit construction strategy. No coverage count is claimed.

## Limits, reuse and trust

Read-only dependencies: frozen selector_candidate records/candidate data
construction helpers, generator factories, and existing compact/Artifact/
container/proof-value modules. No independent P33 generator implementation,
proof inference checker or evaluator is selected. P20 files remain unchanged.
The local manifest quotes EVERY source path and is not installed anywhere.

Inherited guards: <=4 MiB each record, 1..4096 goals, <=1024 domain entries,
<=2048 hypotheses, depth <64, <=32768 construction proof/cache nodes,
8,000,000 arena nodes and separate 20,000,000 construction/proof-value work
budgets. The independent catalogue's 128 CLASS shard limit is not a goal
count and is not guessed/enforced from missing inventory here. Resource
limits never justify dropping a class/site. Registered state is cleaned on
ordinary failure; inherited constructors have no proved strong recoverable-
OOM guarantee. End/discard the process after resource failure.

## Supervisor build, replay and controls

In isolated scratch preserve exact manifest-relative source paths and copy
this manifest to scratch bootstrap/host/tools.trc ONLY. Use a separately
selected trusted startup; never change protected installations:

```text
START build scalar_step_candidate NEW_EXECUTABLE
START check scalar_step_candidate NEW_EXECUTABLE INPUT_PIN
START build scalar_step_candidate_controls NEW_CONTROLS
START check scalar_step_candidate_controls NEW_CONTROLS CONTROL_INPUT_PIN
NEW_CONTROLS PROBLEM GOALS
NEW_EXECUTABLE PROBLEM GOALS NEW_DIRECTORY
recovery-verify derivation NEW_DIRECTORY/problem.trc NEW_DIRECTORY/goals.trc NEW_DIRECTORY/derivation.trc
```

INPUT_PIN and CONTROL_INPUT_PIN are distinct program-specific receipt input
pins independently bound to actual ordered source/tool bytes, not a Git HEAD
or product digest. Retain command/settings/timing/failure evidence and exact
products. Require checker exit 0 and `trame.derivation-result/1`, status
checked, released ~. Independently validate P33 inventory before deduplication,
every cold/unsupported site, dependencies/CODE, semantic bridges, goal
completeness/nonvacuity, producer-match, and tool-source/executed-tool linkage.
Startup, compiler, host adapters and OS remain explicit trust inputs.

Controls construct four real-shard packages, compare deterministic exact
bytes, mutate separate outputs, drop/reuse packages and preserve input bytes.
Eight strict negatives cover stale binding, empty/missing/duplicate/mixed
unsupported input, division, and malformed problem/goals. Another 64
reproducible pseudorandom offset mutations toggle a goal byte without
rebinding. These are deterministic stress controls, NOT secret randomness or
cryptographic tests. Require exit 0, `trame.proof-generation-test/1`,
bindingMutations 64, packages 4, refusals 72, status passed, released ~.
Tag family, exit/kind and status must match; unrelated failures do not count.
Tagged M1 exits are preserved (invalid 4, unresolved 5); core CLI invalid/I/O
is 2, unsupported 3. Both mains check stderr flush and never print a diagnostic
tag as a core offset.

Supervisor CLI controls: missing/extra arguments, stale bindings, unsupported
late goal (destination absent), existing sentinel paths, missing/unsafe/denied
parent, changed originals/readback and write/flush/close/stdout faults.
For kernel rejection, mutate a reachable hyp index to len(H), or corrupt a
subst template's free-variable depth, retaining goals/problem/roots. The
separate checker must reject. No control or validation outcome is claimed.
