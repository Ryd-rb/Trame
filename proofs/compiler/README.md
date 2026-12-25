# Incremental compiler-proof components

This is a **partial proof library**, not a proved compiler or a release
certificate. The existing Trame `trame.derivation/1` kernel checks the exact
compact goal/problem/derivation artifacts in each package. Compiler and
checker executable sources are unchanged.

| Slice | Checked roots | Scope |
|---|---:|---|
| [encoder](encoder/README.md) | 12 | Packing-adjacent arithmetic, addresses, edge scans, reserve bounds, header and two dispatch cases |
| [scanner](scanner/README.md) | 5 | Decimal preguard/thresholds and token append bounds |
| [bytes](bytes/README.md) | 5 | Four exhaustive Word8 theorems and a composed classifier theorem |
| [steps](steps/README.md) | 26 | Remaining dispatch/mnemonic cases, symbolic unknown fallback, cursor/control/error selectors |
| [contracts](contracts/README.md) | 16 | Conditional Nat trace induction, abstract map frames, EOF/control and capacity contracts |

All 64 roots are pinned to completed source revision
`6080ea2d874b780df47a1633ca994de011b37029`. The current proof branch changes
only `proofs/compiler/`. Changed source, semantics, selected goals, tools or
artifact bytes require revalidation; prior checks do not transfer by name.

## Replay

Use a separately trusted read-only checker selected as `verify` in the
frozen `bootstrap/host/tools.trc`. From the repository root:

```text
recovery-verify derivation PACKAGE.problem.trc PACKAGE.goals.trc PACKAGE.derivation.trc
```

The encoder and bytes aggregates instead use `problem.trc`, `goals.trc`, and
`derivation.trc` inside their directories. Require the exact compact result
`format trame.derivation-result/1`, `status checked`, `released ~` and exit 0.
Negative derivations must reject as described in the slice guides. A KEEP
recommendation, successful process launch or favorable sample is insufficient.

The development checker used for these checks has source-input closure
`876f84240a9a91b2edaba41ecca90bcfe20dfeeae87d7c8aac4cb3ea0be55a53`
and SHA-256 `c01f2b385dfae083af462e469f91daad364043fbc19bfa3bc22354cc4af9a36e`.
Its startup/compiler, host adapters and OS remain explicit trust inputs;
this digest is not a protected installation or an emitter-correctness proof.

## Local candidate generation

The untrusted [byte certificate generator](generator/README.md) constructs
the existing five-goal / 1,036-node bytes candidate. Its standalone CLI,
exact-byte baseline comparison and separately trusted read-only checker
replay are documented there. Generation adds no checked roots or compiler
correctness/release claim; independent goal selection remains mandatory.

## Still open

* Independently generated complete compiler obligations from the exact
  source, contracts, machine semantics and callers. These manually selected
  mathematical goals cannot replace that generator or fix its own scope.
* Checked source-to-term correspondence, including word operations, casts,
  every block/edge/fault and return/error payload. Pure selector/word
  theorems do not alone establish an executable function's correctness.
* Establishing caller and loop invariants, complete path partitions,
  readable initialized source bytes, nonwrapping pointers, alignment,
  allocation extents, ownership/shares and termination/recovery obligations.
* End-to-end source/encoding refinement, exact UM16 bytes and first errors,
  complete accepted/rejected input coverage, objective binding and release
  authority. The reserved complete 32-bit instruction-packing lemma is not
  implemented in this slice.

No open obligation is silently assumed proved or weakened. The library is
useful only for the exact explicit statements and dependencies it binds.
