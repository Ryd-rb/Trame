# Conditional trace, frame and control contracts

Current bindings are listed in the [integration reseal note](../README.md#current-integration-bindings).
Historical source pins/results below are preserved; the resealed artifacts require fresh replay.

These twelve compact proof packages contain sixteen standalone statements
for completed encoder/scanner operations at source revision
`6080ea2d874b780df47a1633ca994de011b37029`.

```text
recovery-verify derivation proofs/compiler/contracts/NAME.problem.trc proofs/compiler/contracts/NAME.goals.trc proofs/compiler/contracts/NAME.derivation.trc
```

Require `format trame.derivation-result/1`, `status checked`, `released ~`.
Each exact goal stream is selected independently of the candidate body and
bound by the immutable problem. No compiler/checker executable source changes.

* `scan-trace-growth-induction` uses Nat induction over an **assumed abstract
  cursor map**: an initial lower bound and per-step growth imply a lower
  bound after every finite prefix. It does not construct an execution trace
  or prove source-loop correspondence.
* `scan-prefix-budget` specializes that trace bound to a bounded cursor,
  giving a finite-prefix step budget. A concrete trace satisfying the
  hypotheses is cursor(k)=start+toZ(k); this is not a fairness or whole-VM
  termination theorem.
* `store-word-hit` proves hit and unequal-key frame facts for a total
  functional `Map Int Word(32)`. `store-header-byte-frame` separates a header
  byte key 0..7 from an instruction byte key 8+4*pc+offset, pc>=0,offset=0..3.
  These are abstract map statements, not heap stores, permissions, byte
  ordering, initialization, alignment, alias control or concurrency proofs.
* `byte-at-inside-summary` covers the chosen inside value and excludes
  whitespace/line markers on the outside sentinel arm. The summaries assume
  the pure byte-at selection; actual safe reads and grants remain separate.
* `line-end-lone-cr-rejected` models the selected CR path when i+1=n;
  `line-end-lf-control-summary` covers the two selected LF/CRLF summaries.
  Source reachability, cursor no-wrap and pointer safety are not inferred.
* `instruction-error-propagation` covers the selected instruction and
  compile-decode error payloads, with arbitrary successful continuations.
  It does not establish preceding parse success or error reachability.
* `compile-short-magic-third` excludes the third magic byte for n<3 under
  the byte-at summary. `compile-empty-body-selector` covers exact EOF's
  status-five selection. Neither is a complete compiler rejection theorem.
* `word-at-offset-multiple-four` supplies an existential integer witness
  for paired-order equality to a multiple of four. It proves relative
  arithmetic alignment only, not base alignment or memory validity.
* `compile-full-capacity-room` proves cap>=264 suffices for reserve's size
  guard at pc=0..63, without claiming source parsing or allocation rights.

All conditional root contexts have ordinary satisfying models. Equality and
inequality conditions are exact, and intermediate contradiction branches
do not grant an unreachable-code exemption. No independent complete
source-to-goals compiler, memory ledger or approved release follows from
these statements. Role mappings extend [the encoder](../encoder/README.md)
and [scanner](../scanner/README.md) slices.
