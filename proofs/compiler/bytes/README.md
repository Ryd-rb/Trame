# Universal byte-word proof slice

Current bindings are listed in the [integration reseal note](../README.md#current-integration-bindings).
Historical source pins/results below are preserved; the resealed artifacts require fresh replay.

Five closed `Word(8)` theorems for the pure word operations used by
`stdlib/bytes/scan.trame`, pinned to source revision
`6080ea2d874b780df47a1633ca994de011b37029`:

1. Every unsigned byte value is in 0..255.
2. Widening that value through `wrap(16, uint(byte))` preserves it and
   remains below 256.
3. The scanner's wrapped u16 subtraction by 48 followed by `<10` agrees
   exactly with the inclusive ASCII digit interval 48..57.
4. Wrapped u16 subtraction by 97 followed by `<26` agrees exactly with
   the lowercase ASCII interval 97..122.
5. The disjunction of those two source classifiers agrees with the
   disjunction of the two ASCII intervals.

The first four theorems use the kernel's **exact finite `enum` rule**:
256 closed `eval` instances in ascending unsigned order, followed by one
universal root. No input is sampled. The fifth reuses the digit and alpha
theorems through `lift`, `allE`, `refl`, two checked `subst` steps, and
`allI`. Its substitution predicates are typed under an extra Bool binder,
so the outer byte variable moves from depth zero to depth one.

There are 1,036 nodes and five ordered roots. All nodes must belong to
their combined root closure. The word domain is nonempty and complete;
there are no assumed conclusions or inconsistent root contexts.

## Boundary and replay

These are installed **core-term** statements, not an automatically
generated whole-function or compiler-refinement proof. The translation
from source casts, `subw`, comparisons and Boolean OR to these exact terms
still needs independently checked source/semantics correspondence. The
u16 EOF sentinel 256 is not a byte input and is deliberately outside this
quantified domain. Pointer validity, source bounds, initialization,
ownership, looping and parser acceptance are not inferred.

```text
recovery-verify derivation proofs/compiler/bytes/problem.trc proofs/compiler/bytes/goals.trc proofs/compiler/bytes/derivation.trc
```

Require the exact `trame.derivation-result/1` result with `status checked`
and `released ~`; a process exit alone is insufficient. The source and
goal byte identities are bound in `problem.trc`. Role mappings extend the
[encoder](../encoder/README.md) and [scanner](../scanner/README.md) slices
with `proof-eval` -> `bootstrap/recovery/trame/proof_eval.trame` and
`proof-values` -> `bootstrap/recovery/trame/proof_values.trame`.

Regression mutations must refuse a missing enumeration case, swapped
first two cases, and substitution of the digit equality where the alpha
equality is required. No compiler or checker executable sources change.
No release authority is claimed.
