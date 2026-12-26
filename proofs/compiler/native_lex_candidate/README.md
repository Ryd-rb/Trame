# Native lex_scalar derivation candidate (P125)

Untrusted Trame !s2 constructor for the exact public P124 sequents, compiler
source base `6080ea2d874b780df47a1633ca994de011b37029`. This folder alone is
owned. Earlier tasks are untouched. The only selected records read were the
public `.trame-build/proof-p124-01/Selected/goals-0.trc` through `goals-12.trc`.
No separate obligation-generator/checker implementation was inspected.

**Current writer status: substantive compression/retention revision, frozen for
independent integration.** No build, test, candidate generation, control
execution or kernel replay was run by this writer. Static source inspection
is not replay. The target for roots9/11 is at most3145728 bytes each, leaving
at least25% of the unchanged4194304-byte grant unused; it is UNMEASURED here.

The supervisor reports P125-02 again passed exact roots0/1/2/4/5/6/7/8, with
3/10/12 still explicit residuals. Successful P125-01 derivation byte counts,
in that order, were458,4545,18745,9572,1945128,2003856,1959881,1953485.
P125-02 retained encoded root9/root11 sizes were5129173/4913023; each failed
at the unchanged grant. Their construction arenas reached17602751/16927225
nodes (1126629376/1083375616 node-region bytes). The lifecycle failure was
comparison stage9, first-package phase2, control family12, region3, domain5,
context34:9169038 arena nodes,586874880 node-region bytes,4096-byte failed
allocation. These are relayed supervisor observations, not measurements of
this revision or an inferred host heap/leak diagnosis.

This revision factors actual derivations into discharged small-context cuts
and closed parametric whole-pair Boolean lemmas, and copies only reachable
proof records into a fresh arena at a completed root. It does NOT remove a
root/test/leaf, alter any selected D/H/B, add assumptions or rules, widen limits,
assume Boolean reflection, change ISA gates or credit a supplied verdict.
Candidate byte sizes, all thirteen exact roots, negative controls and the
single-process lifecycle MUST be independently rerun. Original residuals
remain OPEN. No input pin or positive result is fabricated.

## Commands and exact binding

```text
native_lex_candidate PROBLEM GOALS NEW_DIRECTORY
native_lex_candidate_controls PROBLEM GOALS
```

Library `r_sc_package(c,problemRaw,goalsRaw)` borrows immutable bytes and returns
separately owned `[problem,goals,derivation]`; drop once with
`r_sc_package_drop`, which accepts nil. Existing scalar record/data factories
and byte certificate factories are reused; the local instrumented factory is
the same construction route with diagnostic hooks. No oracle, inference checker,
evaluator, independent obligation producer or prior entry point is imported.
The term reducer is a bounded proof constructor using explicit equality facts,
proj and subst. It does not evaluate arbitrary predicates, implement bitwise
semantics or decide proof validity. Closed uint-literal/bit-residual claims are
submitted to the installed kernel's eval rule, not credited by this program.

Problem/goals bytes are copied unchanged, including legal alternate spelling,
whitespace or final LF. The canonical compact trame.derivation/1 binds the actual
problem bytes and has no final LF. IDs, order and full selected D/H/B are
preserved. Adapters compare complete structural sequents, not a goal ID or a
supplied verdict. One unsupported root refuses the WHOLE shard before output;
no filtering, weakening, sample selection or partial successful receipt occurs.
Artifact-role authentication and independent problem generation remain external.

The CLI constructs before making a fresh directory, revalidates original file
identities/bytes before and after writes, reads back all three outputs and
flushes its candidate-only receipt. Any output after failure is unusable. Use
private quiescent paths; privileged concurrent path replacement is not covered.
Exit 4 means invalid input/binding, 5 unsupported/resource/internal, 6 I/O.

## Exact root partition

These are implemented construction profiles, NOT claimed successful replays:

| P124 index | Exact root | Candidate behavior |
|---|---|---|
| 0 | native-lex.nat-nonnegative | Construct Nat induction |
| 1 | native-lex.nat-totality | Construct double Nat induction |
| 2 | native-lex.nat-cover | Construct coverage via actual Nat thresholds |
| 3 | native-lex.cover-open | Explicitly unsupported/OPEN |
| 4 | native-lex.cover-gated | Construct from the exact decision antecedent |
| 5..8 | native-lex.region-0 .. native-lex.region-3 | Construct four guarded bank cuts |
| 9 | native-lex.assembly | Construct from the Cover antecedent by explicit orE |
| 10 | native-lex.all-open | Original direct unrestricted Post remains OPEN |
| 11 | native-lex.represented | Construct full represented Post, no decision premise |
| 12 | native-lex.word-nat-open | Word-to-Nat existence remains explicitly OPEN |

Additional composable foundation profiles are the universally closed Nat Cover
and represented-entry numeric Cover alone. They never substitute for Post.
No arbitrary Bool split, Int-order axiom, Word32/64 enumeration, equality from
ordered inequalities or Boolean extensionality is used.

For X an Int, L=55296, U=57343, M=1114111:

```text
C0 = X<L
C1 = L<=X AND X<=U
C2 = U<X AND X<=M
C3 = M<X
Cover = (C0 OR C1) OR (C2 OR C3)
Gate = (X<L OR L<=X) AND ((X<=U OR U<X) AND (X<=M OR M<X))
```

The original unrestricted Int Cover, equal-only Word all-input theorem and
Word-to-Nat existence obligation remain visible, refused, and unproved. No
coherent supplied ordinal is advertised as a proof of its existence.

## Nat and coverage proof structure

`nat.trame` constructs a closed nonnegative theorem by ind, base lin and
successor coefficient one/slack one. Double induction proves
`all m:Nat. all n:Nat. toZ(m)<toZ(n) OR toZ(n)<=toZ(m)`.
The outer zero case inducts on n: zero takes the right arm, successor the left
arm using nonnegativity. The outer successor case also inducts on n: zero uses
nonnegativity of m; successor specializes the lifted OUTER IH at n and uses
orE, transporting each order by lin with coefficient one/slack zero. The inner
IH is retained exactly in its proper context. No induction hypothesis is
invented or strengthened.

`coverage.trame` applies that theorem at n/L, U/n and M/n. Literal toZ forms are
normalized by exact lin certificates. The upper disjunctions are reordered by
orE. This constructs all three Gate decisions, then applies the closed gated
coverage theorem. Represented coverage instantiates at the supplied n and uses
only the given `toZ(n)=uint(x)` equality with subst. It assumes no decision.

## Exact acyclic cut and Post

`Pair=Tuple(Word64,Word64)`, `Bank=Map(Nat,Pair)`; Cut is EIGHT Banks.
Direct D is `[Word32 Word64 Bank Bank]`, oldest first x,l,M,T; H is exactly
`[eq(uint(l),uint(x))]`. Represented D appends n:Nat and adds ONLY
`eq(toZ(n),uint(x))`. All notation below expands to chapter-12 syntax.

`model.trame` builds the exact balanced eight Defs equations:
entry S0 writes pair(l,0) to local key0; comparisons write S1/key1,
S2/key2, S3/key3; paired OR and AND write S4/key4 and S5/key5;
T1 stages read(S5,5) at staging key0; S6 copies read(T1,0) to local key0.
All reads/stores retain both limbs. Comparison CF is DERIVED from ordered
operands using the low borrow and high comparison; it is not a free flag.
The M-c subtraction is reversed for SETAE; the other two use SETB. OR/AND
use exactly the restricted canonical-bit arithmetic models in P124.

Every native-result B retains exactly:

```text
and(some Cut Defs,
    all Cut (imp(Defs,Conclusion)))
```

Region Conclusions are `imp(Ci,Post)`; assembly is `imp(Cover,Post)`;
represented Conclusion is the full Post. No Defs equation is added to root H.
The mandatory existential uses eight successive constructive someI/someE
introductions. Fresh named Banks keep the witness acyclic and small instead
of recursively expanding the entire store history. At the end an explicit
tuple witness, eight projection equalities and the actual defining hypotheses
establish Defs. The universal part applies to EVERY satisfying Cut.

`banks.trame` derives read equalities with lookup and equality substitution.
`cuts.trame` proves each actual source comparison or its negation by lin under
the given region, proves the REAL low-borrow branch, and submits the remaining
closed high/SETcc residual to eval. Initial numeric representation is used by
subst; no intermediate Canon assumption appears. After comparison outputs are
proved, the two-lane OR/AND arithmetic becomes closed 0/1 arithmetic. Source OR
and AND propositions are established by their own logical introduction or
elimination rules, not syntactic simplification or proposition-to-true equality.

All THIRTEEN Post leaves remain, in exact balanced order: Canon for five
intermediate pairs; returned full-pair Canon; returned low = ite(P,1,0);
returned high = 0; logical biconditional of P with returned nonzero low;
return-stage equality; result-copy equality; full-pair local and staging frames.
The logical agreement is two implications, NOT an assumed Boolean equality.
Frames use all Nat q, genuine Nat disequality guards and lookup across every
written key. No frame is a low-byte or low-limb-only assertion.

`assemble.trame` eliminates the exact four-way Cover. In root11, Cover is
proved from the coherent ordinal BEFORE the fresh Cut binder, then lifted and
weakened; it is not granted as a root hypothesis. Branch-independent comparison normalization and frame DAGs are shared. The
structural backward-root closure and fresh-arena migration described below
preserve ordered roots and exact rule/argument/claim bytes. Neither is a checker.

## Small-context cuts and retained-arena lifecycle

Previously almost every scalar reduction carried the COMPLETE large Defs and
history of region disjunction hypotheses. The observed retained record sizes
and arena counts motivated these bounded changes, not a guessed runtime patch.

* Comparison cuts now assume only the actual numeric entry equality, one proved
  paired input-read equality and the actual region. Initial read/projection
  normalization is shared under just the FIRST TWO facts, before the region.
* OR/AND value cuts assume just their two proved paired read equalities. There
  is no comparison/Canon answer hidden in those assumptions: the caller derives
  them from the exact store equations and the preceding proved values.
* Source logical facts A/B/D/E/P are constructed under the single region fact,
  packaged, then projected at a FIXED balanced-leaf count. P being itself an
  AND is not confused with an extra conjunction-tree branch.
* Every small-context premise is discharged with impI to an empty-H sequent,
  weakened to the actual caller context and supplied again by impE using the
  actual earlier derivations. Nothing is inserted into selected root H.
* `lemmas.trame` proves separate true/false universal lemmas over arbitrary
  `b:Bool,pair:Pair`, conditional on the corresponding logical case and exact
  pair equality to(1,0) or(0,0). One concludes Canon; another concludes Canon,
  exact normalized low, zero high and the two-implication nonzero agreement.
  Both facts are discharged before allI closes Bool/Pair. allE instantiates
  these SMALL reusable proofs, rather than duplicating their internal lane,
  branch, substitution and contradiction proofs at every native read.

The Boolean lemmas do NOT split an arbitrary Bool. Their genuine case premise
is proved by the region caller; their pair equation is a proved machine-MODEL
store result. The lemma body uses only the existing branch/proj/refl/subst,
logical and closed literal rules. There is no Bool extensionality, conversion
of propositions to equality with true, new installed lemma or new axiom.

Roots9/11 still construct their mandatory outer eight-bank existential ONCE.
The universal part still covers EVERY Cut satisfying the full ORIGINAL Defs.
All five intermediate Canons and all thirteen Post leaves are retained.

Root closure previously copied reachable nodes INTO THE SAME grow-only arena,
retaining all obsolete expression/canonical-key construction temporaries until
package destruction. It now constructs a registered fresh arena containing only
reachable proof rows and earlier ordered roots. A newly copied child is attached
ONCE using the public node-add operation; no old child/metadata is aliased and
no second copy of an already-owned fresh row is made. Only premise/root indices
are remapped; rules, arguments, contexts and conclusions are copied unchanged.
The packager refreshes its proof handle after each root, including multi-root
shards. This explicitly releases the old arena BEFORE final record construction,
serialization and lifecycle parsing, rather than merely hiding its counters.

Final packaging also adopts the freshly detached node/root lists into body,
and that detached body into the outer record, ONCE. The caller establishes unique detached-root ownership; the sibling-zero guard
is NOT a general alias detector. The helper inserts the same record key/map entry and
performs the same child ordering as the ordinary factory, without recursively
copying the entire proof twice again. q's numeric metadata handles are not extra
AST parents. No proof emission/mutation follows adoption. Package outputs are
still new independent byte buffers; the existing double-call/nonalias tests
are retained. This targets the known final-record retention, not an assumed
host allocator behavior or a removed lifecycle test.

The migration is transactional for registered owned state: new proof/cache/key
containers and scratch marks/maps are released on failure; old state remains
selected until the nonallocating commit. After commit, obsolete cache keys,
containers and the old proof arena are released. Control goal-authoring contexts
are also dropped on exceptional return before propagating the original error.
Inherited helper failures before a resource has returned remain outside a claimed
strong recoverable-OOM contract. No whole-host reclamation proof is asserted.

NO allocation/proof grant is refreshed: numeric proof-operation remainder is
carried to the fresh proof; its arena limit is the OLD REMAINING node-allocation
grant, not a new100-million-node allowance. Copying consumes that remainder.
The unchanged q proof-work counter,32768-node bound, shard/input/transport limits
remain in force. Profile peaks include known old+new node-region overlap during
migration; this is not a hidden reset of peak memory.

All original controls remain. Two added cases exercise two ordered successful
foundation roots through migration, and a successful first root followed by an
unsupported original Int-coverage root (whole-shard refusal). The existing
single-process deterministic double-call, buffer nonaliasing, rebinding, parsing,
mutation and teardown checks remain, not isolated into fresh processes or removed.

## Nonvacuity and always-open bridges

Represented entries admit every actual x with a supplied n satisfying the
numeric coherence relation, not selected favorable values. For example l=0,
x=0,n=0 is coherent; each region also has coherent witnesses 0,55296,57344,
1114112. Arbitrary initial M/T remain total maps. Constructive Cut existence
works for them all; it is not a proof that a physical bank realizes S0.
These mathematical examples are explanations, not substituted test evidence
or extra assumptions. The separate Word-to-Nat existence theorem is still OPEN.

No selected PE, typed six-row body, SUB/SBB/SETB/SETAE/MOVZX/zero-high write,
paired load/store, RETURN stage/copy or hook was inspected/validated here.
P124's independent original-source/product binding, complete rows/guards,
mandatory r_check_pe and precise commit cuts remain separate prerequisites.
Architectural flags versus the borrow model, bit effects versus restricted
OR/AND arithmetic, actual initial entry state, physical byte/alias/grant/memory
validity, byte-to-bank relation, heterogeneous caller/payload state, charges,
commit/hook preservation, faults/exhaustion, transition and return-control
interpretation remain OPEN. The mathematics is not execution, hardware
observation, a native-code safety certificate, compiler history or release.

## Independent build, controls and replay

Local quoted-path manifest.trc is NOT installed host wiring. Use the private
scratch-tree procedure of ../generator/README.md: freeze/copy exact selected
relative sources, put this manifest at scratch/bootstrap/host/tools.trc, freeze
startup/settings, and retain the independent checker outside this closure.

```text
START build native_lex_candidate NEW_EXECUTABLE
START check native_lex_candidate NEW_EXECUTABLE INPUT_PIN
START build native_lex_candidate_controls NEW_CONTROLS
START check native_lex_candidate_controls NEW_CONTROLS CONTROL_INPUT_PIN
NEW_CONTROLS SELECTED/problem-11.trc SELECTED/goals-11.trc
NEW_EXECUTABLE SELECTED/problem-11.trc SELECTED/goals-11.trc NEW_DIRECTORY
recovery-verify derivation NEW_DIRECTORY/problem.trc NEW_DIRECTORY/goals.trc NEW_DIRECTORY/derivation.trc
```

Obtain independent program-specific INPUT_PIN and CONTROL_INPUT_PIN from their
own build receipts, bound to each frozen manifest/closure. Neither HEAD, the
source-base pin, executable digest nor the other program's pin substitutes.
No pre-build input pin is fabricated. Startup/compiler/host/OS remain trust
inputs. Require independent P124 problem/product checks, THEN replay exact
candidate bytes, exit0, trame.derivation-result/1, status checked, released ~.
Candidate/control receipts do not substitute for replay.

Unrun controls cover deterministic separately owned outputs, all foundation
profiles and all six native-result profiles (four regions, assembly,
represented), exact input/problem binding, final-LF absence, missing coherence,
extra decision premises, wrong-zero-limb mutation, malformed and missing
bindings, explicit open-root refusals, and sixteen seeded pseudorandom-ID
rebinding/stale-byte cases. They construct candidates, not validate proofs.
The host harness still owes existing/missing/changed paths, write/read/close/
flush/stdout/interruption, root closure, allocation and final artifact checks.

Independent negative controls to perform on separate discarded copies:

* Change nonnegative successor lin slack '1' to '0': proof.lin rejection.
* Swap totality's strict/non-strict successor conclusions without premises:
  reject, not successful totality.
* In a native comparison change the low-borrow branch result 0 to1 or 1 to0
  while retaining its predicate/context: branch rejection.
* Change returned-high zero to one in a retained Post node: reject.
* Remove one local frame store lookup or change its guarded key: reject.
* Append a byte to goals without rebinding: exact binding rejection.
* Change a small value-cut read premise but retain its implication result:
  impE/subst rejection, not a new selected assumption.
* Capture/swap Bool/Pair indices in a reusable lemma instantiation: allE rejects.
* Drop or reorder an earlier root during migration: exact ordered-root rejection.

Inherited hard limits remain: 1..512 ordered unique goals; 32768 construction
nodes; 2000000 charged candidate work units; 128-container nesting; 4 MiB each
input AND complete wrapped derivation. Large multi-root shards may exhaust
these limits and must fail closed; no cap is relaxed, output truncated, or
unsupported root credited. Even singleton native-result output sizes are
UNMEASURED until supervisor replay. Ordinary registered state is cleaned on
failure. Transient exceptions/OOM have no claimed strong recoverable lifetime
contract; discard process and outputs. No allocator, timing or release theorem
is claimed. No generated private artifacts or new implementation language is
stored in this folder.
## Failure-only profiling contract

`profile.trame` retains fixed diagnostics in a fifth slot of this program's
PUBLIC recovery context, not a host-private runtime context. There is NO
rt_context access, configuration change, external profiler, heap inspection,
new checker or evaluator. Only the ordinary record tree, public arena/node
metadata, owned byte buffers and existing proof-work counter are observed.
No profiler byte is inserted in a problem, goals or derivation. The same
failure-only counters remain enabled for this compression replay.

On an OUTER fatal error only, stderr first gets one bounded bare
`trame.native-lex-profile/1` record, then the original error record/message and
exit class. Expected caught negative-control refusals do not print profiles.
Success stdout/stderr is unchanged. The fixed table has at most64 rows;
overflow retains the first63 buckets and replaces the final bucket with the
latest new one, counting replacements. Profiling allocation before context
initialization is necessarily outside this reporting route.

Top-level named counters include current/peak construction nodes, used proof
work, arena nodes and allocated node-region capacity, sampled payload/cache-key
bytes, known live package/input byte buffers, and serializer kind. Work is
EXACTLY `2000000 - remaining`; instrumentation does not consume, reset or extend
that grant. Per-(context,stage,cut,domain-count) rows show first and peak construction
node/work values and arena/storage peaks. Context serials count completed proof-context
creations, separating lifecycle repetitions. These are cumulative
construction snapshots, NOT exclusive ownership, retained-node attribution,
wall time, reachability or proof validity.

Before serialization the profiler counts canonical bytes of the ACTUAL retained
record tree, including `!1 ` and all fields/references. It neither expands a
mathematical witness nor serializes a second derivation. The count is bounded
by32 million node/string-byte visits and128 containers; numeric max-u64 means
UNKNOWN if this diagnostic budget expires, not proof failure. It does not
alter the ordinary serializer, the4MiB grant or error behavior. The actual
buffer used bytes and capacity are captured BEFORE finish/drop, including on
grant failure; `actualPrefixBytes` is therefore a real written prefix, not an
estimate clipped to4MiB. `encodedBytesBeforeGrant` is the current record's full
count when known; `retainedDerivationBytes` retains the final derivation count,
and `retainedGoalBytes` the input/generated goal length. Serialization kind is
1=cache claim, 2=derivation, 3=control goal list, 0=not yet selected.

Storage is deliberately NOT called host heap usage. Node-region bytes count
the exposed65536-byte node chunks, not reference tables, strings, maps or
allocator overhead. String payload and cache-key scans are capped at4096 new
entries per snapshot; they are marked LOWER BOUNDS, with unscanned node lag.
Peaks concern exposed active regions (including known old+new migration
overlap), not the sum of all historically allocated
or released VM regions. Live byte-buffer accounting includes independently owned
packages and unique retained control input buffers; it excludes unregistered
transients. No reclamation, whole-heap peak or leak claim follows.

The eight `peaks` entries are, in order:

1. goal-authoring node-region bytes;
2. goal-authoring arena nodes;
3. proof-construction node-region bytes;
4. proof-construction arena nodes;
5. lifecycle returned-parser node-region bytes;
6. lifecycle returned-parser arena nodes;
7. known lifecycle byte buffers plus that parser's node-region bytes;
8. lifecycle parse incomplete (1 if failure occurred before a parser returned).

An allocating parser that fails internally may destroy its partial arena before
returning it. Such unexposed storage is UNKNOWN, not zero or a measured peak;
the incomplete flag and actual failed allocation request are retained. The
active phase still distinguishes construction from lifecycle parsing. No hidden
runtime accessor is used to manufacture a missing heap measurement.

Phase codes:0 control startup/input,1 candidate CLI,2 control first package,
3 control second package,4 control goal authoring,5 control returned-derivation
parse/binding,6 negative-control attempt. Family is the control's constructor
family, not a proof ID; max-u64 means none. Goal is zero-based shard ordinal.
Cut0..3 denotes the current input region; max-u64 denotes common/aggregate.
At stage15 the cut field instead records the control goal family. The64-row
cap may replace later buckets; active top-level counters always remain available.

Stage codes:

```text
0 init             1 input read        2 problem parse    3 goals parse
4 proof context    5 selected goal     6 foundation       7 acyclic existence
8 universal cut    9 comparison       10 regional Post   11 frame
12 assembly        13 root pruning    14 final serialize 15 control goals
16 control first   17 control second  18 lifecycle parse 19 lifecycle bind
20 lifecycle mutate 21 lifecycle drop 22 negative attempt 23 CLI I/O
25 control problem
```

This revision requires supervisor replay of all roots, the same lifecycle and
negative controls. Root9/root11 size headroom and lifecycle completion are not
claimed until measured. No limit, leaf, incoming Canon or selected context was
relaxed to obtain a favorable result.