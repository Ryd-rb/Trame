# `trame.difference/1`: semantics, coverage and trusted limits

## Input authority and applicability

The authoritative subject is one original standalone `!s1` module. The stock
source decoder validates its complete typed structure, including instructions
that might not execute. Every declaration must be a defined pure function.
Imports, statics, memory, pointers, allocation, concurrency, devices and other
effects are refused. All original functions have a contract row in actual source
order, with exact function and contract identity. No declaration, assumption,
function or branch is supplied by a producer-side inventory.

The closed contract has exactly `format` and `functions`, with format
`trame.difference/1`. Rows are `[FUNCTION CONTRACT INPUTS RESULTS]`. Input and
box-result endpoints reuse the independently validated arithmetic parser:
inclusive canonical quoted decimal bounds inside the actual scalar type, or
null for its full range. Empty intervals, omitted rows, extra rows, changed
names, incorrect order and malformed endpoints are invalid.

Each result tuple has one integer slot. In addition to a box it can contain
`[distance I J]` or `[excess I J 'K']`. I/J are distinct unsigned indices below
the actual input arity and refer to original function-entry arguments, not block
parameters or current register positions. Their actual input types must match.
K is a canonical nonnegative integer String within u64; no fractional, negative
or modular interpretation is introduced.

The intended theorem quantifies over the full Cartesian product of the admitted
input boxes. No ordering, result relation, successful arithmetic, sampled value
or callee postcondition is added to those preconditions. For distance the
postcondition is `result = abs(entry[I]-entry[J])`; for excess it is
`result = max(0,entry[I]-entry[J]-K)`, in mathematical integers. The result must
also be a valid value of its original output type. An unrepresentable result
does not authorize truncation or a narrower input domain.

Supported helper inputs have arity 2..4 and actual signed/unsigned 8, 16, 32 or
64-bit types.
Inputs may have different types except that the two selected relation inputs
must match. There is one integer result; checked integer intermediate/output
widths through 128 bits use the stock exact integer bounds and word conversion.
Original scalar add, sub and checked cast are preserved, not replaced by a
mathematical operation that suppresses their faults.

Helpers use lt/le and acyclic go/if/ret. Their symbolic integer values must remain
`X-Y+C`, including either side being literal zero. Add/sub may cancel variables
but may not produce general affine sums or coefficients of magnitude two as
machine values. Comparing opposite differences may produce magnitude two in a
goal/guard comparison. Other multi-variable forms, unequal coefficients,
wrapping arithmetic, reinterpretation, multiplication, symbolic equality/select
and helper calls are unresolved. These are explicit applicability limits, not
claims that such programs are incorrect.

There may be one no-input function: the actual `[]->[u32]` console entry. It must
be straight-line and may call only helpers, using independently known literal
values. It supports checked scalar operations and comparisons/select of known
values, including known Booleans. Its actual one-input-domain execution is
required, and every callee's input boxes and contract are still checked. All
helper universal proofs are required even when a helper is never called by that
entry. No recursion or other call cycle can enter this profile.

## Exact original-input semantics

An integer symbolic value contains its actual original scalar type, one bounded
coefficient vector over the function's original input tuple and an unbounded
checked integer constant. An integer entry variable initially has coefficient
one at exactly its entry index. Literal values have zero coefficients. Integer
operations use exact addition/subtraction; source machine values are restricted
to one positive and/or one negative unit coefficient. Coefficient arithmetic is
bounded before interpretation, not reduced modulo a word width.
Negative coefficients are stored/retrieved only by equal-width S2 `bits`
reinterpretation. Their actual arithmetic is checked i64 arithmetic with
magnitudes at most two. Positive magnitude casts remain checked. The shared
`ao_small` constructor is used only for values bounded within 32 bits; the u64
clock maximum is parsed from its full exact decimal String instead.

Every checked add/sub has a two-sided kernel identity relating the reconstructed
canonical value to the operation on the actual decoded operands. Every add/sub
and cast has an original-result-type bound under only boxes and preceding path
constraints. This obligation is emitted before any later branch is inspected.
A checked cast preserves the same mathematical expression only when its new
type bound is proved. A later sign test cannot retroactively make an earlier
overflow, underflow or failed cast safe.
Differences introduced only to normalize a comparison or interpret the required
absolute/excess result are mathematical ghost terms, not invented checked
source instructions. Their possibly negative or wider values do not create or
erase an original machine fault. Original instructions alone receive their
actual machine-type bounds.

Boolean predicates retain immutable copies of the actual comparison operands
and opcode. At every edge all operands are evaluated in the old symbolic
environment and then bound simultaneously in a fresh block environment.
Integer provenance and copied predicates continue to name original inputs.
Reordered parameters cannot rename an old guard. Both arms are traversed even
when they have the same destination. Static CFG checking visits every block,
including unreachable blocks, and refuses every cycle.

For `a < b` the true mathematical condition is `a-b <= -1`; the false condition
is `b-a <= 0`, including equality. For `a <= b` the corresponding conditions are
`a-b <= 0` and `b-a <= -1`. Normalize the actual difference as `m*(Xi-Xj)+C`,
where m is 1 or 2 and either variable may be literal zero. Its true threshold B
is the exact integer floor of `(-C-strict)/m`. The opposite threshold is
`-B-1`, with variables reversed. Constant guards are retained as constant
constraints; an impossible source arm is not discarded.

Kernel roots check the closed inequalities `m*B <= -C-strict < m*(B+1)` and
the exact adjacency of the complementary thresholds. Under each chosen
canonical region, a separate root proves the actual original predicate outcome
on its reconstructed operands. The overlap of both regions has a checked
opposed-order contradiction. Exhaustive integer partition construction is part
of the authoritative profile generator: the regions `D<=B` and `D>=B+1` are
adjacent and cover the integer line. No open excluded-middle, trichotomy,
fractional rounding rule or new proof-kernel rule is installed.

Symbolic sequents use one Int per original entry scalar, in entry order; entry
i has de Bruijn index n-1-i. Hypotheses first contain each input's lower and upper
inclusive box, in that same order. When there is a cross-variable constraint,
one normalized `[le [sub [v I] [v J]] [z 'C']]`, I!=J, is the first hypothesis
after the 2*n box bounds. All other actual path constraints are retained.
DBM consequences, successful-operation assumptions and the requested result
relation never appear as extra hypotheses.
Guard-overlap-impossible roots retain all 2*n input-box bounds and the entire
prior path prefix, followed by both complementary constraints; the same
first-cross-variable reordering applies. They are not two-assumption-only roots.
Generation visits helpers in source order and the optional closed entry last.

## Return relations and nonvacuity

Box results have their inclusive result bounds checked on every complete path.
Distance/excess constructs the selected difference from the original entry
indices and K. The checker may select a nonpositive/nonnegative case only when
its path constraints imply that sign; a kernel sign root checks the implication.
Otherwise both adjacent sign modes are generated with the same checked guard
partition procedure. Each mode receives a two-sided equality between the actual
returned expression and the selected required value. There is no assumption of
that equality, of a relation between original arguments, or of x!=y.

An exact difference-bound matrix uses input boxes, a fixed literal-zero node and
the reconstructed normalized path constraints. Floyd-Warshall arithmetic is
exact integer arithmetic. It is an independent selection/refusal mechanism,
not a proof rule: its bounds are never hypotheses in a sequent. Kernel roots
must prove the actual type/sign/result claims from the original boxes and path
constraints, irrespective of the matrix's conclusions.

For every complete source path/result mode the matrix selects integer potentials
as a candidate witness. The checker independently converts them to typed original
arguments and rechecks every box and path constraint directly before execution.
The actual original source VM must complete on those arguments with the exact
source branch trace and reconstructed returned value. Helper source-step counts
must agree too. All instructions of all source functions and both executed arms
of every source if must have coverage. A negative cycle, impossible arm, absent
complete path or failed witness remains unresolved. There is no unreachable-edge
exemption and no universal claim justified by a single example.

The result-sign modes are conditional specification cases, not extra source
branches. A case already selected by the real guards needs a proved sign;
otherwise both generated modes need independently admitted original-VM witnesses.
Thus a sign selection cannot remove unexamined inputs. Original box domains stay
nonempty; no result case becomes an assumed caller condition.

Every concrete VM invocation starts from independently checked in-domain entry
values. It checks every actual call's precondition against the evaluated original
operands. Every actual return is checked against that frame's saved original
entry tuple, not stale block registers. Each actual scalar result is also
cross-checked with independent exact integer add/sub/cast/comparison/select
semantics. A checked arithmetic fault is a counterexample only when the
original VM actually faults and independent arithmetic confirms that those
actual operands violate the original result type. A safe mathematical result
with a VM fault, a different VM scalar value or a mismatched model trace is a
checker disagreement and stays unresolved.

When a required bound/equality is not established, independently selected matrix
extrema may be replayed as additional probes. Their inputs are re-admitted; they
are not producer hints. A returned box/relation violation or an observed original
call-precondition violation can yield a concrete counterexample. Failed proof
search, an unsatisfied estimate, an out-of-domain callee invocation by the
checker itself, an invalid witness or a rejected derivation cannot do so.
Resource exhaustion and internal VM/model disagreements suppress refutation as
well as positive checking. No complete refutation search is claimed.

## Binding, resources and trust

The CLI problem inventory starts with `source`, `contract`, `checker-runtime`,
`semantics`, in that order. Reconstructed scope, decoded code/sites/origins and
every member of an optional complete package are also included; `goals` is last.
The derivation is excluded to avoid circular identities. Original input paths,
identities and bytes are captured and revalidated, as are all package members.
Checking regenerates the exact three output files and rejects extra members or
changed bytes. It always uses the stock `r_verify_derivation` and
`ao_unique_derivation`; no result can bypass either.

For `PRODUCT != -`, the stock original-PE-bound checker is mandatory on the exact
original SOURCE and complete windows-x64 package. Its target/ABI/representation
checks are unchanged. A source-only helper theorem is universal over its boxes;
the closed console execution and stock PE binding retain their existing scope.
Concrete native replay is not a universal native refinement theorem.

Application bounds are 32 functions, 64 blocks per function, 128 block registers,
1024 original instructions, acyclic depth below 64, at most 32 path constraints,
256 symbolic prefixes, 64 complete path/result modes and 512 goals. Original VM
runs use two frames, 256 live registers, 128 transferred scalars and 65536 source
ticks. There are at most 256 VM invocations and 262144 aggregate observed steps;
at most 128 independent extremal probes are retained. The static finite call/CFG
shape bounds universal source instructions by T*(T+1), T<=1024, strictly below
the u64 clock limit. No implicit clock wrap is allowed.

The unchanged evidence limits include 32 variables per sequent, 16384 proof
nodes, 8 MiB canonical sequent pool, 4 MiB proof/goal vectors and 4 MiB captured
derivations. This generator uses at most four root variables. All budgets fail
unresolved; none silently truncates code, paths, constraints, coefficients,
witnesses or evidence. No physical timing or performance claim follows.

Trusted components remain the original decoder/type checker and binding, the
profile's complete extraction/partition and obligation generator, exact integer
representation, original VM, stock kernel, native checker compiler/runtime and
artifact integrity mechanisms. The kernel roots do not prove this extractor
implementation in a stronger metalogic. The human intent-to-contract match,
blind independence, formal acceptance and release are separate obligations.
This profile provides no new general concurrency, memory or arbitrary affine
program guarantee, and controls are not application certification.
