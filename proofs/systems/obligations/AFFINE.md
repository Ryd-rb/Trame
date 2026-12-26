# Opt-in arithmetic successor: affine-knownbits-20261226-1

`trame.arithmetic/2` is a separately versioned, non-releasing successor of the
[interval /1 profile](CONTRACT.md). `/1` remains on its original implementation,
semantics, scope, commands, controls and result format. Only its installed tool
identity changes when the additional implementation is built into that tool.
The shared numbers, inputs, goals, intervals and paths modules are unchanged.
The two profiles share exact integers, validated source decoding, ordinary
interval operations, package binding, stock VM operations and the stock kernel;
that sharing is an explicit assumption, not another independent installation.

## Normative input and interface

The command arguments and `trame.arithmetic-result/1` envelope are unchanged:

```text
systems_obligations generate SOURCE CONTRACT PRODUCT NEW_OUTDIR
systems_obligations check SOURCE CONTRACT PRODUCT OUTDIR DERIVATION
systems_obligations controls
systems_obligations controls2
```

Only a closed contract explicitly naming `/2` selects the successor. The format
has exactly `format` and `functions`; all functions are listed in source order.
Each row has actual function name, actual contract name, ordered input ranges
and ordered results, just as `/1` does. Each result can additionally be:

```text
[affine 'constant' ['coefficient0' ... 'coefficientN-1']]
```

The coefficient count is exactly the original function input arity. The exact
result is the mathematical integer `constant + sum(coefficient_i * input_i)`.
The symbols always denote that function's ORIGINAL entry tuple, never its
current block parameters, register numbers or its caller's tuple. Constants and
coefficients are canonical quoted signed decimal Strings, bounded to 41 bytes
per number. Leading zeros, `-0`, plus signs and unquoted numbers are invalid.
Existing `~` and `['LOW' 'HIGH']` result intervals retain their `/1` meaning.
Input ranges remain `/1` ranges; affine formulas are not allowed as inputs.

```text
!1 (format trame.arithmetic/2 functions [
 [cancel cancel_contract [~] [[affine '0' ['0']]]]
])
```

For example, `x-x` is safe and exactly zero over the full `u64` or `i64` domain.
`(x+1)-x` is NOT made safe by its simplified final expression: the actual
intermediate addition is checked separately and can overflow.

The integer/Boolean type domain, pure functions, complete source declarations,
acyclic call/CFG requirements, budgets, target binding and all-site/nonvacuity
rules from `/1` remain in force. Signed and unsigned integer arithmetic through
128 bits is supported. Empty input/result tuples are supported; a pure empty
return has an explicit `return-empty` goal and still needs an original-VM path
and completed-site witness. It is not a no-goal success exemption.

## Exact affine interpretation and calls

Each value has a mathematical interval, optionally an exact affine expression
over its original entry inputs, and optionally width-indexed known bits.
Expressions are derived from source, never installed from submitted equations.
Checked addition/subtraction combine coefficients, singleton multiplication
scales them, representable checked casts retain them, and simultaneous block
moves copy them without rebasing their symbols. Constant input boxes can be
substituted exactly. Every original checked intermediate receives type-fit
obligations before a normal result can be used. Nonlinear or unavailable exact
expressions fall back to reviewed `/1` interval transfers; an exact postcondition
that cannot be established remains unresolved, not implicitly true.

Each callee is analyzed completely before its callers, in an independently
checked call DAG. Its summary is derived from all surviving body paths. A
submitted affine form can become the summary only after every actual return
has independently matched it and the entire body has no open safety or caller
obligation. An open callee cannot lend its submitted equation to a caller; its
successor information is conservatively reset to the full result type. Ordinary
interval result summaries are derived by joining actual return boxes, not by
blindly substituting the submitted output interval. Final `check` additionally
requires the stock kernel to prove ALL exact regenerated body goals.

Caller arguments must fit the independently admitted callee input ranges.
A known derived result expression is substituted with the actual typed argument
expressions, in declared order. Each return is compared to the enclosing
function's own original-input formula. This applies to cold functions too.
Local comparison opcode/operand provenance is cleared at every block boundary,
when storing a function summary, and on every call result. Such local register
indices never escape into another block or function. `select` may copy a known
candidate within its current block; unknown selection joins its candidates.
The candidate operations have already been checked in either case.

## Known-bit transfer boundary

The installed known-bit lemma is trusted checker semantics, not an added kernel
rule or a stock proof of general bit-vector semantics. For width `W<=64`, masks
`Z` and `O` mean those word positions are definitely zero and one. They are
width-checked against the declared type, disjoint, and restricted to that width.
Origins are exact literals or the common fixed prefix of a validated interval
which stays within one sign region. An interval crossing signed zero initially
has no fixed bits. Widths above 64 retain the original interval/exact-singleton
fallback; there is no unchecked conversion of a 128-bit word to a host word.

Installed transfers are:

* `and`: zero bits union, one bits intersection;
* `or`: zero bits intersection, one bits union;
* `xor`: equal fixed bits yield zero, opposite fixed bits yield one;
* `inv`: fixed-zero and fixed-one masks exchange;
* fixed, proved in-range `shl`, `lsr`, `asr`: shift fixed positions and add only
  the specified zero/sign fill, at the actual width. Left shift truncates.

Variable shift counts still use the original explicit `0<=count<W` obligations.
Thus a masked count, followed by a proved checked `u8` narrowing, can establish
safe variable shifts without claiming an exact affine shift result. Useful
masked fields can likewise establish narrowing casts. A checked cast establishes
its destination type BEFORE any new representation masks are derived. Equal-
width `bits.T` preserves representations, not an assumed mathematical equality;
only identity or fully representable mathematical conversions preserve affine
expressions. Unknown signed sign bits conservatively retain the full signed
result interval. Sign-fixed results use the correct two's-complement offset.

The decomposition lemma says an actual represented mathematical value is
`offset + remainder`, with `0<=remainder<=freeMask`. `offset` includes known-one
positions and subtracts `2^W` when a fixed signed sign is one. An explicit stock
Int sequent proves the resulting lower/upper bounds from those remainder bounds;
a separate closed goal proves type fit. The source opcode, location, affine
coefficients and masks/width are bound in the new scope record. These meaningful
numeric sequents do NOT pretend to prove the installed bitwise lemma itself.
All host mask shifts have bounded counts; weight sums, signed offsets and affine
arithmetic use exact integers, not overflowing host addition.

## Goals, evidence and limits

The new identities are `trame.arithmetic-semantics/2` and
`trame.arithmetic-scope/2`, revision `affine-knownbits-20261226-1`. The ordered
problem binds originals, contract, checker runtime, this semantics record,
regenerated scope, complete optional target and all goals. Output files remain
exactly `goals.trc`, `scope.trc`, `problem.trc`; final check reconstructs and
byte-compares them, verifies every kernel root and rejects duplicate canonical
proof sequents. The kernel is unchanged.

Affine transfer, substitution and exact-return equality are explicit
conjunctions of `<=` in both directions. Correlated bounds use at most eight
original-input Int symbols with inclusive interval hypotheses; an unavailable
exact return adds one independent actual-result Int with its derived box.
There are no submitted postcondition equations among the hypotheses. Current
path input boxes can be refined by independently checked local comparisons;
this is not a general relational path solver. Tracking becomes conservative
when such boxes cannot establish the needed relation. Existing 512-root and
source/path/candidate/step limits remain; exceeding a limit is unresolved.

The original VM, not the affine interpreter, checks concrete witnesses. Each
active VM frame retains its original admitted entry tuple separately, including
through reordered block arguments and nested calls. Actual return tuples are
compared to the exact equations with independent signed integer evaluation.
Wrong equations, actual arithmetic faults and actual call violations may yield
reproduced `REFUTED` witnesses. Missing coverage, failed search, unsupported
relations and VM resource failures cannot yield a proof or a refutation.

`controls2` is checker-owned and separate from the unchanged `/1` controls. Its
24 controls include full-width cancellation, exact singleton multiplication,
wrong equations, an overflowing intermediate with a fitting final expression,
call/block tuple reordering with deliberately unequal entry values, masked
narrowing and shifts, signed shifts/reinterpretation, width-transition-then-word
operations, Bool provenance isolation, malformed coefficients and a pure empty
root. A bounded grid runs all 256 `u8` words once against the original VM for
`(x & 15) ^ 3`, compared with an independent small host-integer reference. This
is implementation cross-check evidence, not a universal proof or fixture-based
release authority.

Controls describe regression requirements, not independent admission or release
authority. Successful replay alone does not establish a universal program claim.
See [the systems proof workflow](../README.md) for frozen-input building, exact
artifact verification, independent checks and the remaining trust boundaries.