# Incremental compiler-proof components

This is a **partial mathematical proof library**, not proved functions, a
proved compiler, source equivalence or a release certificate. The existing
Trame `trame.derivation/1` kernel checks the exact compact goal/problem/
derivation artifacts. These packages do not modify compiler or checker
executable sources. Root counts are static statements, not coverage counts.

| Slice | Checked static roots | Scope |
|---|---:|---|
| [encoder](encoder/README.md) | 12 | Packing-adjacent arithmetic, addresses, edge scans, reserve bounds, header and two dispatch cases |
| [scanner](scanner/README.md) | 5 | Decimal preguard/thresholds and token append bounds |
| [bytes](bytes/README.md) | 5 | Four exhaustive Word8 theorems and a composed classifier theorem |
| [steps](steps/README.md) | 26 | Remaining dispatch/mnemonic cases, symbolic unknown fallback, cursor/control/error selectors |
| [contracts](contracts/README.md) | 16 | Conditional Nat trace induction, abstract map frames, EOF/control and capacity contracts |
| [byte-access](byte-access/README.md) | 4 | Conditional allocation/read-grant interval, byte/sentinel separation and other-state map frame |
| [line-ends](line-ends/README.md) | 1 | Connected two-read line-ending model: exact EOF, beyond EOF, LF, CRLF and rejection cursors |
| [horizontal](horizontal/README.md) | 9 | Accepted-prefix induction, exact cursor/rank bounds, conditional first stop and EOF partition |
| [decimal-loop](decimal-loop/README.md) | 7 | Guarded prefix invariant, eager append bounds, first failure, finish and EOF contracts |
| [token-keys](token-keys/README.md) | 8 | Symbolic fold ranges and length/first-difference separation through five bytes, not arbitrary long-token injectivity |
| [instruction-flow](instruction-flow/README.md) | 4 | Conditional operand/instruction composition, observable returns and contract nonvacuity |
| [argument-flow](argument-flow/README.md) | 5 | Thirteen-path control partition/disjointness, pack-entry facts, nonvacuity and missing-separator precedence; not packing correctness |
| [edge-scan](edge-scan/README.md) | 5 | Decoded-word continuation/rank, prefix induction and conditional first edge/fallthrough error or final-ret success |
| [compile-loop](compile-loop/README.md) | 8 | Joint count/size induction, prefix/store bounds, first-error precedence and exact terminal size under explicit call/control summaries |
| [word-frame](word-frame/README.md) | 4 | Allocation/alignment arithmetic, functional byte/word update sequences, rereads and header-last frames |

The original **64 roots are unchanged**. The ten additional aggregate packages
add **55 roots and 3,362 proof nodes**, for **119 static roots** in total.
All bind source revision `6080ea2d874b780df47a1633ca994de011b37029`.
Their selected mathematical statements and explicit hypotheses remain the
scope of each certificate. Changed source, semantics, selected goals, tools
or artifact bytes require revalidation; prior checks do not transfer by name.

## Verification outcomes

Each of the ten additional packages returned exit 0 with
`format trame.derivation-result/1`, `status checked`, `released ~`.
The linked scanner `decimal-preguard` dependency also replayed successfully;
its universal implication closure remains an explicit decimal-loop
hypothesis, not a kernel cross-file import.

All ten packages rejected their documented linear mutation with
`proof.lin` and changed-goal bytes with `proof.problem`.
Instruction-flow additionally rejected both wrong-offset mutations with
`proof.inference`: **22 negative controls** across these ten packages.
These outcomes establish the stated derivations and artifact binding, not
source execution/refinement, complete compiler coverage or release approval.

## Replay

Use a separately trusted read-only checker selected as `verify` in the
frozen `bootstrap/host/tools.trc`. From the repository root, older standalone
packages use their basename-qualified files:

`recovery-verify derivation PACKAGE.problem.trc PACKAGE.goals.trc PACKAGE.derivation.trc`

The encoder, bytes and all ten additional aggregates use this layout;
replace DIR with the package directory from the table:

`recovery-verify derivation DIR/problem.trc DIR/goals.trc DIR/derivation.trc`

For decimal-loop, also replay its exact linked dependency:

`recovery-verify derivation proofs/compiler/scanner/decimal-preguard.problem.trc proofs/compiler/scanner/decimal-preguard.goals.trc proofs/compiler/scanner/decimal-preguard.derivation.trc`

Require exit 0 and the compact result
`!1 (format trame.derivation-result/1 released ~ status checked)`.
Follow each slice guide's exact scratch-copy derivation mutations, leaving
positive artifacts unchanged. To repeat a goals-binding control, append one
LF to a scratch copy of goals.trc and supply it with the unchanged problem
and derivation; require `proof.problem`. The allowed separator still changes
the bound bytes. A KEEP recommendation, successful process launch or favorable
sample is insufficient. Verify exact inputs and retain actual results.

The development checker recorded for the original checks has source-input
closure `876f84240a9a91b2edaba41ecca90bcfe20dfeeae87d7c8aac4cb3ea0be55a53`
and SHA-256 `c01f2b385dfae083af462e469f91daad364043fbc19bfa3bc22354cc4af9a36e`.
Its startup/compiler, host adapters and OS remain explicit trust inputs;
this digest is not a protected installation or an emitter-correctness proof.
Resolve and validate the actual checker and immutable input references for
any replay.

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
* Establishing the caller and loop invariants for actual executions,
  discharging the conditional summaries, complete path partitions,
  readable initialized source bytes, nonwrapping pointers, alignment,
  allocation extents, ownership/shares and termination/recovery obligations.
* End-to-end source/encoding refinement, exact UM16 bytes and first errors,
  complete accepted/rejected input coverage, objective binding and release
  authority. The reserved complete 32-bit instruction-packing lemma is not
  implemented in this library.

No open obligation is silently assumed proved or weakened. The library is
useful only for the exact explicit statements and dependencies it binds.
