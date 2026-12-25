# Untrusted mask lane and range candidate

P30 standalone `!s2` construction, not a checker or cast-completion proof.
Source base: `6080ea2d874b780df47a1633ca994de011b37029`.
No protected source changes, independent producer imports, evaluator,
unchecked rule, source-operand narrowing assumption or authority changes.
This worker has not built, run, replayed or measured these files.

## Exact supported scope

The independent `mask_obligations` producer selects direct same-block
AND-result -> cast sites, classifies every narrowing/cross-signed cast and
keeps unsupported sites explicitly open. Low contiguous masks `2^k-1`
require `k < source width` and `k <= destination value bits`. No guard or
loop assumptions may be added. This candidate accepts the public lower-level
ordered goals, not raw code or a supplied proof verdict.

All `k=0..127` are supported, including k=0 with range and nonvacuity only.
Target spellings are `u8/u16/u32/u64/u128` and `i8/i16/i32/i64/i128`;
unsigned value bits equal width, signed value bits equal width minus one.
First-occurrence class ordering is retained from the received goal list.
Duplicate classes, missing/extra lanes, changed contexts/hypotheses or terms,
unsupported IDs/types, noncanonical width spelling and invalid value-bit
bounds reject rather than silently skipping a class.

For every class the expected IDs are `mask.k<K>.t<TYPE>.lane.<I>` in
ascending I, then `.range`, then `.nonvacuity`. The lane has one Word8 domain
and no hypotheses. With `bit(c)=ite(eq(c,word8(0)),z(0),z(1))`, its formula
is exactly `0 <= 2^I*bit(v0) <= 2^I` as an `and` of two `le` terms. The
range has k Word8 domains, no hypotheses, and the exact signed/unsigned
destination bounds `Tmin <= S <= Tmax`. The sum is checked structurally:
each lane appears exactly once, in ascending bit position, with weight
`2^I` and code variable depth `k-1-I`. The public balanced add tree is
supported; other legal associations and additive zero seeds also admit the
same exact linear certificate without changing any received bytes or claim.
Nonvacuity is closed, with that same S opened at all-zero/all-one Word8 codes
and results exactly 0 / `2^k-1`. Every nonzero code maps to one, not only
code 1. Decimal integer terms retain precision through `2^128-1`.

### Open bridge (not discharged or assumed)

Every matched source site still requires existence and uniqueness of the
**full source operand** bit decomposition; actual typed AND result equality
to the weighted low-bit sum; and signed interpretation where applicable.
The original operand is not assumed already narrowed. Earlier eager
instruction/operand definedness, reachability, source correspondence,
complete cast semantics, fault observations and all other independent open
sites remain open. No certificate produced here completes a cast, proves
whole-compiler correctness or authorizes release. Exact extraction and
source-width eligibility are the independent producer/integration boundary,
not facts inferred from these low-level mathematical roots.

## Shared construction

Only one 256-case ascending `eval` / exact `enum` proof establishes the
closed universal base lemma `all Word8, 0 <= bit(code) <= 1`. It is built
lazily, so a k=0-only or empty package does not emit unused base proof nodes.
A cached lift chain places this universal in each required Word8 context.
Cached `allE`, `andL`, `andR` instances serve every class sharing k.
Each distinct lane exponent needs two weighted `lin` steps and `andI`,
reused across target classes. Ranges combine the unweighted bit bounds with
exact `2^I` coefficients using two `lin` steps and `andI`, not enumeration
over tuples. Lower slack is `-Tmin`, upper slack `Tmax-(2^k-1)`, computed
as decimal data without implementing proof evaluation. Nonvacuity uses one
closed `eval` per class. No new trusted rule or Bool case-split is used.
All emitted nodes are intended to belong to the combined root closure;
independent replay must establish that property and every rule application.

The P01 library is reused read-only for data factories, literals, sequents
and node/root records. Its byte proof package and legacy LF serializer are
not called. Only approved foundation compact/data helpers are imported.
No independent generator/checker implementation is imported or implemented.

## Library and CLI

```text
r_mc_candidate(c, problemRaw, goalsRaw) -> owned derivationRaw
mask_candidate.exe PROBLEM GOALS NEW_DIRECTORY
mask_candidate_controls.exe PROBLEM GOALS
```

Inputs are borrowed, unchanged and never consumed. Returned bytes are fresh
owned storage; the caller drops them. Completed parsers, proof storage,
cache state, digests and serialization buffers are cleaned on ordinary
raised errors. Partial allocation failure inside reused constructors retains
their existing foundation behavior; exhaustive fault coverage is not claimed.

The problem is an ordered list of 1..512 distinct artifact references ending
in the exact supplied goals byte count and computed digest. Circular and
premature roles reject. Other artifact references remain bound by the exact
problem bytes; this candidate does not reopen/authenticate their subjects or
reselect source obligations. The emitted `trame.derivation/1` computes its
problem reference from those original problem bytes. No CLI argument accepts
a supplied hash or proof material. Legal alternate input spelling remains
part of the received identity.

After complete in-memory generation and validation, a fresh output directory
receives unchanged `problem.trc`, unchanged `goals.trc`, and canonical
`derivation.trc`: minimal legal quoting, sorted record keys, one separator,
no trailing LF. Process stdout has LF framing and says `status candidate`,
`released ~`. A partial failed output or failed receipt/flush is not a
successful candidate. No existing file is replaced or automatically removed.

Configured caps: 512 ordered problem roles, 256 KiB problem, 4 MiB
goals/output, 4,096 goals, 65,536
proposed proof steps, 6,000,000 arena data values and compact depth 128.
Balanced public sums avoid depth growth at k=127. No width/k pruning is
performed. The supplied public package has 280 roles / 28,009 problem bytes
and 159 goals / 73,723 goal bytes, within these parser-facing limits; this
is a size/interface review, not successful generation or checker replay.
If a batch exceeds a transport/resource cap, generation remains
unresolved; an independently enumerated shard plan preserving every class
and open site is required. No empirical shard adjustment or runtime/memory
claim has been established by this worker.

## Reproduction and independent replay

Freeze the original source repository, complete ordered dependency closure,
startup executable identity and settings. Copy this quoted-path standalone
manifest only to a separate private scratch `bootstrap/host/tools.trc`, with
its selected relative source files. Never overwrite the original manifest.
Every manifest path is single-quoted as required by the host-driver grammar;
that rule is separate from generated proof-record canonicalization.
The two programs select separate command entries. No embedded self-pins.
From the scratch root use an absolute trusted startup path, not PowerShell's
`start` alias:

```powershell
& $Start build mask_candidate $Candidate
& $Start check mask_candidate $Candidate $CandidateInputPin
& $Start build mask_candidate_controls $Controls
& $Start check mask_candidate_controls $Controls $ControlsInputPin
```

Check each process exit immediately. Each check needs its own program's
**input pin**, obtained from its build receipt and independently bound to
the frozen manifest and ordered source bytes, not its product digest or
the other program's pin. All checks remain the integration owner's work.
Run the obligation emitter against the original source repo, not scratch's
replacement manifest:

```text
mask_obligations.exe emit SOURCE_REPOSITORY NEW_OBLIGATIONS_DIRECTORY
mask_obligations.exe controls SOURCE_REPOSITORY
mask_candidate.exe OBLIGATIONS/problem.trc OBLIGATIONS/goals.trc NEW_CANDIDATE_DIRECTORY
mask_candidate_controls.exe OBLIGATIONS/problem.trc OBLIGATIONS/goals.trc
recovery-verify derivation CANDIDATE/problem.trc CANDIDATE/goals.trc CANDIDATE/derivation.trc
```

Require complete receipts, every exit status, exact final artifact identities,
and separate read-only checker result `format trame.derivation-result/1`,
`status checked`, `released ~`. A build, control or candidate receipt alone
is not proof acceptance. No generated private artifact is checked in.

## Controls and unverified evidence requirements

The local control entry accepts no extra arguments. It exercises repeated
fresh generation, byte repeatability, nonshared handles, mutation/drop
isolation, no final LF, missing goal binding, malformed freshly bound goals,
freshly bound unsupported identifiers, post-failure recovery, and changed
exact problem-byte binding. Three legal-whitespace variants use reproducible
input-seeded pseudorandom choices (not security randomness). Their candidates
must differ from the original because exact problem bytes differ. Controls
use a problem below the input cap by at least three bytes. Synthetic minimal
problem wrappers in negative controls have no source/release authority.
These controls do not evaluate/check proofs or establish allocation limits.

Independent integration must also exercise fresh private subjects:

* Missing/extra arguments, missing/malformed/oversized files; no output
  directory on input rejection. Existing directory/file with sentinel must
  remain unchanged; unsafe/reparse destinations and missing parents fail.
* Randomized goal mutations with freshly computed problem bindings: wrong
  lane power/code/depth, missing/reordered lane/class, extra hypothesis,
  narrowed destination bounds, unsupported type, invalid k and duplicates.
  They must reject before creating output. Include k=0, 7, 8, 15, 16, 31,
  32, 63, 64, 126, 127 and every eligible destination, not favorable samples.
* Two fresh positive destinations: exact original subject copies, identical
  canonical derivations, independently replay both exact products.
* Separate checker refusal of removed/swapped enum cases, wrong lane linear
  coefficient, changed range slack, wrong allE code/depth, altered nonvacuity
  witness, stale problem reference, root reorder and root-context mutation.
* Replay an old derivation against a randomized re-spelled or otherwise
  changed problem: reject despite unchanged decoded references. The newly
  generated derivation must bind/replay the changed exact bytes instead.
* File create/write/flush/close failures; stdout zero/error/invalid-count
  writes and final flush failure; allocation failure at each owned lifecycle
  boundary. Short positive writes must complete. Preserve diagnostics and
  private leftovers, but never accept partial output or suppress a failure.

External fault injection and randomized full-interface campaigns require the
integration harness and have not been run here. Retain all failed subjects
and exact source/tool identities; rebuild/replay final integrated bytes after
fixes. Kernel semantics, trusted independent checker, source selection,
source-to-term/decomposition bridge, host/startup behavior and original open
proof gates remain explicit trust/unfinished inputs.
