# Unconditional point-projection candidates

Untrusted ordinary Trame `!s2` construction for compiler source pin
`6080ea2d874b780df47a1633ca994de011b37029`. The mathematical subject
is a Nat point projection, not a Word/Int correspondence, execution or
whole-vector theorem. No prior package, protected source, independent
producer/checker implementation or host installation is changed.

## Exact public interface and shards

For position i, A=2^i and T=2^(i+1) are exact Int literals. E denotes both
non-strict integer orders. On Nat projections the relation is exactly
`R(n,q,b,l) = E(n,T*q+(A*b+l)) and (b<2 and l<A)`.
Every position has three roots in order:

* `point.i<I>.exist`: closed forall n, exists Nat q,b,l satisfying R;
* `point.i<I>.unique`: D=n,q,b,l,Q,B,L, hypotheses the two R relations,
  conclusion `E(q,Q) and (E(b,B) and E(l,L))`;
* `point.i<I>.endpoint`: D=n,q,b,l, hypotheses R and n<T,
  conclusion E(q,0).

No named prerequisite, supplied witness or Word-to-Nat premise is added.
Internal division/order/representation facts are reconstructed as actual
proof nodes in the same shard and discharged through the installed rules.

Each supplied shard must contain exactly 24 goals: eight contiguous
positions beginning at a multiple of eight, with all three roots at each
position. Supported positions are 0..127, including i=0/A=1 and the
2^128 endpoint. The independent producer supplies sixteen separate exact
problem/goal pairs covering the entire range. Whole-inventory coverage
and the relationship among shard bindings remain independent producer/
caller obligations; this CLI never substitutes a smaller shard or skips
an endpoint or uniqueness root.

The CLI verifies that the final problem Artifact binds the exact supplied
goal bytes, copies problem/goals unchanged and binds the actual problem
bytes in the derivation. Every produced root's exact D/H/B is compared to
the supplied sequent. There is no formula rewrite, alpha repair, inference
oracle, evaluator, checker or duplicate source selector. Exact P79 final
byte compatibility and kernel replay remain pending integration.

## Compact construction and reuse

The local manifest imports P40 division, P48 split/power, and P66 compact
structural factories read-only. Their long helpers are neither copied nor
edited. No previous checker result is treated as an axiom. Common Nat
nonnegativity/order, division by two, and Nat representability of 2*q+b
are reconstructed once per shard. Division by A is constructed once per
position, with the A=2 instance sharing the common division-by-two roots.

* Existence divides n by A, then its Nat quotient by two. It eliminates
  all four intermediate Nat witnesses, recombines their paired equations
  with explicit linear coefficients, and introduces exactly q,b,l in the
  public binder order. All existential assumptions are discharged.
* Uniqueness constructs Nat carriers c,C for 2*q+b and 2*Q+B using P66's
  induction lemma. It derives two ordinary division-by-A relations, uses
  closed division uniqueness to align c,C and l,L, then division-by-two
  uniqueness to align q,Q and b,B. No Int sum is silently used as a Nat.
* Endpoint splits q<=0 or 0<q with the constructed Nat order theorem. The
  latter arm contradicts T*q+(A*b+l)<=n<T, b>=0 and l>=0. The former
  supplies both orders of E(q,0) using Nat nonnegativity.

The constructor is structural and parameterized, not a precomputed proof
tree or one local per literal. Repeated context/term/witness operations use
bounded existing loops. Proof size per position is independent of the
numeric divisor value apart from decimal literal length; no A-way input
enumeration or finite sample replaces a universal proof. Decimal powers
through 2^128 use the exact existing digit helper, never host truncation.

The generator refuses a shard exceeding 32,768 proof nodes; the existing
canonical serializer enforces 4 MiB. No measured success within these
limits is claimed here. If eight positions exceed a limit, coordinate an
explicit independent shard-profile revision rather than omit positions,
relax budgets, change formulas or publish a partial aggregate.

## Standalone build, candidate CLI and replay

Every source path in `manifest.trc` is single quoted. Copy the selected
relative closure into fresh private scratch, including unchanged host
entry, P01 data factories and read-only P40/P48/P66 sources. Place this
local manifest only at the scratch tree's `bootstrap/host/tools.trc`,
never in the checkout. Freeze source bytes, startup and settings:

~~~powershell
& $Start build point_projection_candidate $Candidate
& $Start check point_projection_candidate $Candidate $CandidateInputPin
& $Start build point_projection_candidate_controls $Controls
& $Start check point_projection_candidate_controls $Controls $ControlsInputPin
& $Candidate $Problem $Goals $Out
& $Controls $Problem $Goals
~~~

Use explicit executable paths and fresh private absolute output paths;
check each exit immediately. Each check needs its own program-specific
source INPUT_PIN from its receipt, independently bound to its frozen
source closure, not HEAD, another program's pin or only a product hash.
No build, control, candidate-generation run or checker replay is claimed.

Output is a fresh directory containing unchanged `problem.trc` and
`goals.trc`, plus canonical compact `derivation.trc` without final LF.
Stdout is only a flushed `trame.proof-generation/1` receipt,
`status candidate`, `released ~`; existing output paths refuse.
Independently verify the source/goal/inventory bindings, then replay each
of the sixteen exact shard pairs using a separately trusted checker:

~~~text
recovery-verify derivation OUT/problem.trc OUT/goals.trc OUT/derivation.trc
~~~

Require exit zero and `format trame.derivation-result/1`,
`status checked`, `released ~`. A generation or control receipt is not
proof acceptance. Join every shard check; none proves a single shared
vector or Word interpretation merely by passing its local Nat goals.

## Controls, ownership and open gates

The controls entry exercises repeatability, distinct output buffers,
mutation isolation and retention after dropping another candidate. It
tries eight deterministic pseudorandom changed-goal bindings, malformed
problem, missing goal bytes and unsupported exponent refusal. Its passed
receipt is a construction/binding control only, not a proof verdict or
allocation measurement. None has been run here.

Also exercise correctly rebound unsupported IDs, missing endpoint,
reordered/duplicate triplets, gapped positions, wrong shard boundary,
existing output sentinels, and file/stdout write/flush/close failures.
For proof negatives change a recombination coefficient A to one, omit a
uniqueness remainder bound, change a Nat witness binder, or weaken/remove
a term in the endpoint contradiction. Retain the exact problem/goals and
require separate checker rejection of owned temporary mutated copies.

M1 and core diagnostic formats remain distinct; unassigned M1 input index
65536 prints null. Captured parser/arena/result/path handles are released
on ordinary caught failures. Exceptional shared/decimal helper allocations,
complete diagnostic reclamation and recoverable OOM lack a proved strong
recovery guarantee; stop after resource failure. Fatal host writes can exit
without cleanup, and failed file operations may leave partial files in the
newly created owned directory. Use a private, non-concurrently-mutated
parent; no hostile filesystem-race protection is added.

Startup/compiler, OS, hashing and shared host/data adapters remain trust
inputs. Word/Int/Nat correspondence, adjacency of point projections into
one vector, complete vector validity, source bitwise/shift refinement,
caller substitution, state/trace refinement, native lowering, full compiler
correctness and release remain separate explicit open gates.
