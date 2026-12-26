# Scanner classifier proof candidate

Untrusted standalone `!s2` producer for the independently specified P16
interface at scanner source pin
`6080ea2d874b780df47a1633ca994de011b37029`. It is not a checker,
source-correspondence proof, whole-compiler certificate or release authority.
Protected sources are unchanged; the independent obligation implementation
is not imported.

## Interface and ownership

```text
r_cc_candidate(c, problemRaw, goalsRaw) -> owned derivationRaw
```

Inputs are borrowed, never rewritten or consumed. The caller drops the
returned byte buffer. Each successful call creates independent writable
storage; no buffer borrows the temporary parsers or proof arena. Ordinary
raised failures clean up completed temporary parsers, proof storage and
serialization buffers before propagating. Allocation failures inside reused
foundation constructors retain their foundation's existing behavior; no
allocation-fault coverage is claimed here.

The executable accepts only paths, not caller-supplied digests or proof
material:

```text
classifier_candidate.exe PROBLEM GOALS NEW_DIRECTORY
classifier_candidate_tests.exe PROBLEM GOALS
```

`NEW_DIRECTORY` must be fresh. Only `derivation.trc` is created there, after
input validation and complete in-memory generation. Existing destinations
are refused. A partial failed output is not an accepted candidate and must
not be replayed as a successful run. No automatic deletion or replacement
is attempted. File creation/flush/close and stdout completion errors are
nonzero failures through the existing host I/O helpers.

The supplied problem must contain 1..128 distinct ordered artifact roles,
no circular problem/derivation/verdict role, and a final `goals` reference
whose byte count and computed digest match the exact received goal bytes.
The producer checks all twelve ordered identifiers and complete sequents
against the public interface, including the Word64 contexts and EOF premise.
It does not accept a differently scoped goal simply because it is provable.
The new derivation contains a freshly computed reference to the complete
original problem bytes. Legal alternate input spelling is not canonicalized
before hashing. Problem inputs other than `goals` are preserved by that
binding, not reopened or authenticated by this producer. The independent
extractor and integration review must establish their actual source/tool
identity and linkage; `linkage.trc` is not itself interpreted here.

New records use the existing canonical encoder, minimal legal quoting,
byte-sorted map keys, single separators and **no final LF**. The P01 legacy
serializer is deliberately not called. Stdout receipts have an LF only as
process framing and say `status candidate`, `released ~`, never checked.
The derivation's exact schema remains `trame.derivation/1`; candidate status
is in the process receipt, not an unauthorized extra derivation field.

## Proof construction

All statements have empty hypotheses. Only the two `take` goals have an
outer context containing one arbitrary `Word(64)` value. The six byte
statements quantify the entire `Word(8)` domain, not samples.
Source classifier constants retain their typed Word16 lowering: subtraction
uses `[uint [word 16 '48']]` / `[uint [word 16 '97']]`, and comparison uses
`[uint [word 16 '10']]` / `[uint [word 16 '26']]`. The gate capacity is
`[uint [word 64 '1099511627776']]`. These are not replaced with mathematical
`z` abbreviations. The independently stated ASCII interval targets still
use `z` endpoints; widening and the EOF value target are unchanged.

| Ordered goal | Construction | Proposed root |
|---|---|---:|
| `classifier.byte_at.extend` | 256 ascending closed evals, exact enum | 256 |
| `classifier.byte_at.eof` | closed eval | 257 |
| `classifier.decimal16.digit.byte` | 256 ascending closed evals, exact enum | 514 |
| `classifier.decimal16.digit.eof` | closed eval | 515 |
| `classifier.short_word.alpha.byte` | 256 ascending closed evals, exact enum | 772 |
| `classifier.short_word.alpha.eof` | closed eval | 773 |
| `classifier.short_word.decimal.byte` | 256 ascending closed evals, exact enum | 1030 |
| `classifier.short_word.decimal.eof` | closed eval | 1031 |
| `classifier.short_word.word.byte` | 256 ascending closed evals, exact enum | 1288 |
| `classifier.short_word.word.eof` | closed eval | 1289 |
| `classifier.short_word.take.byte` | two lifts, allE, refl, subst, allI | 1295 |
| `classifier.short_word.take.eof` | lift, weak, hyp, andL, subst, impI | 1301 |

There are 1,302 proposed nodes and twelve roots. The byte gate reuses the
word-classification root without enumerating Word64 or introducing an
arbitrary Bool assumption. In its substitution predicate the byte moves
to depth 1 and the packed word to depth 2 under the extra Bool binder.
The EOF gate assumes the exact antecedent, extracts its classifier
conjunct, substitutes the closed EOF equality to derive false, then
discharges that antecedent. No hard case or capacity condition is dropped.
Every emitted node belongs to a proposed root's dependency closure.

The existing read-only P01 library supplies data factories and byte-term
constructors, not its five-goal package, proof search or an evaluator.
There is no checker/inference/evaluation implementation in this manifest.
Construction counts are not evidence of kernel acceptance.

Configured bounds are 256 KiB for the problem, 128 KiB for goals, the
compact parser's depth limit, 1,000,000 arena value nodes, and 4 MiB for
the emitted derivation. The construction is fixed rather than an unbounded
search. These are limits, not measured runtime or peak-memory claims.

## Integration replay (not run by this worker)

Freeze the original source repository and the complete read-only dependency
closure first. The standalone host manifest follows the frozen host-driver
grammar: **every relative `.trame` path is single-quoted**. This host-manifest
requirement is distinct from canonical generated proof records; do not strip
those path quotes when preparing the scratch build.

The manifest names 19 source files in total, selecting 18 for each program:
five host adapters, the host entry, nine foundation modules, the read-only
P01 factory library, this classifier library, and exactly one local command
entry. The foundation selection matches P01's existing data-factory closure;
it includes compact parsing/canonicalization, file and digest helpers,
M1 diagnostics/records/integer utilities and proof values. Neither command
imports inference rules, a proof evaluator or the independent obligation
producer. The two local entry modules are selected separately, never linked
together with duplicate `main` declarations. There are no embedded self-pins.

Copy the exact manifest-selected relative files into a separate private
scratch tree, and this folder's `manifest.trc` only to its
`bootstrap/host/tools.trc`; never replace the source repository's manifest.
Freeze the manifest, ordered source bytes, startup identity and settings.
From the scratch root use an absolute path to the separately trusted
startup executable (`$Start`, not PowerShell's `start` alias):

```powershell
& $Start build classifier_candidate $Candidate
& $Start check classifier_candidate $Candidate $CandidateInputPin
& $Start build classifier_candidate_tests $Tests
& $Start check classifier_candidate_tests $Tests $TestsInputPin
```

`$Candidate` and `$Tests` are absolute fresh executable paths. Check every
exit code immediately. Obtain the distinct, program-specific input pins
from their respective build receipts and independently bind each to its
frozen manifest/ordered-source closure. The check argument is the program's
**input pin**, not its executable digest and not the other program's pin.
A build receipt or digest match is not proof acceptance.

Run the independent obligation emitter against the **original** source
repository, not the scratch tree's replacement manifest:

```text
classifier_obligations.exe emit SOURCE_REPOSITORY NEW_OBLIGATIONS_DIRECTORY
classifier_candidate.exe OBLIGATIONS/problem.trc OBLIGATIONS/goals.trc NEW_CANDIDATE_DIRECTORY
classifier_candidate_tests.exe OBLIGATIONS/problem.trc OBLIGATIONS/goals.trc
recovery-verify derivation OBLIGATIONS/problem.trc OBLIGATIONS/goals.trc CANDIDATE/derivation.trc
```

Use actual paths in place of these labels. Require every process status,
complete receipt, the exact final input/output identities and independent
read-only checker result `format trame.derivation-result/1`,
`status checked`, `released ~`. A producer receipt alone proves nothing.
No generated derivation or other large derived artifact is checked in.

The local control executable makes seven API calls: five successful fresh
generations and two expected input rejections. It checks repeatability,
nonshared handles, mutation/drop isolation, no final LF, stale goal-byte
binding rejection, rejection of a freshly rebound wrong first goal ID,
and successful generation after both failures. The ID mutation expects the
obligation emitter's ordinary spelling, not an escaped alternate spelling.
It invokes no proof-checking oracle and does not claim checker coverage.

## Required independent negative and lifecycle controls

Use private fresh copies, never alter frozen subjects or protected files.

| Control | Required observation |
|---|---|
| Missing/extra arguments, missing/malformed/oversized inputs | Nonzero exit; no output destination created |
| Existing directory or file destination with a sentinel | Nonzero exit; sentinel unchanged |
| Missing parent, unsafe/reparse destination or denied creation | Nonzero exit; no accepted candidate |
| Two fresh positive destinations | Complete exit-0 receipts; identical derivations; separately replay both exact products |
| Change one goal term, context, premise, name or ordering and freshly rebind the problem | Producer rejects the changed public interface before creating output |
| Change problem bytes only, retaining the original goal reference | New candidate must bind those exact new problem bytes; the old derivation must reject with the changed problem |
| Missing final goals role, wrong count/digest, duplicate/circular roles | Nonzero exit; no accepted candidate |
| Extra argument to the local control executable | Nonzero exit; no passed receipt |
| Remove an enum case, swap its first two premises, or alter the byte literal in a case | Separate checker rejects the altered derivation |
| Replace gate subst's word equality with the alpha equality, or change its packed-word depth 2 to 1 | Separate checker rejects; no Bool/capacity premise silently disappears |
| Remove/alter EOF impI's assumed antecedent, hyp index, weak or subst premise | Separate checker rejects; no EOF omission is accepted |
| Stale problem digest or altered derivation root order | Separate checker rejects the exact mutation |
| Inject file create/write/flush/close, allocation, or stdout write/flush failures | Nonzero exit; no successful/accepted candidate; inspect private leftovers only |

Fault injection needs an isolated external harness and is not supplied or
claimed as run. Short positive writes must complete; zero/error/invalid
counts and failed final flush/close must fail. Preserve actual diagnostics
and failed subjects. Recheck final integrated bytes after any correction.

Remaining assumptions include independently justified source-to-term and
branch linkage, the frozen source/tool input identities, kernel semantics,
trusted checker implementation and host/startup behavior. This slice does
not prove readable memory, pointer ownership, cursor/loop invariants,
allocation extents, parser acceptance, append arithmetic, instruction
packing, complete compiler refinement or release authorization.
