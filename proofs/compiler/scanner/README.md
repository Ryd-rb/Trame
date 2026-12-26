# Scanner arithmetic proof slice

Current bindings are listed in the [integration reseal note](../README.md#current-integration-bindings).
Historical source pins/results below are preserved; the resealed artifacts require fresh replay.

Five standalone mathematical sequents for `stdlib/bytes/scan.trame`, an
encoder dependency selected by `compiler.trc`, at source commit
`6080ea2d874b780df47a1633ca994de011b37029`.

Each basename supplies exact compact `goals`, `problem`, and `derivation`
artifacts for the existing checker:

```text
recovery-verify derivation proofs/compiler/scanner/NAME.problem.trc proofs/compiler/scanner/NAME.goals.trc proofs/compiler/scanner/NAME.derivation.trc
```

Require `status checked`, `format trame.derivation-result/1`, and
`released ~`. These mathematical goals are explicitly selected, not the
output of a complete independent compiler-obligation generator.

* `decimal-preguard`: with accumulator x in 0..65535 and digit d in 0..9,
  0 <= 10*x+d <= 655359. This covers the arithmetic **before** the source
  overflow guard, including rejected appends, rather than assuming a
  conveniently reduced accumulator domain. It fits u32; the proof does not
  establish the scanner invariant or the machine arithmetic correspondence.
* `decimal-overflow`: three nonempty regions establish no arithmetic
  overflow for x<=6553,d<=5; overflow for x>=6554,d>=0; and overflow for
  x>=6553,d>=6. This is not a complete partition or a parser-acceptance
  theorem: leading-zero rejection and other regions remain separate.
  Satisfying examples are (0,0), (6554,0), and (6553,6).
* `short-word-append`: under 1<=word<2^40 and 0<=byte<256,
  256<=256*word+byte<2^48. The range is conditional; token classification,
  loop establishment/progress, and equivalence to the source shift/OR
  remain unproved. A satisfying example is word=1,byte=97.

All domains are mathematical Int, oldest accumulator/key then newest
digit/byte. No assumptions about valid pointer grants, readable initialized
bytes, cursor bounds or no-wrap address addition are inferred here.
No compiler/checker executable source changes or release claims are made.

The ordered problem references bind the encoder, scanner, compiler source
selection, compact/UM16/systems specifications, checker manifest and kernel
sources, and finally each exact goal byte stream. Shared role mappings are
listed in [the encoder slice](../encoder/README.md); the additional roles
are `scanner` -> `stdlib/bytes/scan.trame`, `systems-spec` ->
`design/spec/03-systems.md`, and `compiler-sources` -> `compiler.trc`.
