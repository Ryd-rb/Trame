# Untrusted arithmetic range candidates

P36 for compiler source base `6080ea2d874b780df47a1633ca994de011b37029`.
Supervisor P36-02 built/checked the prior two CLIs; both refused real P35
shape #3 with exit 5. This revision addresses that capability gap. No build,
test, inspect run or replay of this revision was run by this writer.
Only the authorized public A/shapes.trc and S3 problem/goals records were
read; no independent generator/checker implementation was inspected.

## Commands and binding

```text
arithmetic_candidate PROBLEM GOALS NEW_DIRECTORY
arithmetic_candidate inspect SHAPES.trc
arithmetic_candidate_controls PROBLEM GOALS
```

Normal mode remains whole-shard, 1..32 ordered unique selected IDs. It copies
problem.trc/goals.trc byte-for-byte, binds actual problem bytes and emits a
canonical complete derivation.trc with no final LF. Exact spelling, received
whitespace and final LF are not normalized. Unknown/unsafe members refuse
ALL output, not merely that member. Final goals binding/circular-role checks,
full-sequent caching, fresh-directory lifecycle and input revalidation reuse
scalar_candidate/records.trame and numbers.trame read-only. Scalar generate
is not selected. No proof checker or evaluator is selected/implemented.

The library `r_ac_package(c,problemRaw,goalsRaw)` borrows immutable inputs
and returns separately owned [problem,goals,derivation] buffers. Drop once
with r_sc_package_drop (nil allowed). CLI construction precedes fresh-directory
creation; original bytes/identities are checked before/after writes and all
three writes are read back. Require successful complete flushed receipt.
I/O failure can leave output without success; paths must be private and
quiescent. No privileged concurrent-replacement defense is proved.

## Supported plans and proof construction

B must be `[and [le [z MIN] E] [le E [z MAX]]]` or strict `lt` above.
Canonical signed literals, Int variables, nested add/sub and multiplication
with a literal on either side are planned. Literal coefficients may be zero
or negative; negative multiplication swaps endpoints and proof sides.
Variable-variable multiplication, division/remainder, shifts, wrapping/bit
operations and conditional expressions have no arithmetic plan.

D may contain Int/Bool (at most 32 entries); H at most 64 items. H retains
its original exact order. Inclusive literal lower/upper intervals are read
from H, with duplicate/missing/inverted interval pairs refused. An Int local
may lack both bounds only when a supplied defining equation exists. At most
one equation per lhs local is admitted. Equations are supplied assumptions,
never inserted into H or inferred from an instruction's successful prefix.
Unused Bool/ite definitions can remain in H but supply no arithmetic bounds.
Other path-hypothesis forms are unsupported, not silently simplified.

A local may use its typed interval or unfold its supplied `[eq LOCAL RHS]`.
RHS can itself use aliases and affine operations. No variable-index direction
is assumed: P35's larger-index lhs can reference a smaller-index local;
older-style input orientation also works. A visiting set/depth cap prevents
unbounded unfolding. The unfolded interval is used only when contained in
its typed interval (or when no typed pair exists); otherwise the typed pair
is retained. No intersection/correlation solving or infeasibility argument
is attempted. This deliberately incomplete choice can refuse true goals.

Planning constructs no proof nodes. Only after BOTH requested bounds fit a
plan are needed bound proofs emitted, preventing speculative unused nodes.
Each endpoint is derived with hyp/lin. Add/sub combine endpoint premises;
literal multiplication uses its exact nonnegative absolute coefficient.
Alias transport uses hyp/refl/subst to reverse the supplied equality and
transport each bound. Substitution explicitly lifts the old variable under
its binder. Final weakening slacks are inferredLower-MIN and
MAX-inferredUpper (minus one for strictness), followed by andI. Exact
D/ordered H/B caches share claims without conflating different contexts.
No nonlinear bounds or unchecked successful prefixes are asserted.

P35 shape #3 can now plan v1=v0 using v0 in [0,65535], then v1+10 in
[10,65545] inside [0,4294967295]. This is a construction argument, NOT a
reported replay. Unsafe full-width increments/multiplications remain open.

## Inspect is only an authoring hint

Inspect reads a raw ordered `!1 [[id [D H B]] ...]` stream (up to 4096
entries, including the public 523-shape inventory) and attempts each formula
in an isolated candidate context. It returns zero-based `supported` and
`unproved` index arrays in trame.arithmetic-authoring-hint/1 with status
untrusted-hint, released ~, and an exact input Artifact reference. It emits
NO derivation and no checked/released result. Malformed input aborts;
unsupported/resource attempts are unproved hints. Partial stdout is invalid.
The receipt describes only read bytes, not privileged path stability.

A supported hint is NOT proof validation or source coverage, and an unproved
hint is NOT a counterexample. An independent selector must regenerate/rebind
any selected shard, retain every omitted/dead/cold site in the inventory as
unresolved, and independently replay exact produced artifacts. Inspect does
not change normal mode's all-or-nothing selection or authenticate shape IDs.

## Explicit trust and open gates

All statements are conditional on ALL original H, including ambient result
bounds and equations. Nonvacuity/consistency of full H is NOT established by
interval parsing; cyclic/contradictory prefix equations are not evidence of
safe execution. The independent nonvacuity gate remains mandatory. Source
instantiation, successful-prefix establishment, source-to-sequent and machine
semantics, complete inventory/shape IDs, caller/memory/fault/termination
contracts, independent exact replay and release authority remain open.
No checker agreement, whole-function safety or publication follows here.

Inherited limits: 32768 proof nodes, 2000000 charged work units, 4096-bit
arithmetic, 128-container nesting, 4 MiB each input AND full wrapped output.
Plan depth is 32. Transient numeric/plan/control exception paths have no
proved recoverable-OOM guarantee: resource failure is fatal to that process
attempt; discard process/outputs. Inspect's per-formula failures likewise
remain unproved, not validation. No allocator/lifecycle theorem is claimed.

## Supervisor build, pins, controls and replay

Local quoted-path manifest.trc is NOT installed host wiring. Follow the
isolated scratch-tree procedure in ../generator/README.md; freeze selected
relative sources, manifest, startup and settings, keeping the independently
trusted checker outside this closure.

```text
START build arithmetic_candidate NEW_EXECUTABLE
START check arithmetic_candidate NEW_EXECUTABLE INPUT_PIN
START build arithmetic_candidate_controls NEW_CONTROLS
START check arithmetic_candidate_controls NEW_CONTROLS CONTROL_INPUT_PIN
NEW_EXECUTABLE inspect P35/A/shapes.trc
NEW_CONTROLS P35/S3/problem.trc P35/S3/goals.trc
NEW_EXECUTABLE P35/S3/problem.trc P35/S3/goals.trc NEW_DIRECTORY
recovery-verify derivation NEW_DIRECTORY/problem.trc NEW_DIRECTORY/goals.trc NEW_DIRECTORY/derivation.trc
```

Obtain independent program-specific INPUT_PIN and CONTROL_INPUT_PIN from
build receipts and bind each to its frozen manifest/selected closure. Neither
HEAD, source base, executable hash nor the other program's pin substitutes.
Startup/compiler/host/OS remain trust inputs. First require P35's independent
source/problem/inventory check; exact replay must exit 0 with format
trame.derivation-result/1, status checked, released ~. No pins are fabricated
before builds and no candidate receipt substitutes for replay.

Unrun controls retain ownership, determinism, exact inputs/problem binding,
no final newline, 32/33 shard edge, malformed/missing/inverted/unsafe/mixed
refusals and sixteen seeded pseudorandom rebinding/stale-byte cases. New
positive cases cover the real cast alias, alias chains and negative literal
multiplication; nonlinear refusal is now variable-variable multiplication.
Host-harness controls remain existing output, missing/changed files,
write/read/close/flush failures, stdout failure and interrupted output.
Inspect record completeness, supported/unproved disjoint exhaustion and
fresh isolated contexts require supervisor checks as well.

Independent negative: increase one generated lin node's final slack by one,
retaining sequent/roots/problem/goals; replay must reject with proof.lin.
Append a byte to goals without rebinding: reject binding, not budget failure.
