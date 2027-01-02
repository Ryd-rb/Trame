# V02 · Scalar and control-flow boundaries

Public additions to [P04](../P04/README.md), at the inputs pinned by
[seal.trc](seal.trc). These are closed, single-actor, service-free
[UM-S](../../../design/spec/03-systems.md) logical entry invocations under
the [Win64 v1 contract](../../../progress/provisional/self-host/compiler-01/work/TARGET.md).
They are not console or file adapter entries. No objects, grants, imports,
external transitions or memory events. The four named contracts are pure
and use the signatures in the two modules. The success rows give exact
results and traces; fault rows are diagnostic probes, not permission to
admit a program with unmet arithmetic guards. Validate the entire source,
including cold edges and sites, before running even a zero-fuel case.

## Replay

Verify the seal first, then parse the exact sources and [vectors.trc](vectors.trc).
All tuple fields follow their declared order and types: decimal strings
are mathematical integers, and `+`/`-` are Boolean. When comparing bytes,
use two's complement at the declared width, little-endian, with zero unused
bits in each physical cell. Do not compare process exit codes in place of
tuples. Neither input uses an object or an external scheduler.

* **Arithmetic**: a row is `[id inputs t code result]`. The path lists
  completion sites of kind 0, including the root return transferring
  `result` to `exit`. No result for nonzero code. The checked i8 add,
  i32 multiply, i64 quotient and remainder all precede the shifts.
  At minimum i64 divided by -1, reject even if only the remainder is
  requested. The u16 subtract and u128 add wrap. For the half-width case
  `wide = 2^64 + 3`; shifting left by 64 gives `3 * 2^64` after trimming,
  and shifting right by 64 gives 1. Count 128 is not a shift by zero.
  The byte ASR must sign-fill and reject both 8 and 64.
* **Flow**: a row is `[id inputs paths t code bindings]`. Concatenate the
  listed paths. A path row is `[site kind]` for an ordinary completion,
  or `[site kind destination tuple]` for a transfer. For an edge or
  call, destination is the function and destination block; for a return,
  it is the continuation site or `exit`. Resolve tuple names against
  the original entry arguments `a b stop h n k w s x tag` and the row's
  additional bindings, **not** against the renamed block locals. The
  final transfer to `exit` supplies the root result. The suffix after a
  fault is never evaluated and need not have populated bindings.
  The slow path swaps the first two arguments simultaneously, calls
  twice, and returns twice before consuming the original signed LT
  predicate. The later LT compares the swapped operands and has the
  opposite value on both successful slow rows. At `run.route` the two
  polarities have the same destination but different permutations.
  In `taken` the inner add yields -3 and the 128-bit adjustment
  subtracts 3 with a borrow from the high half. In `early` the same
  exceptional operand as in `leafFault` is never evaluated.
* **Pressure**: the slow row carries ten mixed-width cells across the
  first edge and keeps values live across two nested calls. It passes
  six locals (including a u128 and a source above slot 7) into `mid`,
  returns two cells from each callee, and transfers ten on the final
  edge and return. With the fixed template this crosses the short and
  staged tuple paths and the short displacement threshold; it is not
  a capacity-exhaustion claim. P04 separately covers the frame limit.

For each row, test both trace settings at every fuel **B = 0 through
t+1**, plus **100000000000**, with a fresh invocation. Start at tick
zero, actor 0; number completions from one. If B < t or (B = t and code
is nonzero), stop with code 2, no attempt or result, and the next site
at index B (zero-based). Otherwise use the row's code and completed
prefix of length t. A nonzero row code names the attempted site at
index t, with no completion or result. No next site on success or
operation fault in this normalized report. Keep only the selected
prefix and report remaining fuel B minus completed ticks. Without
tracing, require the same terminal result, status, site and fuel, but
no event stream. On fault there are no returns synthesized during
unwind. For example, `leafFault/4` stops before `leaf.inc`, while
`leafFault/5` faults there, after both calls have committed. For
`early/3`, the exact budget already includes a successful return.

## Rejection inputs

Each `reject` row `[id B field replacement]` changes only the named
observation of a traced replay. `next` and `attempted` are distinct.
Replace `code` or `ticks` directly; `target` and `kind` use
`[tick value]`; `omit` removes the event at that tick.
`resultAt` uses `[zeroBasedIndex value]`, and `transferAt` uses
`[tick zeroBasedIndex value]`. Encode replacements at the original types.
Reject all rows, even if the remaining report (including the root result)
still agrees. In particular `half` substitutes a modulo-64 shift,
and `untaken` changes the edge label without moving the destination.

Each `edits` row is `[id module function.site region replacement row B
firstMismatch]`. Replay **one** edit in a fresh copy; leave the original
expectation unchanged. `operand` replaces an ordinary step or return
operand at the zero-based index; `trueOperand` replaces one true-edge
argument; `trueTarget` edits only the true destination block name;
`op` replaces the whole opcode field. Run admission again rather than
rejecting the edited copies by hash alone. The three invalid edits must
fail admission, not produce a zero-fuel trace. The other edits are
well-typed diagnostic surrogates for these target faults:

| Edit | Win64 v1 target mutation to replay when checking candidate bytes | First differing completion on the named row |
|---|---|---|
| wrongTarget | Retarget only the true-edge JMP at `run.choose` from the first site of `early` to the first site of `work` (recompute rel32 from the end of the JMP). | Tick 2: wrong destination, same type signature and edge kind. |
| wideClobber | At `run.enter`, snapshot arg 1 from slot 6 into XMM1 using MOVQ instead of MOVUPS (`410f104e60` → `f3410f7e4e60`). This erases the live high word. Re-layout and fix relative references when reassembling the negative. | Tick 3: arg 1 becomes 2 instead of `2^65 + 2`. |
| staleSlot | On the true edge of `run.route`, source the first staged cell from caller slot 0 instead of call-result slot 10. Change both disp32 operands, 160/168 to 0/8, not the result type or tuple order. | Tick 13: arg 0 becomes 12 instead of -9. |

These are separate logical, static and target-byte controls. A target
checker should reject a retargeted or reassembled candidate against
the original source and binding even if its output manifest is fresh.
Do not execute unchecked mutated PE images. The source edits exercise
the observable consequences without requiring those images or a
producer-generated map.

## Author checks

Expect 19 rows and 372 logical invocations (48 successes, 280 fuel stops,
44 operation faults), plus 16 false reports and six source edits. An
isolated author-side scalar evaluator checked typed admission and
recomputed the observations from the compact source using mathematical
integers, then compared them to the frozen vectors. It used no producer
sources, product bytes, verdicts, or implementation trace. The oracle
is P04 plus the referenced contracts, not the evaluator. No compiler,
embedding, C0–C3 or installation inputs were changed or rebuilt.
Actual candidate byte rejection, native replay and independent review
remain separate gates; no readiness or performance claim follows.
