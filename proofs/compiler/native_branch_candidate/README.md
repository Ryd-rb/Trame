# Untrusted native conditional-branch candidate

Standalone Trame `!s2` library/CLI for independently supplied P62 common
arithmetic/canonical-byte goals. Frozen compiler base:
`6080ea2d874b780df47a1633ca994de011b37029`. No builds/tests, proof replay or
generated artifacts were run/created by this writer. No independent P62
implementation, checker or ISA interpreter was inspected or imported.

## Exact-byte interface

```text
native_branch_candidate PROBLEM GOALS NEW_DIRECTORY
native_branch_candidate_controls PROBLEM GOALS
r_nbc_package(c, problemRaw, goalsRaw)
    -> owned refs[exactProblemCopy, exactGoalsCopy, canonicalDerivation]
r_nbc_package_drop(package)
```

Inputs are borrowed, nonnil immutable buffers. Returned package/buffers own
separate writable storage; drop once (nil-drop allowed). The final problem
Artifact must bind EXACT received goals bytes/count/SHA-256 under `goals`.
Every prior role is retained, subject to circular/misplaced-role refusal.
There is NO 256/300-Artifact count limit: the received ordered reference
list may exceed 300 entries within the existing 4 MiB parser/record cap.
The candidate does not dereference/validate the other roles' source files.

The derivation binds the complete received problem bytes. Original
problem/goals spelling/LF are copied unchanged; the generated derivation
is canonical compact WITHOUT final LF. Every supplied ID, D, ordered H, B
and root order is retained. Empty/missing/duplicate/unsupported goals stop
the entire pair before directory creation. No filtered catalogue, weaker
assumptions, changed goal bytes, partial output or automatic resharding.

Fresh files only. The CLI reads all outputs back and rereads both original
inputs before its candidate-only receipt. Require exit 0 AND complete
trame.proof-generation/1, status candidate, released ~, plus stdout flush.
Private quiescent parents are required; these snapshots do not establish
safety against privileged concurrent path replacement. Failed I/O may leave
unaccepted partial files in the newly created directory. Tagged M1 exits
4/5 remain tagged exits; core invalid/I/O is 2, unsupported 3. Both mains
check stderr flush. No strong recoverable-resource exception guarantee is
claimed for inherited constructors or local temporaries; discard the process
and outputs after resource failure.

## Public statement coverage / construction

No root IDs, count seven, targets or machine cuts are hardcoded. Strategies
are designed for the supplied public seven-root family:

* bool-arms: independent implications under b and b-implies-false select
  ite(b,T,F)'s corresponding arm. No arbitrary Bool split or excluded-middle
  inference is installed.
* canonical-pc: enumerate ALL 256 Word8 literals in exact unsigned order
  under the actual canonical predicate uint(c)<=1; compare the two PC
  selectors under that predicate.
* relative: exact Int cancellation with the separately typed sint(rel32)
  treated as an opaque integer expression, not a decoded machine address.
* event-choice: the same complete guarded byte enumeration for arm kinds.
* charge: positive abstract fuel permits subtract-one; the increment after
  subtraction conserves fuel by exact linear certificates.
* ordered-observation: canonical byte enumeration compares the actual tuple
  in order [remaining fuel, event kind, successor PC]. Fields are never
  permuted or replaced with a set/multiset observation.
* nonvacuity: supplied closed examples receive eval candidates, without a
  local evaluator or a hardcoded successful verdict. Only the independent
  kernel can decide whether those exact formulas are true.

For literal 0/1 enum instances, explicit closed guard/negated-guard eval
candidates feed branch; tuple/application congruence uses typed subst with
all free variables lifted under its binder. Both source and target selectors
are independently reduced and their resulting equality is composed using
refl/subst-derived symmetry/transitivity. Separate arbitrary Bool premises
are used only where supplied by the actual implication context.

For literals 2..255, an eval candidate proves the NEGATION of the exact
closed canonical predicate. Hyp supplies the local positive predicate,
impE yields false, absurd proves the requested equality, and impI discharges
ONLY that predicate. Every byte instance remains an enum premise; no
noncanonical instance is omitted as unreachable. The canonical predicate
shape and actual literal order are required, not inferred from goal names.
This establishes a CONDITIONAL byte theorem; canonical representation at
actual machine sites remains an independent bridge.

Read-only P45 helpers generate bounded lin certificates for arithmetic
conjuncts; opaque sint/uint terms can cancel without interpreting them.
No host-width approximation is made for symbolic fuel or large bound
literals. Search limits and exact checked coefficient/slack arithmetic are
those documented in native_fuel_candidate. All rules are existing kernel
rules; no checker, evaluator, solver verdict rule or ISA truth assumption.

## Limits and open gates

Read-only manifest dependencies: existing generator/data factories, P20
packaging/substitution helpers, P34 data/congruence helpers, and P45
arithmetic/opening utilities. No long helper implementation is copied.
Previous assignments and protected host/compiler/checker wiring are unchanged.
EVERY manifest source path is single-quoted for the frozen host grammar.

Existing guards remain unchanged: 4 MiB each received/generated record;
1..4096 received roots; <=1024 domain entries and <=2048 hypotheses;
depth <64; <=32768 construction proof/cache nodes; 8,000,000 compact arena
nodes; separate 20,000,000 construction/proof-value work budgets. DAG reuse
includes exact D/H/B; final root closure removes unused construction nodes
and renumbers all references. There is no assumption/record truncation.
The three public Word8 roots construct 256 cases each. Actual serialized
fit, allocation, runtime and full seven-root byte compatibility remain
UNMEASURED until supervisor replay; a guard failure stops the entire pair.

Observed arm kinds 1/2, charge one, zero polarity and actual cuts gate P62
eligibility outside this producer. Abstract tuple equality is NOT physical
trace correspondence. All representation/ISA/payload/failure/hook/caller/
history/progress/provenance bridges stay OPEN. Source selection, complete
inventory, genuine nonvacuity, generator-source/executed-tool match and
problem-role closure must be independently validated. A newly authored
well-bound incomplete goal array cannot be detected from two supplied records.

## Supervisor build, replay and controls

Preserve exact manifest-relative source paths in isolated scratch and copy
this quoted-path manifest to scratch bootstrap/host/tools.trc ONLY. Use a
separately selected trusted startup; never edit protected installations:

```text
START build native_branch_candidate NEW_EXECUTABLE
START check native_branch_candidate NEW_EXECUTABLE INPUT_PIN
START build native_branch_candidate_controls NEW_CONTROLS
START check native_branch_candidate_controls NEW_CONTROLS CONTROL_INPUT_PIN
NEW_CONTROLS PROBLEM GOALS
NEW_EXECUTABLE PROBLEM GOALS NEW_DIRECTORY
recovery-verify derivation NEW_DIRECTORY/problem.trc NEW_DIRECTORY/goals.trc NEW_DIRECTORY/derivation.trc
```

INPUT_PIN and CONTROL_INPUT_PIN are distinct program-specific receipt input
pins independently bound to actual ordered source/tool bytes, not Git HEAD
or executable digest. Retain all exact bytes, tool/product identities,
commands/settings/timings and failures. Require checker exit 0 and
trame.derivation-result/1, status checked, released ~. Independently validate
ALL role references, including problems with >300 source/input references.
Startup/compiler/host/OS remain explicit trust inputs.

Controls construct four real supplied packages; compare deterministic bytes,
separate writable ownership, input retention and lifetimes. Eight strict
negatives cover stale binding, empty/missing/duplicate/mixed goals,
unsupported division and malformed problem/goals. Another 64 reproducible
pseudorandom byte-offset mutations retain stale bindings; these are stress
controls, not secret randomness or cryptographic tests. Require exit 0 and
trame.proof-generation-test/1, bindingMutations 64, packages 4, refusals 72,
status passed, released ~. Wrong diagnostic family/exit/kind/code never counts
as an expected refusal. These controls do not establish proof acceptance.

Independent proof rejection: in a generated reachable enum node, remove
one premise, or swap only its literal0/literal1 premise references. Keep its
sequent, problem/goals and roots; require kernel rejection. In a reachable
noncanonical case, replace the negated-predicate eval conclusion with the
positive predicate while preserving its eval rule/context; require rejection.
Also corrupt a typed subst free-variable depth or arithmetic lin slack.

Supervisor CLI regressions: missing/extra arguments, stale bindings,
unsupported late goal (destination absent), existing sentinel paths,
missing/unsafe/denied parents, altered originals/readback and file/stdout
write/flush/close failures. No validation/control outcome is claimed here.
