# Projection adjacency and directional prefix candidates

Untrusted ordinary Trame `!s2` construction for compiler source pin
`6080ea2d874b780df47a1633ca994de011b37029`. Only this folder is owned.
Earlier proof/data modules are imported read-only, not copied or modified.
No protected source, independent implementation, checker/evaluator, host
wiring, new trusted rule or supplied-link assumption is introduced.

## Exact public families

`projection.adj.i<I>`, i=0..126, retains the exact P85 adjacency contract:
D is seven Nats n,q,b,l,Q,B,L; H is the two P79 relations R_i and R_(i+1)
at the same n; B is `E(q,2*Q+B) and E(L,A*b+l)`, A=2^i.
Both high and low compatibility conclusions remain. There is no named
uniqueness/link theorem or supplied witness in H. Position zero and the
last pair (126,127) are supported without truncating the 2^128 threshold.
Adjacency shards accept 1..8 contiguous increasing positions, preserving
the exact supplied independent shard order and formulas.

For **every actual width w**, there are two mandatory separate singleton
shards, sequentially `projection.prefix.w<W>.forward`, then
`projection.prefix.w<W>.reverse`. Both must be generated and independently
replayed; one direction is not an equality or a substitute for the pair.
D is oldest-first `n:Nat, r:Map Nat Nat, b:Map Nat Nat`. Write
`r_j=toZ(read(r,nat(j)))`, `b_j=toZ(read(b,nat(j)))`.

Forward H is the ordered flat list:

1. r_0<=0;
2. r_(i+1)<=2^i*b_i+r_i for every i=0..w-1, in ascending order;
3. toZ(n)<=r_w.

Forward B is `toZ(n)<=Sum(0,w)`. Reverse H reverses **each** order
above, in the same list order; reverse B is `Sum(0,w)<=toZ(n)`.
No digit, base or endpoint is omitted. Each singleton sum is exactly
`2^i*b_i`, without leading zero; larger sums split at
`first+floor((past-first)/2)` and add child sums. Width 1 and odd actual
widths are supported, as are all widths through 128.

These approved directional implications require fewer assumptions than
the former paired-E input, not fewer conclusions across the mandatory
pair. Under that full paired input their checked conclusions give both
orders of the reconstruction equality. No unproved reconstruction is in H.
The producer/use inventory must require both direction IDs for every raw
integer/mask width; the singleton CLI cannot inspect an absent companion
shard. Complete inventory/paired coverage is a separate explicit gate.

The exact finite width inventory must bind raw signed/unsigned integer
operand/result uses and nonzero low-mask widths, rather than only used
midpoint widths. P85 owns that selection and its source/coverage bindings;
this candidate consumes exact independent problem/goals, not a duplicate
selector. Per-point-to-map instantiation and digit boundedness remain open.

## Compact proofs and resource evidence

Adjacency constructs a Nat witness c for 2*Q+B using P66's actual induction
proof. P80's structural recombination gives `n=T*c+L`, T=2*A. The
constructor proves A*b+l<T, then splits the Nat orders of q,c in both
directions. Each strict branch contradicts the two n equations, remainder
bounds and nonnegative low terms. The remaining arms give E(q,c), and
explicit linear steps produce both requested equalities. There is no
fractional linear coefficient or unchecked Int-to-Nat witness.

Each prefix direction has exactly w+2 `hyp` nodes followed by **one**
`lin` node with every coefficient one and zero slack. The flat updates
telescope, cancelling all intermediate accumulators and the zero base.
The supplied balanced sum is preserved, not re-associated or zero-padded
in the root. No interval/composition theorem or hidden induction is needed.

Static construction sizing predicts 131 proof nodes and approximately
2,191,613 bytes for width 128 in either direction (the exact problem
reference length may change this slightly). This is an in-memory sizing
estimate, not a candidate run, profile measurement or checker result.
The earlier paired-map estimate/capacity blocker is superseded by the
approved direction split. Actual integrated artifacts still require checks.
The serializer keeps its 4 MiB limit and node count is checked against
32,768. Exceeded bounds refuse the whole shard; no truncation or partial
output is permitted.

## Exact binding, standalone build and replay

The CLI verifies the final problem Artifact against exact supplied goals,
copies problem/goals unchanged and binds the actual problem bytes in its
canonical derivation. Every produced root's exact D/H/B is compared to
the supplied sequent. Unknown IDs, missing direction suffix, duplicate/
gapped adjacency positions, mixed families, malformed inputs, wrong
binding or exceeded limits refuse before output-directory creation.

Every manifest source path is single quoted. Copy the full selected
relative closure into fresh private scratch, including unchanged host
entry and read-only P01/P40/P48/P66/P80 modules. Place this local manifest
only at the scratch tree's `bootstrap/host/tools.trc`, not the checkout.
Freeze source bytes, startup and settings:

~~~powershell
& $Start build projection_chain_candidate $Candidate
& $Start check projection_chain_candidate $Candidate $CandidateInputPin
& $Start build projection_chain_candidate_controls $Controls
& $Start check projection_chain_candidate_controls $Controls $ControlsInputPin
& $Candidate $Problem $Goals $Out
& $Controls $Problem $Goals
~~~

Use explicit executable paths and fresh private absolute output paths;
check each exit immediately. Each check needs its own program-specific
source INPUT_PIN from its receipt, independently bound to its frozen
source closure, not HEAD, another program's pin or only a product hash.
No build, control, candidate-generation run or checker replay is claimed.

Output is a fresh directory with unchanged `problem.trc`, `goals.trc`
and canonical compact `derivation.trc` without final LF. Stdout is only
a flushed candidate receipt, `released ~`; it is not acceptance.
Separately validate source, finite width/low-mask inventory and coverage
bindings. For every adjacency shard and both singleton directions of
every selected width, replay:

~~~text
recovery-verify derivation OUT/problem.trc OUT/goals.trc OUT/derivation.trc
~~~

Require exit zero, `format trame.derivation-result/1`,
`status checked`, `released ~`. Join every selected shard's check;
never treat just forward or just reverse as a complete prefix result.

## Controls, lifecycle and open gates

The controls entry exercises repeatability, distinct output buffers,
mutation isolation and retention after dropping another candidate. It
tries eight deterministic pseudorandom changed-goal bindings, malformed
problem, missing goal bytes, unsupported exponent and missing direction.
Its passed receipt is a construction/binding control only, not a proof
verdict or allocation measurement. None has been run here.

Also exercise correctly rebound unsupported IDs, wrong prefix schema,
missing/duplicate updates or endpoint, odd/one/maximal widths, a missing
companion direction in the overall inventory, gapped or mixed adjacency
shards, existing output sentinels, and file/stdout write/flush/close failures.
Proof negatives should mutate a strict-branch coefficient T, one prefix
linear coefficient or its slack, or remove an update premise while keeping
the selected root. Retain exact problem/goals and require independent
checker rejection of owned temporary mutated copies.

M1 and core diagnostic formats remain distinct; unassigned M1 input index
65536 prints null. Captured parser/arena/result/path handles are released
on ordinary caught failures. Exceptional shared/decimal helper allocations,
complete diagnostic reclamation and recoverable OOM lack a proved strong
recovery guarantee; stop after resource failure. Fatal host writes can exit
without cleanup; file failures may leave partial files in the newly
created owned directory. Use a private, non-concurrently-mutated parent;
no hostile filesystem-race protection is added.

Startup/compiler, OS, hashing and shared host/data adapters remain trust
inputs. Final P85 byte-level compatibility, paired/inventory coverage,
per-point to map instantiation, actual digit bounds, Word/Int/Nat
correspondence, vector validity, source bitwise/shift refinement, caller
substitutions, state/trace refinement, native lowering, full compiler
correctness and release remain separate explicit open gates.
