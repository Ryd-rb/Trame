# Incremental compiler-proof components

This is a **partial mathematical proof library**, not proved functions, a
proved compiler, source equivalence or a release certificate. The existing
Trame `trame.derivation/1` kernel checks the exact compact goal/problem/
derivation artifacts. These packages do not modify compiler or checker
executable sources. Root counts are local mathematical statements, not
coverage counts.

**Integrated checkpoint through `4ff344645a777eba039b65dfc7b97a54dcc16841`:**
**26,285 kernel-replayed registered local statements** (1,303 prior/local + 24,982
C0-bound). Registration is per role, not a count of distinct formulas,
unique theorems, executable functions, a percentage or whole-program site
coverage. Aggregate assembly, concrete history joins and source/machine
gates remain open. No runtime
qualification, universal correctness, certification or release claim follows.
The bootstrap chain below establishes development reproducibility only.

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
add 280 to reach 744. P79 adds 384 roots in 16 arrays and P85 adds 175
in 64 arrays, giving **1,303 prior/local mathematical statements**. These
projection additions are **not C0-bound**. Named premise links do not close
aggregate assembly or source bridges.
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
| [P79 point projections](point_projection_obligations/README.md) | [point_projection_candidate](point_projection_candidate/README.md) | 384 |
| [P85 projection chains](projection_chain_obligations/README.md) | [projection_chain_candidate](projection_chain_candidate/README.md) | 175 |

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

The cumulative **24,982 registered local mathematical statements** here are bound to
a separately selected development C0. Its external `check-bound` observation is
`check-bound-original-inputs`, **development-pass only**. The source base
remains `6080ea2d874b780df47a1633ca994de011b37029`.

| Selected artifact | SHA-256 |
|---|---|
| compiler.trc | `1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff` |
| C0 code.words | `acf044e3c649ac01bfaa793881152860506bb21120d4b22b51f1b358da991378` |
| C0 program.exe | `96784fd9eeb4c65a23473a120452d33bafab7f699f71ac85bc5c48019133b641` |

On the same `6080ea2` source base, **C1, C2 and C3 were each generated by
an admitted predecessor**. For each, the independent stream reader compared
all **12,776,779,773 steps**. C2's compiled `check` accepted C3 under the
expected identity; C3's own compiled `replay` of C3 rebuilt `confirmed`.
**C0, C1, C2, C3 and confirmed have identical 11 exact product files**.
Independent `check-bound` against original inputs passed per product, and
`generations` / `generations-bound` passed for all five. Compiled `check`
rejected a deliberately wrong expected identity with exit 4.
These are **development reproducibility results**, not universal compiler
correctness, execution coverage, certification, release or automatic
rebinding of C0-specific mathematical statements to later generations.

The first table retains the earlier 24,245 C0-bound statements; the next
adds 411, and the latest increment adds 326, reaching 24,982. Duplicate
aggregate replay or replay under another original binding earns no extra
credit; the exact history-dispatch overlap is identified below.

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

### Earlier C0-bound additions (+411)

Partial singleton rows state **checked / attempted**, not arrays / roots.
Keep their omitted exact judgments and original aggregate records open;
never replace them with a smaller purportedly complete family.

| Independent component / interface | Constructor or trace route | Exact integrated replay |
|---|---|---|
| [P68 byte_at trace](byte_at_trace_obligations/INTERFACE.md) | [byte_at_trace_candidate](byte_at_trace_candidate/README.md) | 8 / 14 singletons checked; 6 Word gates OPEN |
| [P73 native move](native_move_obligations/INTERFACE.md) | [native_move_candidate](native_move_candidate/README.md) | 1 array, 8 statements |
| [P75 history](history_obligations/INTERFACE.md) | [history_candidate](history_candidate/README.md) | 6 singletons, including both expanded originals; counted once |
| [P84 total traces](total_trace_obligations/README.md) | [trace candidate](selector_trace_candidate/README.md) | 5 arrays, 10 statements |
| [P81 native Bool](native_bool_obligations/README.md) | [native_bool_candidate](native_bool_candidate/README.md) | 1 array, 31 statements |
| [P93 guarded traces](guarded_trace_obligations/README.md) | [trace candidate](selector_trace_candidate/README.md) | 5 arrays, 10 statements; no checked arithmetic inside selected functions |
| [P72 stack](stack_step_obligations/INTERFACE.md) | [stack_step_candidate](stack_step_candidate/README.md) | 8 / 10 exact singletons checked; shards 6 and 9 OPEN |
| [P91 grants](grant_obligations/INTERFACE.md) | [grant_candidate](grant_candidate/README.md) | 16 / 19 singletons checked; 3 exact Int equality gaps and aggregate OPEN |
| [P87 byte intervals](byte_interval_obligations/INTERFACE.md) | [byte_interval_candidate](byte_interval_candidate/README.md) | 23 / 25 exact singletons checked; 2 Int key equality gaps OPEN |
| [P89 native stack](native_stack_obligations/INTERFACE.md) | [native_stack_candidate](native_stack_candidate/README.md) | 9 individual statements and the same aggregate; 9 counted once |
| [P96 result banks](result_bank_obligations/README.md) | [result_bank_candidate](result_bank_candidate/README.md) | 58 arrays, 231 statements; aggregate data and conditional callee |
| [P94 history coverage](history_cover_obligations/INTERFACE.md) | [history_cover_candidate](history_cover_candidate/README.md) | 2 arrays, 32 statements |
| [P101 history flags](history_flag_obligations/INTERFACE.md) | [history_flag_candidate](history_flag_candidate/README.md) | 7 singletons, 7 statements |
| [P103 scalar events](scalar_event_obligations/INTERFACE.md) | [scalar_event_candidate](scalar_event_candidate/README.md) | 1 array, 12 statements |

P103's profile has 11,658 applicable, 60 excluded and 30,188 outside-profile
sites. It is **not all 15,745 Case0 sites**, nor evidence that applicable
sites actually execute safely. P84/P93 total/guarded model traces do not
establish checked-arithmetic execution or whole-program traces.

### Latest registered C0-bound statements (+326)

These exact component releases were independently rebuilt and replayed in
the integrated tree under their final input/tool pins. Counts below retain
partial families and residuals; they do not declare a smaller complete
specification or authorize a proof-size, bound or semantics workaround.
Each linked guide provides the exact CLI headers, usage names and controls.

| Independent component / public interface | Untrusted constructor | Exact checked scope / new registered credit |
|---|---|---|
| [Native CALL abort prefixes](native_abort_obligations/INTERFACE.md) | [native_abort_candidate](native_abort_candidate/README.md) | 7 |
| [Successful GO/IF event cut](control_event_obligations/INTERFACE.md) | [control_event_candidate](control_event_candidate/README.md) | 6 |
| [Seeded native Bool carriers](native_carrier_obligations/INTERFACE.md) | [native_carrier_candidate](native_carrier_candidate/README.md) | 12 |
| [Conversion residual events](residual_event_obligations/INTERFACE.md) | [residual_event_candidate](residual_event_candidate/README.md) | 64, covering 32 conversion classes; duplicate aggregate excluded |
| [Local first-fault cuts](first_fault_obligations/README.md) | [first_fault_candidate](first_fault_candidate/README.md) | 4 / 9: s0, s1, s5, s7 |
| [Guarded memory events](memory_event_obligations/INTERFACE.md) | [memory_event_candidate](memory_event_candidate/README.md) | 116 / 120, including u8 and cuts; 4 independent-done residuals OPEN |
| [Native lex_scalar](native_lex_obligations/INTERFACE.md) | [native_lex_candidate](native_lex_candidate/README.md) | 10 / 13 |
| [Scalar caller cuts](scalar_caller_obligations/INTERFACE.md) | [scalar_caller_candidate](scalar_caller_candidate/README.md) | 26 / 29; 3 symbolic Word32 wrap gaps OPEN |
| [Chronological decimal reach](decimal_reach_obligations/INTERFACE.md) | [decimal_reach_candidate](decimal_reach_candidate/README.md) | 19 / 27; s2, s3, s4, s17, s18, s19, s20, s24 OPEN |
| [Invocation event/clock/stack cuts](invocation_event_obligations/INTERFACE.md) | [invocation_event_candidate](invocation_event_candidate/README.md) | 56 / 74; 18 over-output-cap judgments OPEN; exact candidate and peer rechecks |
| [Active finite history dispatch](history_dispatch_obligations/INTERFACE.md) | [history_dispatch_candidate](history_dispatch_candidate/README.md) | s0, s1, s2 checked (3 / 5); s2 exactly overlaps earlier history flags, so only +2 |
| [PC/continuation alignment](history_pc_obligations/INTERFACE.md) | [history_pc_candidate](history_pc_candidate/README.md) | s0 through s3 checked (4 / 6); s4 and s5 OPEN |

Unlisted judgments in partial rows remain OPEN. Memory-event independent-done
claims are stronger residuals, not supplied by the revised local cuts.
The dispatch and PC components account for the **entire 41,906-row
inventories**; that is not proven operational behavior over all sites.
Their conditional local results do not discharge actual invariant/PC state,
chronology, coverage, concrete history or whole-program composition gates.
Neither native lex_scalar nor the caller/decimal cuts establish full
function correctness. Capacity refusals and symbolic wrap gaps remain
unresolved, not impossible, excused or silently weakened.

### Data-only joins: zero proof credit

[P71 local coverage](coverage_join/INTERFACE.md),
[P98 GO/IF coverage](control_coverage_join/INTERFACE.md) and
[P99 CALL/RETURN coverage](call_coverage_join/README.md) are data joins,
not extra mathematical roots or execution coverage. P98 accounts for
6,023 GO/IF sites and 10,761 arms. P99 accounts for 16,369 CALL sites,
3,674 RET sites and 50 exact adapters; retain its P27/P57 recheck process
chain, exact source/CODE bindings and open provenance/composition fields.

### Boundaries that counts do not close

* The 36 selector traces, 35 additional bounded pure scalar functions and
  three direct-CALL traces (`lex_delimiter`, `wp_review_opt`, `wm_type`)
  establish **model traces only**. The direct calls do not assume callee
  results; that does not make them concrete native execution histories.
* P59's two compact roots remain in the earlier count. P75 now also checks
  both expanded original `history-step` and `history-instantiation` claims,
  including replay under **P59's original problem/goal bindings**. They are
  counted once within P75's six, not extra credit for repeated replay.
  These are **conditional mathematical judgments**, not established actual
  state histories. Concrete instantiation, semantic premises, chronology,
  global family composition and simulation still need their own evidence.
* Pointer identity/offset transport and conditional joins do not establish
  unconditional pointer-frame joins, allocation validity, liveness,
  ownership, initialized memory or the required permissions.
* Native inventories include 4,738 IF sites / 9,476 arms, 4,454 EQ sites and
  1,735 SELECT sites. P81 adds conditional whole-slot representation roots,
  not global runtime Bool canonicality; checking only a low byte remains
  insufficient. Actual carrier-state invariants remain open. These are not
  complete runtime-path or instruction-correctness coverage inventories.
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
For externally selected products, the existing independent interfaces are:

```text
recovery-verify check-bound SOURCES LENGTHS ORIGINAL_INPUT PRODUCT
recovery-verify generations compiler.trc C0 C1 C2 C3 confirmed
recovery-verify generations-bound SOURCES LENGTHS ORIGINAL_INPUT C0 C1 C2 C3 confirmed
```

For data-only P99, follow its linked guide's **four separate invocations of
one pinned executable**: `recheck-call`, `recheck-pointer`, `selected`, then
`check_selected`, with unchanged original inputs and peer packages throughout.
The first two independently recheck the complete P27/P57 packages and exit;
the latter two do not substitute for those rechecks. Preserve each process
exit and complete diagnostics, and repeat the entire chain after any mutation.
This preserves the existing bounded process/heap separation, not a new
certificate or a proof supplied by a count. P98 likewise requires its exact
`generate`/`compare` cycle, retained original bundles and dependencies.

For the recorded compiled check/replay route, the existing usage forms are
`COMPILER check PRODUCT --expect EXPECTED_MANIFEST_PIN` and
`COMPILER replay PRODUCT --out NEW_PRODUCT --expect EXPECTED_MANIFEST_PIN`.
Select and pin the predecessor, expected product identity and original
inputs independently; a successful replay is not a universal proof.

The invocation-event interface requires the same separate-process discipline
as the CALL/RETURN join: its own `recheck-call`, `recheck-pointer`, `selected`
and `check_selected` invocations, with the original complete P27/P57 peer
packages and unchanged full selected CODE. Run its separately pinned cases
program as documented. Candidate replay alone cannot replace peer rechecks,
exact regeneration or successful completion of each process. For dispatch
and PC interfaces, use their documented `dependencies`, `generate` and
`compare` commands from the original frozen root, plus their own cases
programs. Preserve all exact mandatory singleton/aggregate and open records.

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
invariants, source-to-term and target refinement, concrete execution-history
instantiation of conditional history claims, end-to-end bytes/first-error
behavior, objective alignment and protected release authority remain open.
Startup/compiler, shared host adapters,
checker implementation and OS remain explicit trust premises. No local
replay or matching generation removes those premises or proves the whole
compiler. The reserved complete 32-bit instruction-packing lemma is not
implemented in this library.
