# Operational PC proof candidate (preparatory cut)

Untrusted derivation constructors only. No kernel changes, evaluator, proof
verdict, source execution claim or cross-file proof import is supplied.
These files have not been built or replayed by this author.

## Available constructors

`nat_proofs.trame` constructs closed kernel DAGs for:

- `all a:Nat. all b:Nat. a<b or (eq(a,b) or b<a)`, where order uses
  `toZ` and equality is actual Nat equality;
- `all n:Nat. eq(n,n('0')) or some k:Nat. eq(n,succ(k))`;
- `all a:Nat. all b:Nat. eq(succ(a),succ(b)) -> eq(a,b)`.

The first uses outer induction on a and inner induction on b. Its equality
arm is transported through successor with `subst`; linear order certificates
never conclude Nat equality. Injectivity eliminates the two strict-order
arms by transporting their successor inequalities through the given equality
and deriving false. Decomposition constructs the predecessor witness
explicitly. No unrestricted Bool split occurs.

Pass the node index of the closed nonnegativity theorem constructed by
`r_dc_nonnegative` to `r_hpc_trichotomy`; pass its resulting node to
`r_hpc_injective`. These are references to actual earlier nodes in the same
DAG, not imported theorem names or hypotheses. Decomposition is independent.
All intermediate nodes remain subject to normal complete-root closure
pruning and independent kernel replay.

`prefix_proofs.trame` provides guarded induction assembly. For arbitrary
outer context C and exact invariant I, `r_hpc_prefix` accepts actual proof
nodes in C for:

- I(0);
- all k:Nat. k<h -> (I(k) -> I(succ(k))).

It constructs all k:Nat. k<=h -> I(k), retaining C unchanged. It derives
k<=h and k<h from succ(k)<=h with explicit linear certificates before
activating the current invariant and operational step. Inputs must be
proof nodes in the current DAG; it does not add either statement to H.
The context-carrier uses only exact domain extension and hypothesis
weakening. This constructor can be used again for a live stack prefix;
it does not itself assert stack relation or operational transitions.

## Read-only dependencies

Use the existing compact/data foundation, generator proof factory,
`division_candidate/division_proofs.trame`, and
`radix_chain_candidate/chain_proofs.trame`. No long helper is copied.
All paths are relative to the repository root. The frozen source base is
`6080ea2d874b780df47a1633ca994de011b37029`.

## Standalone candidate interface and limits

`manifest.trc` quotes every source path and links only existing data/proof
construction helpers, not an obligation producer, evaluator or checker.
Programs:

- `history_pc_candidate PROBLEM GOALS NEW_DIRECTORY`
- `history_pc_candidate_controls PROBLEM GOALS`

Each invocation requires one exact singleton with one of the six mandatory
public IDs, in its independently supplied problem/goal pair. The candidate
binds the raw goal bytes through the final goals Artifact, preserves both
inputs unchanged, and binds the real problem digest. A successful construction
writes those two inputs plus canonical `derivation.trc` (no final LF) into a
fresh directory. Nothing is written before the whole singleton constructs.
The receipt says candidate, never checked or released.

Constructors for `history-pc-nat-trichotomy` and
`history-pc-successor-injective` build and discharge the Nat lemmas in the
same dependency closure. The latter root retains exactly its one successor
equality hypothesis, not a supplied injectivity theorem.
`history-pc-byte-decisions` uses 256 literal cases, then the installed enum
rule and universal elimination. `history-pc-lookup-agreement` likewise
constructs all 256 literal equalities from the independently supplied two
lookup expressions. It does not evaluate these formulas locally: every
closed `eval` node must be checked by the separate kernel. Wrong lookup
contents can therefore produce a rejected candidate, never a proof verdict.
Complete generated statement and source binding must still be independently
validated; the candidate is not an authoritative profile selector.

**Operational proof remains incomplete and unvalidated.** Only the six public
expanded goals in the supplied Selected directory were read, never the
independent producer/checker implementation. Both operational IDs retain the
original complete goals and their 29-domain/eight-premise contexts.

`operational_proofs.trame` now makes a dedicated bounded attempt rather than
calling only the old structural routine. It opens the actual horizon and
invariant implications; instantiates available Nat universals at actual Nat
variables, zero and source/target PC/depth terms; projects conjunctions;
activates implications only from derived antecedents; and splits only actual
proved disjunctions. Demand-driven normalization chooses a proved ite guard
BEFORE visiting its selected arm, leaving unknown/inactive arms untouched.
It uses substitution, constructor congruence and actual tuple projections.
For a proved natural index strictly below zero it constructs nonnegativity
in the same DAG and derives the empty-live-stack contradiction by `lin`.
Closed literal formulas produce `eval` requests for the independent kernel,
not local evaluations or claimed acceptance.

For prefix alignment the attempt constructs the exact initial invariant,
constructs the exact local step, then passes those actual nodes to guarded
Nat induction. Fetched-opcode alignment may use the resulting prefix theorem
only through a temporary hypothesis that is mechanically discharged and
applied to the constructed prefix proof. No root adds this theorem to H.
The implementation still lacks a complete dedicated active terminal/opcode
case treatment and general pushed/popped stack frame construction. Either
root can therefore refuse unresolved; no partial singleton is emitted and
no primary root is weakened. Exact integration diagnostics are needed before
claiming which phase closes or blocks in execution.

Diagnostics preserve failure exits and include numeric phase 0 (CLI),
1 (problem/binding), 2 (singleton shape), 10..15 (roots 0..5), 20 (pruning),
21 (serialization). An eight-entry chronological ring retains tuples
`[stage proofNodes compactArenaValues proofWorkConsumed depth]`.
These counters use candidate-owned diagnostic storage and the linked public
proof-data arena; they never inspect host-private runtime context.
Diagnostics-only revision: both M1 and core recovery failures now first emit
a separate `trame.history-pc-generation-profile/1` stderr record, then retain
their original error record/exit path. Previously core allocation exhaustion
bypassed the M1-only ring writer. The profile uses only static borrowed text,
existing core numeric/output scratch and fixed candidate storage; neither
snapshot nor emission allocates. The 352-byte diagnostic block is reserved
at startup: the original 336-byte ring plus 16 bytes tracking the live proof
list and its availability, not extra proof capacity. No proof/work/compact
limit is changed.

On caught generation failure, before freeing the proof arena, the last
entered checkpoint is repeated with the live proof-list count, arena-value
count and work consumed at capture time. Depth and stage remain those of
the last entered checkpoint; these do not pretend to identify an unmarked
internal call inside a linked helper. `phase` names the active outer phase;
`samples` is the checkpoint serial, and `ring` retains its last eight entries
in chronological order. A failure before proof-list construction can have
an empty ring. Flush failure uses the existing direct I/O exit without
trying to allocate another error. The snapshot/output revision has not been
executed by this author; measurement remains the supervisor's next action.

Stages 30..34 are quantifier/forward rounds, 40 goal entry, 41 guarded cases,
42 equality normalization, 43 Boolean/order normalization, 44 normalization
entry, 49 unresolved leaf, 50 prefix entry, 51 local-step composition,
52 fetched alignment, 59 unresolved initial invariant. The ring is printed
only on failure, without copying D/H. No-specific-input is `~`, not 65536.

Bounds inherited by the structural attempt: 512 facts per local context,
64 goal levels, 48 normalization levels. Data compaction allows 131072
construction nodes, 32768 retained nodes and 64000000 interning comparisons.
Canonical output is limited to 4 MiB. These are refusal limits, not evidence
of measured feasibility. Shards cannot be truncated to meet them.

Controls construct repeated independently owned candidate buffers, mutate
and drop sibling buffers while retaining the original, reject eight
reproducible changed-goal bindings, malformed problem and missing goals,
check unsupported ID classification, and ensure the structural helper does
not invent unrestricted Bool excluded middle. These controls have not run.
A kernel negative control should mutate one retained linear coefficient in
a scratch Nat derivation, or a retained byte eval literal, and require
rejection; preserve the positive artifact. Appending LF to scratch goals
without changing the original problem must fail binding.

## Independent build/check and replay

Copy the frozen relative manifest closure into separate scratch. Put this
local manifest at scratch `bootstrap/host/tools.trc`, never the checkout.
Select an independently trusted startup and verifier. From scratch:

~~~powershell
& $Start build history_pc_candidate $Candidate
& $Start check history_pc_candidate $Candidate $CandidateInputPin
& $Start build history_pc_candidate_controls $Controls
& $Start check history_pc_candidate_controls $Controls $ControlsInputPin
& $Candidate $Problem $Goals $Out
& $Controls $Problem $Goals
& $Verify derivation "$Out/problem.trc" "$Out/goals.trc" "$Out/derivation.trc"
~~~

Use a separate program-specific INPUT_PIN from each independently bound
frozen source closure and build receipt. HEAD, another program's INPUT_PIN,
a product hash, a source pin or a candidate receipt is not that pin.
Check every exit and verify complete artifact bytes independently. All six
mandatory singleton shards are required; success of roots 0..3 alone is
not operational-PC preservation. No build, candidate run, control run or
kernel replay was performed by this author.

Finite table interpretation/composition, concrete PC/state linkage, branch
and terminal data coupling, return payloads, native continuation storage,
physical bounds and runtime/source refinement remain separate open gates.
Entry alignment and next-PC alignment must be derived in the final DAG,
not installed as current/next cross-PC premises.

## Evidence-directed construction revision

Supervisor P127-03 evidence reports kernel passes for singleton roots 0..3
and passing lifecycle controls. Root 4 exhausted allocation during forward
round 32: 105 proof nodes / 2733207 arena values grew to 125 / 18606079.
Root 5 refused during its initial invariant attempt. This is not a local
preservation or prefix proof verdict.

The scoped correction replaces the operational search's speculative
whole-formula substitution with sparse exact fact lookup, conjunction
assembly, equality symmetry and exact whole-Bool/negative-guard transport.
Already-known consequences are not emitted again. Global quantified table
laws are instantiated only at the actual source PC; operational laws only
at the current time; live-frame laws at the fresh stack index. A quantified
implication is emitted/applied only after its antecedent is proved. Order
guards may be matched after demand normalization, using explicit equality
substitution for both the available fact and requested guard. No antecedent
is guessed or appended as a new root premise.

An independently visible initial-normalization gap is also corrected:
after rewriting a composite key (for example the initial source PC to its
literal entry), the normalizer now revisits the resulting lookup. This
permits applying the actual entry-map equality to the rewritten key rather
than stopping at the unevaluated lookup. It is not a new table law.

These changes leave roots 0..3, public sequents, closed lemma constructors,
controls and all limits untouched. They are unvalidated until a new frozen
integration replay. Active terminal/opcode case decisions and push/pop frame
closure remain incomplete; no complete root 4/5 success is claimed.
Unresolved leaf checkpoints now distinguish strict order (61), non-strict
order (62), equality (63) and disjunction (64), without printing large terms.
The existing 49 remains the fallback unresolved shape.
