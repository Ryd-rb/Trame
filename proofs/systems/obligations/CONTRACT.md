# Arithmetic interval profile interval-20261226-1

## Trusted boundary and claim

This checker is an installed independent obligation generator/abstract
interpreter. Its interval-transfer implementation is trusted and requires
review, like the independently decoded source semantics and stock proof kernel.
The kernel proves only the exact generated sequents. Closed endpoint goals are
**not by themselves** a formal derivation of the general multiplication theorem,
word range theorem or the program's transition relation. Those small abstract
transition lemmas are explicitly installed checker semantics, documented below;
no new proof inference is hidden inside `trame.derivation/1`.

The claim is absence of arithmetic faults and satisfaction of every function's
ordered result-interval contract for every admitted input of that function,
subject to the typed UM-S scalar semantics, acyclic finite control/calls and
host/target premises. Functions are pure scalar code: no imports, statics,
memory, handles, resources, external effects, recursion or loops. Every source
function is checked under its independently selected nonempty input contract,
even if cold from the selected root. Caller argument and callee result contracts
are explicit. Acyclic call checking prevents circular assumed postconditions.
Native scope additionally needs stock original-bound complete target checking.
It does not claim publication, objective authentication, physical performance,
zero code overhead, full M3a closure or memory/termination beyond this slice.

## Abstract state and coverage argument

A value has a validated scalar type and an inclusive mathematical integer box
[L,U]. The invariant is: every normal concrete state represented at this path
has each mathematical value in its corresponding box. The entry product is
exactly the declared input intervals; separate closed goals establish L<=U.
All interval arithmetic uses independent signed exact integers (stock proof
integer primitives), including 256-bit products of 128-bit endpoints.

For every surviving path the checker visits every instruction and transfer in
order. The complete typed source decoder separately validates all syntax,
identifiers, signatures, operands, results and cold declarations before this
analysis. A decoded instruction/transfer ledger is retained in scope. Every
function starts at its real first block, not a selected favorable block.

A go/if edge evaluates all arguments in the old environment first, then binds
a fresh destination environment simultaneously. Only these parameters exist
in the destination. Comparison provenance contains current-block operand
indices: **it is cleared at every block boundary**. Preserving it across a
register renaming would be unsound. A block can be reached along several
paths; each path is analyzed separately, not silently joined or dropped.

Unknown Boolean conditions partition into true and false. Refinement is a
sound necessary constraint on the selected arm; it need not be complete:

* a<b: a.upper<=b.upper-1, b.lower>=a.lower+1;
* a<=b: a.upper<=b.upper, b.lower>=a.lower;
* false arms exchange operands and reverse strictness;
* equality true intersects both boxes; equality false removes a singleton
  endpoint when representable (otherwise retains the box);
* comparisons of the same local obey reflexivity directly.

The bounds on the right are taken from the old boxes. Intersection cannot
remove a concrete satisfying state. Empty boxes may suppress that abstract
path but are **not a dead-branch exemption**. Every source site and both if
outcomes must separately be executed by an admitted concrete witness. Dead
sites/branches, omitted abstract paths or missing witnesses keep check open.

Finite acyclic CFG traversal and acyclic calls cover every admitted finite
execution by ordinary induction on the executed prefix and call DAG. Result
checking is required at every encountered return and for every result slot.
There is no unreachable-success exception or unchecked arithmetic escape.
When an abstract safety condition fails, its false closed goal is retained,
UNCERTAINTY is marked and a conservative full-type successor box is used only
to finish collecting downstream obligations. That cannot prove the original
safety obligation or turn a faulting execution into an admitted normal one.

## Installed transition lemmas and proof goals

* **Checked add/sub.** Integer order is monotone: add endpoints are
  [La+Lb,Ua+Ub], subtract endpoints [La-Ub,Ua-Lb]. Emit a local Int linear
  transition with four operand bounds and conjunction of result bounds, then
  closed type-fit goals. Both mathematical endpoints must fit the declared
  type before the normal box can be propagated.
* **Checked multiplication.** For fixed b, a*b is affine in a and therefore
  bounded by its two endpoint values; each such endpoint product is affine
  in b. Thus the four corners bound every product, even across zero. Compute
  the exact minimum/maximum of all four; emit one closed conjunction bounding
  each actual endpoint-product expression and a type-fit goal. Also emit a
  local linear transition when either factor is a singleton. General
  variable×variable soundness is the reviewed installed extrema lemma, not a
  stock `lin` theorem about opaque nonlinear atoms.
* **Wrapping add/sub/mul.** Modulo 2^W followed by declared signed/unsigned
  reinterpretation is total and lies in the complete declared type. Unless
  both operands are exact, use that complete box. Exact results are computed
  by stock independent scalar semantics. No overflow safety goal is borrowed
  from checked arithmetic and no checked fault is relabeled wrapping.
* **Div/rem.** Require the whole divisor box to exclude zero. For unsigned
  inputs the quotient is representable whenever the divisor is nonzero. For
  signed inputs the only representability fault is MIN/-1, including rem's
  required quotient: exclude MIN from the dividend box or -1 from the
  divisor box. Emit these exact closed obligations. Otherwise conservatively
  retain the full result type; exact singleton results use stock independent
  truncation-toward-zero semantics. No sampled quotient claims narrow a box.
* **Shifts.** Require 0<=count.lower and count.upper<W, with explicit u8 count
  from the typed decoder. shl discards high bits; lsr/asr fill as specified.
  The full declared result type is sound; exact singleton results may narrow
  it. No arithmetic left-shift representability check is invented.
* **Bitwise operations / bits.T.** They are total on validated representations
  and yield a full target-type box unless exact or identity reinterpretation.
  A bits cast never silently narrows widths; the typed decoder enforces this.
* **cast.T.** Emit exact lower/upper representability obligations. Preserve
  mathematical bounds only if they fit; otherwise mark open and propagate a
  full target box for downstream collection only. Widening through 128 bits
  is supported when representable.
* **Comparisons.** Mathematical endpoint order determines constant true/false
  only when forced; otherwise result is [0,1]. Keep provenance only within
  the defining block. Bool equality is supported; pointers are not.
* **select.** Both candidates were already evaluated and validated. A known
  condition selects its box; an unknown condition uses the smallest box
  containing both. No cold candidate is excused by the select condition.
* **Calls/returns.** Every actual argument box must fit its callee input
  contract. Results use the callee's declared box only because that complete
  body is independently proved under the same contract, in an acyclic call
  graph. Every return box must fit the enclosing function result contract.

Goals use only stock Int literals, add/sub/mul, le/lt, and/or and Boolean true;
linear goals use two Int variables with inclusive literal bounds. IDs bind
function/block/site/path ordinal and claim kind. The ordered problem binds
exact originals, contract, checker runtime, semantics, generated scope,
optional complete target and goals. Scope and goals are freshly rederived,
not read as candidate authority. All proof nodes/roots are checked by stock
`r_verify_derivation`, including rejection of unused nodes and foreign roots.

## Independent concrete nonvacuity and refutation

Concrete witnesses do not establish universal safety: the boxes and proved
numeric obligations do that. For each function, deterministic candidate inputs
come from contract endpoints, in-range 0/1/-1 and typed comparison literals
with +/-1 boundaries. At most 16 distinct values per input are retained.
The candidate Cartesian search is bounded, not claimed exhaustive.

Each admitted candidate is replayed with stock original typed VM operations,
not the interval interpreter or candidate executable. The observation wrapper
records exact root go/if edges, completed source sites and true/false outcomes;
it invokes stock frame transfer, scalar, call and return operations. Actual
callee preconditions and every observed result tuple are checked too. Every
abstract complete path must match an actual successful replay; every decoded
site and if outcome must be observed. This includes cold functions as separate
contract-admitted roots. Missing concrete evidence never proves unreachability.

If interval safety is open, witness search does **not** stop merely because
one safe input covered the sole path. It continues within bounds to seek an
actual fault or contract violation. Only original VM arithmetic faults
10/11/12 or directly observed pre/result-contract violations under an admitted
root input create REFUTED. VM resource/internal faults and budget exhaustion
remain unresolved. Fresh check replays/regenerates any counterexample and
compares the complete exact artifacts. A claimed counterexample is never an
input to the checker.

Bounds: 4MiB source/contract/goals/scope/problem/derivation each; 32 functions;
8 inputs/results; 64 blocks and depth<64; 256 locals/block; 256 complete paths;
512 branch prefixes and 512 proof roots; 4 local linear hypotheses per root;
4096 candidates/function, 8192 overall; 65536 source steps/replay and 262144
aggregate observed steps. Exceeding any bound cannot produce CHECKED. Complete
product retention has stock package bounds; checker image bound is 128MiB.
No cache, solver status, new kernel rule, native execution or external service
is used. Ordinary filesystem/OS/image identity and authenticated host startup
remain explicit premises, not protection against a hostile concurrent OS.
