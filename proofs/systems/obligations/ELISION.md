# Checked-arithmetic elision profile checked-wrap-20261226-1

`trame.elision/1` is an opt-in, non-releasing verification profile for one exact
UM-S source transformation. It does not search for an optimization, produce a
replacement program, change the arithmetic contracts, or accept an optimizer's
site list. The optimizer and proof search remain untrusted and separate.
Existing arithmetic `/1` and `/2` semantics and ordinary commands are unchanged.

## Commands and admission

```text
systems_obligations elide-generate ORIGINAL CONTRACT ORIGINAL_PRODUCT REPLACEMENT REPLACEMENT_PRODUCT NEW_DIR
systems_obligations elide-check ORIGINAL CONTRACT ORIGINAL_PRODUCT REPLACEMENT REPLACEMENT_PRODUCT DIR DERIVATION
systems_obligations elide-controls
```

Both products must be complete original-bound `windows-x64` packages. Neither
can be `-`, missing, substituted for the other, or replaced by a source-only
result. The original source must be a pure, single-module `!s1` program admitted
by the existing arithmetic `/1` or `/2` contract profile. The selected Windows
entry has no inputs; all other function inputs still retain their full declared
contracts, not just values supplied by the entry. Every function, cold site,
branch outcome, checked intermediate, call precondition and exact result is
examined under the original profile. No prior verdict serves as evidence.

Generation freshly produces exactly `goals.trc`, `scope.trc`, `problem.trc` in a
new directory. It reports `OPEN` or a reproduced `REFUTED`, never an admission.
Checking repeats the whole examination, regenerates and byte-compares those
files, and requires an exact `trame.derivation/1` certificate for that problem.
An exact candidate certificate from an earlier run may be supplied again; its
bytes are independently checked against the freshly reconstructed problem.
A prior verdict is not a substitute. Missing evidence cannot trigger fallback. Original unresolved, invalid or refuted work cannot
become admitted because its replacement uses total wrapping arithmetic.

Full replies use `trame.elision-result/1`, the exact operation name, status
`OPEN`/`CHECKED`/`REFUTED`, `scope windows-x64`, `released ~`, problem/goals/scope
artifacts, source/contract/replacement artifacts, the checker artifact with role
`checker-runtime`, optional derivation, and a uint `sites` count. Errors use the
usual partial `INVALID` or `UNRESOLVED` diagnostic in that same result format.
Exits retain meanings 0/4/5/6/7. Read the exit and record together. Controls use
`trame.elision-controls/1` and have no source/package admission authority.

## Exact permitted edit

Every decoded checked `add`, `sub`, `mul` instruction (opcodes 8, 9, 10), and
only those instructions, must become its matching `addw`, `subw`, `mulw`
(opcodes 13, 14, 15). At least one instruction must be replaced. Selection is
derived from every original typed CFG, including cold functions and blocks.
A source instruction is selected once, regardless of how many abstract paths
or concrete invocations reach it. Existing wrapping operations are unchanged.

Each selected original opcode must have the bare, unescaped ASCII token
`add`, `sub` or `mul`; quoted or escaped selected spellings are outside this
profile. The replacement must equal the original bytes with exactly one byte
`w` inserted at the end of every selected opcode atom. All other bytes remain
identical: whitespace, spellings, sites, names, contract identities, literal
notations, bindings, tuple order, control flow and returns. There is no
canonicalizing, algebraic rewriting, reordering, deletion or subset selection.

Both sources are decoded independently. The checker verifies function and
block shapes, names, ordered types, local/destination indices, literal and local
operands, qualifiers, returns, word indices, branch targets and simultaneous
edge tuples. Raw instruction/function spans must have only the displacement
caused by the derived insertions. The complete decoded site stream is exactly
equal. The full `TCODE01` span is exactly equal except each selected instruction
word's low opcode byte, which changes by exactly five. No other header, type,
operand, branch, literal or trailing byte may change. The raw origin stream is
also checked against its exact derived displacement. These checks are in
addition to, not replacements for, the exact source-byte comparison.

Each scope site entry is ordered as function, block, instruction, word index,
original opcode, integer type code, replacement opcode, original opcode span,
original instruction span, replacement instruction span, and full type bounds.
Bounds are stock `[z 'decimal']` terms. Each new root uses the existing
location-bound arithmetic ID scheme with kind `elision-residue-distance`.

## Mathematical transfer and installed trust boundary

The complete original arithmetic goal list is retained, byte for byte as a
prefix of the new list; every original root still has to be proved. The
original profile must establish nonoverflow at every checked site for every
admitted original input, together with all of its other safety and result
requirements. No sample-derived precondition is added.

At each selected site let `R` be the original mathematical result and `Y` the
wrapping result interpreted at the same declared signed/unsigned width `W`.
The original proof establishes `R` is representable. UM-S wrapping semantics
establishes `Y` is representable and `R` and `Y` are congruent modulo `2^W`,
because the independently checked operands and operation family are unchanged.

An explicit stock Int root is added for each selected instruction. With four
inclusive interval hypotheses giving arbitrary `R,Y` in its actual full type
interval, it proves:

```text
-2^W < R-Y < 2^W
```

For both signed and unsigned types that interval has diameter `2^W-1`.
The installed modulo-uniqueness law says congruent integers at this strict
distance coincide: their difference is a multiple of `2^W`, and the only such
multiple strictly between `-2^W` and `2^W` is zero. This law, the typed wrapping
semantics and the source-to-source correspondence bridge are trusted checker
transfer semantics. The unchanged stock kernel proves the exact original
math roots and these nontrivial distance sequents; it does NOT acquire an
unadvertised modulo rule or independently prove the whole transformation.

Equality of each normal site result preserves all later operands, calls,
branches and result tuples by induction on the original acyclic execution and
call DAG. No instruction is inserted or removed. Each committed source step
has the same logical word index and kind and commits once. Consequently the
logical observations, completed values, committed ticks and fault behavior are
preserved under the original contracts. Any original arithmetic counterexample
remains a refusal, even if wrapping would hide its fault. Resource/fuel bounds
are not enlarged or treated as a successful proof. Physical time, energy,
native overhead and target execution are not claimed or measured here.

## Exact native products, stability and limits

Each complete 11-member Windows package is independently replayed against its
OWN exact source using the stock `r_source_bound` path. Both retained packages
and all authoritative source, contract, replacement, checker and derivation
inputs are identity/byte revalidated through checking and final comparison.
The new ordered problem separately binds both sets of 11 members, all exact
source inputs, checker runtime, original arithmetic semantics, new elision
semantics, original complete math scope, new scope and combined goals. The new
scope embeds the complete original scope, including witnesses, open facts and
any original counterexample, plus the unique site correspondence ledger.

The native/source checker, typed decoder, exact integer primitives, arithmetic
profile transfers, modulo law, ordinary OS/filesystem assumptions and stock
proof kernel remain explicit installed TCB. Original-bound package replay is
not a new independent compiler-correctness proof or a physical execution trial.
No native target executable is launched by this profile. `CHECKED` has no
publication or objective-authentication authority.

Existing source, arithmetic, proof, package, witness and no-duplicate/unused
bounds are preserved. Additional correspondence limits are 8192 source
instructions, 512 unique rewritten sites, and the same 512 total math roots;
original roots are never dropped to make room. All three generated records are
bounded to 4 MiB each. Exceeding any bound is unresolved, not a smaller proof.
The source-byte budget also includes the inserted bytes.

`elide-controls` describes 36 checker-owned regression requirements, including
forbidden partial edits, whitespace/literal/site/name/tuple/edge/return changes,
pre-existing wrapping sites, non-bare opcodes, missing products/evidence,
substituted decoded code/site/origin streams, retained original refutation and
nonvacuity, and all ten signed/unsigned machine widths. A bounded grid compares
all 256 `u8` inputs for original/replacement subtraction against an independent
zero reference and identical VM words, completed tuples, ticks and fault state.
These source/VM controls do not build, execute or stand in for the two native
packages. Complete-product and certificate substitution are integration
regression requirements. Controls and favorable replay alone are not
independent admission or release. See [the systems proof workflow](../README.md)
for frozen-input verification and the remaining independent boundaries.