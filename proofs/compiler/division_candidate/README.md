# Positive literal division candidates

Untrusted ordinary Trame `!s2` construction for source pin
`6080ea2d874b780df47a1633ca994de011b37029`. The mathematical subject is
Nat quotient/remainder for a positive literal divisor, not a Word quotient
primitive, signed division, dynamic divisor or a machine execution theorem.
No protected source, checker, compiler or host installation is changed.

## Proof construction

`division_proofs.trame` constructs the installed-rule DAG directly from
data factories. It contains no evaluator, rule checker, arithmetic oracle
or independent source selector. There are no assumed cross-file lemmas.

1. Nat induction proves `0<=toZ(k)`.
2. Nested Nat induction proves
   `forall a,b. toZ(a)<=toZ(b) or toZ(b)<toZ(a)`. The inner successor
   step opens the lifted outer induction hypothesis at its current index.
3. For each d, induction on n establishes Nat witnesses q,r with
   `n=d*q+r` expressed as both orders, and `r<d`. The step uses the
   preceding order theorem at literal Nat d and succ(r). Its two branches
   reset r to zero/increment q or increment r/retain q.
4. Uniqueness splits quotient orders in both directions. Strict branches
   contradict the two division relations, remainder bounds and Nat
   nonnegativity. The equal-quotient branch derives both remainder orders.
5. Fit follows from `n<=2^w-1`, the relation and nonnegativity, using
   coefficient d-1 to derive the quotient bound and d for the remainder.
   The positive-divisor fact is closed evaluation of the actual literal.

The DAG size is constant per divisor and per width/divisor pair; decimal
literal transport and predecessor construction scale with digit count.
There is no d-way enumeration, bounded-n sampling or assumed desired fact.
Common nonnegativity and order proofs are inside the same shard and used by
its roots. Construction-only intermediates not used by a root are omitted
from the source recipe; no unchecked inference is removed from a proof.

## Exact interface and census

The library consumes exact supplied `problem.trc` and `goals.trc`.
The final problem Artifact must bind those goal bytes. Goal IDs are
`div.d<D>.exist`, `div.d<D>.unique`, `div.d<D>.u<W>.safe`; the
first divisor encounter must introduce adjacent exist/unique goals,
followed by width-pair goals in the supplied order. D is canonical positive
decimal at most 2^128-1; W is 8,16,32,64 or 128. Duplicate IDs, unknown
families, unsupported/malformed sequents and missing unique roots refuse
the entire shard. Every constructed root's exact D/H/B is compared to the
received sequent before output. No input goal is rewritten or skipped.

An independent reading of `compiler.trc`'s module order and unsigned
literal div/rem operand forms found these first width/divisor encounters:

| d | width | First module |
|---|---|---|
| 256 | 64 | stdlib/bytes/decode.trame |
| 10 | 128 | encoder-01/work/flow.trame |
| 10 | 64 | encoder-01/work/sites.trame |
| 2 | 64 | bootstrap/rivo/front/front.trame |
| 5 | 64 | compiler-01/work/unpack.trame |
| 3 | 64 | compiler-01/work/app_draws.trame |
| 4 | 64 | compiler-01/work/player.trame |
| 120 | 64 | compiler-01/work/player.trame |
| 1000 | 128 | compiler-01/work/player.trame |
| 100 | 64 | compiler-01/work/player.trame |
| 1000 | 64 | compiler-01/work/player.trame |
| 8 | 64 | compiler-01/work/web_math.trame |

Abbreviated self-host module paths above are under
`progress/provisional/self-host/`. This census suggests 10 divisor pairs
of existence/uniqueness plus 12 fit roots, 32 roots total. It is not a
replacement independent source/typing/coverage implementation. The actual
supplied goal bytes, source binding and independent producer remain the
authoritative interface. Final interface compatibility and replay are pending.

## Build, candidate CLI and independent replay

The standalone `manifest.trc` quotes every local source path. In a fresh
private scratch tree preserve all selected relative sources, including the
unchanged host entry and P01 data factory. Install the local manifest only
as that scratch tree's `bootstrap/host/tools.trc`, not into the checkout.
Freeze source closure, manifest, startup and command settings, then run:

~~~powershell
& $Start build division_candidate $Candidate
& $Start check division_candidate $Candidate $CandidateInputPin
& $Start build division_candidate_controls $Controls
& $Start check division_candidate_controls $Controls $ControlsInputPin
& $Candidate $Problem $Goals $Out
& $Controls $Problem $Goals
~~~

Use explicit executable paths and fresh private absolute output paths;
check each exit immediately. Each check needs its own program-specific
source INPUT_PIN from its receipt, independently bound to its frozen
source closure, not HEAD, another program's pin or only a product hash.
No builds, controls, candidate-generation run or checker replay is claimed.

The candidate CLI copies problem/goals bytes unchanged into a fresh
output directory and writes canonical compact `derivation.trc` without a
terminal LF. Existing destinations refuse. Stdout is a flushed candidate
receipt with `released ~`; it never says checked or released. Separately:

~~~text
recovery-verify derivation OUT/problem.trc OUT/goals.trc OUT/derivation.trc
~~~

Require exit zero and `format trame.derivation-result/1`,
`status checked`, `released ~`. A generation receipt is not acceptance.
M1/core diagnostics use distinct layouts; unassigned M1 input index 65536
prints null, not an actual input number. Failed file operations may leave
partial files in the newly created owned output directory.

## Controls, ownership and open gates

The controls entry checks repeated generation, distinct owned buffers,
mutation isolation and retention after dropping another buffer. It tries
eight deterministic pseudorandom changed-goal bindings, malformed problem,
missing goal bytes and zero-divisor refusal. Its passed receipt is only a
construction/binding control, not a proof verdict or allocation measurement.
Diagnostic-allocation reclamation and recoverable OOM are not established.

The integrator should additionally exercise missing CLI arguments/files,
existing output sentinels, a correctly rebound unsupported root, missing or
reordered root pairs, decimal spelling/width limits, fresh repeated outputs,
and write/flush/close failures. For proof negatives mutate one coefficient
in the quotient-strict contradiction, swap a reset/nonreset order branch,
or change a fit coefficient d-1 to d, retaining the exact problem/goals.
Independent replay must reject each. Preserve originals and mutate only
owned temporary copies. Controls and evidence collection remain pending.

The package releases captured parser/arena/output/path handles on ordinary
caught failures. Shared factories have no proved strong recoverable-OOM
guarantee. Stop after resource failure. Fatal host writes can exit without
cleanup; use a non-concurrently-mutated private parent. Startup/compiler,
OS, hashing and shared data/host adapters remain trust inputs. Source
semantics, typed literal selection, Word-to-Nat interpretation, fault paths,
caller substitutions, full source/state/trace refinement, physical lowering,
complete compiler correctness and release are separate open gates.
