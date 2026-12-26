# Local pointer-step proof candidate

Prior authoring metadata below is historical. Refreshed obligations for the
current fixed stream-enabled compiler selection require full independent
re-pinning, regeneration, controls and kernel replay; prior artifacts or results
do not transfer to that selection. No new validation is claimed here.

P58 untrusted Trame `!s2` producer. Frozen compiler base:
`6080ea2d874b780df47a1633ca994de011b37029`.
No protected source changes, evaluator/checker imports or authority changes.
No builds/tests, proof replays, timing runs or Git operations were performed
by this writer. The revised P53-03 public problem/goals records were inspected
read-only against the supplied segmented syntax. Integrated construction and
independent replay remain pending; inspection is not validation.

## Segmented scope and retained open join

The owner authorized independent segmentation of the P53 frame-preservation
clause, not edits to public goals by this producer. The full conditional
source/target frame equality is unchanged. For the SAME other key, SAME ite
frame expression and original disequality, preservation is stated separately
under each side's success guard and its negation, as implications. Selected
root H is not extended. Clause 5 retains the exact outer Q implication and
the ordered source-success/source-fault, target-success/target-fault pairs:

```text
(imp Q (and (and (imp ds Rs) (imp (imp ds false) Rs))
            (and (imp dt Rt) (imp (imp dt false) Rt))))
```

Q is destination != other; Rs/Rt keep the actual prior conditional-read
expressions. This is explanatory notation only.
All other pointer, fault, offset/POS, ledger and frame
clauses retain their independently supplied D/H/B and ordered identities.

The former unguarded branch-join frame identity remains explicitly
**UNRESOLVED**. The separately retained `join-goals` / `join-problem` are
not claimed by this assignment. It is not claimed proved by these segmented
implications.
The old public shards are not silently rewritten, partially emitted or
relabelled as complete. If an entire input shard cannot be constructed, no
output directory is created. This is not a claim that the old theorem is
false or impossible; no supported derivation for that join was found here.

Each supplied implication is introduced with `impI`'s exact local premise,
then discharged. A guard or its negation must be available in that exact
local context before `branch` is emitted. For successful preservation,
contextual `subst` transports the branch equality through `read`; `lookup`
uses the supplied key disequality (deriving reversed orientation through
symmetry/implication when needed). For the fault side, branch reduction and
reflexivity preserve the original frame. No arbitrary Boolean split,
conditional-map identity axiom, order axiom, safety assumption or weakening
of a selected root is used.

## Construction and read-only reuse

`candidate.trame` adds evidence-driven ite/read reduction to structural
congruence, using exact hypotheses and projection from supplied conjunctions.
Input correlations work at Nat/object-ID, Word64 offsets, Word128 deltas,
Boolean guards and typed Map frames/ledgers; static wrap widths stay static.
Expressions are not numerically evaluated here. Reflexivity, symmetry,
transitivity, contextual substitution, supplied definitions toward older
variables, conjunction/implication construction and optional universal
introduction emit ordinary proposed kernel nodes.

Read-only dependencies are P34's scalar candidate data/shape/assumption/
lookup/shift helpers and the selector candidate's context/cache/congruence/
serialization factories. They are explicitly authorized producer libraries,
not independent checker or obligation-generator implementations. The shared
DAG cache keys exact D,H,B. The shared root-closure serializer removes unused
construction nodes and renumbers every premise before serialization.
P34's package/CLI are not imported; the local package invokes this strategy.

Closed supported formulas may receive `eval` candidates without being
evaluated by this producer, as in the reused construction strategy. Only the
separate kernel can validate them. Unsupported grammar/correlations or an
unavailable conditional-frame guard stop the whole shard; matching an
operation name is never a successful proof verdict.

## Commands, ownership and binding

```text
pointer_step_candidate PROBLEM GOALS NEW_DIRECTORY
pointer_step_candidate_controls PROBLEM GOALS
r_psc_package(c, problemRaw, goalsRaw)
    -> owned refs[exactProblemCopy, exactGoalsCopy, canonicalDerivation]
r_psc_package_drop(package)
```

Inputs are borrowed, unchanged buffers. Returned package and byte buffers
are separate writable owners; drop once. Nil package drop is allowed.
Existing destinations are refused. Exact problem/goals bytes, including
legal alternate spelling, are copied unchanged. The final problem reference
must bind the received goals role, length and computed SHA-256. Circular or
premature roles reject. Every supplied ID, root order and sequent is retained;
missing, duplicate or unsupported goals stop the entire package before mkdir.
No input digest or proof material is accepted as a CLI argument.

The derivation is `trame.derivation/1`, with canonical shortest legal quoting,
byte-sorted map keys, single separators and **no final LF**. The process
receipt uses LF framing and says `status candidate`, `released ~`, never
checked. Only fresh problem.trc, goals.trc and derivation.trc are written.
All outputs are read back for exact equality; both original files are read
again before the receipt. Use a private quiescent directory: repeated reads
do not prove protection against privileged path-replacement races.

Registered state, completed parsers, proof storage, caches and packages are
cleaned on ordinary raised errors. File create/write/flush/close and stdout
completion failures are nonzero. Partial failed output remains unaccepted;
no automatic deletion occurs. Inherited constructors do not establish strong
recoverable cleanup under every allocation fault; isolated injection is a
pending integration requirement, not claimed evidence.

Inherited limits are unchanged: <=4 MiB each record, 1..4096 goals, <=1024
domain entries, <=2048 hypotheses, syntax depth <64, <=32768 proof/cache
nodes, 8,000,000 arena values, and separate 20,000,000 work budgets. No opaque
file/grant caps were raised. Limits cannot justify dropping a site or changing
an assumption. Other problem subjects, source metadata, authorization and
inventory are not reopened/authenticated from these two input buffers.

## Build and independent replay

Freeze the original source repository, complete selected dependency closure,
startup identity and settings. Copy the quoted-path local manifest and its
selected relative source files to a separate private scratch tree, with this
manifest only at scratch's `bootstrap/host/tools.trc`. Never replace the
source repository's manifest. Every manifest path remains single-quoted as
required by the host grammar, independently of generated-record canonical
encoding. Each program selects its own command entry; no embedded self-pins.
From scratch, use an absolute trusted startup path, not PowerShell's `start`
alias:

```powershell
& $Start build pointer_step_candidate $Candidate
& $Start check pointer_step_candidate $Candidate $CandidateInputPin
& $Start build pointer_step_candidate_controls $Controls
& $Start check pointer_step_candidate_controls $Controls $ControlsInputPin
```

Check every exit immediately. Each check needs its program-specific **input
pin**, obtained from its build receipt and independently bound to the frozen
manifest/ordered-source closure, not its product digest or another program's
pin. Run the independent obligation emitter against the original source repo,
not scratch's replaced manifest, and use its revised exact public subjects:

```text
pointer_step_candidate SHARD/problem.trc SHARD/goals.trc NEW_CANDIDATE_DIRECTORY
pointer_step_candidate_controls SHARD/problem.trc SHARD/goals.trc
recovery-verify derivation CANDIDATE/problem.trc CANDIDATE/goals.trc CANDIDATE/derivation.trc
```

Require complete receipts, every exit status, exact final artifact identities,
and separate checker result `format trame.derivation-result/1`,
`status checked`, `released ~`. A producer/control/build receipt is not
proof acceptance. No supplied or generated private proof artifact is copied
into this folder or checked in.

## Controls and unverified evidence requirements

Local controls retain repeated fresh packages, exact-byte repeatability,
nonshared handles, mutation/drop/input ownership isolation, stale binding,
malformed/missing/duplicate/unsupported goals and recovery behavior. They
include 64 reproducible input-seeded randomized single-byte goal mutations
against the unchanged problem binding: every mutation must refuse.
Additional synthetic data controls cover Nat correlation, typed ledger
congruence, success-guarded preservation, fault-guarded preservation and
refusal of the former unguarded frame join. Synthetic minimal problem
wrappers carry no source, validity or release authority. These controls are
not an independent proof checker and have not been run by this writer.

Independent integration must also cover:

* Exact revised public syntax for BOTH complete selected shards, all clauses,
  both same-key success/fault branches per side, unchanged full-frame
  correspondence and all ledger obligations. Retain the old unguarded join
  as open, not counted among proved revised obligations.
* Missing/extra arguments, missing/malformed/oversized files; no output on
  input refusal. Existing directory/file sentinels must remain unchanged;
  unsafe/reparse destinations and missing parents must fail safely.
* Two fresh positive destinations: exact original subject copies, identical
  canonical derivations and separate replay of both complete final products.
* Freshly rebound changed positive/negative controls: absent source or target
  input correlations, wrong ledger sort, offset interpretation, key or
  destination, missing/reversed guard, changed fault predicate, added safety
  hypothesis, omitted other-key branch, changed root/context or observation.
  Unsupported construction or kernel rejection must not become acceptance.
* Separate checker refusal of wrong branch evidence/arm, wrong lookup key or
  disequality, missing/reordered subst premises, changed binder depth/static
  width, changed input hypothesis, removed impI, stale problem reference,
  altered root order and orphan proof node.
* File create/write/flush/close and final stdout flush faults, including
  zero/error/invalid-count writes and allocation failures at owned lifecycle
  boundaries. Short positive writes must complete. Preserve failed subjects,
  diagnostics and private leftovers; never accept partial output.

All replay/fault campaigns remain the integration owner's work. Preserve
actual frozen input/tool identity, commands, settings, status and diagnostics;
rerun final integrated products after fixes. Explicit open gates include
source-to-term correspondence, source definedness/reachability, typed pointer
validity/provenance, ownership/memory/ledger semantics, the old unguarded join,
whole-machine/compiler refinement and live release authorization. No safety,
execution, cost or whole-machine claim is made.
