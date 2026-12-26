# Untrusted TCODE01 header-codec candidates

Standalone ordinary `!s2` producer, not an independent obligation generator,
checker, execution engine, source-refinement proof or release authority.
Only this directory is authored. No builds, controls, Trame execution or
kernel replay were run by this author. Every constructive route below is
unverified implementation until the supervisor builds/checks/replays it.
The supervisor reported 71 exact kernel-admitted singleton roots out of
77 attempted for revision -01; that evidence does not validate these -02
changes or assert an aggregate/all-77 result.
The subject is **TCODE01, not UM16**.

## Exact input and API

```text
header_codec_candidate PROBLEM GOALS NEWDIR
header_codec_candidate_controls PROBLEM GOALS
```

Library `r_hc_package(c,problemRaw,goalsRaw)` borrows its inputs and returns
owned refs[3]: exact original problem, exact original goals, canonical
`trame.derivation/1`. Drop once with the reused `r_nsc_package_drop`; nil is
allowed. Successful separate calls own independent buffers. No output
borrows a parser or proof arena. No candidate/input file is executed.

The 77 independently supplied public singleton goal records define the
catalog. `catalog.trame` binds each exact ID/D/H/B/typed-literal row by the
SHA-256 of its canonical singleton bytes; it contains no proof blobs.
An input array can contain 1..77 independently selected catalog rows, in
its received order, with no duplicate ID. No row, hypothesis, conclusion,
quantifier, literal width or root may be repaired, weakened or discarded.
A changed row is refused even if a changed problem legitimately binds it.
This profile restriction is not an independent authentication of the chosen
source problem; that selection and its original role closure remain the
caller's responsibility.

Inputs must be strict canonical compact UTF-8 without BOM, alternate
spacing or a final LF. The reused ordinary Artifact parser validates all
roles, duplicate names, circular/misplaced roles and the **last exact goals
Artifact** against the actual supplied goal bytes. Original bytes are
copied, never normalized. The derivation's problem Artifact uses the actual
supplied problem length and SHA-256, not a catalog/problem placeholder.
No derivation, verdict, receipt, prior proof or named-lemma assumption is
accepted as an inference premise.

## Construction paths and explicit unresolved routes

The implementation supplies these genuine installed-rule proof recipes:

* `header.byte.bits-exist`: 256 ascending Word8 instances, each with its
  explicit eight-Boolean tuple witness, closed `eval`, `someI`, then `enum`.
  This is complete byte enumeration, not sampled bit reconstruction.
* `header.byte.bounds` and `header.byte.nat-exist`: the same exact 256-case
  construction; Nat witnesses are exact natural literals. The eight-byte
  bits witness uses eight separately instantiated existential byte lemmas
  and capture-aware `someE`/`someI`, not a 2^64 enumeration or an assumed tuple.
* Nat nonnegativity, addition-witness existence and total integer order are
  reconstructed with `ind`, `someE`, `someI`, `allI`/`allE` and `lin`, in the
  current DAG. Natural scaling and sum witnesses construct the two decoder
  Nat witnesses. No imported arithmetic theorem is an axiom.
* `header.decoder-unique` is general in both Word8 tags and both Nat
  quotients. Nat-order alternatives, byte bounds and the exact received
  encoding equality yield explicit linear contradictions with coefficient
  256; the remaining two quotient orders yield both tag orders. It does
  not enumerate quotient values or assume their equality.
* Output projections, base256 identities, output/low56 bounds and tag
  truncation/lossless statements use `proj`, substitution and exact affine
  combinations. Byte bounds are reconstructed, not added to root contexts.
* Closed opcode cases use exact closed `eval`. The symbolic unknown case
  uses its received exclusion hypotheses and checked branch/congruence
  nodes. Conditional lookup, code_instruction and code_step return/fault
  paths retain the supplied eager evaluation conditions and caller outcomes.
  Logical selection does not prove executable semantics or load rights.

**Three named routes are deliberately unresolved and return exit 5:**

| Catalog ordinal | Exact ID | Missing construction |
|---:|---|---|
| 20 | `header.word64.bytes-roundtrip-open` | General symbolic wrap/uint/byte roundtrip |
| 21 | `header.word64.decomposition-open` | Constructive eight-byte witnesses for arbitrary Word64 |
| 75 | `header.opcode.coverage-open` | Complete symbolic Word128 opcode classification |

All other catalog rows have construction paths, **not replayed support
claims**. Failed search, representation/work limits or any further difficult
case return unresolved; they never imply mathematical impossibility. No
extra decidability, source safety, roundtrip or successful callee assumption
is inserted. In particular there is no all-77 completion claim.

There is **no subset fallback**: each supplied row must obtain its exact
root before serialization. Any unresolved row aborts the complete requested
array before destination creation. Independently selected singleton inputs
are separate tasks, not producer-selected omissions from an aggregate.

## Dependencies and fixed bounds

The quoted-path `manifest.trc` selects existing untrusted byte factories,
`native_select_candidate` record/binder/serialization and packaging helpers,
and their ordinary core/compact/Artifact/file/hash data helpers. It selects
no proof kernel/rules/inference/evaluation checker, independent generator,
compiler/PE implementation or previously generated derivation. No shared
manifest, dependency or host/kernel limit is edited.

Complete inputs and the **complete wrapped derivation** are each <=4 MiB.
The inherited node limit is 32,768 and construction-charge budget 2,000,000;
this producer further caps its proof-data work budget at **8,000,000 per
construction attempt**, without resets during that attempt.
Its bounded affine search uses exact signed-magnitude u64 coefficients,
never floating point; unsupported coefficient/product overflow is unresolved.
For at most 8,000,000 residual rows, positive/negative accumulation uses
two u64 limbs with explicit carry and borrow: each total is strictly below
2^87, so same-sign intermediate sums cannot overflow these two limbs.
Only exact cancellation is accepted for opaque atoms. A nonnegative final
slack outside the existing u64/sentinel representation is a search miss,
not a proof; no coefficients, kernel budgets or root statements change.
Native binder/transport bounds and the host's finite heap still apply.
Failed attempts are not retried with raised caps, a new language, changed
specification or fewer selected roots. No timing/allocation bound is proved.

## Bounded -02 repair and remaining plan

The supervisor's -01 evidence identified allocation exhaustion on catalog 3
(224 profiler samples, private peak 1,771,696,128 bytes, unchanged 1536 MiB
host grant, exit 5 and no output), positive accumulator overflow on 28/29,
and a controls exit 4 carrying `unterminated container` on input 0.
These are supplied observations, not author-run measurements.

The allocation repair replaces only the tuple witness leaf's generic proof
search with eight direct projection/substitution constructions. The old
path repeatedly normalized large witness contexts and unknown bit selects;
ordinary proof-arena list insertion deep-copies its inputs. This is a
structurally smaller construction, not a measured allocation guarantee.
Both openings of each substitution predicate are compared against the exact
hypothesis and goal before emission; an ordering/shape mismatch is an
internal failure naming the tuple lane. All eight witnesses and all 256
instances of the byte prerequisite remain in the constructed DAG.

The arithmetic failure came from separately summing u64 magnitudes before
cancellation. Two identical 2^64-1 bound constants already exceed one limb,
even when their eventual signed residual cancels. Two-limb totals preserve
that exact residual without enlarging the emitted coefficient language.
Isolated controls exercise wide constant/atom cancellation, nonzero atoms,
wide negative contradictions and rejection of negative/unrepresentable
slack. These controls are implementation diagnostics, not kernel evidence.

The controls bug compared a tagged transport diagnostic's exit (4) to the
raw recovery kind `r_invalid` (1). Controls now distinguish those layouts,
normalize the exit only for the tagged layout and require the exact status/
transport code **and detail**, including `transport.syntax` / `unterminated
container`, `binding.bytes` / the exact goals-binding detail, the canonical
framing refusal and the rebound changed-row refusal. An unrelated error,
including resource exhaustion, is rethrown, never counted as a rejection.
No expected malformed record is itself treated as a lifecycle failure.

**20, 21 and 75 remain explicitly unresolved.** A follow-up must find genuine
bounded installed-rule derivations, not relabel arithmetic or add premises:

* 20 needs a symbolic bridge from `uint(wrap(64,sum))` to the bounded
  eight-byte sum. Existing interval lemmas bound `sum`; `lin` treats the
  wrap/uint expression as a distinct opaque atom. Bounds alone do not bridge
  them. Cross-enumerating eight bytes is not a viable bounded recipe.
* 21 needs explicit byte witnesses for every arbitrary Word64 and their
  weighted-sum equality. The byte-existence lemma has Word8 input and cannot
  silently supply decomposition of a Word64. Quotient/remainder existence,
  word-to-integer linkage and actual byte witness construction would all
  require derived prerequisites, not new assumed contracts.
* 75 needs a constructive exhaustive symbolic Word128 classifier, including
  the default branch. The closed opcode cases and the separately conditional
  unknown-op row do not supply decidability of each symbolic comparison.
  A proposed case split must itself have an installed-rule proof. Word128
  enumeration is outside the unchanged transport/work budget.

No bounded construction for those bridges has been established here; this
is not an impossibility proof. Retain the exact three failure routes and
all requested roots while investigating them. Do not retry by lifting caps,
changing the kernel/specification, injecting a proof receipt or omitting
selected rows. Supervisor rebuild/check, allocation profiling of 3, exact
replays of all previously admitted roots and 3/28/29, and the complete
lifecycle/rejection controls remain required for this frozen -02 revision.

## Supervisor build, controls and independent replay

Freeze originals and tools first. Use a fresh private build mirror containing
only the quoted manifest-selected relative files, with this local manifest
copied to the mirror's `bootstrap/host/tools.trc`, never the original one.
Use externally admitted startup/checker identities. From the build mirror:

```text
START build header_codec_candidate NEW_TOOL CANDIDATE_INPUT_PIN
START check header_codec_candidate NEW_TOOL CANDIDATE_INPUT_PIN
START build header_codec_candidate_controls NEW_CONTROLS CONTROLS_INPUT_PIN
START check header_codec_candidate_controls NEW_CONTROLS CONTROLS_INPUT_PIN
```

These are command/profile-0 programs with **different program-specific
input-packet pins**. Neither pin is a product hash, startup hash, another
program's pin or a source-approval decision. Join/check products before use.

From the frozen original root, with independently selected exact input
problem/goals (one or more full catalog rows) and an absent output directory:

```text
NEW_CONTROLS PROBLEM GOALS
NEW_TOOL PROBLEM GOALS NEWDIR
recovery-verify derivation NEWDIR/problem.trc NEWDIR/goals.trc NEWDIR/derivation.trc
```

The control input must be a constructible profile; named unresolved profiles
must refuse, not report a positive control pass. Controls perform in-memory
repeat/determinism, independent buffer ownership, mutate/drop isolation,
input preservation, nil-drop, malformed/stale binding, canonical framing,
and correctly rebound changed-conclusion rejection with exact reason checks,
plus the isolated residual-accumulator controls above. They write no files and
are not a proof-checking oracle. Repeat against byte witnesses, decoder
uniqueness, bounds and representative caller branches. Independent replay
must require exit 0 and exactly:

```text
!1 (format trame.derivation-result/1 released ~ status checked)
```

Rejection controls belong in supervisor scratch, retaining problem/goals:
remove one premise from an `enum`, swap its first two instances, change an
explicit byte witness bit, change a decoder uniqueness coefficient 256 to
255, or change a `subst` predicate's lifted free index. The read-only kernel
must reject each changed derivation, not merely the producer's goal guard.
Changing one goal byte without rebinding must fail exact problem binding.
Also require the producer to refuse catalog 20, 21 and 75 individually and
any independently selected mixed array containing them, without a directory
or reduced candidate. Existing output/sentinel preservation, missing files,
replaced originals, actual write/flush/close failure, short writes and final
stdout-flush failure remain supervisor host-harness controls, not authored
positive outcomes.

The CLI constructs before making NEWDIR, writes only problem.trc, goals.trc
and derivation.trc with checked create/flush/close, rereads every byte and
revalidates both input identities/bytes before and after writing. Its only
success stdout is the standard small `trame.proof-generation/1` candidate
receipt with byte count, `released ~`, one framing LF and successful flush.
Failure-only stderr uses the reused bounded diagnostic envelope; logical
failure names the catalog ordinal/ID or the explicit unresolved route.
Invalid input exits 4, unsupported/resource construction 5, I/O 6.

A failed write/flush/close can leave a partial or complete fresh directory;
existence is not success and no such output is authorized. Ordinary captured
owners are dropped on caught failures; inherited allocation/parser helpers
have no proved strong recoverable-OOM cleanup guarantee. Stop/discard after
resource failure. Quiescent protected parents are required; identity/reread
checks are not an adversarial filesystem locking proof. Source-to-core,
machine-word interpretation, actual caller/memory/effects, whole-compiler
coverage, objective alignment, startup/checker/OS trust and release gates
remain explicit independent obligations.
