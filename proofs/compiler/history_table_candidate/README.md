# History table derivation candidate (P137)

Untrusted Trame !s2 constructor for the nine exact P136 table roots, compiler
source base `6080ea2d874b780df47a1633ca994de011b37029`.

**Current status: focused P137-02 compaction, frozen for supervisor replay.**
The supervisor reports both P137-01 builds, controls and exact singleton
roots0..7 independently kernel-pass. Root8 construction exceeded the unchanged
4MiB grant:4302435 encoded bytes,1410 retained nodes,2537 work units; actual
written prefix4194304. This is relayed supervisor evidence, not a result for
this revision. Root8 remains UNCHECKED until replay.

This revision computes each conditional clause's outer read transport in the
SMALL lookup-facts context, without its input clause or output guard.
That equality is then weakened as a whole; individual lookup facts and the
entire normalization are no longer repeatedly weakened/reproved for forward
and reverse arms. The pure transport is shared in root8. Nested successor
lookup remains AFTER the actual bound proof, exactly as before. Pointwise
universal instantiation also occurs before weakening in the large input property.
No statement, assumption, guard, rule, root/test or limit is changed or dropped.

No builds/tests, candidate/control execution or kernel replay was run by this
writer. Static inspection is not replay. Exact public input shapes were read
only from the authorized table-goals-0..8 records; no independent implementation
was inspected. New byte size/headroom and all regressions remain UNMEASURED.
No successful receipt or input pin is fabricated.

## Commands and binding

```text
history_table_candidate PROBLEM GOALS NEW_DIRECTORY
history_table_candidate_controls PROBLEM GOALS
```

Library `r_sc_package(c,problemRaw,goalsRaw)` borrows immutable bytes and returns
owned `[problem,goals,derivation]`; `r_sc_package_drop` accepts nil. This entry
uses the shared PUBLIC recovery context constructor `r_nx_context`.
Problem and goals are copied BYTE FOR BYTE, including any legal whitespace or
alternate spelling. The compact canonical trame.derivation/1 binds the actual
problem byte count/SHA256, retains ordered IDs and complete structural D/H/B,
and has no final LF. IDs never select a favorable answer. One unsupported root
refuses the WHOLE shard before output; there is no filtering or silent splitting.

A fresh directory is required. Input file identities and bytes are revalidated
before and after writes, and every output is reread before the candidate receipt.
Any directory after failure is unusable, even if some files exist. Use private
quiescent paths; privileged concurrent path replacement is not covered.
Exit4=invalid input/binding,5=unsupported/resource/internal,6=I/O. Failure-only
stderr includes bounded construction/storage/retained-prefix counters followed
by the original error; counters are not proof, timing, host-heap measurement
or a release decision. Success output remains candidate-only.

## Exact supported partition

| index / ID | Exact mathematical scope |
|---|---|
| 0 history-table-dense-nat | forall N,V,H, the sole dense insertion recurrence implies Stored for EVERY bounded prefix and earlier ordinal |
| 1 history-table-dense-word8 | identical keys/stages/guards with Word8 payloads, not a Nat coercion |
| 2 history-table-adjacent-order | adjacent strict order implies all i<j<N are strictly ordered |
| 3 history-table-sparse-nat | Adj then sparse insertion imply Stored; global order/injectivity is DERIVED, never assumed |
| 4 history-table-prefix-interpretation | exact [Adj,Build] give all eighteen correlated Prefix equations |
| 5 history-table-entry-h1 | dense insertion of V=put(I,e,t) gives the exact completed lookup read(A(N),e)=t |
| 6 history-table-h2-from-rows | exact [Adj,Build] give RowCoherence implies FinalH2 |
| 7 history-table-rows-from-h2 | exact [Adj,Build] give FinalH2 implies RowCoherence |
| 8 history-table-h2-correspondence | and of BOTH complete implications, constructed in one connected DAG |

These are implemented construction profiles, not reported checked results.
Original mandatory singletons are preserved; no root/leaf/guard is replaced by
an easier helper or credited from another certificate/verdict.

Rows have eighteen fields, Nat except Word8 at class column1. R has eighteen
Map Nat payload fields; U has eighteen Map Nat (Map Nat payload) fields. Every
column reads the SAME original site ordinal. Columns3,5,7,9,11,13,15,17 write
at row0(i), while every other column writes at i. Source and target remain
separate. Initial Uc(0) maps are arbitrary. All bound variables are explicitly
lifted/opened, not repaired by changing the statement.

The current public selected records carry N=41906, e=41893, t=428926 and28
classes. These are READ FROM AND RECHECKED AGAINST THE WHOLE supplied sequent,
not hardcoded proof answers or presumed linked-manifest facts. Literal-table
profiles accept unsigned32-bit N/e/t; the entry profile requires literal e<N
and emits a closed checked bound proof. The first four generic roots retain
unrestricted Nat parameters. Both balanced class-lookup trees are separately
retained and reconstructed from their ordered Nat leaves (1..256), with the
exact class bound and all guards. Source/target lookup values need not agree.
No alias, branch, cold row, CALL caller/destination field, true/false order or
required original selector is omitted.

## Kernel derivation structure

`order.trame` constructs a CLOSED Nat trichotomy theorem by double Nat induction:
`forall m,p. p<m OR (p=m OR m<p)`. Equality arises from the zero reflexive arm
and successor congruence using subst. It is NEVER inferred from toZ inequalities.
No arbitrary Bool split or unbounded enumeration is introduced. Nonnegativity
is an actual emitted induction proof from the shared constructor, not an axiom.

Adjacent-to-global order inducts on the later index j, with an inner universal i.
The trichotomy distinguishes i<j, i=j and j<i at a successor cut. The first arm
uses the actual IH and actual adjacent equation, with strict transitivity's
coefficient1,1/slack1 certificate. The equal arm uses an explicit substitution
template keeping the successor endpoint fixed. The impossible arm contradicts
i<succ(j). Two lifts/instantiations transpose the auxiliary quantifier order
back to the EXACT prescribed forall i,j statement.

`stored.trame` inducts on construction prefix m, keeping its entire universal p
predicate in the IH. Prefix0 is excluded by a proved nonnegative Nat contradiction.
For succ(m), the actual m<N recurrence follows from succ(m)<=N. Trichotomy p/m
has three honest arms:

* p<m: apply the IH and a lookup non-overwrite proof. Dense keys differ by their
  strict ordinal order. Sparse keys differ by the REPLAYED adjacent-order cut.
  A hypothetical key equality is substituted into the strict inequality and
  contradicted; no Nat equality is manufactured from order.
* p=m: use the actual self-write lookup, then explicit subst. The stage H(succ m)
  remains FIXED while the row/key/value parameter is replaced.
* m<p: contradict p<succ(m), then absurd to the required equality.

Dense Nat, dense Word8, sparse Nat and order helpers are closed with impI/allI
and instantiated with allE/impE. They are proof nodes in this derivation, not
linked previous results. No completed lookup or desired successor mapping is
inserted in selected H.

`tables.trame` extracts EACH of the eighteen insertion equations from the SAME
Build instance and proves the corresponding universal column recurrence.
It applies the closed dense/Word8/sparse helpers and assembles the exact balanced
Prefix under arbitrary m,p and the original guard. Target non-overwrite uses
actual-IP geometry. Entry H1 applies dense Stored to the explicit put(I,e,t)
value map, then performs a genuine self-key lookup; it does not assume I(e)=t.

`bridge.trame` derives all completed column reads from Prefix, plus the guarded
universal lookup law for completed column0. Sparse final reads first substitute
A(N,p)=row0(p), then use the corresponding sparse Prefix equation. Each of the
eight original clauses is transported in a small context of PROVED lookup facts.
Those facts are discharged as implications and supplied again by their actual
caller proofs; there are no extra selected assumptions.

For nested successor lookups, the corresponding conditional clause supplies
its OWN successor<N bound before the column0 law is instantiated. Forward and
reverse directions retain their separate input clause, actual guard polarity,
class lookup and CALL frame structure. Boolean formula equalities used during
transport come ONLY from congruence/subst of proved value equalities; no Bool
reflection/extensionality or logical-iff-to-equality rule is used. Pointwise
implications are universally closed before application to the full input
property, avoiding repeated large assumption contexts. Root8 explicitly pairs
the two actual proofs; it is not credited from separate runs.

## Reuse, ownership and caps

The quoted-path LOCAL manifest imports only existing byte factories, recovery
data/compact helpers and these read-only P125 utility sources:

* native_lex_candidate/records.trame: package/binding/canonical record factory;
* profile.trame: bounded public-context counters, not a runtime-private accessor;
* algebra.trame: syntactic binders and explicit kernel-node constructors;
* nat.trame: actual nonnegative Nat derivation constructor (no imported verdict).

No P125 entry, native lex model, selected certificate, problem, generator,
checker, oracle, inference module or whole-compiler claim is imported. P125 and
all earlier folders are UNCHANGED by this writer. `finalize.trame` retains the
same registered fresh-arena root-closure utility: it remaps only premise/root
indices and releases obsolete construction storage before serialization. Existing
cumulative allocation/proof-operation remainders are carried, not refreshed.
Detached final node/root containers are adopted only once by the shared factory;
no proof emission follows adoption. Normal output buffers remain independent.

Hard limits are unchanged:1..512 ordered unique goals,32768 construction proof
nodes,2000000 charged candidate work units,128-container ordinary nesting,4MiB
inputs AND complete wrapped derivation; existing arena/parser limits also apply.
A large combined shard may fail; mandatory singletons are NOT silently split.
Registered package/arena state is cleaned on ordinary failure. Exceptions before
inherited helper allocations return do not have a claimed strong recoverable-OOM
contract. Discard failed process/output. No allocation, lifetime or timing theorem
is claimed.

## Nonvacuity and always-open obligations

Finite increasing address rows and functional insertions provide nonvacuous
mathematical valuations; e.g. ordinal IPs with finite horizon2, arbitrary initial
maps and the indicated successive puts satisfy Adj/Build. The entry put really
registers its chosen datum independent of other I values. These are explanations,
not substituted finite samples, a new map-existence rule or execution witnesses.
The universal prefix theorems do not assert that a supplied R/U actually denotes
any retained file or that the real producer has established these relations.

In particular, RowCoherence itself is NOT proved from file hashes, opcode-only
instances, equal counters or favorable controls. Both source and target class
lookup equations, numeric registration, geometry, successor facts, complete use
coverage and actual correlated rows still need independent Option-B evidence.
The entry history is not identified with U0 by merely referencing both files.

Also OPEN: original/source/product/schema authentication and actual R/U/build
registration; physical storage and runtime table interpretation; native/interpreter
PC/state/event/stack/flags/outputs; P111/P59 instantiation; P126 transition laws,
preservation, H3/global history, finite-prefix operational composition, reachability,
provenance and acceptance. No whole compiler, totality, safety or release follows.
The P136 independent checker must still bind the unchanged original D29/H8/root
and exact capture-safe H1/H2 replacement to the selected product. This authoring
constructor cannot authenticate that provenance from its input identities.

## Supervisor build, replay and controls

Use the existing private scratch-tree manifest procedure: freeze/copy the EXACT
relative source closure, including all read-only utility dependencies; place this
manifest at scratch/bootstrap/host/tools.trc. Do not edit protected/shared wiring.
Independently admit startup/compiler/host/OS and obtain separate program-specific
INPUT_PIN and CONTROL_INPUT_PIN from their own build receipts. Neither compiler
base, executable hash, HEAD nor another program's pin substitutes; no pre-build
pin is invented.

```text
START build history_table_candidate NEW_EXECUTABLE
START check history_table_candidate NEW_EXECUTABLE INPUT_PIN
START build history_table_candidate_controls NEW_CONTROLS
START check history_table_candidate_controls NEW_CONTROLS CONTROL_INPUT_PIN
NEW_CONTROLS SELECTED/table-problem-8.trc SELECTED/table-goals-8.trc
NEW_EXECUTABLE SELECTED/table-problem-I.trc SELECTED/table-goals-I.trc NEW_DIRECTORY_I
recovery-verify derivation NEW_DIRECTORY_I/problem.trc NEW_DIRECTORY_I/goals.trc NEW_DIRECTORY_I/derivation.trc
```

First require independent P136 original/product/problem/goal checks; then replay
EVERY exact singleton0..8. Require exit0 and trame.derivation-result/1 status
checked, released ~. Neither candidate nor controls receipt substitutes.

Unrun controls cover the supplied exact packet; all nine profiles on separate
small authoring examples; deterministic independent double-call outputs and
buffer mutation/nonaliasing; binding/readback/parsing/teardown; removed hypotheses,
added false hypotheses, altered conclusions (all refused, never weakening);
circular/missing bindings and malformed input; sixteen seeded pseudorandom-ID
fresh/stale byte-binding cases. Small examples deliberately use different source
and target lookup values. They are NOT an independent obligation producer or
kernel checker. No test is isolated into fresh processes to conceal lifecycle
retention. Host harness still owes existing/missing/changed paths, file identity,
write/read/close/flush, stdout, interruption, exact root closure and final-artifact
checks. No controls or negative mutations ran here.

Independent negative mutations, on discarded copies only:

* Change adjacent transitivity slack1 to0: proof.lin must reject.
* Replace trichotomy's successor equality arm by an order-derived identity:
  subst/ind must reject; there is no equality-from-le rule.
* Mutate the dense/sparse non-overwrite key while keeping its premise: lookup
  must reject. Alter a Word8 payload sort: typing must reject.
* Move the construction-stage term into the subst hole of the p=m arm without
  changing the target sequent: reject the resulting stage mismatch.
* Omit a correlated column, swap true/false fields or remove a CALL frame field:
  exact goal/conjunction matching must reject.
* Remove the guarded successor bound used for the nested column0 read: impE
  must reject; a presumed final-table lookup is not a premise.
* Change H1's entry self-write result or retained ordered root: lookup/root
  matching must reject.
* Append a byte to goals without rebinding the problem: exact binding rejection,
  not budget exhaustion.