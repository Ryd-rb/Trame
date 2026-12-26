# Symbolic native select candidate

Untrusted !s2 proof constructor for independently selected SELECT obligations.
Historical authoring base: 6080ea2d874b780df47a1633ca994de011b37029.
The current compiler SUBJECT is the exact `compiler.trc` byte stream (33,242
bytes), SHA-256
`d2ee4b6c172ed333afaa41e7fc5d9e0fd550749c73cbf964fdca4fcc646ce487`.
This is not a program INPUT_PIN, a product provenance receipt or a new validation
result. Regenerate/select against independently admitted current subject and
dependency registrations; historical pins and results do not transfer. The
candidate binds received problem/goals, not their source correspondence.
See the [index pairing guide](../README.md#native-select-and-scalar-family-step-pairings).

No build, execution, checker replay or target-code validation is claimed by this
update. Historical authoring descriptions below keep their original scope.
Only this directory is owned; no PE, native emitter, independent generator or
hardware oracle
is imported or inspected. The reusable data factories are P01's unchanged
module; compact/arena/serialization helpers are unchanged host dependencies.

## Exact boundary

The public schema relates p:Bool and c:Word64 by one positive disjunction:
(p=true,c=1) or (p=false,c=0). Four independent Word64 inputs form true and
false two-lane tuples. Source selects true on p; target selects false when
c=0, true otherwise. The constructor discharges both canonical arms using
orE, branch, literal 0/1 eval facts and explicit subst congruence. A
contradictory *child* arm of a constrained true/false goal is discharged by
an explicit literal conflict/absurd derivation, never by assuming its goal.
No alternatives, output equality or other hypothesis are added to roots.

Full Word64 lanes stay symbolic, including both lanes of 128-bit values;
there is no truncation, packing enumeration or finite-value substitution.
The constructor also handles functional bank update congruence and unequal
key lookup frames. Closed witness conjunctions/disjunctions are constructed
from reflexive equalities, not a general evaluator. Gate eval construction
is limited to the explicit Bool and Word64 zero/one literal table; the
independent kernel checks every use. Inactive arms remain present in the
original terms and must satisfy the independent source/target definedness
and eager-evaluation obligations. Logical branch equalities do not prove
machine evaluation order, native instruction semantics or memory safety.

The actual seven public records are received: select-result, select-true,
select-false, select-bank, select-frame, and both closed witnesses. Bank
terms use Map Nat (Tuple Word64 Word64), with destination/observation Nat
keys; the bank root equates whole put maps and the frame root reads the
non-destination slot. Witness pairs are (1,2) and (3,4). The unchanged
congruence/lookup/witness recipes target these exact shapes. Acceptance
remains pending separate regeneration/comparison and kernel replay. Trusted open boundaries include
canonical input establishment, source-to-term and CMOVE-to-term translation,
full value representation, definedness, allocation/grants, actual native
instruction selection/decoding and the admitted build/runtime/OS closure.
No successful candidate or checked roots grant release authority.

## API, exact bytes and lifecycle

r_nsc_package(c,problem_raw,goals_raw) returns owned refs[3]: exact copies of
problem/goals and canonical derivation bytes without a final LF. Drop once
with r_nsc_package_drop; nil is allowed. Inputs/context are borrowed and
outputs do not borrow the proof arena. Separate calls have independent
writable arenas. Every root must match its received sequent; closure pruning
retains all roots and their complete premises. Unsupported shapes stop
unresolved; no placeholder or omitted proof is emitted. Limits: 128 goals,
32 domain entries, 64 hypotheses, 32,768 nodes, construction ticks 2,000,000,
structural depth 128 and proof/reduction depth 48, 4 MiB records. Artifact
roles have no 128-role cap: the positive parsed count is bounded by the
original problem byte length, and the growable uniqueness map is sized to
that full count. Both library inputs are explicitly capped at 4 MiB before
parsing; parser/host resource limits still apply. Goals retain their separate
128-goal cap. The coordinator supplied a 30,920-byte, 304-role problem that
the prior role cap refused. Every role, including each compiler-module role,
is validated in order and preserved in the original problem bytes; none is
folded, filtered or replaced. Binding retains its current Artifact and role
map in the captured package state, so ordinary duplicate-role, malformed-role
and stale-binding refusals clean them before dropping the parser. Separate
host/kernel budgets also apply. No strong recoverable-OOM guarantee is
claimed for all inherited or temporary allocations; failure is terminal.

CLI: native_select_candidate PROBLEM GOALS NEW_DIRECTORY. It binds the
final goals Artifact, preserves ordered problem bytes, refuses circular or
duplicate roles/goal IDs, rechecks original file identities/bytes and writes
only fresh files after all construction. The host checks complete writes,
flush/close and stdout flush. Require exit 0 plus the candidate receipt;
partial failed outputs carry no authority. Freeze inputs in a private parent
against path replacement. Other role contents require independent admission;
this producer cannot authenticate its own source-to-goal relationship.

## Reproduction and pending controls

Copy every manifest-selected relative source into a fresh private scratch
root and put this manifest at scratch bootstrap/host/tools.trc only. Never
replace a protected manifest. Use an admitted absolute startup, not a shell
alias; freeze the ordered source closure and each program's independent
INPUT_PIN from its build receipt. Do not reuse one program's pin for another.

~~~powershell
& $Start build native_select_candidate $Candidate
& $Start check native_select_candidate $Candidate $CandidateInputPin
& $Start build native_select_candidate_controls $Controls
& $Start check native_select_candidate_controls $Controls $ControlsInputPin
& $Controls $Problem $Goals
& $Candidate $Problem $Goals $NewDirectory
& $Checker derivation "$NewDirectory/problem.trc" "$NewDirectory/goals.trc" "$NewDirectory/derivation.trc"
~~~

Check each exit before dependent work. Select the read-only checker
separately, never from this manifest. Independently regenerate/compare the
selected inputs, then require replay exit 0 and exact status checked,
format trame.derivation-result/1, released ~. No such run is claimed here.

Controls consume the supplied bare kernel problem/goals: repeat construction
and exact byte comparison, preserve original inputs, drop/recreate packages,
refuse malformed problem and empty/missing goal bytes, refuse 32 seeded
single-byte goal mutations against the unchanged binding, and stop unresolved
on false with empty assumptions. Additional wide controls create an
in-memory problem of at least 512 roles (or one more than the supplied
count), retaining every original role in order and inserting unique empty-
artifact control roles before the original final goals reference. They
construct a complete candidate and compare its problem/goals bytes exactly.
Separate wide copies must refuse a duplicate role, an empty/malformed
Artifact record, a goals role moved before the final role, and missing goal
bytes. The synthetic wide problems are control-only, not replacements for
P41's independently selected closure; no files are emitted for these
controls. Near-budget inputs without padding headroom may stop unresolved.
No controls in this revision were run by this writer. Their status remains
candidate; these are
producer lifecycle/binding controls, not independent proof acceptance. Also
exercise missing CLI arguments and an existing destination (preserve it).
For checker negatives, mutate an orE arm conclusion, reverse the target's
zero test, remove a lane or unlift a subst predicate while preserving the
original problem/goals. Require independent rejection, not an accepted or
unresolved verdict. Keep failed copies coordinator-owned and separate.
