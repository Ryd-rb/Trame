# Bounded radix-split candidates

Untrusted ordinary Trame `!s2` construction for the public split profile
at compiler source pin `6080ea2d874b780df47a1633ca994de011b37029`.
This package proves selected mathematical Nat statements only after separate
replay; it does not implement a checker, evaluator or source selector.
No protected source, independent implementation or host wiring is changed.

## Exact interface

The candidate CLI receives exact problem/goals bytes. The final problem
Artifact must bind the supplied goals. It preserves those bytes unchanged,
binds the actual problem bytes in its derivation, and checks every emitted
root's exact D/H/B against the received sequent. It never rewrites goals,
adds assumptions, skips join/bit roots or emits a partial shard.

For every supplied width w, in strictly increasing numeric order, it
requires the adjacent triplet `split.w<W>.exist`,
`split.w<W>.unique`, `split.w<W>.join`; finally `split.bit`.
Supported widths are 2..128, at most 382 roots including the final leaf.
Unknown IDs, noncanonical widths, duplicate/reordered/missing triplet
members, missing/nonfinal leaf or mismatched statements refuse the whole
construction before output-directory creation. Width selection and its
source/coverage binding remain the independent producer's responsibility.

Let m=2^floor(w/2), h=2^ceil(w/2), C=2^w, and E denote both non-strict
integer orders. Split(n,q,r) is exactly
`E(n,m*q+r) and (r<m and q<h)`, on Nat projections. The roots are:

* forall n, n<C implies exists Nat q,r satisfying Split;
* two Split relations for the same n imply E(q,q') and E(r,r');
* q<h and r<m imply m*q+r<C;
* forall Nat n, n<2 implies E(n,0) or E(n,1).

The existence root's n is Nat, not a Word input. No unsigned-range fact,
Word-to-Nat bridge, symbolic word equality or quotient primitive is assumed.
Final public byte-level interface compatibility remains pending integration.

## Construction and read-only reuse

`division_candidate/division_proofs.trame` is imported read-only. Its
nonnegativity, nested-induction Nat order, general division existence and
uniqueness constructors emit their complete derivations into **this** DAG.
No previously checked lemma is treated as an axiom. Existing public helper
functions suffice; P40 requires no modification or new exposed API.
Its package module supplies the existing canonical serialization helper;
no division CLI or controls entry is linked.

`split_proofs.trame` adds:

1. Closure of division uniqueness: discharge both relation assumptions and
   universally introduce all five variables, allowing subsequent exact
   instantiation under the split assumptions.
2. Bounded existence: instantiate general division at n, eliminate its Nat
   witnesses, then split h<=q or q<h using the constructed Nat order lemma.
   The first arm contradicts m*q+r<=n<C=m*h and r>=0; the second supplies
   the missing quotient bound. Reintroduce both witnesses and discharge
   the input bound. No selected-address or fit conclusion is assumed.
3. Uniqueness: extract the exact unbounded division relations from the two
   split hypotheses and instantiate the closed uniqueness derivation.
4. Join: combine q<h with coefficient m and r<m with coefficient one;
   exact constants produce C-(m*q+r)-1, including the endpoint.
5. Bit leaf: split n<=0 or 0<n and combine Nat nonnegativity with n<2.
   Both E directions for the chosen bit are explicit linear steps.

Proof-node count is constant per width; there is no m/h-way enumeration,
finite input sampling, unchecked proof oracle or assumed cross-file lemma.
The decimal-power helper doubles decimal digits, never a host word value.
It constructs the exact literal 2^128 (one above unsigned 128-bit maximum),
without truncating or wrapping it. Kernel literals remain mathematical Int.
Construction-only unused intermediates are absent from the source recipes;
all proof dependencies are explicit nodes inside the generated shard.

## Standalone build, candidate CLI and replay

Every source path in `manifest.trc` is single quoted. Copy the selected
relative source closure, including unchanged host entry, P01 data factories
and P40 imports, into fresh private scratch. Place this local manifest only
at the scratch tree's `bootstrap/host/tools.trc`; never install it into the
checkout. Freeze manifest, ordered source bytes, startup and settings:

~~~powershell
& $Start build bit_split_candidate $Candidate
& $Start check bit_split_candidate $Candidate $CandidateInputPin
& $Start build bit_split_candidate_controls $Controls
& $Start check bit_split_candidate_controls $Controls $ControlsInputPin
& $Candidate $Problem $Goals $Out
& $Controls $Problem $Goals
~~~

Use explicit executable paths and fresh private absolute output paths;
check each exit immediately. Each check needs its **own program-specific**
source INPUT_PIN from its receipt, independently bound to the exact frozen
source closure, not HEAD, another program's pin or only a product hash.
No build, control, candidate-generation run or checker replay is claimed.

The candidate CLI copies problem/goals unchanged and writes canonical
compact `derivation.trc` without final LF in a fresh directory. Its stdout
is only a flushed `trame.proof-generation/1` receipt,
`status candidate`, `released ~`. Existing output paths refuse.
Separately validate source roles, goal selection and coverage, then use a
separately trusted read-only checker:

~~~text
recovery-verify derivation OUT/problem.trc OUT/goals.trc OUT/derivation.trc
~~~

Require exit zero and `format trame.derivation-result/1`,
`status checked`, `released ~`. Results remain pending integration.
A source function name, successful generation or another shard's replay
cannot stand in for checking these exact final bytes.

## Controls, ownership and open gates

The controls entry exercises repeatability, distinct output ownership,
mutation isolation and retention after dropping another candidate. It
tries eight deterministic pseudorandom changed-goal bindings, malformed
problem, missing goal bytes and unsupported exponent refusal. Its passed
receipt is a construction/binding control only, not a proof verdict,
allocation measurement or recoverable-OOM guarantee. Controls are not run.

The integrator should also exercise correctly rebound unsupported widths,
missing join/bit, reordered/duplicate triplets, mismatched sequents, existing
output sentinels, and file/stdout write/flush/close failures. Proof negatives:
change a join coefficient m to m-1, replace the existence contradiction's
coefficient m by one, reverse the quotient-bound order branch, or replace
one leaf equality direction. Keep exact problem/goals and require separate
checker rejection of each owned temporary mutated copy.

M1 and core failures retain distinct diagnostic layouts and exit handling;
M1's unassigned input marker prints null rather than 65536. Captured input,
parser, arena, result and path handles are released on ordinary caught
failures. Decimal helper/shared factory exceptional allocations and
complete diagnostic reclamation lack a proved strong recovery guarantee;
stop after resource failure. Fatal host writes can exit without cleanup.
File failures may leave partial files only in the newly created owned
directory. Use a private, non-concurrently-mutated parent; no hostile
filesystem-race protection is added.

Startup/compiler, OS, hashing and shared host/data adapters remain trust
inputs. Source-to-term correspondence, bitwise/shift semantics, recursive
whole-word decomposition assembly, Word/Nat representation, caller
substitutions, complete state/trace refinement, physical lowering,
whole-compiler correctness and release remain separate open gates.
