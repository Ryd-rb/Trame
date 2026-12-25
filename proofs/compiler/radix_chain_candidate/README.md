# Radix-chain chunk candidates

Untrusted ordinary Trame `!s2` construction for compiler source pin
`6080ea2d874b780df47a1633ca994de011b37029`. Only selected Nat
chunk contracts are targeted. No compiler/checker/host wiring, independent
producer implementation, earlier package or source program is changed.

## Public interface and exact-byte gate

The CLI receives exact problem/goals bytes. It checks the problem's final
goals Artifact, preserves both streams unchanged, binds the actual problem
bytes and compares every constructed root's exact D/H/B to its supplied
sequent. The current implementation uses compact runtime structural factories for
terms, capture-aware lift/open, contexts, projections, and proof nodes,
with bounded loops for repeated operations. It contains no mechanically
unrolled term-local expansion or encoded precomputed proof tree.
There is no goal rewriting, alpha repair, added root hypothesis,
skipping, partial output, checker, evaluator or inference oracle.

All eight fixed roots are required exactly once:
`chain.div2.exist`, `chain.div2.unique`, `chain.bit`,
`chain.peel`, `chain.seed`, `chain.pair.unique`,
`chain.neighbor`, and `chain.zero`.
Links `chain.link.i0` onward must be contiguous, in increasing encounter
order, through i127; all 128 links and all eight named roots (136 total) are
required for the current profile. Supplied root
order is retained. The source producer determines the required maximum,
width/operand graph and dependencies; the candidate does not infer a
smaller graph or claim omission detection beyond its explicit gates.

Using E(x,y) for both orders and Nat-to-Int projection throughout, the
construction expects the supplied public schema with these exact binary
conjunction shapes (no implicit association):

* R(n,q,b) = `E(n,2*q+b) and b<2`.
* Pair(n,h,b,a) = `E(n,(4*h+2*b)+a) and (b<2 and a<2)`.
* Peel conclusion: `exists q,b. R(n,q,b) and
  (q<C and (E(b,0) or E(b,1)))`.
* Pair uniqueness conclusion: `E(h,H) and (E(b,B) and E(a,A))`.
* Neighbor's third hypothesis: `Pair(n,h,b,a) and
  (Pair(q,H,B,A) and R(n,q,r))`.
* Neighbor conclusion: `E(a,r) and (E(h,2*H+B) and E(b,A))`.
* Link conclusion: `E(n,(2*A)*h+(A*b+l)) and A*b+l<2*A`.

Other domains, hypothesis positions and formulas are exactly those in the
public work order. The exact public goals/problem at the supplied P61 interface were read
without inspecting other output or the independent implementation.
Their displayed conjunction nesting matches these constructors; successful
generation and kernel replay remain pending integration. A mismatch
refuses instead of adapting it.
The producer's open aggregate and Word-vs-Nat bridges remain explicit.

## Reused and new proof construction

P40 division and P48 split constructor/data modules are imported read-only,
without copying their long helpers or changing any exposed API. The new
shard reconstructs nonnegativity, Nat order, division-by-two existence,
closed division uniqueness and the bit dichotomy inside its own DAG.
Previously replayed results are not axioms. The three closed prerequisite
roots are emitted exactly as selected roots, not merely named dependencies.

One additional internal lemma is constructed once by Nat induction:
`forall h,b. exists Nat c. E(c,2*h+b)`. Its base witness is b; its
successor witness is succ(succ(c)). This avoids silently using an Int sum
as a Nat witness or assuming a Nat/Int representation bridge.

* Peel eliminates division witnesses from its exact existence hypothesis.
  Nat order splits C<=q versus q<C. The first branch contradicts
  2*q+b<=n<2*C and b>=0; the second gives the quotient bound. Its bit
  conclusion uses the exact supplied bit hypothesis and remainder bound.
* Seed is paired linear identity plus the closed positive-unit fact.
* Pair uniqueness constructs Nat witnesses for both high/low combinations,
  invokes the supplied closed division uniqueness twice, and transports
  paired orders by explicit linear steps to recover all three components.
* Neighbor aligns the low remainders with one uniqueness instance, builds
  the quotient relation, then uses a second instance to align the
  overlapping components. No existential or parity conclusion is assumed.
* Each link uses its exact representation and division relation with
  coefficients one and A; the low-part range follows with coefficients A
  and one. The supplied bit premise is preserved, even where unnecessary.
* Terminal zero derives both equality orders from n<1 and Nat
  nonnegativity; it is not silently inferred by the graph producer.

Common proofs are shared once per shard, not copied per link or occurrence.
Each link and each fixed chunk adds constant proof-node count; literal
transport grows with digit length. Decimal powers use P48's exact helper,
including 2^128, not a truncated host word. No timing, memory or transport
budget success is claimed before integration measurements. If the exact
combined record exceeds the existing 4 MiB limit, coordinate an explicit
shard interface rather than omit roots or weaken conclusions.

## Standalone build and replay

Every source path in `manifest.trc` is single quoted. Copy the full selected
relative closure into fresh private scratch, including unchanged host
entry, P01 data factories and read-only P40/P48 imports. Place this local
manifest only at the scratch tree's `bootstrap/host/tools.trc`; never
install it into the checkout. Freeze source bytes, startup and settings:

~~~powershell
& $Start build radix_chain_candidate $Candidate
& $Start check radix_chain_candidate $Candidate $CandidateInputPin
& $Start build radix_chain_candidate_controls $Controls
& $Start check radix_chain_candidate_controls $Controls $ControlsInputPin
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
`status candidate`, `released ~`. Existing output paths refuse.
Validate the independent source/goal/graph binding separately, then replay:

~~~text
recovery-verify derivation OUT/problem.trc OUT/goals.trc OUT/derivation.trc
~~~

Require exit zero and `format trame.derivation-result/1`,
`status checked`, `released ~`. Checks and exact interface reconciliation
remain for the supervising integration batch; no deadlines or runtimes
are inferred from an unmeasured constructor.

## Controls and trust boundary

The controls entry exercises repeatability, distinct output buffers,
mutation isolation and retention after dropping another candidate. It
tries eight deterministic pseudorandom changed-goal bindings, malformed
problem, missing goal bytes and unsupported exponent refusal. Its passed
receipt is a construction/binding control only, not a proof verdict or
allocation measurement. None has been run here.

Also exercise correctly rebound missing prerequisites, missing zero,
missing/gapped links, duplicate IDs, wrong nesting, unsupported roots,
existing output sentinels, and file/stdout write/flush/close failures.
For proof negatives change a link coefficient A to one, omit a remainder
bound in pair/neighbor composition, alter the Nat-combination successor
witness, or reverse a peel order arm while retaining exact problem/goals.
Require separate checker rejection of owned temporary mutated copies.

M1 and core diagnostic formats remain distinct; unassigned M1 input index
65536 prints null. Captured parser/arena/result/path handles are released
on ordinary caught failures. Exceptional shared/decimal helper allocations,
complete diagnostic reclamation and recoverable OOM lack a proved strong
recovery guarantee; stop after resource failure. Fatal host writes can exit
without cleanup, and failed file operations may leave partial files in the
newly created owned directory. Use a private, non-concurrently-mutated
parent; no hostile filesystem-race protection is added.

Startup/compiler, OS, hashing and shared host/data adapters remain trust
inputs. Per-width/per-operand aggregate composition, complete decomposition
witness assembly, source/Word/Nat semantics and bridges, bitwise/shift
refinement, caller substitutions, complete state/trace refinement, physical
lowering, full compiler correctness and release are separate open gates.
