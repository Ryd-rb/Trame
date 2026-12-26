# Affine countdown induction checker

This is a non-releasing application-proof checker, independently authored from
source and the mathematical contract. It does not import candidate search or
accept producer verdicts. Shared assumptions are the installed typed-source
decoder, original VM, exact signed arithmetic, source/product binding and stock
`trame.derivation/1` kernel. It is not a protected independent acceptance role.

## Closed contract

The input is a closed M1 record with exactly `format` and `functions` fields:

```text
!1 (format trame.induction/1 functions [
 [count count_contract [~] [[linear '3' [[0 '2']]]] ~]
 [main main_contract [] [[linear '7' []]] ~]
])
```

Rows cover every function in source order: actual function name, actual contract
name, one range per input, exactly one affine integer result, and optional hint.
`~` admits the input type's full domain; `['LOW' 'HIGH']` admits a closed range.
All coefficient and endpoint strings are exact canonical decimal integers.
There is one unsigned `u8/u16/u32/u64` input countdown function, and optionally
one no-argument `u32` console root which calls it at a typed literal and returns
the call result, optionally through a checked `u32` cast. Accumulators/results
support every signed and unsigned machine integer width through 128 bits.
A supplied range restricts the theorem, not the actual source integer width.
The true source entry must be the loop or optional console as appropriate.

The loop must contain exactly four distinct blocks, with no omitted cold
blocks: entry, header, body and return. The entry transfers its actual input and
a literal-derived accumulator. Header bindings are counter then accumulator.
The header has exactly a supported unsigned positive/zero comparison and the
actual `if` consuming that comparison. Body and exit edges are discovered from
actual successors, not block names. The body returns to the same header with
actual transfers `k-1` and `a+c`; the exit directly returns its accumulator.
Entry/body operations are checked addition, subtraction, constant multiplication,
checked casts and identity bits only. Every intermediate result has an actual
source location and destination machine type. All declarations are defined pure
functions; effects, imports, statics, nonlinear terms, other control flow and
counter strides are unsupported, never silently approximated.

An optional hint names the actual header, bindings and counter rank:

```text
(header loop counter k accumulator a
 invariant [eq a [add [z '3'] [mul [z '2'] [sub [input 0] k]]]]
 rank k)
```

Hints are not premises. A matching hint is still pending the independent proof.
A mismatched invariant leaves a false obligation and an unresolved result;
incorrect cutpoint/binding/rank names are invalid inputs.

## Universal obligations and semantic bridge

The checker derives `a0`, `c`, block transfers, intermediate expressions and
instruction counts from decoded original source. For each admitted natural
input `n`, its prefix theorem quantifies over every natural `t`. When `t<=n`,
it establishes counter `n-t`, accumulator `a0+c*t`, the stated invariant,
whole-counter and accumulator bounds, and a bounded exact logical clock.
For `t<n` it checks the actual body-arm guard, each checked intermediate machine
result, both actual backedge transfers against the successor prefix, strict
rank descent, successor nonnegativity and `t+1<=n`. For `n<=t` it checks the
actual exit-arm guard and the exact result. Initialization separately checks
every original entry intermediate and both header bindings. The exact exit
contract is checked independently. The optional console adds actual call
precondition, checked `u32` fit, exact console result and total clock bound.

The exact helper ticks are
`entryInstructions + (headerInstructions + bodyInstructions)*n +
headerInstructions + exitInstructions`.
Console ticks add call, return and its actual optional cast. The logical clock
is `u64`; inputs whose required clock bound cannot be established are unresolved,
even if the arithmetic result fits a wider integer type.

`check` independently regenerates and byte-compares every goal, scope and problem
record. The stock kernel must verify the exact problem and all named goals.
The actual universal prefix root must use the stock `ind` rule, after full kernel
validation; a valid alternate derivation is outside this induction profile and
returns unresolved, not a mathematical refutation. Duplicate canonical proof
sequents are rejected by the shared profile guard. Source, contract, checker
runtime and complete optional Windows package are hash-bound and revalidated.
No universal claim follows from the sample runs or local endpoint predictor.

## Concrete evidence and outcomes

The unchanged original VM is stepped with its real arithmetic and control
transfers. Candidate values 0, 1, 2 and admitted endpoints are used only for
actual-site and both-header-arm coverage, caller checks and refutation. A single
positive input can cover both header arms during its genuine countdown; a
restricted contract need not admit zero at entry. Coverage is required for every
actual instruction, including the optional console. Budget exhaustion or missing
coverage is unresolved. A reproduced original arithmetic fault, violated call
precondition or wrong exact result is `REFUTED` with input/site/tick evidence.
The VM witness is finite evidence; it never replaces induction.

```text
systems_induction generate SOURCE CONTRACT PRODUCT NEW_OUTDIR
systems_induction check SOURCE CONTRACT PRODUCT OUTDIR DERIVATION
systems_induction controls
```

`PRODUCT` is `-` for source-only; otherwise it is the original-bound complete
Windows package and requires the literal console root. Outputs are exactly
`goals.trc`, `scope.trc`, `problem.trc`. Generation is `OPEN`, not proven.
Check success is `CHECKED` only for this mathematics and scope, always
`released ~`. Missing proof, failed search, unsupported shape, inadequate clock,
unproved hint or missing real coverage is unresolved (exit 5). Invalid evidence
is exit 4; reproduced original counterexamples exit 7. These are not compiler
correctness, physical performance, release or trading/configuration authority.

`controls` includes safe/inferred/matching and mismatching hints, wrong rank,
restricted-range real branch coverage, wrong result, an actual intermediate
machine overflow despite a fitting final expression, signed decrement, swapped
branch refutation, unsupported stride and stock-kernel induction/base/step
mutations. It exhaustively cross-checks all 256 `u8` inputs against independent
`3+2*n` result and `6*n+4` tick/progress/exit references. This finite grid is a
small-width implementation cross-check, not the universal loop proof.

The [development replay](../README.md#countdown-replay) is performed by the
lead on frozen checker inputs after handoff. The checker author did not run
those tests. Neither author is a protected acceptance reviewer.
