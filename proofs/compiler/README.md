# Incremental compiler-proof components

This is a **partial mathematical proof library**, not proved functions, a
proved compiler, source equivalence or a release certificate. The existing
Trame `trame.derivation/1` kernel checks the exact compact goal/problem/
derivation artifacts. These packages do not modify compiler or checker
executable sources. Root counts are local mathematical statements, not
coverage counts.

**Integrated checkpoint through `e2afa7db0af0f6df2e6480ecf9018f63a0ca0570`:**
**24,989 replayed mathematical statements** (744 prior/local + 24,245
C0-bound). This is not a percentage, a count of unique theorems, executable
functions or whole-program site coverage. Aggregate assembly, concrete
history joins and source/machine gates remain open. No C1, runtime
qualification, certification or release claim follows.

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

## Prior/local generated components

The earlier 464-root checkpoint comprises the 119 static roots above plus
36 opcode, 12 classifier, 72 safe scalar-envelope, 30 memory-helper,
36 conditional xbytes and 159 mask-decomposition roots. The next five rows
add 280, giving **744 prior/local mathematical roots**, including named
premise links; aggregate assembly and source bridges remain open.
Each linked guide supplies its exact commands, controls and exclusions.

| Independent obligations / public scope | Untrusted constructor | Replayed roots |
|---|---|---:|
| [Opcode](obligations/README.md) | [opcode_candidate](opcode_candidate/README.md) | 36 |
| [Classifiers](classifier_obligations/README.md) | [classifier_candidate](classifier_candidate/README.md) | 12 |
| [Scalar envelopes](scalar_obligations/README.md) | [scalar_candidate](scalar_candidate/README.md) | 72 |
| [Memory helpers](memory_obligations/README.md) | [memory_candidate](memory_candidate/README.md) | 30 |
| [Conditional xbytes](xbytes_obligations/README.md) | [xbytes_candidate](xbytes_candidate/README.md) | 36 |
| [Mask decomposition](mask_obligations/README.md) | [mask_candidate](mask_candidate/README.md) | 159 |
| [P39 literal division](division_obligations/README.md) | [division_candidate](division_candidate/README.md) | 32 |
| [P31 guarded scalars](guard_obligations/README.md) | [guard_candidate](guard_candidate/README.md) | 23 |
| [P35 arithmetic](arithmetic_obligations/README.md) | [arithmetic_candidate](arithmetic_candidate/README.md) | 10 |
| [Bit splitting](bit_split_obligations/README.md) | [bit_split_candidate](bit_split_candidate/README.md) | 79 |
| [Radix chains](radix_chain_obligations/README.md) | [radix_chain_candidate](radix_chain_candidate/README.md) | 136 |

Scope is narrower than the inventories: the 72 safe scalar shapes have
559 local instantiations; 17 generic negative goals remain unusable for the
other 202 narrowing/shift sites. They admit countervaluations under their
full type envelopes, not established program counterexamples. P31 attempted
125 guard sites: 13 sites and 23 unique goals checked, 112 unresolved,
within the broader 761-site scalar inventory. Its contextual proofs do not
make the original generic negative goals true. P35 replay covers eight
shards with ten selected shapes, out of 523 shapes over 2,801 sites.
The [earlier byte generator](generator/README.md) reproduces the existing
five-root / 1,036-node bytes package and adds no roots to these totals.

## Separately selected development C0

The following 24,245 local mathematical roots are bound to a separately
selected development C0. Its external `check-bound` observation is
`check-bound-original-inputs`, **development-pass only**. The source base
remains `6080ea2d874b780df47a1633ca994de011b37029`.

| Selected artifact | SHA-256 |
|---|---|
| compiler.trc | `1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff` |
| C0 code.words | `acf044e3c649ac01bfaa793881152860506bb21120d4b22b51f1b358da991378` |
| C0 program.exe | `96784fd9eeb4c65a23473a120452d33bafab7f699f71ac85bc5c48019133b641` |

Arrays are independently selected checked goal arrays; roots are their
replayed statements, not distinct behaviors or complete source functions.
Constructor reuse does not merge their problem bindings or open gates.

| Independent obligations / interface | Untrusted constructor | Checked arrays | Replayed roots |
|---|---|---:|---:|
| [Selector refinement](selector_refinement/README.md) | [selector_candidate](selector_candidate/README.md) | 36 | 616 |
| [Transfers](transfer_obligations/README.md) | [transfer_candidate](transfer_candidate/README.md) | 52 | 10,238 |
| [CALL/RETURN](call_obligations/README.md) | [call_candidate](call_candidate/README.md) | 359 | 5,739 |
| [Scalar steps](scalar_step_obligations/INTERFACE.md) | [scalar_step_candidate](scalar_step_candidate/README.md) | 127 | 2,028 |
| [Selector traces](selector_trace_obligations/README.md) | [selector_trace_candidate](selector_trace_candidate/README.md) | 36 | 72 |
| [Native SELECT](native_select_obligations/README.md) | [native_select_candidate](native_select_candidate/README.md) | 1 | 7 |
| [Native fuel](native_fuel_obligations/README.md) | [native_fuel_candidate](native_fuel_candidate/README.md) | 1 | 6 |
| [Conversions](conversion_obligations/INTERFACE.md) | [scalar_step_candidate](scalar_step_candidate/README.md) | 2 | 32 |
| [Logical steps](logical_step_obligations/README.md) | [scalar_step_candidate](scalar_step_candidate/README.md) | 1 | 11 |
| [Shift steps](shift_step_obligations/INTERFACE.md) | [scalar_step_candidate](scalar_step_candidate/README.md) | 7 | 102 |
| [Division steps](division_step_obligations/INTERFACE.md) | [scalar_step_candidate](scalar_step_candidate/README.md) | 2 | 24 |
| [Memory steps](memory_step_obligations/INTERFACE.md) | [memory_step_candidate](memory_step_candidate/README.md) | 49 | 49 |
| [Pointer steps](pointer_step_obligations/INTERFACE.md) | [pointer_step_candidate](pointer_step_candidate/README.md) | 2 | 28 |
| [Scalar traces](scalar_trace_obligations/README.md) | [selector_trace_candidate](selector_trace_candidate/README.md) | 35 | 70 |
| [CALL pointers](call_pointer_obligations/README.md) | [call_candidate](call_candidate/README.md) | 324 | 5,172 |
| [Edge pointers](edge_pointer_obligations/README.md) | [transfer_candidate](transfer_candidate/README.md) | 2 | 17 |
| [Compact simulation](simulation_obligations/INTERFACE.md) | [simulation_candidate](simulation_candidate/README.md) | 1 | 2 |
| [Native equality](native_equality_obligations/README.md) | [native_equality_candidate](native_equality_candidate/README.md) | 1 | 19 |
| [Native branches](native_branch_obligations/INTERFACE.md) | [native_branch_candidate](native_branch_candidate/README.md) | 1 | 7 |
| [Direct-CALL traces](scalar_call_trace_obligations/README.md) | [selector_trace_candidate](selector_trace_candidate/README.md) | 3 | 6 |

### Boundaries that counts do not close

* The 36 selector traces, 35 additional bounded pure scalar functions and
  three direct-CALL traces (`lex_delimiter`, `wp_review_opt`, `wm_type`)
  establish **model traces only**. The direct calls do not assume callee
  results; that does not make them concrete native execution histories.
* P59 closes only the two compact simulation roots. Both expanded history
  goal/problem pairs (`history-step` and `history-instantiation`) remain
  open. Actual history instantiation, family composition and aggregate
  simulation are not supplied by the compact lemmas.
* Pointer identity/offset transport and conditional joins do not establish
  unconditional pointer-frame joins, allocation validity, liveness,
  ownership, initialized memory or the required permissions.
* Native inventories include 4,738 IF sites / 9,476 arms, 4,454 EQ sites and
  1,735 SELECT sites. **Full native Bool-slot canonicality remains open**;
  checking only a low byte is insufficient. These are boundary inventories,
  not complete runtime-path or instruction-correctness coverage.
* P56 inventories 7,309 pointer-bearing arms among 10,761 GO/IF arms;
  its local roots do not close whole-program pointer state or memory safety.
* Mask/split/radix arithmetic, helper effects/frames, division witnesses and
  named premise links still need their actual source-operation, operand,
  callee, state and machine bridges. Checked conditional hypotheses must be
  discharged, not inserted as safety guards or treated as established facts.

## Reproduction and controls

Use the paired guides for exact program names, shard/array selection,
CLI arguments, bounds and controls. Component manifests belong only in
isolated fresh build mirrors as `bootstrap/host/tools.trc`; never overwrite
the repository manifest. Start with externally bound startup provenance
and independently selected source/product identities.

Common build/check forms, from the selected build mirror, are:

```text
START build PROGRAM NEW_EXECUTABLE PROGRAM_INPUT_PIN
START check PROGRAM NEW_EXECUTABLE PROGRAM_INPUT_PIN
START pack LIBRARY_PROGRAM NEW_PACKET LIBRARY_INPUT_PIN
```

Each executable, including a separate controls/tests program, needs its
**own program/profile-specific input-packet pin** at build/check. Command,
verifier and entry-free library profiles are 0, 1 and 2 respectively; a
profile is not authority. Use the guide's `controls` subcommand or separately
built controls executable. Pack profile-2 libraries where specified; do not
invent entries. Program input pins are not executable digests, startup pins
or another program's pin. Join/admit products before running them.

From the original frozen source root, follow the extractor's documented
emit/generate and check/regeneration commands against the independently
selected original inputs and C0 where required. Preserve the complete site
inventory, exclusions and open records. Freeze exact problem and goal bytes
before candidate construction: a candidate does not select its own claims.
For the externally selected C0, the existing independent interface is:

```text
recovery-verify check-bound SOURCES LENGTHS ORIGINAL_INPUT PRODUCT
```

Run the candidate with the guide's exact selected problem/goals, without
normalization, rebinding, omitted roots or weakened hypotheses. Replay each
final array/shard using the separately selected read-only checker:

```text
recovery-verify derivation PROBLEM GOALS DERIVATION
```

Require exit 0 and exactly
`!1 (format trame.derivation-result/1 released ~ status checked)`.
Retain input/tool pins, settings, start/end, exits, diagnostics and exact
final bytes. Reuse integrated controls/results only for unchanged exact
inputs/tools; otherwise rerun affected checks and dependents. Include the
paired guides' binding, lifecycle and kernel-rejection controls. Candidate
controls are not inference checking, and not every documented host
fault-injection control is implied by these replay totals. Author-local
"not tested" statements do not negate later owner-integrated replay, nor
do later replay counts authorize a new tool, source revision or release.

## Source inventory and remaining gates

The [source-path inventory](source_paths/INTERFACE.md) retains **219 sites
and 75 edges, all open**, in its two-module `encoder-scan/1` scope. The full
`compiler.trc` census is **250 modules, 1,990 functions, 9,697 blocks and
41,906 sites including terminators**. Neither census, exact byte matching,
structural typing nor the root totals prove source gates:

* **contract:** bind/prove actual function and callee semantics; equal names
  do not bind semantic artifacts.
* **definedness/effects:** dynamic safety, eager operands and faults,
  valid memory, grants and permitted state changes.
* **transition/observation:** actual ordered argument/return transport,
  successor states and observable results, including errors.
* **coverage/termination:** all required paths/arms and well-founded
  progress, with no cold-code or assumed-unreachable exemption.

Preserve `OPEN.proof`, `OPEN.unprovable`, `OPEN.unsupported` and
`OPEN.noncovered` as the component-defined inventory classifications, not
program-completion verdicts. Arithmetic nonvacuity witnesses do not create
a complete live/granted state; `full-nonvacuity` and source denotation
bridges remain separate obligations.

Complete independently generated compiler obligations, actual caller/loop
invariants, source-to-term and target refinement, concrete history joins,
end-to-end bytes/first-error behavior, objective alignment and protected
release authority remain open. Startup/compiler, shared host adapters,
checker implementation and OS remain explicit trust premises. No local
replay or matching generation removes those premises or proves the whole
compiler. The reserved complete 32-bit instruction-packing lemma is not
implemented in this library.
