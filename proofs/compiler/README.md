# Incremental compiler-proof components

> **Pinned replay only.** Every “current”, “repository root” and “current binding”
> here and in component guides means this clean proof checkout, NEVER later main.
> History containing this Git object is required. From the original repository,
> use the NEW unused path below, or substitute a fresh absent path if already used:

```powershell
if (Test-Path -LiteralPath 'private/proof-replay-f3fafd02c') { throw 'Choose a fresh absent path' }
git worktree add --detach private/proof-replay-f3fafd02c f3fafd02c539656bf7415080b6f4018b1a410428
if ($LASTEXITCODE -ne 0) { throw 'Worktree creation failed' }
Set-Location -LiteralPath 'private/proof-replay-f3fafd02c' -ErrorAction Stop
if ((git rev-parse HEAD) -cne 'f3fafd02c539656bf7415080b6f4018b1a410428' -or $LASTEXITCODE -ne 0) { throw 'Wrong proof commit' }
if ((git rev-parse 'HEAD^{tree}') -cne 'ed434306e94f61dc6376b2abba9d2e4c9acd91a9' -or $LASTEXITCODE -ne 0) { throw 'Wrong proof tree' }
$State = @(git status --porcelain=v1 --untracked-files=all)
if ($LASTEXITCODE -ne 0 -or $State.Count -ne 0) { throw 'Tracked/untracked drift' }
Get-FileHash -Algorithm SHA256 -LiteralPath compiler.trc,bootstrap/host/tools.trc -ErrorAction Stop
```

Compare BOTH SHA-256s with the binding table below; stop on any mismatch/drift.
All builds, generation, replay, independent pin/admission and controls are for
this checkout: never silently swap compiler inputs or transfer proof credit to
changed sources. Local proof components do NOT certify correctness of main HEAD.

This is a **partial mathematical proof library**, not proved functions, a
proved compiler, source equivalence or a release certificate. The existing
Trame `trame.derivation/1` kernel checks the exact compact goal/problem/
derivation artifacts. These packages do not modify compiler or checker
executable sources. Root counts are static statements, not coverage counts.

## Current integration bindings

These 48 static problem/derivation pairs are metadata-refreshed for integration
base `f4f25c8e44304ed4521fa5394ca0b7bdedd0f7c0`. The earlier refreshes for
`c3779dfdde8bac38ef7cd89cde3a167e1ae00200` and
`1c4aebb29ced3bb00a447dc2ee8ceb2a85031873`, and reseal for base
`0508d56fd09ea6967264a962400439b776f1d810` with selected first-slice merge
`fd157706c8066fa67481db6b161ee1f0fc7bae74` remain historical.
This is NOT a fresh execution, checker replay or release outcome. Original
`6080ea2` provenance, all 119 statements, goals, IDs, node bodies and role order
are preserved. Historical source pins and checked-result descriptions below
refer to the original authoring/checks; they do not authenticate the current
input containers or transfer acceptance.

Current exact disk identities (SHA-256):

| Role/path | Bytes | SHA-256 |
|---|---:|---|
| `checker-manifest`: `bootstrap/host/tools.trc` | 42843 | `24fd070b11b88f2f684dc3b603ef2aaf987f5b94867d47b8ff17945f86c57f42` |
| `compiler-sources`: `compiler.trc` | 33242 | `d2ee4b6c172ed333afaa41e7fc5d9e0fd550749c73cbf964fdca4fcc646ce487` |
| `encoder`: `progress/provisional/self-host/encoder-01/work/encoder.trame` | 11334 | `138b3c33953a5248f78f72c7f522c4f274e76cae563cb94bf9fe79a10f5eeb25` |
| `scanner`: `stdlib/bytes/scan.trame` | 3850 | `025f6d092519a449b96f4b6b85c26ca58e8158ce750827752f6f58b945423972` |

This refresh rebinds all 48 checker-manifest references and the 47 existing
compiler-sources references. The original encoder-only problem has no compiler-
sources role, and none was added; its checker-manifest binding DOES change.
All other non-transitive role bytes match their prior references; scanner and
encoder source bytes are unchanged. Each derivation changes ONLY its final
problem Artifact to the exact new problem byte count/hash. Original transport
and trailing-LF conventions remain in place.

Decimal-loop additionally binds the refreshed scanner preguard problem
(1679 bytes, `031231c83226710c809dc2c758635b49f54470a2f523aceb6d52311060301315`)
and derivation
(1558 bytes, `bd5e8dcb7cb290445712fa333c3d3fc3f8f560d21f24896ed29a537e89c82f6a`).
Its preguard goal bytes are unchanged. These references remain explicit linked
input identities, NOT a kernel import or a discharged decimal-loop hypothesis.

All 801 problem role records and all 48 final problem bindings were compared
with actual disk identities during this refresh; goals and derivation bytes
outside the final Artifact were preserved. This metadata audit is not kernel
validation or source-to-term verification. Fresh owner-run role audit, 119-root
replay, mutations, generator controls and actual checker/build admission remain
required. No build, test, generator or checker execution is claimed here.

All five delivered `reject-*.trc` controls (encoder: two; bytes: three) now bind
their exact refreshed problem bytes. ONLY their final problem Artifacts changed;
all historical negative mutation bodies, goals and provenance are preserved.
Run all five against their corresponding current problem/goals and require the
documented linear, enumeration, substitution or root-order refusal. A stale-
binding refusal must NOT count as the intended negative result. Additional
documented mutations use PRIVATE copies of the current positive attachment,
preserving its current problem binding. No new rejection outcome is claimed
by this metadata refresh.

## Historical authoring scope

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

## Historical verification outcomes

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

From the repository root, use an independently admitted current read-only
checker; its program-specific input pin must be obtained and checked separately.
The old executable/source-closure digests below are historical, not current pins.
A quick complete attachment replay in PowerShell is:

```powershell
$ErrorActionPreference = 'Stop'
$Checker = 'C:\trusted\recovery-verify.exe' # separately admit this exact tool
$slices = @(
    'encoder','scanner','bytes','steps','contracts','byte-access','line-ends',
    'horizontal','decimal-loop','token-keys','instruction-flow','argument-flow',
    'edge-scan','compile-loop','word-frame'
)
$problems = @($slices | ForEach-Object {
    Get-ChildItem -LiteralPath (Join-Path 'proofs/compiler' $_) -File -Filter '*problem.trc'
} | Sort-Object FullName)
if ($problems.Count -ne 48) { throw "Expected 48 attachments; found $($problems.Count)" }
$expected = '!1 (format trame.derivation-result/1 released ~ status checked)'
$completed = 0
foreach ($problem in $problems) {
    $stem = $problem.FullName.Substring(0, $problem.FullName.Length - 'problem.trc'.Length)
    $reply = @(& $Checker derivation $problem.FullName ($stem + 'goals.trc') ($stem + 'derivation.trc'))
    $code = $LASTEXITCODE
    $reply # retain actual stdout; stderr remains visible
    if ($code -ne 0 -or $reply.Count -ne 1 -or $reply[0] -cne $expected) {
        throw "Replay failed or result differed: $($problem.FullName)"
    }
    $completed++
}
if ($completed -ne 48) { throw "Incomplete replay: $completed of 48" }
```

This selects all 48 current pairs only from the 15 listed top-level slice folders,
including decimal-loop's scanner preguard; it does not recurse into future
generated goal trees. It refuses missing/extra attachments and any result other
than the exact checked record with exit 0.
Require the exact checked/released result for EACH invocation as well as exit 0;
retain stdout/stderr and the actual tool/input identities. Resolve and hash all
mapped roles independently before application: the replay command does not by
itself authenticate the source files named by those role IDs.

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

## Source-linked proofs

These components generate new obligations separately from the 119 historical
first-slice roots above; no additional checked-root count is claimed here.

| Component | Purpose |
|---|---|
| [Opcode obligations](obligations/README.md), [contract](obligations/CONTRACT.md) | 36 source-bound opcode statements, including double-negated refinement, known/unknown cases, coverage and witnesses. |
| [Opcode candidate](opcode_candidate/README.md) | Untrusted derivation constructor consuming the exact independent problem/goals. |
| [Classifier obligations](classifier_obligations/README.md) | 12 selected scanner widening, ASCII/EOF and capacity-gate statements with source linkage. |
| [Classifier candidate](classifier_candidate/README.md) | Untrusted constructor for those 12 statements, not an obligation selector or checker. |
| [Source-path inventory](source_paths/INTERFACE.md) | Encoder/scanner inventory with `status open`; not a certificate or discharged coverage. |

The guides' `6080ea2` references identify the unchanged scanner/encoder authoring
snapshot, not the whole input closure at the owner-selected integration base
`a615d29`. Recompute actual input identities; apply metadata reseals only where
the respective owner's guide documents them. This index asserts no new reseal,
execution or validation result. A local kernel proof is not source equivalence,
whole-compiler correctness or release authority; the opcode refinement is
explicitly double-negated and the fixed classifier interpretation retains its
source/semantics and caller/loop/memory application obligations.

These tools are standalone, not installed in the protected host manifest. Follow
each linked guide: copy its EXACT manifest-selected relative source closure to a
fresh private build tree, and its local manifest only to that tree's
`bootstrap/host/tools.trc`. Never replace the original repository manifest.
Independently admit startup and checker; build/check each command and its controls
with its own independently bound, program-specific INPUT_PIN, not an executable
hash, Git HEAD or another program's pin. Stale pins require owner review, not
silent substitution.

Using separately admitted executable paths, run emitters against the ORIGINAL
source repository (not the substituted build mirror). Replace the labels below
with actual paths; outputs must be fresh as required by the component guide.
`recovery-verify` denotes the independently admitted installed read-only checker.

```text
obligations emit OPCODE_GOALS OPCODE_PROBLEM
obligations compare OPCODE_GOALS OPCODE_PROBLEM
opcode_candidate OPCODE_PROBLEM OPCODE_GOALS NEW_OPCODE_PROOF_DIR
recovery-verify derivation OPCODE_PROBLEM OPCODE_GOALS NEW_OPCODE_PROOF_DIR/derivation.trc

classifier_obligations emit ORIGINAL_REPO NEW_CLASSIFIER_INPUT_DIR
classifier_candidate NEW_CLASSIFIER_INPUT_DIR/problem.trc NEW_CLASSIFIER_INPUT_DIR/goals.trc NEW_CLASSIFIER_PROOF_DIR
recovery-verify derivation NEW_CLASSIFIER_INPUT_DIR/problem.trc NEW_CLASSIFIER_INPUT_DIR/goals.trc NEW_CLASSIFIER_PROOF_DIR/derivation.trc

source_paths ORIGINAL_REPO/compiler.trc
```

Require exit 0 and the complete documented receipt for every positive command,
exact source/problem/goals binding, and each linked negative/lifecycle control's
prescribed outcome. Candidate receipts are not acceptance. Kernel replay must return exit 0 AND the exact record
`!1 (format trame.derivation-result/1 released ~ status checked)` for the supplied
attachment; inventory output remains open regardless. These are replay
instructions, not claims that this integration's checks have run.

## Generated envelopes and helper proof layers

These independently generated obligation packages and untrusted constructors
remain separate from the historical checked counts above. No new checked total,
current compiler census or execution result is asserted here.

| Layer | Independent obligations | Candidate constructor | Exact boundary |
|---|---|---|---|
| Safe scalar envelopes | [Guide](scalar_obligations/README.md) | [Guide](scalar_candidate/README.md) | Cast/shift definedness over source-type envelopes; unsafe, unsupported and noncovered sites remain in the open inventory. |
| `xbytes` | [Guide](xbytes_obligations/README.md) | [Guide](xbytes_candidate/README.md) | Conditional control, bounds and functional memory facts; not a byte-content or full-function certificate. |
| Memory helpers | [Guide](memory_obligations/README.md) | [Guide](memory_candidate/README.md) | Conditional `slot`, `byte_ptr`, `get_word` and `set_word` arithmetic, intervals, rights and byte/init frames. |
| Mask decomposition | [Guide](mask_obligations/README.md) | [Guide](mask_candidate/README.md) | Word8-coded lane bounds, weighted-sum ranges and nonvacuity; not decomposition of the actual source operand. |

The guides distinguish their historical `6080ea2` authoring scope from their
current input-binding policies and documented metadata integration changes.
Regenerate against the intended current source root and audit every retained
reference, source/site mapping and open/scope record. Old pins, filenames,
counts and verdicts do not transfer. Each pair keeps its own assumptions:
`xbytes` still needs eager `pos+n` definedness and its mask/cast/content bridge,
without an `n<=16` shortcut. Memory facts do not construct a caller's live
allocation, conserved ledger, Word64 codec or actual execution. Every mask-
matched source site remains open until full-operand bit existence/uniqueness,
typed-AND/value correspondence, signed interpretation and earlier eager work
are established. A mask range theorem alone does not close another package's
cast or payload gate. No source-equivalence or whole-compiler claim follows.

Follow each guide's exact local `tools.trc` or `manifest.trc`: copy only its
selected relative source closure into its own fresh private build tree, with
the local manifest at scratch `bootstrap/host/tools.trc` only. Do not install
these tools into the protected manifest. Independently admit startup and the
CURRENT read-only verifier, outside the producer closure. Build/check every
command and control with its own independently bound, program-specific INPUT_PIN;
keep entry-free library/profile pins distinct, and do not substitute a compiler-
manifest hash, executable hash or historical pin. Run obligation emitters/checks
against the original source root, not the substituted build mirror.

After independent package generation/checking, retain all inventory/open/scope
files and pass the exact selected problem/goals to the matching constructor.
The labels below denote actual fresh paths and separately admitted executables;
`SCALAR` means its proof-pending shard, not a filtered substitute for the census.

```text
scalar_candidate SCALAR/problem.trc SCALAR/goals.trc NEW_SCALAR_PROOF
xbytes_candidate XBYTES/problem.trc XBYTES/goals.trc NEW_XBYTES_PROOF
memory_candidate generate MEMORY/problem.trc MEMORY/goals.trc NEW_MEMORY_PROOF
mask_candidate MASK/problem.trc MASK/goals.trc NEW_MASK_PROOF

recovery-verify derivation NEW_PROOF/problem.trc NEW_PROOF/goals.trc NEW_PROOF/derivation.trc
```

Run that last command separately for each exact candidate directory with the
current admitted verifier. Require exit 0 AND
`!1 (format trame.derivation-result/1 released ~ status checked)`; construction
receipts are not acceptance. Run all guides' negative, binding and lifecycle
controls with their prescribed outcomes. Successful local replay leaves every
listed source, caller and semantic bridge open. These instructions claim no
unrun build, control or replay outcome.

## Division, guard, arithmetic and radix-split layers

These are separate generated mathematical obligations and untrusted proof
constructors, not new accepted totals or a whole-compiler certificate.

| Layer | Obligation guide | Constructor guide | Scope |
|---|---|---|---|
| Division | [Guide](division_obligations/README.md) | [Guide](division_candidate/README.md) | Nat quotient/remainder existence, uniqueness and fit for positive unsigned literal divisors; signed, dynamic and zero-divisor cases remain open. |
| Guard entailment | [Guide](guard_obligations/README.md) | [Guide](guard_candidate/README.md) | One-hop ingress guards, parameter transport and per-case feasibility for scalar definedness; not multi-hop invariants or earlier eager safety. |
| Checked arithmetic | [Guide](arithmetic_obligations/README.md) | [Guide](arithmetic_candidate/README.md) | Conditional add/sub/mul range obligations; supported interval/alias proofs do not establish successful prefixes or full-H nonvacuity. |
| Radix splitting | [Guide](bit_split_obligations/README.md) | [Guide](bit_split_candidate/README.md) | Bounded Nat split existence, uniqueness, joining and final bit leaf; not source Word/bitwise/shift semantics. |

Use the guides' current binding requirements, not historical `6080ea2` pins or
old inventories/results. Build each command and its controls from its exact
local manifest-selected closure in a separate private scratch tree; copy that
manifest only to scratch `bootstrap/host/tools.trc`, never the protected original.
Independently admit startup, each program/profile-specific INPUT_PIN and the
CURRENT read-only verifier. A manifest hash, executable hash or another command's
pin is not an input pin; entry-free libraries retain their separate pack profile.
Run obligation generation/checks against the intended original source root.
No binding refresh or validation outcome is asserted by this index.

Preserve each selected goal stream's order. Division keeps its existence/uniqueness
pairs and supplied fit roots. Bit splitting keeps increasing-width
existence/uniqueness/join triplets and the final bit leaf. Shared helper code or
another package's checked receipt is NOT a named theorem import: every required
helper derivation must be present in the submitted DAG under its exact context.
For guards, use `generate/check` for the global package or `site/check-site` for
an ordinal derived from the actual inventory, never a hardcoded favorite site.
A site shard retains the join and EVERY incoming case's feasibility goal,
including complementary, cold and same-destination alternatives.

All four candidate CLIs take a fresh **directory**, not an output-file argument.
After independently generating/checking the corresponding source package:

```text
division_candidate DIV/problem.trc DIV/goals.trc NEW_DIV_PROOF
guard_candidate GUARD_SITE/problem.trc GUARD_SITE/goals.trc NEW_GUARD_PROOF
bit_split_candidate SPLIT/problem.trc SPLIT/goals.trc NEW_SPLIT_PROOF
recovery-verify derivation PROOF/problem.trc PROOF/goals.trc PROOF/derivation.trc
```

Run the verifier separately for each exact candidate directory. Arithmetic has
an additional shard workflow; use the SAME admitted obligation executable and
unchanged `FIRST COUNT` throughout. The interval is contiguous shape order, not
a site list or permission to omit an unsupported member:

```text
arithmetic_obligations generate compiler.trc NEW_ARITH_SHARD FIRST COUNT
arithmetic_obligations compare compiler.trc NEW_ARITH_SHARD FIRST COUNT
arithmetic_candidate NEW_ARITH_SHARD/problem.trc NEW_ARITH_SHARD/goals.trc NEW_ARITH_PROOF
```

First compare `NEW_ARITH_PROOF`'s problem/goals BYTE-FOR-BYTE with the shard's
originals. Only then copy its actual `derivation.trc` into the still-fresh shard
at the absent `NEW_ARITH_SHARD/derivation.trc`; do not copy/replace the problem,
goals or any other file. This single-file addition enables the obligation tool's
exact ten-file `check/controls` route, distinct from the constructor's new-dir
output. Retain all original inventory/catalog/selection records, then run:

```text
arithmetic_obligations check compiler.trc NEW_ARITH_SHARD FIRST COUNT
arithmetic_obligations controls compiler.trc NEW_ARITH_SHARD FIRST COUNT
recovery-verify derivation NEW_ARITH_SHARD/problem.trc NEW_ARITH_SHARD/goals.trc NEW_ARITH_SHARD/derivation.trc
```

Require exit 0 and the exact installed-checker result
`!1 (format trame.derivation-result/1 released ~ status checked)` for every replay,
plus all guides' binding, negative and lifecycle controls. `inspect` hints,
constructor receipts and one shard's success do not discharge other shapes/sites.
Unsupported or unproved selections stay unresolved, not filtered successes.
Word/Nat and signed interpretation, actual division/bitwise effects, recursive
whole-word assembly, source/edge instantiation, prefix/caller validity, memory,
faults and complete execution/refinement remain separate gates. Later guards
cannot protect earlier eager operations. No unperformed build, control or replay
is claimed here.

## Selector, transfer and CALL obligation/candidate pairings

Use each independent obligation package with its corresponding **untrusted**
candidate constructor; these interfaces are not interchangeable:

| Independent obligations | Candidate constructor | Complete input shard pair |
|---|---|---|
| [selector_refinement](selector_refinement/README.md) | [selector_candidate](selector_candidate/README.md) | `fN.problem.trc`, `fN.goals.trc` |
| [transfer_obligations](transfer_obligations/README.md) | [transfer_candidate](transfer_candidate/README.md) | `problem-N.trc`, `goal-shard-N.trc` |
| [call_obligations](call_obligations/README.md) | [call_candidate](call_candidate/README.md) | `problem-N.trc`, `goals-N.trc` |
| [selector_trace_obligations](selector_trace_obligations/README.md) | [selector_trace_candidate](selector_trace_candidate/README.md) | `fN.problem.trc`, `fN.goals.trc` |

Read the linked public guides for the CURRENT admitted closure and limits.
Historical revision pins, counts and outcomes there or above do not authenticate
this integration. A stale dependency binding must stop for owner review, not an
automatic refresh, relaxed check or reconstruction fallback.

### Isolated builds and distinct input pins

For EACH package, stage only its local manifest's exact selected relative source
closure into fresh private build scratch. Put that manifest at **scratch only**
`bootstrap/host/tools.trc`, preserving single-quoted host-manifest paths. Never
replace the original repository's or an installation's host manifest. From that
scratch root, use the separately admitted startup executable, not a shell alias:

```text
start.exe build PROGRAM NEW_EXE INPUT_PIN_PROGRAM
start.exe check PROGRAM NEW_EXE INPUT_PIN_PROGRAM
```

Substitute each table entry's program ID and build its controls separately.
Obligation control IDs are `selector_refinement_cases`, `transfer_cases`,
`call_obligations_cases`, and `selector_trace_cases`; these take no arguments.
Candidate control IDs are the corresponding candidate name plus `_controls`;
these take `PROBLEM GOALS`. Every executable/control program needs its OWN
independently reviewed, current, ordered input-packet SHA-256. `INPUT_PIN_PROGRAM`
is neither an executable digest, compiler/theorem-input pin nor transfer's
`DEPENDENCIES_PIN`. Library packets, if used, have their own profile-2 input pins;
`start check` checks executables, not packed library files. Check each exit and
retain exact tool/source/product identities and receipts; none is proof replay.

### Complete selected CODE versus reconstruction-only evidence

Run obligation commands from the ORIGINAL subject repository, not the scratch
mirror with its replacement manifest. The program IDs below stand for the
owner-built executable paths. Output directories must be new. `COMPLETE_CODE`
is a separately retained complete little-endian TCODE01 stream, not a fragment,
trace, PE image, proof directory or producer-supplied result equation:

```text
selector_refinement emit compiler.trc COMPLETE_CODE NEW_SELECTOR
selector_refinement check compiler.trc COMPLETE_CODE NEW_SELECTOR
transfer_obligations diagnose DEPENDENCIES_PIN selected-product COMPLETE_CODE
transfer_obligations emit DEPENDENCIES_PIN selected-product COMPLETE_CODE NEW_TRANSFER
transfer_obligations check DEPENDENCIES_PIN selected-product COMPLETE_CODE NEW_TRANSFER
call_obligations selected compiler.trc COMPLETE_CODE NEW_CALL
call_obligations check_selected compiler.trc COMPLETE_CODE NEW_CALL
selector_trace_obligations emit compiler.trc COMPLETE_CODE NEW_TRACE
selector_trace_obligations check compiler.trc COMPLETE_CODE NEW_TRACE
```

Each supplied stream must match independent whole-stream reconstruction exactly;
that match does NOT authenticate its external origin. Transfer additionally
requires the independently retained SHA-256 of its CURRENT `dependencies.trc`,
not a build pin. Its explicit `KIND` is mandatory: the commands above use
`selected-product`; use that label only for an externally selected actual product.
It remains caller-declared and origin-unverified.

Reconstruction-only routes retain the open producer-match gate:

```text
selector_refinement reconstruct compiler.trc NEW_SELECTOR_RECON
selector_refinement check-reconstruct compiler.trc NEW_SELECTOR_RECON
call_obligations reconstructed compiler.trc NEW_CALL_RECON
call_obligations check_reconstructed compiler.trc NEW_CALL_RECON
selector_trace_obligations reconstruct compiler.trc NEW_TRACE_RECON
selector_trace_obligations check-reconstruct compiler.trc NEW_TRACE_RECON
```

For transfer, replace `selected-product` with `reconstruction-only` in its three
commands above; a COMPLETE_CODE argument is STILL required and checked. There is
no implicit evidence kind or automatic fallback. Do not relabel reconstruction as
product evidence. Evidence-kind changes change bound problem identities.

### Exact pairing, construction and independent replay

Take N and the actual file pairs from each obligation package's own inventory:
selector/trace `inventory.trc`, transfer `inventory.trc` in recorded numeric order,
and CALL `shards.trc`. Preserve the entire open/eligible/cold-site inventory and
every listed shard/root in order; one successful shard is not coverage of siblings.
Do not choose favorite functions, prune unsupported roots or split an assigned
shard to fit a constructor's limits. Keep candidate outputs OUTSIDE the closed
obligation package, under a private stable parent with no concurrent writer.

For every complete assigned pair, run its candidate controls with the same first
two arguments, then construct a fresh candidate directory:

```text
selector_candidate_controls SELECTOR/fN.problem.trc SELECTOR/fN.goals.trc
selector_candidate SELECTOR/fN.problem.trc SELECTOR/fN.goals.trc NEW_SELECTOR_PROOF
transfer_candidate_controls TRANSFER/problem-N.trc TRANSFER/goal-shard-N.trc
transfer_candidate TRANSFER/problem-N.trc TRANSFER/goal-shard-N.trc NEW_TRANSFER_PROOF
call_candidate_controls CALL/problem-N.trc CALL/goals-N.trc
call_candidate CALL/problem-N.trc CALL/goals-N.trc NEW_CALL_PROOF
selector_trace_candidate_controls TRACE/fN.problem.trc TRACE/fN.goals.trc
selector_trace_candidate TRACE/fN.problem.trc TRACE/fN.goals.trc NEW_TRACE_PROOF
```

The calling convention is always `PROBLEM GOALS NEW_DIRECTORY`, not an output-file
argument. Constructors must preserve received problem/goals bytes and all IDs,
D/H/B and root order; their `derivation.trc` binds the complete received problem.
Independently compare both copied subject files with the originals. The final
problem member must bind the exact goals under role `goals`, not a physical path.
Candidate/control success is construction data, not a checker verdict.

Regenerate/check the original obligation package before and after replay. For
EACH candidate directory, use the separately admitted checker, not one obtained
from a candidate manifest:

```text
recovery-verify derivation PROOF/problem.trc PROOF/goals.trc PROOF/derivation.trc
```

Require exit 0 and the installed result `format trame.derivation-result/1`,
`status checked`, `released ~`, plus the linked guides' binding, negative and
lifecycle controls. Preserve original bytes, inventories, actual receipts and
failure diagnostics. Failed/partial writes or exhausted budgets are unresolved,
not accepted prefixes or permission to change goals. No build, control or replay
outcome is claimed by this guide.

These remain local conditional/expression results: selector refinement retains
its defining hypotheses; selector trace is pure extensional value/trace agreement,
not current-bank execution or operational events. Transfer still needs scalar/
Bool representation, pointer and reachability bridges. CALL's callee-contract
implication and machine-value/tuple-projection interpretation remain OPEN; Nat
pointer tokens are not addresses. Inventory completeness, actual source-to-term
and supplied-CODE correspondence, executable/bootstrap/checker admission, guards,
faults, memory/grants, time, termination, whole-function execution/whole-compiler refinement
and release remain separate obligations. No shared helper or checked receipt is
an imported theorem or evidence that these remaining gates are discharged.

## Native SELECT and scalar-family step pairings

These independently selected local obligations use two untrusted constructors;
no new accepted totals, whole-word execution or compiler-correctness result is
claimed. Historical `6080ea2` authoring scope is distinct from the current
compiler subject identified in the candidate guides.

| Layer | Independent obligation guide | Constructor guide |
|---|---|---|
| Native SELECT | [Usage](native_select_obligations/README.md), [contract](native_select_obligations/CONTRACT.md) | [native_select_candidate](native_select_candidate/README.md) |
| Scalar local steps | [Interface](scalar_step_obligations/INTERFACE.md) | [scalar_step_candidate](scalar_step_candidate/README.md) |
| Conversions | [Interface](conversion_obligations/INTERFACE.md) | [scalar_step_candidate](scalar_step_candidate/README.md) |
| Logical bit planes | [Guide](logical_step_obligations/README.md) | [scalar_step_candidate](scalar_step_candidate/README.md) |
| Single-bit shifts | [Interface](shift_step_obligations/INTERFACE.md) | [scalar_step_candidate](scalar_step_candidate/README.md) |
| Relational DIV/REM | [Interface](division_step_obligations/INTERFACE.md) | [scalar_step_candidate](scalar_step_candidate/README.md) |

Reuse [isolated builds and distinct input pins](#isolated-builds-and-distinct-input-pins)
and [exact pairing and replay](#exact-pairing-construction-and-independent-replay)
above. Freeze each local manifest's FULL quoted-path closure and independently
admit every command/cases/controls program with its own INPUT_PIN. Entry-free
libraries require their actually registered pack program and a separate library-
profile pin, not executable `check`; the logical guide specifies
`START pack logical_steps_library NEW_LIBRARY LIBRARY_INPUT_PIN`. These local
registrations do not install tools into the protected host manifest. A current
subject hash is not a program pin, and a binding refresh is not proof acceptance.

Run from the original SUBJECT root, not the build mirror. Closed registration
must retain every original part, dependency, role and captured tool byte stream;
recompute actual identities under the admitted current profile. Logical bundles
also retain their runtime bytes/partition. Do not repair supplied identities or
replace a subject to force admission. Require exact regeneration and closed
package membership: missing, renamed, altered or surplus files are failures.

Native SELECT requires the separately admitted complete product directory:

```text
native_select_obligations controls
native_select_obligations emit compiler.trc VERIFIED_PRODUCT_DIR NEW_SELECT
native_select_obligations check compiler.trc VERIFIED_PRODUCT_DIR NEW_SELECT
```

Its complete words/map/body comparison and all-use inventory do not authenticate
product provenance, ISA semantics or the full PE/loader. For the other families,
`CODE` is separately selected COMPLETE raw TCODE01, compared in full with source
reconstruction and separately decoded, including cold sites. Do not substitute
reconstructed words as selected-product evidence. Use each row's command names:

| PROGRAM | WRITE | RECHECK | Cases program |
|---|---|---|---|
| scalar_steps | generate | compare | scalar_steps_cases |
| conversion_obligations | emit | check | conversion_obligations_cases |
| logical_steps | generate | compare | logical_steps_cases |
| shift_step_obligations | emit | check | shift_step_obligations_cases |
| division_steps | generate | compare | division_steps_cases |

```text
PROGRAM dependencies NEW_DEPENDENCIES.trc
PROGRAM WRITE compiler.trc CODE NEW_DEPENDENCIES.trc NEW_PACKAGE
PROGRAM RECHECK compiler.trc CODE NEW_DEPENDENCIES.trc NEW_PACKAGE
```

Run the corresponding cases program and all guide-specific negative controls.
Each dependency descriptor belongs to that exact program/closure, not a sibling.
Logical `pilot-generate/pilot-compare` is explicitly reconstruction-only; its
producer-match gate remains OPEN. It is not a fallback for selected mode. The
other scalar-family routes above provide no reconstruction-only success mode.

Enumerate EVERY paired `problem-N.trc`/`goals-N.trc` from the generated bound
roles/manifest in numeric shard order, preserving class/root order and every
site/lane mapping. Compare against the complete regenerated enumeration, not a
wildcard sample or a guessed total. Keep all cold, unsupported, literal and alias
cases; no omitted shard, favorable lane, extra split or filtered root counts as
completion. Family-specific shard boundaries stay exact. Native SELECT keeps
its entire `problem.trc`/`goals.trc` and inventory, not one preferred arm/use.
Keep proof directories OUTSIDE the closed obligation package:

```text
native_select_candidate_controls SELECT/problem.trc SELECT/goals.trc
native_select_candidate SELECT/problem.trc SELECT/goals.trc NEW_SELECT_PROOF
scalar_step_candidate_controls PACKAGE/problem-N.trc PACKAGE/goals-N.trc
scalar_step_candidate PACKAGE/problem-N.trc PACKAGE/goals-N.trc NEW_STEP_PROOF
recovery-verify derivation PROOF/problem.trc PROOF/goals.trc PROOF/derivation.trc
```

Repeat the shared constructor/controls for every exact scalar-family shard and
independently compare copied problem/goals bytes. Require EACH installed-kernel
exit 0 and exact `!1 (format trame.derivation-result/1 released ~ status checked)`;
receipts, matching regeneration and shared helpers are not theorem imports or
proof verdicts. Recheck originals and run all binding, lifecycle, malformed and
adversarial controls with their prescribed outcomes. Interrupted, unsupported or
oversize construction stays unresolved; never weaken goals or bypass limits.

SELECT remains conditional on canonical input representation, eager definedness,
grants, guard/fuel, hook and ISA-to-model bridges. Scalar/conversion results are
local definedness/fault predicates and conditional typed-bank facts, not absence
of faults. Logical/shift planes need all-lane Word/state reassembly and semantic
application. DIV/REM equates specified relations for arbitrary q/r/result; it does
NOT prove quotient existence/uniqueness or compute a result. Actual state/operand
realization, provenance, execution, reachability, timing, complete functions,
compiler refinement and release remain OPEN. No new build, control or replay
outcome is claimed by this guide.

## M7: memory and pointer local steps

Pair [memory obligations](memory_step_obligations/INTERFACE.md) with the
[memory constructor](memory_step_candidate/README.md), and
[pointer obligations](pointer_step_obligations/INTERFACE.md) with the
[pointer constructor](pointer_step_candidate/README.md). These use the SAME
fixed stream-enabled compiler selection as the preceding section, manifest
SHA-256 `d2ee4b6c172ed333afaa41e7fc5d9e0fd550749c73cbf964fdca4fcc646ce487`;
this is a subject identity, not a program input pin or moving-HEAD proof credit.
Reuse the isolated build/admission and exact pairing/replay instructions above.
Independently build/check each local-manifest-selected command and controls/cases
with its own input pin; pointer's entry-free `pointer_steps_library` is packed
with its separate profile-2 pin, never checked as an executable. Do not install
these manifests into protected wiring or import a checker into a constructor.

From the ORIGINAL subject root, using separately admitted tools, new dependency
files and absent output directories:

```text
memory_steps dependencies MEMORY_DEPS.trc
memory_steps controls
memory_steps emit compiler.trc COMPLETE_C0_CODE MEMORY_DEPS.trc NEW_MEMORY
memory_steps check compiler.trc COMPLETE_C0_CODE MEMORY_DEPS.trc NEW_MEMORY
pointer_steps dependencies POINTER_DEPS.trc
pointer_steps generate compiler.trc COMPLETE_C0_CODE POINTER_DEPS.trc NEW_POINTER
pointer_steps compare compiler.trc COMPLETE_C0_CODE POINTER_DEPS.trc NEW_POINTER
pointer_steps_cases compiler.trc COMPLETE_C0_CODE POINTER_DEPS.trc
```

Keep the separately selected COMPLETE C0 raw TCODE01, not a fragment, native
image or substituted reconstruction. Full comparison to independently rebuilt
words and separate decoding precede selection, including cold instructions and
excluded-profile rows; neither authenticates C0 provenance. Memory's explicit
`emit-pilot/check-pilot` relaxes only its class floor, not CODE selection,
mandatory roots or semantic gates. Preserve actual originals/partitions, tool,
dependencies, sites/shapes, roles and manifest bytes. Recompute/check every role
and dependency from its actual bytes, retaining ordered aliases/literals and
excluded cases. Closed-directory checks must reject extra, missing, renamed or
changed files; matching regeneration is not independent proof acceptance.

Use the COMPLETE regenerated numeric shard enumeration, not a favorite site or
a guessed total. Memory keeps each one-root shard in class order: defined-fault,
effects/frame, every separately bound source then target byte readback for wide
classes, and the final offset-distinctness companion. Each extracted readback
retains full D/H and the original success guard; no payload, frame or byte may
be dropped. Pointer keeps every component and ordinary shard in order, including
both success/fault preservation arms per side. Retain all `join-problem-K.trc` /
`join-goals-K.trc` pairs as explicit OPEN unconditional-join obligations; branch
proofs do not discharge that join, and no arbitrary Boolean split is installed.

For EVERY ordinary paired shard, use its actual bound filenames, then place
proof output OUTSIDE the closed obligation directory:

```text
memory_step_candidate_controls MEMORY/problem-N.trc MEMORY/goals-N.trc
memory_step_candidate MEMORY/problem-N.trc MEMORY/goals-N.trc NEW_MEMORY_PROOF
pointer_step_candidate_controls POINTER/problem-K.trc POINTER/goals-K.trc
pointer_step_candidate POINTER/problem-K.trc POINTER/goals-K.trc NEW_POINTER_PROOF
recovery-verify derivation PROOF/problem.trc PROOF/goals.trc PROOF/derivation.trc
```

Compare copied problem/goals bytes exactly; require each independently admitted
kernel replay to exit 0 with exactly
`!1 (format trame.derivation-result/1 released ~ status checked)`. Run all guides'
malformed/stale/missing/unsupported, changed-context/key/guard, binding and kernel
mutation controls, plus repeatability, nonshared ownership, mutation/drop/reuse,
file/flush/close and resource-failure controls. Preserve required refusal kinds;
an unrelated failure is not a passing negative. Partial files and constructor
receipts are not acceptance. Unproved join pairs stay visible, never relabelled
as checked or silently excluded from scope.

Limits differ: obligation shapes/shards allow up to 16 MiB and individual
sequents up to 1 MiB, while both constructors cap each received/output record at
4 MiB, with distinct 32,768 proof/cache-node, 8,000,000 arena-node and work bounds.
Memory additionally retains its 256-artifact bundle cap and one-root segmentation;
pointer retains its 1..16-root shard boundaries and separate open-join family.
Do not aggregate, truncate, split again, widen caps or weaken premises to fit.
Discard a resource-failed process; bounded lifetime is not a proved recoverable-
allocation guarantee. A small input can still exceed construction or wire limits.

These are local conditional byte-map or pointer-component/ledger facts, not
physical LOAD/STORE/OFF execution or safety. Memory's ordered reasons are an
abstract profile, not proved runtime fault priority; byte/typed-value expansion,
representation, grants and volatile/device memory remain OPEN. Pointer identity
is not an address, one-past eligibility is not access permission, and allocation
validity, provenance, ledger invariants and the unconditional join remain OPEN.
Actual source/target state realization, eager evaluation, control/fault/hook and
ISA semantics, reachability, complete functions, compiler refinement and release
require separate application. No new result, coverage total, build, control or
replay outcome is claimed here.

## M8: native fuel boundaries and arithmetic

Pair the [native fuel obligations](native_fuel_obligations/README.md) with the
[untrusted constructor](native_fuel_candidate/README.md). Keep the same fixed
stream-enabled selected compiler as above, manifest SHA-256
`d2ee4b6c172ed333afaa41e7fc5d9e0fd550749c73cbf964fdca4fcc646ce487`.
This subject hash is not a program INPUT_PIN or moving-HEAD proof authority.
Reuse the isolated-build instructions: preserve each local manifest's complete
quoted-path closure only in scratch, separately build/check the obligation,
candidate and controls commands with their OWN independently admitted input
pins, and admit the read-only verifier separately. Never replace protected
wiring, import a checker into a producer or transfer another component's credit.

From the ORIGINAL subject root, use the complete, externally check-bound,
immutable selected C0 product, not reconstructed substitutes or receipt hints:

```text
native_fuel_obligations controls
native_fuel_obligations emit compiler.trc VERIFIED_PRODUCT_DIR NEW_FUEL
native_fuel_obligations check compiler.trc VERIFIED_PRODUCT_DIR NEW_FUEL
native_fuel_candidate_controls NEW_FUEL/problem.trc NEW_FUEL/goals.trc
native_fuel_candidate NEW_FUEL/problem.trc NEW_FUEL/goals.trc NEW_FUEL_PROOF
recovery-verify derivation NEW_FUEL_PROOF/problem.trc NEW_FUEL_PROOF/goals.trc NEW_FUEL_PROOF/derivation.trc
```

Both output directories must be absent; proof output stays outside the obligation
package. The expected obligation files are EXACTLY `goals.trc`, `mapping.trc`,
`lengths.bin`, `problem.trc` (problem written last). Independently enforce that
exact ordinary-file directory membership, rejecting surplus/missing/renamed
entries: obligation `check` regenerates and compares the REQUIRED byte streams;
do NOT treat it as an extra-file rejection check. Recheck originals and compare
the candidate's copied problem/goals bytes exactly; all supplied roots, D/H/B
and their order remain mandatory. A well-bound incomplete catalogue is not
made complete by the two-input constructor.

Preserve every original part/boundary, actual dependency and ordered role byte
identity, and all retained product members, including unauthenticated build
context. Full words/map/PE reconstruction comparison precedes boundary decoding;
retain all cold instructions, excluded operations and conditional-arm fields.
Admitted scalar leading guards and anchored charge/hook cuts do not supply
intervening computation semantics or close excluded instructions. Never select
only favorable rows or silently drop a failed boundary.

Require EACH independent kernel replay to exit 0 with exactly
`!1 (format trame.derivation-result/1 released ~ status checked)`. Run the guides'
boundary mutations, malformed/stale/missing/duplicate/unsupported controls,
repeatability and independent ownership/mutation/drop lifecycles, input rereads,
existing-path protection and write/flush/close/resource-failure cases. Corrupt
linear slack, induction scope or a root on disposable evidence and require the
prescribed kernel refusal; an unrelated failure is not a passing negative.
Candidate/control receipts and matching regeneration are not proof verdicts.
Partial writes and exhausted budgets remain unusable/unresolved; retain failures
and use bounded process lifetimes, never relax record/node/work limits to fit.

These are conditional arithmetic fuel/clock and decoded-boundary facts, not
actual scalar-body execution, failure-frame preservation or hook history.
Product/startup provenance, ISA denotation, register/state validity, precommit
faults/clobbers, hook reentry, caller and initial clock/fuel linkage remain OPEN.
Neither byte equality nor a mathematical prefix theorem proves physical charges,
complete-function behavior, whole-compiler refinement or release. No new build,
control, empirical count, proof result or acceptance is claimed here.
