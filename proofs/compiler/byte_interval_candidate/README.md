# Byte interval proof candidates (P88)

Untrusted standalone `!s2` certificate producer for the independently selected
P87 bounded **Int logical address** byte-at model. This supplements P68/P70;
it does not change or discharge the original symbolic Word64/128 obligations.
No compiler, evaluator, inference rule, independent obligation generator or
checker is implemented or modified here. No build, execution, control result,
root count, timing, memory measurement or kernel acceptance is claimed.

## Exact inputs and outputs

```text
byte_interval_candidate.exe PROBLEM GOALS NEW_DIRECTORY
byte_interval_candidate_controls.exe PROBLEM GOALS
```

The producer parses the received problem and complete ordered goal list,
checks its final exact `goals` Artifact length/SHA binding, refuses circular
reserved roles, duplicate IDs, malformed sequents, unsupported constructions
and budget exhaustion. It never accepts a supplied proof, verdict, digest
replacement, desired result or assumed individual-key grant. Other Artifact
references remain exactly received; resolving their subjects and independently
regenerating the goals are the integration checker's obligations.

Every row must obtain a candidate root in original order, with exactly its
received D/H/B. There is no root selection or omission. One unsupported root
refuses that invocation before creating output. The independently supplied
25 single-root pairs must all be attempted and retained, including refusals;
a partial campaign does not complete their mandatory package.

On construction success a fresh directory receives exact, independently owned
copies `problem.trc`, `goals.trc`, and canonical compact `derivation.trc`.
New proof records use minimal legal quoting, one-space separators, byte-sorted
map keys and no trailing LF. Received subject bytes are never normalized.
The derivation binds the exact received problem bytes. The reused root-closure
serializer removes unused proposal nodes and renumbers premises. Files are
read back and original inputs reread before a receipt with `status candidate`
and `released ~`; only process receipts use an LF terminator. Existing outputs
are not overwritten. Use private quiescent paths: rereads are not a guarantee
against privileged path replacement.

A candidate receipt is not a proof-checking result. The producer emits rule
applications; it does not evaluate formulas or validate its own inferences.
In particular, a proposed closed `eval` node still needs independent replay.

## Mathematical constructions

- Under the original interval G and the separately introduced inside premise,
  instantiate the actual universal grant with the exact read key K, using
  `allE`. Prove both membership inequalities from input bounds, the inside
  inequality and `offset+n<=length`; then apply the implication and project
  initialization/positive share/upper share. Strict order can also yield its
  non-strict version by coefficient 1 and slack 1. No grant is added to H.
- A small bounded affine proposal search combines zero to three existing
  integer order premises with unit nonnegative weights and exact nonnegative
  slack. Paired Int equalities are converted to both orders by reflexivity
  and substitution, never by assuming a desired order. It handles add/sub,
  constants, zero/unit products and natural literals. Other products remain
  opaque proposal atoms. The independent kernel alone checks each `lin`.
  This is enough in principle for the offset/length domain chains, including
  the strict-inside extra byte, without a new arithmetic rule.
- Construct one closed universal `Word8` lemma with all 256 literal cases,
  proving `0<=uint(byte)<=255`. Reuse it through context lifts, ordinary
  hypothesis extension and `allE` at the arbitrary map read. Upper bound
  65535 follows from coefficient 1 and slack 65280. The memory map is never
  enumerated, replaced by a fixture, or restricted to a selected payload.
- Closed Nat induction proves `0<=toZ(q)` once. For B=2^64 or 2^128, the
  residue constructions induct on the actual quantified Nat quotient. The
  zero case uses the supplied relation and order algebra. In a successor
  case, `x<=U`, the relation's `B*toZ(succ(q))+r<=x`, `0<=r` and proved
  `0<=toZ(q)` combine with weights 1,1,1,B to constant `U-B<0`.
  Absurdity discharges that successor case, including genuine Nat equality
  to zero. Nested induction handles two quotients in uniqueness. Existence
  chooses Nat zero and the expression x as residue, via `someI` with full
  binder lifting. E is always two orders, not Int equality. The B128 sign
  bound can follow from the residue order and U; no false B64 sign bound is
  introduced.
- Reuse P70/P58 structural `subst`, `branch`, `lookup`, conjunction and
  implication construction, with explicit success/failure guards. Selected
  branch guards can be proved from G or contradicted by the actual failed
  stage. Equality construction compares a pair of trees and reduces only
  a root selection justified by an existing guard proof, composing its
  equality before continuing. Identical trees return reflexivity immediately;
  it does not first simplify both complete sides independently. Thus an
  identical arbitrary first-fault reason stays symbolic, including a known
  prefix followed by an unconstrained initialization-map read. Matching
  constructors can use inherited congruence without choosing unknown guards.
  When a missing branch guard is directly paired by an explicit equality in
  H, transport its proved positive or negative counterpart with `subst`;
  neither equality nor either truth value is added as an assumption.
  Only a genuinely unmatched conditional needs its selected guard proved.
  Closed key lookup equality may receive an
  `eval` candidate. Map lookup substitution runs before order proposal search,
  retaining the original key/target by `subst`, rather than treating a known
  read-after-put as a free affine atom. The logical witnesses use Int zero, retaining arbitrary base maps and bank;
  the invalid witness must expose the zero-permission LOAD failure, not an
  assumed return/fault flag.

The generic scalar existential policy also permits literal Nat/Int zero;
other sorts require an explicit orientable witness in the body. A witnessed
existential still needs a derivation of the exact opened body. Goal names
are output identities, not hardcoded mathematical verdicts.

## Explicit equality and representation gates

The published `map-key-equality-S` asks for Int Eq(S,add(S,0)). Existing
integer `lin` yields only order or false, and `refl/subst` do not supply a
symbolic arithmetic identity or order antisymmetry. No registered equality
normalization rule is imported. This strategy therefore leaves that exact
root unsupported rather than converting E to Eq. Keep both original roots.
An independently authored E component could be an additional useful lemma,
not a replacement for their Eq judgment. `map-key-transport-S`, whose Eq is
an explicit implication premise, is separately constructible by congruence;
it must not be used as if that premise had been discharged.

All original P68 gaps remain OPEN, including Word->Int->Word/Euclidean
interpretation, physical/allocation addresses, E-to-key transport, valid
entry and grant/ordinary/ownership interpretation, source-to-model and
operational first-fault/RETURN ABI correspondence, coverage and execution,
unconditional joins, ticks/cost and complete compiler/release claims.
A checked logical interval theorem would close none of those bridges.
Exact independent P87 record replay is still required; their concrete
term sizes and all construction successes/failures are not measured here.

## Resource and lifecycle boundaries

Read-only imports are the existing foundation/compact/Artifact/big-integer
helpers, P01 proof factories, selector context/cache/serialization helpers,
P34 scalar shapes/assumptions, P58 pointer constructors and P70 byte-at
constructors. No dependency is edited; their package/CLI/control programs
are not imported. The standalone manifest includes their ordered closure.

Inherited caps are unchanged: 4 MiB records/serialized products, 1..4096
goals, at most 1024 domain entries/2048 hypotheses, syntax depth below64,
32768 proof/cache nodes, 8,000,000 arena values and separate 20,000,000 work
budgets. The proposal search additionally caps order facts and affine atoms
at64, input integer text at80 digits and slack text at160 digits. It never
increases opaque file/grant capabilities. The shared byte proof contributes
256 closed instances and one enum before context adapters; no claim is made
that the remaining exact P87 trees fit until replay. Exhaustion refuses,
never removes a condition, stage, failed read or root.

Registered contexts, parsers, packages and search buffers are dropped on
ordinary success/failure. Strong cleanup for every inherited constructor's
allocation-failure path is not established. Use bounded process lifetime,
especially after failure. Partial output is not accepted or automatically
deleted. File/write/flush/close/readback/stdout completion failures are
nonzero; failed products must not be reused.

## Independent reproduction and controls

Freeze source base `6080ea2d874b780df47a1633ca994de011b37029`, the actual
ordered dependency closure and startup identity. In a separate scratch tree,
copy the standalone manifest to scratch's `bootstrap/host/tools.trc` and its
listed sources at their relative paths. Do not replace the original source
repo manifest. Every host-manifest source path is single-quoted, separately
from generated record canonicalization. From scratch, use the absolute
independently trusted executable, not PowerShell's `start` alias:

```powershell
& $Start build byte_interval_candidate $Candidate
& $Start check byte_interval_candidate $Candidate $CandidateInputPin
& $Start build byte_interval_candidate_controls $Controls
& $Start check byte_interval_candidate_controls $Controls $ControlsInputPin
```

Check every exit immediately. Each check needs its own program's **input
pin**, obtained from and independently bound to its manifest/ordered-source
build receipt, not the product digest or the other program's pin. Independent
P87 extraction must run against the original source repo, not scratch's
replacement host manifest. For every mandatory exact pair, separately:

```text
byte_interval_candidate.exe SELECTED/problem-N.trc SELECTED/goals-N.trc NEW_OUTPUT
byte_interval_candidate_controls.exe SELECTED/problem-N.trc SELECTED/goals-N.trc
recovery-verify derivation NEW_OUTPUT/problem.trc NEW_OUTPUT/goals.trc NEW_OUTPUT/derivation.trc
```

Controls need a constructible public pair. Unsupported pairs must instead
refuse without an output package; still record all25 attempts. Require final
checker exit0 and `format trame.derivation-result/1`, `status checked`,
`released ~`, with exact final artifacts before counting a checked statement.

Authored local controls cover fresh repeatability and nonshared writable
buffers, exact input preservation, mutation/drop isolation, malformed/empty/
duplicate/unsupported/missing input, stale binding, and 64 reproducible
input-seeded random byte mutations against unchanged problem binding.
Synthetic controls cover arbitrary byte bounds; direct/decorated interval
key instantiation; refusal with the universal grant removed; Nat positivity;
both bases' residue/existence/uniqueness; branch/frame success and fault;
paired state and map congruence; lifted/nested witnesses; wrong observables;
lookup-before-order and an unknown conditional first-fault reason preserved
identically on both sides; positive/negative guard transport; a shared arbitrary
map-read reason under a known prefix; refusal with guard correlation removed;
and refusal to infer Eq from E. These are construction controls, not a second
proof oracle. All are authored, not run.


Refusals print `byte-interval-context` to stderr with the original goal ID,
phase, local D/H counts and a bounded target-tree hint. Leaf phases distinguish
order proposal, stage contradiction and unavailable formula construction;
the root boundary also reports inherited-constructor failures. Hints visit
at most48 values, at most8 children per list and omit string contents beyond
96 bytes; they are diagnostics, not canonical proof records. Original failure
codes and all goal/problem identities are preserved. Expected negative controls
can therefore print such context lines without producing a positive receipt
for their refused synthetic package. This adds no proof rule or resource cap.
Integration still must exercise all25 actual judgments, freshly rebound
wrong grants/interval endpoints/key/payload/fault stages/quotient relations/
binders/roots, and independent checker rejection of changed enum cases,
lin coefficients/slack, induction steps, allE arguments and stale bindings.
Also require missing/extra CLI arguments, missing/malformed/oversized files,
existing output sentinels, unsafe/reparse/missing-parent paths, repeated
fresh exact products, and isolated file/short-write/stdout/allocation fault
injection. Preserve commands, input identities, settings and failures. No
private generated artifact is checked in and no positive campaign result is
claimed by this folder.
