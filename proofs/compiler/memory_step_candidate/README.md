# Untrusted memory-step proof candidate

Prior authoring metadata below is historical. Refreshed obligations for the
current fixed stream-enabled compiler selection require full independent
re-pinning, regeneration, controls and kernel replay; prior artifacts or results
do not transfer to that selection. No new validation is claimed here.

Standalone Trame `!s2` producer for independently selected P52 goals.
Compiler source base: `6080ea2d874b780df47a1633ca994de011b37029`.
No builds/tests, proof replay or generated artifacts were run/created here.
Only this directory is owned; P34/P20 helpers are reused READ-ONLY, never P45.

## Exact-byte interface

```text
memory_step_candidate PROBLEM GOALS NEW_DIRECTORY
memory_step_candidate_controls PROBLEM GOALS
r_msc_package(c, problemRaw, goalsRaw)
    -> owned refs[exactProblemCopy, exactGoalsCopy, canonicalDerivation]
r_msc_package_drop(package)
```

Inputs are borrowed, nonnil immutable buffers. Returned package/buffers own
separate writable storage; drop once (nil-drop allowed). The final problem
Artifact must bind EXACT received goals bytes/count/SHA-256 under `goals`.
Every other role remains untouched. The derivation binds complete received
problem bytes; problem/goals spelling/LF are copied unchanged. New derivation
is canonical compact without final LF. IDs, D, ordered H, B and root order
are preserved. Missing/duplicate/unsupported goals stop the ENTIRE shard
before directory creation, with no weaker assumptions or automatic filtering.

Fresh files only. The CLI reads all three outputs back and rereads original
inputs before its candidate-only receipt. Require exit 0 AND complete
trame.proof-generation/1, status candidate, released ~, plus stdout flush.
Private quiescent parents are required; repeated snapshots do not establish
protection against privileged path replacement. Failed I/O may leave
unaccepted partial files in the newly created directory. Tagged M1 exits
4/5 remain tagged exits; core invalid/I/O is 2, unsupported 3. Both mains
check stderr flush. Context/allocator constructors have no proved strong
recoverable-resource guarantee; discard the process after resource failure.

## Public schema and proof strategy

P52 supplies defined-fault/effects-frame goals and explicit wide-class
readback roots, default ONE root per independently bound shard. D contains source/target state pairs,
arbitrary Int index and destination base, plus paired Word8 STORE payloads.
State fields are offset/length/address Int, live/aligned/ordinary-valid Bool,
data and bank Map Int Word8, initialized Map Int Bool, permission Map Int Int,
and scale Int. H supplies exact corresponding input/payload equalities and
positive source scale, not successful access or other safety assumptions.

`.defined-fault` compares independently built definedness, its negation and
ordered Int reasons. `.effects-frame`, under the supplied and(ds,dt), contains
balanced equalities for data/init/bank/permission effects and bytes, followed
by source-side and target-side guarded frames/readbacks. Reasons are a
DERIVED ABSTRACT ordered profile, not normative concrete fault-priority facts.
The producer does not assume liveness/alignment/init/permissions/range true.

Whole-expression substitution is central. For each actual variable-pair H
equality it orients toward the older reverse-indexed variable, finds every
occurrence and replaces them together through ONE typed subst application.
It does not generate a proof node for each data leaf or infer equality from
matching opcode names. An occurrence prepass avoids copying unaffected
expressions. Both expressions can be normalized; free variables and binders
are shifted explicitly in subst templates. Exact normal-form agreement closes
the equality. This supports maps, Bool and arbitrary indices uniformly.

Original read-after-put expressions are processed BEFORE normalization so
source/target frame guards continue to match their original keys. Lookup
walks multiple put layers explicitly: hit gives the payload; unequal keys
give the preceding-map read. Non-destination guards are projected from the
actual balanced H conjunction. Opposite-direction disequalities are derived
by equality symmetry, not assumed. Whole-expression normalization can then
compare related surviving byte values or map expressions. Nested and/imp
roots are composed by andI/impI; no giant tuple-of-effects is required.

For `[add BASE [z 'i']]` versus `[add BASE [z 'j']]`, i!=j, the local helper
also proves NE without any order-totality assumption. It assumes their
equality locally, constructs reflexive order by lin with empty premises,
transports it with typed subst, constructs the strict offset order by empty-
premise lin with slack abs(i-j)-1, and combines the two into false by lin.
ImpI discharges ONLY that local equality. BASE is arbitrary, not bounded or
assumed aligned. Canonical nonnegative offsets through nine decimal digits
are recognized with exact bounded arithmetic; unsupported offsets refuse.
Standalone NE roots are supported as well as readback lookup premises.

Only installed hyp/refl/subst/andL/R/I/impI/E/lookup/lin/branch-independent
construction helpers are used; fixed literal true can receive eval. No
checker, evaluator, oracle, order-totality axiom or physical-memory model is
implemented/imported. Grammar/sort guards are not independent acceptance.
The candidate does not inspect the independent P52 generator implementation.

## Scale and sharding

Use P52's default ONE-ROOT shard, not a collected multi-class aggregate.
Each class's defined-fault root precedes effects-frame and extracted readbacks;
class discovery, complete inventory, pilot restrictions and correspondence
remain independent-author/owner gates. No class count is hardcoded here.

For same-side readback/frame implications with a conjunction of exact key
NE guards, the producer first constructs `guard -> readback` under EMPTY H,
using only the guard locally. It then appends EVERY actual supplied H entry
through explicit weak nodes. The large outer success predicate and input
correlations are not copied into every lookup/projection step. This is a
stronger local map lemma followed by logical weakening, NOT an assumption
removed from a selected root. D/H/B and guards remain exact; caps unchanged.
Other effect comparisons still use the original paired-input context. This
is source-based removal of avoidable copying, not a measured fit guarantee.

P52's focused split is supported: w<8 retains both original roots; w>=8
retains defined-fault and an effects-frame with all paired effects/payloads
and memory/bank/permission frames, followed by every source readback byte
then every target readback byte. Exact `.readback-s-I` / `.readback-t-I`
shards retain identical FULL D/H and the original and(Ds,Dt) outer guard,
including both data and initialization readbacks for STORE. The companion
remains last. No root name/count is hardcoded in the producer. Completeness,
unchanged guards/conjuncts and exact rebinding are independent catalogue
obligations, never candidate-side filtering or automatic splitting.

Whole-expression proof growth follows paired inputs rather than leaf count,
but every kernel sequent still carries exact H and subst templates. Each
8-byte readback may traverse up to eight puts; source+target data/init
readbacks can require quadratic lookup work in width. Exact-context caching
shares matching premises, not different guarded contexts. Balanced predicates
and the occurrence prepass help, but 8-byte effects remain a genuine size
risk: success predicates are repeated in guarded sequents and serialization
can exceed 4 MiB even for ONE root. Separately, small received goal files can
exhaust the 8,000,000 temporary compact-node arena because factories copy
full contexts, intermediate claims and the final root-closure body. This
is distinct from the 32,768 proof-node and 4 MiB record caps. No unmeasured
fit/performance claim.

Inherited guards: <=4 MiB each record, 1..4096 received roots, <=1024 domain
entries, <=2048 hypotheses, depth <64, <=32768 construction proof/cache nodes,
8,000,000 arena nodes and separate 20,000,000 work budgets. Preparation checks
the supplied root once; recursive structural proofs do not reparse/retype
its entire growing context at every leaf. Unused construction nodes are
pruned and all references renumbered by read-only DAG packaging helpers.
If a complete root exceeds a guard, stop. The independent obligation author
must provide a complete explicitly rebound decomposition/lemma interface;
this producer never drops conjuncts, invents shard bindings or raises limits.

Remaining compatibility gate: complete frozen P52 formula bytes and actual
8-byte shards have not been replayed. Full payload/typed-value expansion,
physical pointer/base/address representation, ownership/fraction conservation,
volatile/device memory, reachability, actual execution, and separate
representation/machine bridges remain OPEN. Local map lookup does not prove
safe physical loads/stores or coverage.

## Supervisor build, replay and controls

Preserve exact manifest-relative source paths in isolated scratch and copy
this quoted-path manifest to scratch bootstrap/host/tools.trc ONLY. Use a
separately selected trusted startup; never edit protected wiring:

```text
START build memory_step_candidate NEW_EXECUTABLE
START check memory_step_candidate NEW_EXECUTABLE INPUT_PIN
START build memory_step_candidate_controls NEW_CONTROLS
START check memory_step_candidate_controls NEW_CONTROLS CONTROL_INPUT_PIN
NEW_CONTROLS PROBLEM GOALS
NEW_EXECUTABLE PROBLEM GOALS NEW_DIRECTORY
recovery-verify derivation NEW_DIRECTORY/problem.trc NEW_DIRECTORY/goals.trc NEW_DIRECTORY/derivation.trc
```

INPUT_PIN and CONTROL_INPUT_PIN are distinct program-specific receipt input
pins bound independently to frozen ordered source/tool bytes, not Git HEAD
or executable hashes. Retain all exact bytes, tool/product identities,
commands/settings/timings and failures. Require checker exit 0 and
trame.derivation-result/1, status checked, released ~. Independently validate
role pins, P52 emit/check inventory, pilot/full selection, nonvacuity, all
readback/guard/representation semantics and tool-source/executed-tool match.
Startup/compiler/host/OS remain explicit trust inputs.

Controls construct four real supplied packages; compare deterministic bytes,
separate writable ownership, input retention and lifetimes. Eight strict
negatives cover stale binding, empty/missing/duplicate/mixed goals,
unsupported division and malformed problem/goals. Another 64 reproducible
pseudorandom byte-offset mutations retain stale bindings; these are stress
controls, not secret randomness or cryptographic tests. Require exit 0 and
trame.proof-generation-test/1, bindingMutations 64, packages 4, refusals 72,
status passed, released ~. Unrelated diagnostic families/codes never count.

Replay P52's public final companion shard (last in the exact catalogue), whose ID
is memory.offset-distinctness-<W> for the largest inventoried width. Its
D=[Int], H=[] balanced conjunction covers every directed J!=I offset pair
in I-major/J-minor order. The same generic NE construction handles it with
no ID/width hardcoding; W=1's empty conjunction + uses fixed true eval.
At W=16 this means 240 local NE proofs, not sampled pairs. This also tests
the helper when ordinary readbacks already carry guards. Require separate
kernel replay; no fit or acceptance outcome is claimed.
For rejection, change that lemma's strict-order lin slack by one, preserving
its sequent/roots/problem/goals: require proof.lin rejection. Also corrupt a
reachable lookup premise/key or subst free-variable depth; require rejection.

Supervisor CLI regressions: missing/extra arguments, stale bindings,
unsupported late goal (destination absent), existing sentinel destinations,
missing/unsafe/denied parents, altered originals/readback and file/stdout
write/flush/close failures. No validation/control outcome is claimed here.
