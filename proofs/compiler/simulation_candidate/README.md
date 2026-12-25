# P65 compact simulation proof candidate

Only this directory is owned. Compiler source base:
`6080ea2d874b780df47a1633ca994de011b37029`. No earlier package was
edited. No separate independent generator/checker was inspected during
this assignment. No build, test, generation or checker replay was run.

## Exact two-root boundary

The revised P59 public contract selects exactly these ordered IDs:

1. simulation-family-join: nine Bool variables, oldest first A,C0..C6,Q.
   H is A, the binary seven-case disjunction, then seven ordered
   implications (A and Ck)->Q. Conclusion Q. Every domain/hypothesis and
   case identity/order is matched. The supplied binary fold is preserved;
   both balanced and other ordered binary associations are derivable.
2. simulation-prefix-induction: D=[Nat, Map Nat Bool, Map Nat Bool], oldest
   first h,I,E. H is I(0), then all Nat n, n<h -> (I(n) -> (I(succ n) and
   E(n))). Int le/lt compare toZ of the Nat terms. The supplied conclusion
   is all Nat n, (n<=h -> I(n)) and (n<h -> E(n)). The equivalent explicit
   conjunction of those two universals is also supported without rewriting
   the received goal bytes or the root's actual conclusion.

There is no full-trace equality hypothesis. The first root splits only
its supplied disjunction using orE, pairs A with each actual case, then
applies the corresponding implication. No classical/excluded-middle rule.
The second uses Nat induction on n<=h -> I(n). Its successor derives
k<=h and k<h from succ(k)<=h by lin, applies the supplied local step, and
keeps the I successor. Event correspondence is separately derived at each
n<h using that proved invariant and the same step. There is no assumed
whole-prefix result or induction at a fixed sampled horizon.

simulation-history-step and simulation-history-instantiation remain OPEN
pinned schema data, never submitted or counted as derived by this tool.
Adding either as a selected root refuses the whole package. Compact-root
success cannot discharge real histories, stuttering/first-terminal laws,
prefix-map instantiation, event/clock/fault semantics, ownership, contracts,
chronology, progress, source correspondence or emitted-code refinement.
P59 must independently bind/check all OPEN data and its nonvacuity model.

## Reuse, binders and resource assessment

No packaging boilerplate was copied. The generic selector record library
provides binding, canonical serialization, full-context DAG sharing, root
preservation and closure-only node retention. Binder-aware shift/open
constructors are reused read-only from the transfer candidate. Only those
candidate/data libraries and factories are selected; no checker, inference
or evaluator implementation is imported or called.

constructors.trame supplies explicit conjunction, implication, allI/allE,
orE, subst and Nat ind construction. The induction helper exposes the base,
fresh successor domains, lifted H plus P(k), and the successor conclusion.
The kernel, not this constructor code, checks supplied proof premises.

r_sim_context_bytes measures canonical [D H] bytes without the !1 header.
For N equal-sized full-context nodes, contexts alone cost N*C bytes; rules,
conclusions, roots and the wrapper consume additional space. At C=16KiB,
fewer than256 such nodes fit; at C=32KiB, fewer than128 fit. This motivated
the compact interface. Canonical [D H] constructed from the relayed public
compact forms is 338 bytes for family-join and181 bytes for prefix; these
are illustrative schema-text counts, not generated proof sizes or measured
history-schema sizes. The compact schemas have fixed small proof structure,
independent of h. Exact final serialization enforces the full 4MiB limit,
not a body-only budget. No actual output size is claimed before generation.

DAG sharing does not compress repeated D/H across distinct nodes. If future
expanded proofs require splitting, P59 must independently select/bind the
compositional obligations and linking proof. No external certificate is
silently treated as a premise and no goal is automatically weakened/split.
Generic helper node/work/depth/arena limits remain. There is no proved
strong recoverable-OOM guarantee; discard a process after resource failure.

## API and standalone supervisor interface

`r_sim_package(c, problemRaw, goalsRaw)` returns owned refs
[exactProblemCopy, exactGoalsCopy, canonicalDerivation]. Inputs are immutable
caller-owned loans. Drop the result once with r_sim_package_drop; nil-drop
is allowed. Returned buffers are separate owned storage, not borrowed arena
views. Original spelling/LF is preserved; the new derivation has no final LF.
Wrong bindings, extra/missing/reordered/unsupported roots refuse before
creating an output directory. Other source-role authority/inventory and
OPEN dependencies remain P59's independent responsibility.

manifest.trc is standalone, with quoted relative paths. Do not install it or
edit protected wiring. Copy its exact selected relative files and manifest
to a fresh scratch tree's bootstrap/host/tools.trc. Freeze startup identity,
manifest, source closure and settings before the supervisor batch.

```text
START build simulation_candidate NEW_CANDIDATE
START check simulation_candidate NEW_CANDIDATE INPUT_PIN
START build simulation_candidate_controls NEW_CONTROLS
START check simulation_candidate_controls NEW_CONTROLS CONTROL_INPUT_PIN
simulation_candidate PROBLEM GOALS NEW_DIRECTORY
simulation_candidate_controls PROBLEM GOALS
recovery-verify derivation NEW_DIRECTORY/problem.trc NEW_DIRECTORY/goals.trc NEW_DIRECTORY/derivation.trc
```

INPUT_PIN and CONTROL_INPUT_PIN independently bind PROGRAM-SPECIFIC source
closures from receipts, not product hashes or branch HEAD. Startup/compiler/
host/OS remain trust inputs. Select the read-only checker separately, never
from this manifest. Require exit0 and exact checker format
trame.derivation-result/1, status checked, released ~. No such result is
claimed here. Candidate/control receipts cannot authorize release.

IO is shared by the two thin mains. Generation precedes fresh-directory
creation. Input identities/bytes are retained/revalidated; all three files
are written/read back. Candidate and controls receipts bind actual inputs
and candidate bytes. A failed write/flush can leave unaccepted partial fresh
files. Require exit0, complete receipt and successful flush; use private
quiescent parents. Identity rereads do not prove protection against privileged
concurrent path replacement. Shared guard diagnostic helpers are reused,
so the generic error format retains their guard-candidate label.

Controls use the real PROBLEM GOALS: repeat generation, ownership/mutation/
drop independence, deterministic bytes, 16 byte-binding mutations, missing/
malformed problems, stale whitespace and rejection of an independently
rebound expanded-history root. These controls have not run. Positive real
P59 replay, altered seven-case premises, wrong induction/strict-bound slack,
step-map changes, event deletion, and host I/O/fuel/capacity injections remain
supervisor checks. Keep goals/problem unchanged when mutating a derivation;
the independent kernel must reject. Keep OPEN history records separately
pinned; their deletion/change must fail P59's independent inventory check,
not be repaired by compact-root success.
