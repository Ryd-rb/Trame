# Incremental compiler-proof components

This is a **partial mathematical proof library**, not proved functions, a
proved compiler, source equivalence or a release certificate. The existing
Trame `trame.derivation/1` kernel checks the exact compact goal/problem/
derivation artifacts. These packages do not modify compiler or checker
executable sources. Root counts are local mathematical statements, not coverage counts.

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

## Static-package verification outcomes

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

## Generated components and integrated replay

This index covers the tracked integration at
`8a1219ebcfab8c44a3eee1191680015f1422b95c`, with compiler source subject
`6080ea2d874b780df47a1633ca994de011b37029`. The independently selected
components below add **345 replayed mathematical roots** to the 119 static
roots: **464 local checked mathematical roots**, not 464 distinct program
behaviors, proved functions or global compiler completion. Component guides'
"not built/tested by the author" statements describe those authors' work;
they do not negate the integration owner's subsequent kernel replays.

| Component | Independent obligation extraction and controls | Untrusted candidate and controls | Replayed local scope |
|---|---|---|---|
| Opcode | [obligations](obligations/README.md) | [opcode_candidate](opcode_candidate/README.md) | 36 opcode statements |
| Classifiers | [classifier_obligations](classifier_obligations/README.md) | [classifier_candidate](classifier_candidate/README.md) | 12 byte/classifier statements |
| Scalar envelopes | [scalar_obligations](scalar_obligations/README.md) | [scalar_candidate](scalar_candidate/README.md) | 72 safe cast/shift type-envelope shapes |
| Memory helpers | [memory_obligations](memory_obligations/README.md) | [memory_candidate](memory_candidate/README.md) | 30 helper arithmetic, effects and frame statements |
| xbytes | [xbytes_obligations](xbytes_obligations/README.md) | [xbytes_candidate](xbytes_candidate/README.md) | 36 conditional control/memory statements, not full byte-content correctness |
| Mask decomposition | [mask_obligations](mask_obligations/README.md) | [mask_candidate](mask_candidate/README.md) | 159 lane/range/nonvacuity statements; source operand-to-bit bridge remains open |

The 72 safe scalar shapes have **559 local site instantiations**; these are
not 559 additional roots. The other **202 narrowing/shift sites** map to
**17 generic negative goals** whose type-envelope hypotheses admit a
countervaluation. Those goals cannot be proved unchanged and are unusable
as safety evidence for those sites. They are not program counterexamples:
actual source guards, caller facts and invariants require separate proofs.
Mask decomposition lemmas do not by themselves close any such source site.

The earlier [byte generator](generator/README.md) reproduces the existing
five-root / 1,036-node bytes candidate; it adds no roots to these totals.

### Reproduce from independent goals

Use each linked component guide for its exact standalone manifest, commands,
limits and positive/negative controls; do not substitute a neighboring
component's procedure or install its local manifest in the repository.

* Authenticate the original subject/semantics closure and independently
  regenerate/check the selected obligations and complete site inventory.
  Freeze the exact problem and goal bytes **before** candidate construction.
  A candidate's supplied goals or success receipt cannot select its own claim.
* Build in isolated fresh mirrors with the documented manifest-selected
  closure. Bind startup provenance externally. Every executable, including
  a controls/tests executable, needs its **own program/profile-specific source
  packet input pin**, supplied to its `start check`; neither another program's
  pin nor an executable digest is that input pin. Pack an entry-free library
  where its guide requires profile 2; do not invent an executable entry.
* Give the candidate the independently selected exact problem/goals. Preserve
  those bytes, ordered roles and their actual digests; do not normalize,
  rebind, weaken hypotheses, omit goals or reuse a result after any change.
  Require new outputs, complete receipts, successful flush/exit and the
  guides' independent regeneration, lifecycle and rejection controls.
* Replay the exact final generated problem, goals and derivation with the
  separately trusted read-only checker using the command in **Replay** above.
  Require exit 0 and `format trame.derivation-result/1`, `status checked`,
  `released ~`. Candidate controls are not inference checking; successful
  construction or a matching reconstruction is not a proof verdict.

The integrated replay counts above apply only to the selected mathematical
judgments. They do not assert that every documented host fault-injection
control has run, authenticate a new executable, or close source proof gates.

## Source inventory and open gates

The reconstructed [source-path inventory](source_paths/INTERFACE.md) has
**219 sites and 75 edges, all open**, in its explicit two-module
`encoder-scan/1` scope. It retains both branch arms, cold blocks, calls,
operand origins and transfers; cycle classification is not termination or
coverage. It must not be extrapolated to the complete `compiler.trc` census:
**250 modules, 1,990 functions, 9,697 blocks and 41,906 sites including
terminators**. Neither census nor structural typing discharges a source gate.

The inventory's existing open fields mean:

* **contract:** bind and prove the actual callee/function semantic contract;
  equal source contract names are not that proof.
* **definedness / effects:** prove reached operations' dynamic safety and
  permitted state changes, including eager operands, memory identity,
  grants, alignment, initialization and fault alternatives.
* **transition / observation:** connect actual ordered edge/return operands,
  successor states and observable payloads to their source semantics.
* **coverage / termination:** cover every required branch/path and establish
  progress/termination separately; no cold-code or assumed-unreachable waiver.

Typed-denotation, source-to-term and conditional-callee bridges remain
obligations even after their local arithmetic/functional-model roots replay.
In particular memory-helper arithmetic witnesses do not establish a complete
live/granted state (`full-nonvacuity` remains open); mask range proofs do not
establish existence/uniqueness of the actual operand's bit decomposition,
AND correspondence or eager definedness. Preserve the component records'
open/unsupported/noncovered classifications. A scalar `OPEN.proof` entry
means a selected provable envelope awaiting proof, not a closed program site;
`OPEN.unprovable` means that envelope is false; `OPEN.unsupported` and
`OPEN.noncovered` retain obligations untranslated by that slice.

## Still open

* Independently generated complete compiler obligations from the exact
  source, contracts, machine semantics and callers. The static selected goals and
  partial source-bound extractors do not constitute that complete generator.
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
