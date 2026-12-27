# Original-input difference checker

`systems_difference` is a non-releasing, independently authored checker for the
opt-in `trame.difference/1` profile. It does not change arithmetic, ordering or
other existing profiles. Shared-workspace development independence is not blind
review or formal acceptance.

```text
systems_difference generate SOURCE CONTRACT PRODUCT NEW_DIR
systems_difference check SOURCE CONTRACT PRODUCT DIR DERIVATION
systems_difference controls
```

`PRODUCT` is `-` for source-only checking or a complete original-bound
`windows-x64` package. Native checking requires the optional closed `[]->[u32]`
console entry. Generation creates exactly `goals.trc`, `scope.trc` and
`problem.trc` in a fresh directory. Checking independently regenerates and
compares all three files. It accepts neither a candidate inventory nor a
candidate-supplied scope.

Normal and diagnostic records use `trame.difference-result/1`; controls use
`trame.difference-controls/1`. `released` is always null. Generation is `OPEN`,
not a proof. `CHECKED` additionally requires complete original-VM nonvacuity,
agreement checks, every regenerated stock-kernel root and the stock unique-
sequent guard. Missing evidence is unresolved, never an implicit fallback.
Exit conventions are 0 successful operation, 4 invalid input/evidence,
5 unresolved/unsupported, 6 I/O failure and 7 a reproduced original-source
counterexample. An unsupported instruction or exhausted budget cannot qualify.

## Contract

```text
!1 (format trame.difference/1 functions [
 [FUNCTION CONTRACT INPUTS RESULTS]
])
```

There is exactly one row per actual typed function, in original source order.
INPUTS uses the existing arithmetic inclusive boxes, one per argument: `~` or
`['LOW' 'HIGH']`. RESULTS has exactly one slot. That slot is a box, or
`[distance I J]`, or `[excess I J 'K']`. I and J are distinct original entry
parameter indices of the same input type. Distance means absolute difference;
excess means `max(0, entry[I] - entry[J] - K)`. K is a canonical nonnegative
decimal String no greater than u64 maximum. The relation is a guarantee, never
an input assumption. See [CONTRACT.md](CONTRACT.md) for precise limits.

Helpers have two through four original signed/unsigned 8/16/32/64-bit integer inputs
and one integer output. Exact integer intermediates through 128 bits are
supported when original-input provenance remains a difference plus a constant.
Installed operations are checked add/sub/cast, lt/le and acyclic go/if/ret.
Simultaneous transfers can copy or reorder both integers and the actual computed
Boolean. A changed block-local index never changes an original-input identity.
Nested tests on computed differences and casts before or after guarded
arithmetic are included. Multiplication, wrapping arithmetic, reinterpretation,
symbolic equality/select and general affine sums are not silently approximated.

The optional straight-line console root may make known-literal calls to helpers,
perform checked scalar arithmetic/casts and compare/select known values. Its
concrete execution covers only its single input. All helper preconditions,
contracts, paths and transitions remain independently required.

## Proof and witnesses

Each symbolic root has one Int variable per original entry scalar, in entry
order. Consequently entry parameter i prints as de Bruijn variable n-1-i.
Hypotheses start with the ordered lower/upper pair for every input box. Any
normalized cross-variable path constraint is placed first after those 2*n
bounds; remaining actual path constraints follow. Derived DBM bounds, result
relations and future guards are never hypotheses.

Canonical branch constraints are differences of two original variables, either
of which can be literal zero. Strict comparisons are translated over integers;
their false arm includes equality. Both branch implications are checked against
the actual predicate operands. Closed threshold/remainder facts and an
infeasible overlap establish the exact adjacent partition. Opposite-direction
comparisons can have coefficient magnitude two, without fractional linear
weights or an added kernel rule.

Every checked intermediate has a type-bound root before any later guard.
Arithmetic normalization has a two-sided identity root. Returns have their
original type, result box or independently selected distance/excess case proved.
If the existing guards do not select a result sign, both adjacent result modes
are generated and independently witnessed. No samples prove a universal claim.

An exact difference-bound matrix is used only to select and validate independent
witnesses, identify unproved bounds and choose extremal counterexample probes.
It supplies no proof premises. Each complete source path/result mode needs a
successful original-VM witness with matching trace and symbolic return. Every
actual source instruction, function and both arms of every if must be covered.
An impossible source arm or missing complete path remains unresolved, rather
than receiving an unreachable-edge exemption.

Scope records include all source locations, original function boxes/claims,
symbolic prefixes, actual transfer operands, path constraints, branch traces,
selected result modes, returned witnesses and counterexample detail. The source
VM additionally cross-checks each scalar result with exact integer arithmetic,
checks every actual call precondition and validates every actual return against
the relevant frame's original entry arguments. A mismatch or resource failure
blocks positive checking. A counterexample requires a verified in-domain
original execution, not a failed bound estimate or rejected derivation.

## Integration

Append this stable group to the requested existing arithmetic closure:

1. `inputs.trame`
2. `values.trame`
3. `goals.trame`
4. `paths.trame`
5. `replay.trame`
6. `controls.trame`
7. `main.trame`

No additional checker-only library is required. Existing capture/revalidation,
exact integer/box APIs, source decoder, original-PE binding, stock proof kernel
and unique-sequent guard are reused unchanged.

The problem's first four artifact names are exactly `source`, `contract`,
`checker-runtime`, `semantics`; `goals` is last. Scope, decoded code/sites/origins
and all eleven package members when present are also bound. Input identities,
bytes, package members and exact output files are revalidated. Native binding
retains its stock closed-entry scope; universal helper source proofs are not
promoted to universal native execution.

Controls exercise the supported widths, shared-destination and reordered
transfers, nested excess guards, checked widening/narrowing, opposite differences,
closed literal calls, concrete violations, nonvacuity refusals, malformed
contracts and stock kernel/evidence rejection. Control success is a development
check, not acceptance of an application.

Initial authoring ran no builds, tests, timings, profiling, startup commands,
network operations or job monitoring. Compilation, complete derivations and
integrated exact-artifact checks remain the coordinating writer's work.
