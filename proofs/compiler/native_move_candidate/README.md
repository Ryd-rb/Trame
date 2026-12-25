# Untrusted native-move map/history candidate

Standalone Trame `!s2` library/CLI for P73's final eight-root public contract:
put-hit, put-frame, prefix-frame, local-transfer, literal-transfer,
transfer-frame, zero-count and stride-eight. No root IDs/counts are hardcoded. Compiler
base: `6080ea2d874b780df47a1633ca994de011b37029`. This writer ran no builds,
tests, generated artifacts or independent replay. Only this folder is owned.

## Exact-byte interface

```text
native_move_candidate PROBLEM GOALS NEW_DIRECTORY
native_move_candidate_controls PROBLEM GOALS
r_nmc_package(c, problemRaw, goalsRaw)
    -> owned refs[exactProblemCopy, exactGoalsCopy, canonicalDerivation]
r_nmc_package_drop(package)
```

Inputs are borrowed, nonnil immutable buffers. Returned package/buffers own
separate writable storage; drop once (nil-drop allowed). The final problem
Artifact must bind EXACT received goals bytes/count/SHA-256 under `goals`.
Every preceding role/order is retained, subject to circular-role refusal.
The derivation binds complete received problem bytes. Original problem/goals
spelling/LF are copied unchanged; the generated derivation is canonical
compact WITHOUT final LF. IDs, D, ordered H, B and root order remain exact.

Empty/missing/duplicate/unsupported goals stop the ENTIRE received shard
before directory creation. No filtered catalogue, weaker assumptions,
automatic resharding or partial proof. The two-input candidate cannot detect
newly authored well-bound omissions: independent catalogue and problem-role
closure are mandatory. Other referenced source files are not validated here.

Fresh files only. The CLI reads all outputs back and rereads original inputs
before a candidate-only receipt. Require exit 0 AND complete
trame.proof-generation/1, status candidate, released ~, plus stdout flush.
Private quiescent parents are required; these snapshots do not establish
safety against privileged concurrent path replacement. Failed I/O may leave
unaccepted partial files in the newly created directory. Tagged M1 exits
4/5 remain tagged exits; core invalid/I/O is 2, unsupported 3. Diagnostics
check stderr flush. Resource failure ends the process attempt: no strong
recoverable-resource guarantee is claimed for constructors/local temporaries.

## Final public profile, not the superseded B-map proposal

Histories are Map Nat (Map Int Word64). The final transfer profile has
OLD plus four histories SP/ST/CP/CT, prefix/tail counts, arbitrary other-stage
value maps and explicit queried source/temp/destination keys. Stage's
selected hit reads CURRENT SP[NSP]; copy's selected hit reads CURRENT
CP[NCP]. Neither OLD-source readback nor simultaneous-copy results are
assumed. Prefix/tail one-put transitions and four explicit NE profiles
protect SrcKey during SP, TempKey during ST/CP, and DestKey during CT.
No source/destination separation is added. The literal path does not require
a valid/disjoint SrcKey and does not invoke source protection unnecessarily.

The constructor retains all supplied range/scale/count/address/alignment,
region and forward-copy premises. It does not infer actual safety from
functional map equations. Stage/copy chronology, aliases, duplicates,
permutations and zero count are not replaced with a parallel assignment.
P73's removal of the earlier B map avoids any arbitrary Bool case-split
axiom. The constructor never changes a root to a proposed alternative.

## Proof construction

Read-only P55 supplies map lookup, capture-aware whole-expression rewriting
and equality composition; P45 supplies bounded arithmetic, Nat binder opening
and induction utilities; P34/P20 supply value/context/DAG packaging helpers.
No long helpers are copied, no previous task edited, and no independent P73
implementation or proof-kernel implementation is inspected/imported.

Own construction modules perform:

* Actual H facts/conjunction projection; bounded allE at current Nat variables
  and zero; guarded impE only after constructing the actual antecedent.
* Closed Nat nonnegativity proved through ind, then lifted/weakened and
  instantiated. It is not assumed as a new profile premise.
* Universal Int introduction for transfer-frame's arbitrary X. Old H is
  lifted exactly under X before introducing its existing separation guard.
* Refl/subst/transitivity plus explicit read-after-put hit/frame rules.
  Derived NE facts may come from supplied guards, reverse-key negations or
  checked linear strict-index evidence; no order-totality assumption.
* Generic prefix-frame induction over the ACTUAL supplied predicate. Base
  opens at zero; successor lifts old H and appends exactly the inductive
  predicate, then discharges it with ind. No desired invariant in root H.
* On demand, a history-read frame helper under ONLY the actual matching
  transition and key-protection premises. It proves all p<=N:
  read(Hist[p],X)=read(Hist[0],X). Both profile premises are discharged with
  impI; explicit weak/impE restore the full unchanged supplied root context;
  allE at N yields the needed endpoint. This helper is a proved lemma, not
  an assumed readback or semantic bridge.
* Final current-state composition follows CT tail to CT[0], the actual
  destination hit/current-temp load, CP prefix, ST tail, the actual temp hit/
  CURRENT source load (or Literal), then SP prefix and OLD. Source/target
  state permutations are not used to invent input equalities.
* Stride-eight arithmetic uses P45 linear candidates and additional exact
  one-premise coefficient search 4..8. Key inequality comes from strict
  order via local equality assumption, typed subst and lin contradiction.
  No host-sized approximation of symbolic indices/bounds is used.

The eighth-signature update includes transfer-frame: all X:Int, under the
balanced conjunction of both hit-key NE conditions and four phase-index NE
profiles, CT[NCT][X]=OLD[X]. Universal introduction supplies arbitrary X;
the exact guarded source/temp/destination frame composition then applies.
No protected-key condition is added to root H. Literal-transfer omits local
SrcKey bounds and SP/SrcKey protection exactly as specified. Zero-count's
three maps use only its two base identities. Root order remains exactly the
received array; no seven/eight-root count is enforced by the constructor.

The local helper requires canonical matching profile forms:
all Nat p, imp(p<N, eq(Hist[succ p],put(Hist[p],Key(p),Value(p))))
and all Nat p, imp(p<N, NE(Key(p),X)) (either NE orientation).
Here p<N is literally lt(toZ(p),toZ(N)); profile expressions are taken from
actual proved H facts, including conjunction projections, not invented.
Physical variable-to-compound address definitions are not expanded as global
rewrite rules: doing so would lose the exact keys in the supplied protected
frame profile. Direct matching equalities can still be used. The helper
validates matches syntactically; other equivalent encodings may
fail unsupported pending another explicit constructor. Values can be
arbitrary/current-read expressions; the frame proof does not pre-assume them.

Fact closure uses three bounded passes; <=256 actual derived facts and
<=17 Nat witnesses (current variables and zero). Arithmetic searches the
32 most recent available order facts, not an altered H. This is proof-search
selection only; unused H stays in every selected root. P45 small-coefficient
search plus factors 4..8 is intentionally incomplete. Pure shape/affine
checks guide candidates, not a local inference checker. Closed supported
formulas can receive eval candidates without evaluation; only the separate
kernel decides truth. Cyclic/unsupported rewrite paths terminate at guards.

## Scope and limitations

P73's exact eight-root public signatures and authorized selected goal/problem
bytes have been read as public data. Successful build, byte compatibility
and independent replay remain integration gates. Prefix-frame, transfers,
transfer-frame and stride constructions
are implemented against the public final profile; successful compatibility
and complete replay remain UNESTABLISHED. Exact transition/NE guard matching
is the main interface check required at integration, not justification to
weaken goals. A different encoding must be supported or reported unsupported.

No instruction decoding, ISA, physical validity/aliasing/ownership, payload
representation, literal limb expansion, faults, caller, history linkage,
coverage, runtime accumulator or progress claim follows. Explicit physical/
profile preconditions and generic per-use ranges remain caller/bridge gates.
Uniform symbolic Nat induction does not unroll 512 limbs, reorder values or
assume that all moves execute. No permutation/duplicate restriction is added.

Existing guards stay unchanged: <=4 MiB each record; 1..4096 received roots;
<=1024 domain entries, <=2048 hypotheses; depth <64; <=32768 construction
proof/cache nodes; 8,000,000 compact arena nodes; separate 20,000,000
instrumented work budgets. Final root closure prunes unused construction
nodes and renumbers every reference. The current full eight-root array is processed unchanged;
if a complete goal still exceeds limits, stop for independently rebound
complete decomposition, never drop terms or raise caps. Fit/time/memory and
failure-exception recovery are not measured/proved.

## Supervisor build, replay and controls

Preserve exact manifest-relative source paths in isolated scratch and copy
this quoted-path manifest to scratch bootstrap/host/tools.trc ONLY. Use a
separately selected trusted startup; never edit protected wiring:

```text
START build native_move_candidate NEW_EXECUTABLE
START check native_move_candidate NEW_EXECUTABLE INPUT_PIN
START build native_move_candidate_controls NEW_CONTROLS
START check native_move_candidate_controls NEW_CONTROLS CONTROL_INPUT_PIN
NEW_CONTROLS PROBLEM GOALS
NEW_EXECUTABLE PROBLEM GOALS NEW_DIRECTORY
recovery-verify derivation NEW_DIRECTORY/problem.trc NEW_DIRECTORY/goals.trc NEW_DIRECTORY/derivation.trc
```

INPUT_PIN and CONTROL_INPUT_PIN are distinct program-specific receipt input
pins independently bound to actual ordered source/tool bytes, not Git HEAD
or executable digest. Retain all exact bytes, tool/product identities,
commands/settings/timings and failures. Require checker exit 0 and
trame.derivation-result/1, status checked, released ~. Independently validate
ALL role references, complete P73 catalogue, actual profile premises,
nonvacuity, selected generator-source/executed-tool linkage and bridges.
Startup/compiler/host/OS remain explicit trust inputs.

Controls construct four real supplied packages; compare deterministic bytes,
separate writable ownership, input retention and lifetimes. Eight strict
negatives cover stale binding, empty/missing/duplicate/mixed goals,
unsupported division and malformed problem/goals. Another 64 reproducible
pseudorandom byte-offset mutations retain stale bindings; these are stress
controls, not secret randomness or cryptographic tests. Require exit 0 and
trame.proof-generation-test/1, bindingMutations 64, packages 4, refusals 72,
status passed, released ~. Wrong diagnostic family/exit/kind/code never counts
as an expected refusal. These controls are not proof acceptance.

Owner replay must include zero count, local swap/duplicate and literal cases,
current-vs-OLD staging/copy distinction, 512-limb symbolic bounds, all eight
actual selected roots and complete premise binding. Rejection controls:
change a reachable lookup key/premise, corrupt an ind successor predicate,
or increase a stride lin slack by one, keeping sequents/problem/goals/roots.
Require separate-kernel rejection. CLI negatives include malformed/extra
arguments, stale inputs, unsupported late goal (destination absent), existing
sentinel paths, unsafe/missing/denied parents, altered originals/readback,
and file/stdout write/flush/close failures. No validation outcome is claimed.
