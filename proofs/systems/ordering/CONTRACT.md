# Weak-order verification contract weak-orders-20261226-1

This installed, non-releasing profile independently derives obligations from an
original pure `!s1` program and `trame.order/1` contract. It does not import proof
search, a producer's class list, expected outputs or a previous verdict. The
stock typed decoder, exact integer library, VM, native package checker and
`trame.derivation/1` kernel are shared installed assumptions, not independent
installations or protected acceptance roles. No kernel or existing protocol is
changed.

## Closed contract

```text
!1 (format trame.order/1 functions [
 [pair pair_contract sorted]
 [median median_contract [rank 1]]
 [main main_contract [constant '7']]
])
```

Rows cover every actual function in source order and bind its actual contract
identity. At least one row is an order function. Such a function has 2..4
ordered inputs of one common signed or unsigned integer type, widths 8, 16, 32
or 64, each independently ranging over its ENTIRE declared type. `sorted`
requires the same number/type of outputs, nondecreasing and exactly the input
value multiset, including duplicates. `[rank K]` requires one output of that
type equal to zero-based sorted position K. K must be a nat below the input
arity; out-of-range rank is INVALID, not a program counterexample.

An optional unique `[constant 'N']` row is permitted only for the actual
no-input entry, with exactly one `u32` result and one block. N is a canonical
quoted decimal integer in the u32 range. An out-of-type claim is invalid.
The wrapper may compare/select scalar words and typed literals and directly
call order functions, not itself. It must return the exact fixed N. Calls are
evaluated from the callee's original source provenance at the actual argument
order class; a desired sorting/rank verdict is not borrowed as a premise.
All callee class proofs are still required.

All declarations are defined pure functions. Order functions support only
`lt`, `le`, `eq` on input-derived words, nested typed `select` (including Bool
selection), `if`, `go` and `ret`. Every word value is a copy of an original
input identity. No scalar constants, arithmetic, casts, imports, effects,
statics, memory or calls occur in an order function. Calls there are outside
this version. Every block and edge, including cold ones, is type/profile
checked; the complete CFG must be acyclic. Only Bool or the function's common
input type may be transported by its blocks. The wrapper's supported word
types likewise stop at 64 bits. Unsupported code cannot become an admission.

## Complete symbolic partition and trusted abstraction

For n inputs, enumerate all n^n rank vectors, retaining exactly those whose
used ranks are the contiguous range 0..k-1. This independently reconstructs
all ordered partitions, including every tie pattern: 3, 13 and 75 classes for
n=2,3,4. The base-n enumeration is injective, so no class is duplicated. Every
integer tuple induces exactly one such vector by equal-value groups in sorted
order. The loop checks the complete expected class count.

Each class has a canonical permutation of input identities sorted by rank,
breaking identity-label ties by original input position. Input labels are
NOT values: two returned slots may copy the same identity when the omitted
identity has equal value in that class. Equality to every canonical sorted
slot establishes the correct value multiset, not a stronger and unnecessary
permutation of labels. Rank claims use the corresponding canonical slot.

The installed abstraction lemma is proved by structural induction over the
supported instructions and acyclic CFG: typed comparisons depend only on the
weak order, select copies a classified candidate, and transfers copy all old
arguments into a fresh environment simultaneously. Bool values are carried
as classified values, not stale local comparison-register indices. Thus all
tuples of the same weak order have identical comparison/selection decisions,
control paths and returned original-input provenance. Constants/arithmetic
would invalidate this argument and are therefore rejected statically, even in
cold code. This partition/transfer bridge is trusted checker semantics; the
kernel is not silently given a new sorting or execution rule.

## Exact stock goals

There is exactly one root for each reconstructed class and one additional
root for an optional closed entry. The context contains n `Int` symbols in
original input order, using stock de Bruijn indices. Premises are only short
adjacent relations along the canonical sorted permutation:

* equal ranks: `x<=y` and `y<=x`;
* distinct ranks: `x<y`, equivalently the integer gap `x+1<=y`.

The actual encodings are `[le [v i] [v j]]` and `[lt [v i] [v j]]`.
No machine samples or submitted postconditions are hypotheses. The all-Int
relations are stronger than the required typed-domain statement; copying and
comparison preserve that interpretation for all admitted word values.

The class conclusion includes every executed comparison direction. False
`lt` becomes reversed `le`, false `le` becomes reversed `lt`, true equality
uses both `le` directions, and false equality uses the independently known
strict direction. Every returned value is equal to its independently sorted
input identity via `le` in BOTH directions. Sorted functions additionally
prove every adjacent output order. Conclusions use deterministic balanced
binary `and`, preserving original fact order and avoiding linear-depth growth.
No new syntax or inference rule is used. Closed-entry equality is a ground
conjunction of both inclusive directions, derived from the exact source
wrapper evaluation, not asserted from N.

The stock kernel must verify the exact regenerated problem and ALL roots.
Canonical duplicate proof sequents are rejected even when both copies are
reachable; unused nodes, missing/foreign roots, altered bindings and untrusted
proofs do not satisfy the check. A candidate from an earlier run may be used
only by fully checking it against the freshly reconstructed exact inputs;
a prior verdict has no authority.

## Original VM and nonvacuity

Every class has one independent original-VM representative: input i receives
its rank 0..3. These are admitted at every supported signed/unsigned width.
The VM's completed logical words, tuple values and path are compared with the
independently generated provenance trace. Every actual return is also compared
with a separate mathematical sort/rank evaluation of that frame's ORIGINAL
entry tuple. Nested wrapper calls retain their own entry tuples; renamed
current block registers are never substituted for them.

All decoded instruction sites and both outcomes of every actual `if` must
have admitted VM witnesses. Select is not a control edge; both candidates must
already be valid, and every class's actual selection is accounted for. A dead
site or impossible if arm remains unresolved even if its infeasibility is
known. There is no unreachable-edge exemption. The closed wrapper is actually
replayed in the VM, including its call arguments, result tuples and final u32
result. Only a normally committed real VM return violating the independently
computed mathematical claim creates `REFUTED`. Resource/fuel/internal failures,
missing coverage, trace disagreement or failed proof search are unresolved.

The VM witnesses establish nonvacuity, implementation agreement and real
counterexamples; they do NOT establish the universal result by extrapolation.
That result uses the complete symbolic partition, installed abstraction and
per-class kernel sequents. The scope retains original source-word sites,
function/type/domain declarations, every class and tie permutation,
comparisons/selects, simultaneous moves, path, returned identities, actual VM
results/trace binding and any original counterexample.

## Exact binding, budgets and authority

The problem binds source, contract, checker runtime, the new semantics and
scope, independently decoded TCODE01/site/origin streams, optional complete
11-member native target and goals. `PRODUCT -` is explicitly source-only.
A Windows claim requires the constant wrapper and stock original-bound
`windows-x64` package replay. All authoritative files, identities and complete
package members are revalidated through checking and final comparison. No
native target is executed. Compiler, startup, OS/filesystem and the installed
native checker remain assumptions; this is not an independent installation,
compiler-correctness proof, physical measurement or publication authority.

Bounds: 4 MiB each source/contract/goals/scope/problem/derivation; 32 functions;
64 blocks/function; 256 locals/block; 8192 source instructions; 4096 symbolic
steps/class; 64 comparison facts/class; 512 total class/entry roots; 128 wrapper
instructions and 16 calls; 65536 VM steps/invocation and 262144 aggregate VM
steps. Exhaustion blocks success, never truncates the claim or drops roots.
The standard canonical-sequent and native-package bounds also remain in force.

Controls describe regression requirements, not independent admission. They
include complete 3/13/75 partitions, sorted and rank results, equal-value label
duplication, nested Bool select, simultaneous reordered moves, normal VM
refutations, invalid rank, forbidden literals, dead-arm nonvacuity, signed i64
boundary wrapper calls, fixed-result mismatch, and missing/altered/duplicate/
unused proof refusals. A separate bounded u8 grid varies all 256 first inputs
against second inputs 0,1,127,255 (1024 VM invocations), comparing with a small
independent host min/max reference. It is not the all-input proof. See the
[systems proof workflow](../README.md) for frozen-input verification and the
remaining independent boundaries.