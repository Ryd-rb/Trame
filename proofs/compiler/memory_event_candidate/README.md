# Memory-event candidate (P121)

Untrusted ordinary Trame `!s2` construction for P120's u8 LOAD31/STORE32
byte-observable P59 projection. Frozen compiler base:
`6080ea2d874b780df47a1633ca994de011b37029`. Only this folder is owned.
No protected source, independent generator/checker, host wiring or earlier
producer is edited. Status remains **candidate**, never checked/released.
This author has run no project code, builds, controls or replay. Coordinator
results belong to their exact prior packets, not this unvalidated refreeze.

## Transport and exact statements

```text
memory_event_candidate PROBLEM GOALS NEW_DIRECTORY
memory_event_candidate_controls PROBLEM GOALS
```

`r_me_package(c,problem_raw,goals_raw)` returns owned refs[3]: unchanged original
problem bytes, unchanged original goal bytes, canonical compact derivation bytes
without a final LF. Drop once using `r_me_package_drop` (nil allowed). Inputs are
borrowed; outputs do not borrow the proof arena. CLI requires a fresh directory,
retains/rechecks both input identities and bytes, and requires successful writes,
flush/close and stdout flush. Partial outputs confer no credit. Use frozen files
and a privately controlled parent; this is not a path-replacement defense.

Each package has exactly one received root, goals <=128 KiB and problem <=4 MiB.
All ordered Artifact roles are preserved, without filtering/folding or a 128-role
restriction. The last goals Artifact binds received bytes; the derivation binds
the actual original problem. Its root D/H/B is compared literally with the input.
No unsupported recipe/resource is promoted to a partial package or impossibility.

All 120 supplied public goals remain eligible for the same CLI: codec; each
selected class's success-step-0..18, denied-step-0..24, success-observable and
all ordered cuts; and both independent-done OPEN roots per class. Mandatory
independent index/coverage comparison remains external. A checked subset does
not establish a step or inventory. No goal ID has a special success/refusal route.

Original P52 D/H remain unchanged, lifted over eleven appended entries:
PS/PT:Nat, OS/OT:Int, DS/DT:Bool, FS/FT:Event, siteS/siteT:Nat,
SiteMap:Map Nat Nat. LOAD has 35 domains; STORE-u8 37. These final entries are
v10..v0. FS/FT stay independent. Original distinct STORE bytes use only their
received paired input equality. Revised H explicitly includes preceding P59
Inv(n)'s eq(DS,DT), paid/OS equality and active hypotheses. No premise is added by
this constructor. Source outcome/cut assumptions come only from the actual H.

The four supplied independent-done roots (current ordinals 59,60,118,119) remove
only that done equality, retaining their exact outcome H and doneNext equality.
They are still attempted normally, expected to remain structural refusals.
Neither revised components nor propositional doneNext / not(doneNext) facts
close them. Boolean equality is never inferred from negation/refutation. This
is not a claim that those semantically true equalities are impossible.

## Focused changes after the supplied profiler evidence

The failure-only diagnostic packet preceded this logic refreeze. Coordinator
feedback identified root-only byte reuse and whole-formula alias rewriting that
allocated millions of arena nodes for very few proof nodes. No cap was raised.

- **Exact byte lifting:** `byte.trame` gets the actual emitted closed foundation
  index from the exact sequent cache, then explicitly lifts through each D sort
  and weakens through every H entry before allE. It does not search final roots,
  register fake extra roots, assume a lemma or import a previous certificate.
  The foundation still has all 256 ordered closed eval cases and enum, proving
  uint bounds and wrap(8,uint(b))=b for every Word8.
- **Dominant guards first:** `logic.trame` keeps only actual hypothesis and and-
  elimination facts, not eager alias-normalized copies of every formula. Queries
  transport needed facts through the received equalities. Refutation of a guard
  uses its explicit failed leaf, or explicit implication/or structure, with real
  hyp/weak/and/orE/impI/impE/subst nodes. No unrestricted Bool split is inserted.
- **Contradiction before large conclusions:** implication synthesis first tries
  to refute its exact antecedent from the existing context. It then discharges
  that temporary assumption by a small explicit contradiction and absurd, rather
  than rewriting an enormous unreachable consequent. If the antecedent is known
  positively, the consequent is attempted in the smaller existing H and explicitly
  weakened before impI. Otherwise ordinary implication introduction remains.
- **Demand-driven values:** `proof.trame` projects selected tuple fields, decides
  actual ite guards, and performs actual map lookup before examining constructor
  children. Unselected branches remain in typed kernel terms; proof construction
  does not execute them. Mapped-site keys and guarded first-terminal operands
  are reduced before read/projection. Equality uses positional congruence, not a
  whole-formula alias sweep. Scalar fallbacks normalize only requested operands.
- **Local memo only:** successful facts, equalities, head reductions and logical
  derivations are memoized under exact D/H and structural operands, within one q.
  Entries contain arena IDs/proof indices, never verdicts or cross-run citations.
  At most 32,768 entries use fixed 48-byte host records; when full, insertion stops.
  Cache scans charge existing work. No failure is treated as a proof. Metadata is
  dropped with the package. Existing r_sel_emit and proof serialization/pruning
  are unchanged: no opt-in emission adapter or shared helper edit is used.

### Observable and ordered-cut follow-up

The supplied exact observable terms wrap an `ite` payload, not an immediately
visible `uint`. Head synthesis now first proves the actual payload selection,
then reduces its destination readback and applies the same Word8 foundation.
No codec premise, cast axiom, payload replacement or source success is inserted.

A fully constructed refutation `not D` is now also registered as that positive
Boolean theorem in the exact D/H-scoped fact memo. Successful search results are
likewise reusable as proved facts. Thus a cut's derived source/target denials can
support later fault/terminal/capture/readback terms, without assuming them or
rebuilding a different first-failure predicate. Entries remain actual prior proof
indices; no derived result is appended to root H or used before its derivation.
No order/cut/site statement or resource cap changes.

Heavy P01, selector/scalar/memory-step, xbytes and grant fact/linear helpers are
imported read-only through the local quoted-path manifest. No oracle, inference
checker, independent producer or machine interpreter is linked. Closed eval
nodes are untrusted proposals for the separate kernel, not a local evaluator or
truth verdict. General equality uses equality/lookup/projection/branch rules or
the byte foundation; paired order inequalities never become an equality.

Limits remain 4 MiB output, 32,768 proof nodes, the original 8M proof-value arena,
original work/context/depth limits and 64 order facts/five-term affine search.
No term, goal, hypothesis, root membership or source claim is weakened. Final
backward pruning retains exactly the ordered roots' transitive proof closure.
General recoverable-OOM cleanup of every imported temporary is not proved.

## Failure-only diagnostics

Stderr on a failed package receives one bounded compact
`trame.memory-event-diagnostic/1` record before the unchanged original refusal.
Successful packages emit none. Reporting is best effort; its write failure is
caught without replacing the construction failure. Only the controls harness can defer a report for an expected rejection. Invalid
bindings must match the existing invalid-input kind; unsupported controls must
match both native unsupported kind and the exact final construction-unresolved
message. Only those matches are quiet. Resource, IO, internal, M1 unresolved and
other unexpected failures still emit the full diagnostic and are rethrown. The
public CLI always reports failures, including the four OPEN roots; its stdout
and exit/refusal behavior are unchanged. Expected failures are never successes.

Reports include validated goal/cut ID (max96 ASCII bytes plus truncation flag),
last stage/call site, D/H sizes, last depth markers, term ID/kind/shallow arity,
current/entry proof-node/work counts, root count, arena used/cap/ref slots/deltas,
memo entries and byte enum/foundation/context-cache/lift indices. A supplemental
unresolved-leaf snapshot retains the deepest requested search miss (latest tie),
its D/H sizes, arena ID/arity, mark number and whitelisted top/left/right operator
tags. It survives the final root-refusal marker; it is construction evidence,
not a semantic counterexample or a claim that proof is impossible. `~` means no
index. `first-reuse` now records the exact current-context cache query; `last-reuse`
records the final explicit lift/weak result. `last-path` is last marked construction
positions, not a native stack; stale sibling markers are not active-call evidence.
`marks-by-family` counts markers, not calls, in plain/facts/normal/search/byte/
package order. Counts are construction metadata, not checked coverage or bytes.

No term, source bytes, runtime value, filesystem path or environment data is
dumped. Diagnostics do not allocate in the proof arena or charge/raise proof
budgets. Fixed fields and <=64 constant labels bound each report below 4 KiB.
No post-fix timing or diagnostic execution is claimed here.

## Reproduction and controls (owner-run)

Copy the complete manifest-selected source closure to private scratch; place this
manifest at scratch `bootstrap/host/tools.trc`, never edit protected host wiring.
Use separately admitted absolute startup/checker paths. Each program needs its
OWN independently bound source INPUT_PIN from its new build receipt, not its
product hash or the other program's pin. Both pins change with this closure.

```powershell
& $Start build memory_event_candidate $Candidate
& $Start check memory_event_candidate $Candidate $CandidateInputPin
& $Start build memory_event_candidate_controls $Controls
& $Start check memory_event_candidate_controls $Controls $ControlsInputPin
& $Controls $Problem $Goals
& $Candidate $Problem $Goals $NewDirectory
& $Checker derivation "$NewDirectory/problem.trc" "$NewDirectory/goals.trc" "$NewDirectory/derivation.trc"
```

Check each exit before dependent commands. Independently regenerate/compare the
complete P120 source/CODE/dependency-bound bundle, then attempt every exact
singleton, including the four OPEN roots. First repeat representative profiler
failures; then regress all prior successes, all misses and lifecycle controls.
Kernel success requires exit0, trame.derivation-result/1, checked, released ~.
Retain exact bytes/digests, commands, actual pins and diagnostics. Construction
success alone is not proof acceptance; no new result is claimed by this refreeze.

Controls retain repeated complete construction/byte comparison and
lifecycle disposal; original input retention; malformed/missing binding and
32 seeded stale-binding mutations; unresolved bare false, unrelated maps and
both independent-done shapes. Unsupported negatives now require their exact
expected construction reason, not a generic resource refusal. Positive cases
exercise full byte codec, guarded
hit, denied retention, ordered cut/reason and paired done laws. Separately test
missing args/files and an existing destination, preserving it. Kernel negatives
should corrupt denied retention, payload/round-trip, mapped site/opcode/clock,
cut order, a required antecedent/enum instance, or lookup/branch premise. Missing/
altered index or shard coverage must fail independent bundle comparison.

## Open gates

Full normative memory-event codec, allocation/heap identity, physical permission/
liveness/representation, physical fault chronology and clock interpretation remain
open. No P91 ledger is regenerated; exact STORE equality is not weakened. P52's
guard order is not relabeled physical first-fault order. Other types/opcodes stay
residual. Opaque Int-state decoding, arbitrary P59 R versus Rmem, actual TS/TT
commutation, trace/history interpretation and global H10 remain open. Source/
executable correspondence, build admission, translations, kernel/host/runtime/
hash/OS are trust boundaries. No whole-compiler, total-execution, native/physical
result or release follows.
