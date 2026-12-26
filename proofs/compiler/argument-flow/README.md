# Arguments: arity, ranges and first errors

Current bindings are listed in the [integration reseal note](../README.md#current-integration-bindings).
Historical source pins/results below are preserved; the resealed artifacts require fresh replay.

Conditional `trame.derivation/1` package for source pin
`6080ea2d874b780df47a1633ca994de011b37029`. It contains five roots and
1,307 nodes. Compiler and checker executable sources are unchanged.

## Exact boundary and domains

This is a symbolic, composable **reached-call control contract**, not an
execution/refinement or whole-compiler certificate. Domain order, oldest first:
`op, a, b, c, p1, p2, p3, ok1, ok2, ok3, result`. The first seven are Int,
the next three Bool, and result is `Tuple Int Int Int Int Int Int Int`.
Here `(okN,pN,valueN)` summarizes operand call N **only if reached**; a/b/c
are its u16 values. Unreached summaries are arbitrary and are not calls.

The first two roots assume a/b/c in 0..65535; explicit decidable alternatives
for ok1/ok2/ok3, opcode comparisons 17/1/16/2, register comparisons a/b/c<16,
and target comparisons a/b<64; and result equal to the full nested arguments
control expression. A false range arm is the positive interval 16<=value or
64<=value, not an assumed desired outcome. These decisions are constructive
caller obligations, not an extra kernel rule. Cursor values are arbitrary
mathematical Ints: no cursor bound, progress or allocation validity is inferred.

The expression preserves `pair`'s actual `(op=1 or op=16)` test and the
subsequent branch test. The derivation connects it to a different, ordered
const/branch decision tree, including distinct-literal exclusions and
linear contradictions for complementary intervals.

Events are `(kind, position, opcode, A, W_or_B, C, operand_calls)`:

* kind 0 is **entry to pack**, not a returned encoded word;
* kind 1 is **entry to merge**, with b and c separate and no merge arithmetic;
* kinds 3/4/10 are syntax/register/target faults. Other data fields are zero;
  the source error result is `(kind,position,0)`.

## Statements

* `argument-flow.path-partition`: an exhaustive factored disjunction of the
  thirteen paths below, retaining every prefix guard, exact event payload,
  cursor and operand-call count. Later parse results and range failures do
  not occur in an earlier leaf's conditions. This establishes first-error
  precedence in the stated control contract, not arbitrary source execution.
* `argument-flow.disjoint-paths`: twelve sibling-separation implications for
  the **same factored partition subexpressions**, with empty hypotheses.
  Every pair of distinct leaves has a first divergent sibling; these checked
  separators establish that no two such paths can hold together.
* `argument-flow.pack-entry-contract`: every event has 1..3 operand calls;
  any pack/merge event has either jump opcode or a in 0..15; merge has b/c
  in 0..15 and three calls; a direct pack target is below 64 (a for jump,
  b for branch); pack is either jump with one call, or const/branch/move
  with two. The partition supplies exact A/W data and merge exclusions.
* `argument-flow.nonvacuity`: a conjunction of thirteen **closed existential
  witnesses** satisfying the complete control-contract hypotheses and each
  complete leaf prefix. Witnesses establish nonemptiness only; symbolic
  case elimination, not these examples, establishes coverage.
* `argument-flow.missing-separator-first-error`: for a reached operand call,
  if skip_horizontal returns h<=input i, the composed operand/syntax
  continuation returns exactly `(3,i,0)`, regardless of decimal success,
  decimal cursor/value or the arbitrary successful continuation. Its domains
  are `i,h,decimal_ok,decimal_cursor,decimal_value,success_continuation`;
  its only hypothesis is h<=i. An ordinary model is i=h=0.

| Leaf (prefix success is retained in the goal) | Event / cursor / calls |
|---|---|
| First operand fails | syntax 3 / p1 / 1 |
| Jump, first value <64 | pack(op,0,a) / p1 / 1 |
| Jump, first value >=64 | target 10 / p1 / 1 |
| Nonjump, a>=16 | register 4 / p1 / 1 |
| Valid nonjump a, second operand fails | syntax 3 / p2 / 2 |
| Const | pack(op,a,b), b may be 65535 / p2 / 2 |
| Branch, b<64 | pack(op,a,b) / p2 / 2 |
| Branch, b>=64 | target 10 / p2 / 2 |
| Narrow, b>=16 | register 4 / p2 / 2 |
| Move, b<16 | pack(op,a,b), no third read / p2 / 2 |
| Remaining narrow, third operand fails | syntax 3 / p3 / 3 |
| Third operand succeeds, c>=16 | register 4 / p3 / 3 |
| Third operand succeeds, c<16 | merge(op,a,b,c) / p3 / 3 |

Nonvacuity includes jump a=63 despite a>=16, jump a=64, const b=65535,
branch b=63/64, move a=b=15, and three-operand ret a=b=c=15. All witnesses
use p1=11,p2=22,p3=33; every full leaf has its own existential certificate.
They are mathematical contexts, not claims of concrete source executions.

## Live-code handoff and remaining obligations

The model follows `arguments` blocks first/form/reg/second/pair/wide_pair/
target/narrow/move/third/triple in
`progress/provisional/self-host/encoder-01/work/encoder.trame`; the missing
separator composition follows `operand.read/missing` and arguments' syntax
continuations. Read `stdlib/bytes/scan.trame` and the adjacent public
`INTERFACE.md` for the scanner and caller boundary.

A source-level caller must establish the reached operand summaries, their
conditional sequencing and u16-to-Int interpretation, guard decisions,
exact source-to-control-expression correspondence, recognized opcode where
required, valid readable initialized bytes, live allocations/shares,
nonwrapping cursor/pointer arithmetic and machine fault/termination behavior.
Missing/invalid decimal parsing needs the operand/scanner contracts; the
missing-separator root does not prove skip_horizontal. Extra/trailing operands
are rejected later by instruction.ending/line_end and are outside this slice.
Direct-target **program** validity and forward edges are later checks, not
this profile-field bound. At merge entry, establish/consume the separate
merge-to-pack contract; this package proves no merge, low-word disjointness,
32-bit packing, encoded word or successful pack return. Existing arithmetic
and single-guard lemmas are not copied as new standalone claims here.

## Bindings, replay and rejection control

`problem.trc` preserves the ordered reference prefix of
`../bytes/problem.trc`, adds role `argument-interface` for the exact public
`INTERFACE.md` bytes (20,726 bytes, SHA-256
`56e7c2a13384bfef16e8b74fc8eaea27e933059899766b3b24b8e4cdfa5b4a87`),
and replaces the final goals reference with this exact goal stream.
The derivation binds the real problem digest. Compact artifacts are canonical
UTF-8 without BOM, CR or final newline; README uses LF. The derivation is
3,431,722 bytes, below the 4 MiB record bound.

From the repository root, using a separately selected read-only checker:

```text
recovery-verify derivation proofs/compiler/argument-flow/problem.trc proofs/compiler/argument-flow/goals.trc proofs/compiler/argument-flow/derivation.trc
```

Require exit 0 and exactly `!1 (format trame.derivation-result/1 released ~ status checked)`.
Source linkage, checker independence and release authority remain separate
obligations.

For the negative control, copy the derivation to isolated temporary
scratch, leaving problem/goals unchanged. At **zero-based node 70**, change
`[lin [68 69] ['1' '1' '0'] ...]` to
`[lin [68 69] ['1' '0' '0'] ...]`, with everything else byte-identical.
The omitted upper-bound premise leaves a nonzero atom in the claimed linear
contradiction. The same replay must reject with `proof.lin`, not checked.
Do not treat transport/budget failure as the expected negative result.
