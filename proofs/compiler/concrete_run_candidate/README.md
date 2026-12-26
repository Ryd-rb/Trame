# Concrete lex-scalar run proof candidates (P114)

Untrusted Trame construction of ordinary `trame.derivation/1` candidates for
exactly the approved `CompactLex.lex_scalar` pilot. No independent checker,
source decoder, transition interpreter or scalar evaluator is imported or
implemented. All rule applications remain candidates for separate replay.
No protected wiring or prior component is edited; prior factories/helpers
are selected read-only by the local quoted-path manifest.

## Exact public inputs and scope

The approved public `goals-0.trc` through `goals-13.trc` contain all 56 roots,
four consecutive roots per supplied file. Inspection was limited to those
public goal files, not their generator, checker or other package paths.
Root IDs/counts/PCs are **not** baked into proof dispatch. Each received
fragment is independent, must have its own exact supplied problem binding,
and is processed wholly in its received order or refuses.

Value is `[Tuple Nat [Word 32] Bool]`: tags0/1/2 mean uninitialized/Word32/Bool.
Bank is `[Map Nat Value]`, Event `[Tuple Nat Nat Int Bool Bool Nat]`, State
`[Tuple Nat Bank History Nat Int Bool Bool Bool Bool Bool]`. Its fields0..9
are IP, bank, history, completed count, remaining fuel, profile-fault,
invocation-returned, stopped, output Bool and output-defined. Uninitialized
Bool storage is not credited as a ready Bool: actual tags are proved first.

D0 has Word32 input, separate older banks/histories, a SiteMap base and Int
fuel. The main D adds S0..S6,T0..T6, with a balanced conjunction Def of fourteen
actual typed state definitions. The successful supporting H is exactly Def
and `le(z(6),f)`. Low-fuel H uses `eq(f,z(m))`, m0..5. Old banks/histories
remain arbitrary and unpaired; no intermediate result, readback, return,
shared-bank, safety, event-match or transition-preservation premise is added.

Every Step has exact priority: terminal flags freeze first; nonpositive fuel
stops without event/tick/charge; actual IP plus current-bank operand tags
activate the successful instruction; otherwise the explicit profile diagnostic
arm is retained. The successful five operations update actual destinations;
RETURN reads actual current slot5, appends the invocation-return event and
holds its terminal IP. Actual source ordinals, target PCs, types, operands
and destinations come only from the independently admitted selected terms.

All mandatory roots remain required: run-exists, run-unique, seven prefixes,
six readiness and event families, ordered output, Unicode bi-implication,
initialized/older-bank and history frames, exact fuels0..5, returned freezing,
eight numeric and background-map run witnesses, run-complete and six
fuel-complete existential run theorems. No definition-conditioned subroot or
successful fragment replaces existence/uniqueness/completion or joint coverage.

## Compact construction method

- Root-first `lookup` reads through actual current puts; tuple/state projection
  transports a definition before extracting its field. Untouched state fields
  and untaken branches are not expanded first. Computed keys (notably previous
  count) are normalized with equality proofs before lookup. Unknown key
  relations remain opaque, not assumed NE: this preserves slot0 in bank-initial
  frames without splitting an arbitrary Nat. Explicit NE premises orient the
  exterior frames, including all initialization writes for bank-older.
- Every normalization has typed equality evidence. Context-indexed memo entries
  reuse those results, separate from claim-cache keys; they carry no checked
  authority. Shared cache/vector, work, arena and node limits are unchanged.
- Activation proofs use the actual terminal OR, fuel order, IP equality and
  right-associated tag readiness. Bounded Boolean proof templates use only
  `andI`, `orL/orR`, implication, actual disjunction elimination and substitution.
  They do not split arbitrary input Bools. Literal control metadata selects
  closed `eval` candidates; the independent kernel checks every such fact.
- Positive compatible fuel bounds use coefficient1/nonnegative literal slack
  with `lin`; complementary order plus a locally assumed opposite order gives
  a negative-constant contradiction. No ordered inequality becomes equality.
  Closed nonnegative fuel subtraction and literal `uint(word(...))` bridges
  emit explicit closed equality `eval` candidates, retaining Phi(i)'s original
  syntax whenever fuel is symbolic. No input-dependent Word32 operation is
  evaluated by a local scalar interpreter.
- The Bool event codec `ite(result,z(1),z(0))` remains symbolic when needed.
  Source/target codec agreement follows from actual value normalization, not
  an arbitrary Bool truth split. SiteMap is the actual finite put chain;
  only its site field is used by the six-field event Match. Older histories
  are not globally related. Predicate equivalence transports the executed
  output fact into the independent numeric-range predicate and back.
- Uniqueness works from the two actual Defs. Whole-Step functional congruence
  replaces all occurrences of an already proved previous-state equality in
  one typed substitution where possible, rather than emitting a separate
  chain for every repeated field occurrence. It treats diagnostic branches
  by congruence too, without assuming successful activation.
- Existence/completion use the exact nested state binders. For each fresh
  state, extract its actual defining RHS and reject dependence on any fresh
  current/future state. Prove the remaining body with that local definition,
  construct its defining singleton existential with `refl`/`someI`, introduce
  the required existential in the branch and close using `someE`. Every
  definition is thereby discharged. Earlier states stay named; fourteen
  fully unrolled state witnesses are not copied into every later expression.
  No Def is added to the principal run-complete/fuel-complete H.

Only installed standard rules are emitted; no new inference, unrestricted
Int/Nat equality partition, circular citation, guessed execution arm, hidden
premise or omitted root is a workaround. Unsupported shapes/capacity stop the
whole package. The separate kernel must check every exact root/context/type,
substitution, linear certificate, existential scope and final root closure.

## Resource and admission gates (unvalidated)

Limits are unchanged: ordinary records4MiB, 4096 selected roots, 32768 proof
nodes, bounded native heap, syntax/depth/work and temporary arena. Normalization
memo keys share existing bounded bookkeeping, not a larger cap. Construction
limits are refusal guards, not measured performance/allocation guarantees.

The first public file combines run-exists (D7/H0, fourteen state binders) with
run-unique (D35/H2, two full Defs) and two prefix roots. This is a concrete
capacity hotspot: their different domains/hypotheses prevent general DAG
sharing across those roots, and repeated full contextual claims are large.
Uniform substitutions and compact existential closure reduce duplication,
but **actual** byte/node/arena/time use must be measured by the owner. Four
roots per fragment is not a fit guarantee. Any remaining overflow refuses;
there is no cap increase, truncation or private splitting. If further
fragmentation is needed, the independent emitter must preserve the identical
formulas, full admission bindings and global consecutive coverage itself.

The independent interface is
`concrete_run_obligations emit|check compiler.trc CODE DIR`, plus `controls`.
Run it against original source base
`6080ea2d874b780df47a1633ca994de011b37029`, never scratch's replacement host
manifest. Its admitted P33 decoding/P59 event conventions/P96-compatible
packaging must validate whole original parts/manifest and separately supplied
whole TCODE before pilot selection. No supplied site table, digest-only gate,
sampling or reconstruction fallback is accepted. This proof producer does
not inspect/copy the separate independent implementation or grant credit to
other functions. All role/source/profile/fragment/tool pins remain external
admission requirements, not established by package binding alone.

Physical representation, raw Boolean canonicality, memory/pointer/grant
validity, provenance, native/ISA behavior, caller behavior, global progress
and whole-state safety stay open. Event field4 is invocation-returned, not
whole-program halt or an arbitrary caller/stack claim.

## Build and independent replay (owner-run)

Copy the exact manifest-selected source closure to fresh private build scratch,
and this manifest only to scratch `bootstrap/host/tools.trc`. Source paths
remain quoted as the host requires. Freeze trusted startup, sources,
manifest and settings. Use absolute startup/product paths, with independently
bound **program-specific** INPUT_PIN values, not product hashes or Git HEAD:

```powershell
& $Start build concrete_run_candidate $Candidate
& $Start check concrete_run_candidate $Candidate $CandidateInputPin
& $Start build concrete_run_candidate_controls $Controls
& $Start check concrete_run_candidate_controls $Controls $ControlsInputPin
```

Check every exit immediately; source/manifest edits invalidate previous pins.
After independent admission, use each approved fragment's actual exact problem
and goals paths (do not hand-bind a fragment to the aggregate problem):

```powershell
& $Controls $Problem $Goals
& $Candidate $Problem $Goals $Out
& $Checker derivation (Join-Path $Out 'problem.trc') (Join-Path $Out 'goals.trc') (Join-Path $Out 'derivation.trc')
```

The CLI is `concrete_run_candidate PROBLEM GOALS NEW_DIRECTORY`; controls take
PROBLEM GOALS only. Inputs are borrowed immutable byte buffers. Output package
owns independent copies of exact received problem/goals and the canonical
new derivation. Nil-drop is permitted; a nonnil package is consumed once.
Final goals and problem references bind exact received bytes/counts/digests.
New proof records have minimal quoting, sorted keys, single spaces, UTF8,
no BOM/final LF; stdout LF is framing, not a hashed object. No protected
wiring, installation or release changes. Shared constructors have no proven
strong recoverable-OOM guarantee: stop after resource failure. Fatal host
writes can bypass ordinary cleanup; no extra hostile path-race protection.

Controls repeat five full packages, audit received root count/order/IDs and
root ranges, exercise mutation/drop and input ownership, and expect seven
refusals: missing library input, malformed compact problem, unsupported local
strategy and four deterministic pseudo-random goal-byte binding mutations.
They require exit0 and `trame.proof-generation-test/1`, calls12, packages5,
refusals7, status passed, released~. These are transport/lifecycle checks,
not inference validation, OOM recovery, leak measurement or fault injection.
The candidate receipt is only status candidate/released~. Require exact
separate result
`!1 (format trame.derivation-result/1 released ~ status checked)` **and exit0**.

Replay **every** mandatory fragment and join complete coverage. Preserve
input/product/tool identities, commands/settings, raw stdout/stderr,
start/end, failures, byte/node/arena counts and isolated timings. Independently
mutate actual IP/tag/read-after-put, operand/destination, event codec/site/
clock/order/fuel, output/frame, definition/binder/existence/uniqueness,
fragment/root/binding and rule-premise fields. Missing/disconnected nodes
must not pass. Exercise CLI refusal, retained sentinels in existing outputs,
oversized/unreadable inputs, denied parents and file/stdout zero/error/
invalid-count writes and flush/close failures (including final stdout flush).
Positive short writes must complete; missing injection coverage stays pending.
Partial files in a newly created private directory have no authority.

No builds, controls, obligation-tool execution or checker replay were run by
this task. No complete-run, resource-fit or pilot-success verdict is claimed.

## Retained P114-02 diagnostic design (before compression)

The owner reported P114-01 host builds/checks joined, fragment9's four roots
replayed, and every other fragment plus controls on fragment0 refused with
`compact node storage exceeds input bound`. This is integration evidence
relayed by the owner, not a local execution or an all-roots success verdict.
This diagnostic revision changes no theorem, rule, strategy decision, byte,
proof-node, arena, depth or work cap. All 56 roots remain mandatory.

`profile.trame` observes the same selector packaging sequence locally so a
caught failure can be inspected BEFORE the parsers/proof context are dropped.
The original read-only selector factories/serialization remain in use. Its
otherwise unused q[4] borrows the package's profile; controls that construct a
bare selector context have q[4]=nil and profiling is a no-op there. Package
ownership and canonical successful outputs/receipts are unchanged. Neither
stdout nor successful stderr receives profile output. An expected package
refusal in controls can also produce a profile: it is still a failure of that
individual package call, not a controls-pass verdict.

Each package has one fixed 3328-byte counter/ring block, three profile refs,
one caught-diagnostic ref, and a 64-byte goals SHA256 identity. No profile
allocations or generated terms occur in recursive proof hooks. The ring keeps
only the LAST32 samples, sampled on phase changes at observed boundaries or
at least 250000 more allocated arena nodes since the preceding sample. Calls
into shared helpers can jump over several thresholds: samples are boundary
observations, NOT an allocation trace or exact native stack/profiler. Counters
are diagnostic overhead; do not treat instrumented runtime as a benchmark.

On failure stderr lines prefixed `concrete-run-profile:` give:
- exact received goals SHA256 and byte count (shard identity), problem bytes;
- validated active root ID (first96 bytes), zero-based ordinal/root total;
  unselected root/unknown binder or not-yet-copied D/H/term is represented by `18446744073709551615`;
- named parsing/binding, claim-copy, construction, body-compaction, artifact,
  input-copy and FINAL serialization phases, distinctly;
- latest observed routine/operation, D/H sizes, arena term ID, local depth,
  peak observed depth, boundary count and last named-state binder inner count;
- actual current arena nodes/bound, emitted proof-node/root counts, remaining
  construction/value-work budgets, cache entries, arena chunk-ref capacity;
- retained input-parser offsets/counts/bounds where a parser is available;
- on this exact compact-node error, failing allocation class, original failure
  part/offset and, during construction, requested arena-node index (count+1);
- last32 chronological phase/high-water samples and their budget trajectory.

Arena count is allocated compact VALUE nodes, NOT derivation proof nodes,
bytes, live heap or post-prune reachable-node count. Shared parser helpers
can dispose their own partial parser before the outer catch; that phase is
still identified but an unavailable parser is not reconstructed. The last
operation names a call boundary containing potentially nested shared helper
allocations; it does not pretend to identify a specific intrinsic allocation
inside that helper. Binder inner count is the last observed existential
binding, not a fabricated complete active binder stack. Final serializedBytes
is zero unless final serialization completed. No expression terms, filenames,
machine paths or raw input records are printed.

Routine codes: 0 package/prepare boundary, 1 linear, 2 key-fact, 3 root-step, 4 normal/cache wrapper,
5 normal implementation, 6 prove, 7 congruent probe, 8 variable-pair probe,
9 uniform probe, 10 uniform-step, 11 congruence, 12 exists, 13 gate.
Operation codes: 0 routine entry; 1 lower; 2 shift (possibly enclosing a
substitution); 3 rebuild/replace; 4 proof emission/substitution/transitivity;
5 value/formula construction; 6 named-binding search; 7 existential subproof; 8 root claim copy/validation; 9 normalization-context materialization/cache-key serialization.
A compound source statement can contain multiple shared calls, so consult its
owned routine together with the operation and trajectory before changing code.

Raw stderr writes are short-write aware and best effort: zero/error/invalid
counts stop profile output without throwing or replacing the original failure.
The diagnostic attempt is separately caught; original failure fields/text are
restored (including the shared emergency object) before ordinary cleanup and
rethrow. A diagnostic error never authorizes proof success or a second run.
Shared factories still lack a strong recoverable-OOM guarantee; profiling does
not change that limitation. Package setup resource failures before the fixed
profile is allocated cannot themselves be profiled.

### Owner's next measurement / non-lossy options

Rebuild/check BOTH program-specific INPUT_PINs using the quoted manifest above;
re-run the identical problem/goals for the failed fragments (first fragment0)
and its controls, preserving exit/stdout/stderr, source/tool/input identities.
Keep fragment9 as a regression and replay its exact derivation independently.
Capture all profile lines plus the original refusal; do not change capacities
or goals. No build/test/project execution was performed by this diagnostic task.

Only after those measurements, possible non-lossy changes to investigate are
allocation-free structural probes (current congruence/uniform probes create
intermediate formula copies), small-context universally lifted lemmas with
explicit installed substitution/weakening steps, and earlier sharing of repeated
proof dependencies before full contextual sequent materialization. Final-body
pruning cannot recover an arena already exhausted by temporary/context copies.
A shared internal term representation would require a separately scoped design:
compact arena child/sibling links are mutable tree storage, not safely hash-consed
nodes. No compression/strategy change is implemented in this revision.
Independent finer consecutive-root shards may reduce cross-root accumulation,
but cannot by themselves fix a single root that exceeds the unchanged bound.
Any such single-root barrier remains OPEN and needs exact evidence before a
new independently selected obligation interface is considered. No goal is
omitted, weakened or credited by refusal.

## P114-03 current compression batch (owner replay pending)

The owner joined the exact diagnostic batch: fragment9 passed; the other
fragments reached the unchanged 8000000-value-node arena bound during proof
construction, not parsing or final serialization. Most failed at their first
root. Roughly 157..313 emitted proof nodes had consumed the arena while the
20M construction/value-work budgets remained mostly untouched. Representative
failure sites were root-step's selected-result wrapping (routine3/operation5),
congruence/substitution (11/4), linear fact emission (1/4) and gate proof (13/4).
These are relayed measurements, not new local executions. Independent singleton
registration alone cannot resolve the reported FIRST-root failures.

This batch stays inside P114 and leaves shared r_sel_emit/body and all imported
modules unchanged. It addresses actual unnecessary materialization and adds a
small-context proof cut, without changing selected formulas or adding premises:

1. `local_values.trame` uses two unsigned arena indices for INTERNAL reduction
   results (selected-term ID, proof-node ID), rather than deep-copying the
   selected term into every result pair. Each lookup checks its reference is
   within this package's still-live proof arena. These internal pairs never
   occur in derivation nodes/arguments or replace a subject term. Emitted
   claims still contain their full actual chapter12 terms and exact contexts.
   No linked compact child/sibling node is aliased or mutated to fake a DAG.
2. Memo queries stream the exact existing canonical `!1 [D H B]` bytes directly
   from the three existing terms. Equality probes stream `B=[eq A B]` without
   first allocating that equality or a copied sequent. Query depths remain the
   same as canonical serialization of an ordinary sequent. The normal-prefix
   namespace and claim-cache identities are unchanged; keys are not digest-only
   or truncated. Query buffers retain the same4MiB limit and caught cleanup.
3. Opaque terms without an actual contextual defining rewrite bypass normal
   memo materialization. Equality availability and uniform-substitution probes
   are read-only structural walks. Uniform matching checks EVERY occurrence,
   including equal-looking subtrees, and refuses binder crossing; it does not
   assert a theorem. Successful construction still supplies the exact typed
   substitution, and separate replay checks it. Existing exact equality cache
   facts remain usable even when outer constructors differ.
4. Local find/symmetry/transitivity preserve the existing installed proof
   templates but use the non-materializing query path; transitivity checks a
   prior exact result before reconstructing substitution terms. Imported
   constructors and inference admission are not replaced or edited.
5. `cuts.trame` proves repeated state-functional congruence using ONLY the two
   exact defining equations and, when needed, the already proved previous
   state equality. It builds a lemma with those two/three ordered local H
   entries, substitutes all matching previous-state occurrences at once,
   and discharges EVERY local H using installed impI. The H-empty lemma is
   explicitly weakened into the actual ambient context and specialized with
   the actual proofs via impE. D is unchanged and remains universally valued;
   no State/Bool valuation is sampled, no successful activation is assumed,
   and diagnostic/terminal arms remain inside the exact function template.
   An unsupported structural cut returns to the original congruence path,
   not a fabricated proof or a weaker root. Other goals use the same exact
   proof strategy with the copy-free internal representations/memo queries.

The bounded profiler remains active. Routine14 is the local equation cut;
operation10 is a direct memo query and operation11 a contextual equation cut.
The same fixed3328-byte block now also counts resultRefs, memoQueries,
matchVisits, equationCuts, opaqueNormal and queryBytesTotal. The last is total
successfully produced query bytes, NOT live heap or final certificate size.
No extra growing diagnostic record or counter allocation was introduced.
Controls add tiny non-inference construction checks for canonical query identity,
internal reference/evidence preservation, complete versus incomplete uniform
substitution, and exact D/H/B after a discharged two-equation cut. They do NOT
implement a checker/evaluator or establish inference validity. Package-call/
refusal counts remain the same; the extra checks make no package call. The
stdout schemas and normal failure exit path are unchanged.

Both original multi-root fragments and independently bound natural singletons
use the same nonempty received-root loop, exact IDs/order and binding checks.
No private goal splitting, re-registration, root dropping or hardcoded
singleton/arity/root-name dispatch was added. Controls still run the complete
received fragment and verify its exact ordered roots and ownership lifecycle.

### Frozen gates / next owner checks

Rebuild/check BOTH program-specific INPUT_PINs with the current quoted local
manifest (it now includes local_values and cuts). Re-run original fragment0,
a representative first-root failure (for example prefix-2), completion and
controls, then the entire mandatory set and natural singletons when supplied.
Retain fragment9 as a replay regression. Preserve exact raw stderr profiles,
exit/stdout, tool/input/source identities and actual final derivation bytes.
Require separate replay of ALL exact roots; generation is not proof admission.
The internal representation change especially requires root/term-binding,
canonical cache identity, unsupported-shape, repeated-call and ownership/drop
controls. Existing negative controls and admission checks remain mandatory.

No local builds, tests, project execution or independent checker inspections
were performed. Resource fit and successful replay remain OPEN. The evidence
so far establishes a temporary arena limit, NOT an unavoidable4MiB wire-size
limit. If the next batch reaches final serialization or one root still cannot
fit, report its exact phase/root/counters and actual checked construction size;
do not raise limits, alter the statement, assume a trace or credit a refusal.

## P114-04 current persistent-data probe (owner replay pending)

The joined P114-03 singleton batch checked11 of56 exact roots: 0,2,9,33..40.
The other45 refused at8000001 compact value nodes. In particular run-unique
completed its proof (269 nodes, one root) and failed during reachable-body
compaction. Prefix-1 still failed during proof construction (405 proof nodes),
as did fuel-complete-0 (381 nodes). Work caps remained mostly untouched.
Original fragment9 still replayed all four roots; the other13 original fragments
refused. These owner-relayed negatives remain evidence, not proof credit.

This revision takes the explicitly permitted P114-local immutable-data opt-in.
The local manifest substitutes `persistent_data.trame` for the read-only
recovery proof_values module FOR THESE TWO PROGRAMS ONLY. No shared source,
checker, inference rule, compiler, host, statement, admission or default wiring
is edited. This is a small data-construction interface, not a checker or
logical/machine evaluator. The existing shape/structural helpers are retained.

### Representation and mutation contract

The SAME compact arena, SAME64-byte node headers, SAME8M selected arena cap,
SAME20M work caps and SAME4MiB final output cap remain. There is no second arena,
extra proof capacity, reference notation on the wire or truncated term. A
record-free list can share its already published CHILD CHAIN in this one arena;
its copy has a fresh root header and its own sibling link. This removes recursive
copies across all existing generator factories, not just selected memo calls.

In the construction arena ONLY, node field16 (otherwise zero on constructed
proof values) holds private flags: 1=published child chain; 2=record in subtree;
4=borrowed published child header. Original input parser field16 continues to
mean source end and is NEVER modified: cross-arena input copies remain deep.
Canonical output/equality ignore private construction flags and expand every
full term normally. Original problem/goals bytes and digests remain untouched.

Publishing a record-free subtree seals descendants once and marks the immediate
child headers borrowed; already sealed subtrees need no repeated traversal.
An append to an OWNED root detaches its immediate child headers before changing
its sibling chain. Copy happens BEFORE detach/append, including self-append.
Mutation of a borrowed published child is an explicit unsupported refusal;
callers must copy a value before extending it. This prevents a read-through
alias from changing another published header. Existing generation callers use
fresh builders or copy-before-append; no read-only term is deliberately mutated.

Records and paths containing records do NOT share record headers, maps or their
mutable field chains. Copies rebuild these paths and their maps, while nested
record-free value lists can share. This preserves existing direct record-field
builders. String payloads are copied into distinct owning headers; maps are
owned once per record header. No payload handle is multiply owned, so ordinary
arena sweeping/drop remains in use. Sharing/sealing and detach work consumes
the existing value-work budget, rather than receiving an unmetered new cap.
The pre-existing lack of strong recoverable-OOM guarantees is unchanged.

The opt-in is intentionally local and fail-closed. It is not a general mutable
DAG API: raw writes to borrowed nodes are outside its supported construction
contract. No parser or inference consumer is taught new terms. All emitted
chapter12 formulas, sequents, node premises and root IDs remain ordinary data.
Final serializer expansion is still bounded and can refuse a genuinely large
certificate even when internal sharing makes construction fit.

### Controls and expected-refusal output

Controls add tiny data regressions for owned-root forks, nested published-value
preservation, unchanged canonical snapshot bytes, the borrowed-header guard,
pre-write self-append and independent record maps/field chains. These checks
are NOT semantic inference validation. They use the existing fixed cleanup
state and create no package calls or new expected rejection; receipt counts
remain calls12/packages5/refusals7. Existing query/substitution/local-cut and
full-package ownership/root-order checks remain.

Expected invalid-input package rejections in controls now use the same generator
with invalid-input profiling suppressed. Unexpected unsupported/resource or
internal failures still profile; normal candidate calls profile all failures.
The unsupported local-strategy control remains separately caught. Thus the
seven EXPECTED controls rejections do not write diagnostic stderr. No stdout
schema, error code or failure ownership is changed.

### Mathematical and remaining resource gates

No additional mathematical/rule barrier has yet been established by the
reported data: these failures are explicit capacity refusals, not failed
inference replays or impossibility proofs. Existence, uniqueness, all supporting
facts and completion still have to replay together. The original and exact
independently registered singleton inputs retain the same dispatch/binding;
there is no private splitting or root credit for failed generation.

This opt-in is a substantive representation change, NOT evidence of successful
replay or of fitting the final wire limit. Rebuild/check BOTH program-specific
INPUT_PINs from the current local manifest and probe singleton run-unique,
prefix-1 and fuel-complete-0, plus controls on a small checked singleton.
Keep original fragment9 and the previously checked singletons as regressions.
Preserve profiles, exact source/input/tool identities, exits and full products;
join jobs and replay each exact derivation independently. If construction fits
but final serialization reaches4MiB, retain that exact new evidence for a
further small-context/universally quantified proof-strategy batch. It would be
a limit of this construction, not an unconditional mathematical impossibility.
Do not raise any limit, drop goals or assume the desired trace.

No local builds, tests, project execution, peer work or independent checker
inspection were performed. Only the P114 folder was written; this probe remains
unvalidated until the owner runs the integrated checks.

## P114-05 current UNIQUENESS-only mathematical refactor (unvalidated)

The owner confirmed P114-04 still checked11/56 singletons and original four-root
fragment9. The representative uniqueness/prefix-1/fuel-complete-0 probes now
reached FINAL SERIALIZATION, with dramatic arena reduction, then exceeded the
unchanged wire grant. This is relayed evidence, not proof credit for those
three roots. No prefix, readiness, event, fuel or completion mathematics is
changed by the present batch.

`persistent_data.trame` remains permanently frozen READ-ONLY at SHA256:
`8164c4e290893ebf754e217bfe2848a7b1adc1cb93bd416070981eb0f33e88b4`.
No edit to that file, any imported shared module, independent checker, compiler,
host, selected problem/goals or other folder is part of this batch.

### Exact uniqueness construction

`uniqueness.trame` handles an exact ordered functional-definition shape, not a
root-name or presumed-success table. It accounts for every leaf of the two H
entries and every equality leaf of B. Paired variables must be distinct, within
the actual D, and have identical exact sorts. Definitions must retain their
received order and exact left sides. Each pair has either an IDENTICAL RHS or
an exact uniform substitution of one EARLIER pair through the whole RHS; all
occurrences must match, constants and other variables must be preserved, and
binder crossing is unsupported. Incomplete/reordered/mismatched definitions,
future dependencies and unmatched RHS changes refuse before proof emission.
The strategy bounds its finite template to32 pairs; the approved root has14.
All original statement/transport/work/arena/proof-node/wire limits are unchanged.

For pair i it emits an ordinary derivation of:

```text
A_i -> B_i -> Q_i                         identical RHS
A_i -> B_i -> Q_previous -> Q_i           exact earlier substitution
```

A_i/B_i are the ACTUAL received defining equations; Q_i is the ACTUAL received
paired-state equality. Only those two/three equations enter the small LOCAL H.
The earlier equality is a local assumption DISCHARGED into the implication,
not an assumed root result. A direct installed subst transports the defining
equation through the complete actual RHS. Equality symmetry/transitivity then
finish the head, and impI discharges every local assumption. In particular the
large original two-entry H is NOT used to obtain each local defining equation
and is NOT reintroduced after each step.

These local implications keep the actual D to avoid duplicating a large typed
function theorem through35 separate lifts per step. Their hypotheses are small;
the expensive full-root context is absent. They are proof nodes, not trusted
helper verdicts, and all their rules remain subject to independent replay.

One separate generic proof uses ONLY Boolean variables in D and a small H:
- balanced conjunction of the abstract local implications;
- first exact Def-shaped conjunction of abstract A leaves;
- second exact Def-shaped conjunction of abstract B leaves.

It obtains each Q head from the corresponding implications, the Def projections
and the already DERIVED earlier Q. It reconstructs B with its EXACT received
conjunction nesting and order, discharges all three assumptions, and closes all
Boolean variables with allI. There is no Bool case split or excluded-middle rule.

The Boolean quantifiers are ordered Q FIRST, then A, then B, so the small Q
formulas are substituted before the large defining equations. This reduces
intermediate formula sizes and structural-depth pressure. The closed generic
proof is lifted with explicit installed lift nodes into the actual D while
H=[]; allE supplies the actual Q/A/B formulas. Actual step implications are
bundled and applied once, yielding under H=[]:

```text
original H[0] -> original H[1] -> original B
```

ONLY THEN are the original hypotheses introduced: two weak nodes, their two
hyp nodes, and two impE nodes (at most six distinct full-root-H rows after
caching). Every local assumption is discharged; the final node's exact D/H/B
is checked structurally against the input. All helpers are included as ordinary
backward proof dependencies in the SAME emitted derivation; there is no theorem
citation across files or shortcut inference.

Root dispatch is unchanged for non-matching shapes. Original shards and natural
singletons still use their complete received ordered root lists and exact
binding. No root ID, source PC, function count or successful verdict is baked
into the strategy. Recognized but unsupported uniqueness shapes stop rather
than using a weakened statement. Other root families retain the prior strategy
and may still exceed the unchanged grant: uniqueness is the only mathematical
claim targeted by this implementation batch.

### Exact final-wire diagnostics

`wire.trame` is a compact-DATA encoding length counter, NOT a logical evaluator
or checker. After reachability pruning, it counts the fully expanded canonical
artifact, including the three-byte `!1 ` header and excluding any final LF.
It counts unsigned decimal widths, minimal atom quoting and every escape,
container delimiter and separator. Record key sorting cannot change this total;
the existing record builder/canonical serializer still enforce actual record
validity and ordering. Private sharing flags/IDs do not appear in the count.

The walk uses no output buffer, memo arena or growing diagnostic record. It
charges node/string-byte work to the existing value-work budget, preserves the
128-container bound and checks u64 size overflow. If counting cannot finish,
its exact flag remains0; it does not invent an exact size. The ordinary final
serializer still uses the SAME4MiB grant. On success, the counted byte length
must equal the actual encoded artifact length or generation fails internally.

The fixed profiler allocation is3360 bytes (the original32-sample ring is
unchanged, plus32 fixed bytes for wire metadata). No logical/resource cap is
raised. `concrete-run-profile: final-wire` reports:
- exact=1 only after complete counting;
- expectedBytes, including the compact header;
- retainedProofNodes, after pruning;
- expandedVisits and the unchanged grant.

Existing serializedBytes still means bytes actually returned by final
serialization; it remains0 on an overrun. Phase17 is final-wire-count; phase16
remains final-serialization. Routine15 is local uniqueness implication,16 its
Boolean template and17 final uniqueness composition. Operations12/13/14 denote
those stages; operation15 is canonical wire counting. These codes are not new
inference rules or claims.

### Controls and next owner probe

Existing full-package ownership, input mutation, independent backing storage,
root-order, repeat/drop and seven expected-refusal controls remain. Expected
invalid-input rejections stay quiet; unexpected failures still profile.

New data/construction controls exercise a two-pair Nat uniqueness chain, exact
final D/H/B and at most six full-context rows. The SAME planning code is checked
against missing/reordered definitions, changed RHS computation and future
instead of proved-earlier dependency; rejected plans must emit no proof nodes.
These four hostile SHAPE checks return decisions without additional generator
calls or thrown expected failures, so receipt counts remain12/5/7. They are not
an independent proof check.

Wire controls compare the counter with actual canonical encoding for quoting,
control-byte escapes, reordered record keys, booleans/null and maximum u64.
A tiny immutable tuple DAG is then expanded19 levels: its exact document size
is5242874 bytes, exceeding the unchanged grant, without writing or materializing
that large output. Its counter work consumes the existing20M control-arena
budget; no fixture/output file or larger cap is introduced.

Rebuild/check BOTH program-specific INPUT_PINs using the current quoted local
manifest. First generate and independently replay EXACT singleton s1
(run-unique), then run its full lifecycle/ownership controls if it fits. Retain
original fragment9 and a previously checked small singleton as regressions;
check original shard0 binding/root order without expecting its other, still
unrefactored roots to fit. Capture exact wire diagnostics for any refusal.
Require separate replay of every node and exact root before claiming success.

No local builds, tests, project execution, Git operations or peer work were
performed. Source/format inspection is not inference or performance validation.
No mathematical obstruction or certified4MiB proof bound is claimed; this batch
is frozen for the owner's representative uniqueness probe before further work.

## P114-06 current control step-summary batch (owner pilot pending)

The owner replayed P114-05 uniqueness twice at2657493 bytes, with kernel and
lifecycle success. The joined regression retained12/56 exact singleton roots
and all four roots/lifecycle in original fragment9; s0/s1/fragment9 controls
passed. Prefix-1 and ready-1 still measured6403616/6156538 encoded bytes.
These are owner-relayed results, not local executions by this task.

New files are ONLY `step_laws.trame` and `steps.trame`. Existing changes are
root dispatch in candidate, construction controls, the quoted local manifest
and this guide. Uniqueness, canonical wire diagnostics and all shared sources
are unchanged. Permanently frozen persistent_data remains READ-ONLY at:
`8164c4e290893ebf754e217bfe2848a7b1adc1cb93bd416070981eb0f33e88b4`.
No protected producer/checker/host/compiler or other folder is edited.

### Narrow scope and complete inputs

The new dispatch recognizes only sufficient-fuel control observations on a
source/target stage1..6 of the approved fixed-PC six-stage profile. It uses no
root names, candidate-supplied PCs or successful verdicts. The two H entries
remain the complete fourteen-equation Def and the actual `le(z(6),f)`.
Definitions must occupy the actual ordered fourteen fresh State variables,
with the same expanded State sort; both initializations and all six priority
updates per side are structurally accounted for. The actual entry/next PCs,
put keys, Cell tags and field constructors are read from those definitions.

Stage0 prefix/readiness deliberately retain the previously checked strategy.
All previously checked root families (including uniqueness) retain their old
routing. Other families, including output/value witnesses, events, frames and
principal completion, still use the prior strategy and remain OPEN where not
replayed. No value witness is newly claimed or privately converted to a
control goal. Original root lists and singleton binding/dispatch are unchanged.

The new observer grammar allows state control fields0,3,4,5,6,7,9 and canonical
Nat-key Cell-tag reads. It excludes output values, history and bare State
comparisons. It requires the two observed stages to correspond on both sides.
Unsupported recognized profile shapes fail closed; there is no dropped root,
statement change, new assumption, changed inference or widened resource cap.

### Summary and state law

For each state the generator constructs:

```text
Q_i = and C_i T_i
```

C_i is the exact balanced seven-field control conjunction (IP/count/fuel and
fault/returned/stopped/output-defined). T_i contains only known initialized
or written Cell tags. Uninitialized tag0 is NOT credited as Bool readiness.
Count/fuel keep their exact succ/nested-sub constructors. PC/flag carry and
updates follow the actual constructor fields; no arithmetic inequality is
silently turned into equality. Separate old banks/histories remain arbitrary
and unpaired.

`step_laws` rebuilds each local proof in a PROJECTED domain containing every
free variable of its actual premises and observation. It does not erase D on
a claimed node: all local assumptions are discharged, all used variables are
generalized by explicit allI, and the closed theorem is lifted/instantiated
back into the exact original D. Out-of-domain variables and binder crossing
are refusals. The final instantiated conditional formula must structurally
match its actual inputs/observation.

Initialization proves the whole observation on the explicit Init tuple under
H=[], then transports it once through the actual defining State equality.
Initial tag lookup crosses the complete ascending put chain with installed
lookup evidence; arbitrary background cells are not assumed ready.

An update first proves the THREE actual ite choices under only Q_previous and
sufficient fuel. The guard proofs establish terminal=false, positive remaining
fuel, exact IP and actual operand tags. The resulting equality must select the
ACTUAL syntactic success tuple, not a diagnostic or stopped tuple. No successful
activation is assumed as a root premise. The whole original Step expression,
including every unselected arm, remains in the defining equality/proof.

The observation is proved on that explicit success tuple under Q_previous,
then one checked subst transports the complete conjunction back to the next
State. This avoids separate guarded-Step expansion for every field. Demand
projection pulls only the HEAD of a read/put Cell before selecting its tag;
it never recursively normalizes the unobserved Bool payload or event history.
The ordinary constructor/projection/lookup rules still check all such terms.

This produces closed, typed implications:

```text
E_initial -> Q_initial
Q_previous -> sufficient_fuel -> E_next -> Q_next
```

Small local contexts and projected domains are used for their actual proof
nodes. These are ordinary derivations included in the SAME emitted proof DAG,
not helper verdicts or axioms. The postcondition is a checked substitution
template, not a newly quantified predicate/function sort. Nothing claims an
arbitrary history property survives put; unobserved fields are simply opaque.

### Filtered composition and observations

Only the needed prefix laws are generated. For the s3/s10 pilot this is two
initializations and two first-instruction transitions; later definitions stay
in the COMPLETE original Def but receive no unnecessary local proof expansion.
Control-summary construction also covers later stages by the same law, including
RETURN's bank/IP hold and returned/output-defined flags; no value evaluation is
added. Later stages may still refuse if exact replay or size does not fit.

A closed Boolean Horn proof composes these conditional summaries and a proved
observer `Q_source -> Q_target -> fuel -> original B`. It has at most30 Boolean
parameters (fewer than the already replayed uniqueness template). Actual small
summary/fuel/observer formulas are instantiated before the fourteen defining
equations. All unused Def leaves retain their exact positions and formulas.
The Boolean proof derives every used summary from the initial/previous head;
it never assumes a free successful result or splits an arbitrary Bool.

Only after obtaining `Def -> fuel -> original B` under H=[] are the ORIGINAL
hypotheses introduced by two weak, two hyp and two impE nodes. The final D/H/B
must match exactly. For prefix observations, the whole seven-field C_i block
is projected at once; readiness uses the derived flags/fuel/IP/tag facts.

### Controls, limits and next owner check

Existing full-package input binding, randomized byte mutation, exact root
order, independent storage, repeat/drop and expected-refusal controls remain.
Additional construction checks cover domain projection with an unused slot,
whole-predicate transport while an arbitrary Bool remains opaque, exact typed
read-after-put tag observation, and the supported three-level priority shape.
Out-of-domain/binder scopes and replaced terminal/non-readiness conditions
must refuse without emitting proof nodes. These are internal shape/data checks,
not an independent inference checker or new expected generator exceptions;
legacy receipt counts remain12/5/7 and expected refusals remain quiet.

The immutable-data module and all arena/proof-node/depth/work/final-wire grants
remain unchanged. Existing bounded profiles and exact final-wire counts remain
active. Routine18 identifies projected initialization,19 successful-arm proof,
20 whole-state observation transport,21 final observer,22 Boolean Horn assembly
and23 final original-context application. No new growing diagnostic record or
capacity is introduced.

Rebuild/check BOTH program-specific INPUT_PINs with the current quoted manifest.
First generate/replay exact s3 (prefix-1) and s10 (ready-1), then their lifecycle
controls. Retain all12 checked singletons and original fragment9 as regressions.
If the pilot fits, check the later prefix/readiness stages produced by the same
control law. Preserve exact wire/retained-node/work diagnostics for every
refusal; generation remains candidate status, never admission.

LIVE VALUES for s41/s48 are intentionally deferred until this pilot is replayed.
They require proved current-bank Cell payload observations and the final
output=P(x) equality, followed by literal-input substitution and closed eval
candidates. Neither those value facts nor event/frame/completion goals are
assumed or closed by this control-only batch.

No local builds, tests, project execution, Git operations or peer work were
performed. LF/no-BOM source inspection is not validation. This is a narrow
frozen control-law batch for the owner's s3/s10 probe, with no claimed fit or
successful replay of its new roots.

## P114-07 narrow freeze: live tags for prefix-6 / ready-5

Owner P114-06 replay evidence: 21/56 exact singleton roots passed, including
prefix-0..5 and ready-0..4, plus original four-root fragment9 and its controls.
The remaining two control roots failed final-wire grants: prefix-6 was
4,970,286 bytes / 2,565 retained nodes; ready-5 was 4,289,754 bytes / 2,258 nodes.
Those are owner measurements of the PREVIOUS frozen implementation, not results
for this change. All remaining root families and original aggregates stay
mandatory, and those failures remain unresolved pending replay.

This narrow batch changes only steps.trame, controls.trame and this guide. No
new filenames or manifest dependencies. persistent_data.trame remains strictly
frozen, read-only and unmodified.

The control-summary planner now retains a tag observation only when its key is
used by a remaining actual readiness expression through the requested horizon,
or by the actual endpoint conclusion. It scans structural subterms, not only
conjunction leaves, so an endpoint tag in reversed equality is not lost. An
endpoint key remains live across earlier steps where its tag already exists;
it is not matched only against the earlier state variable. All future Step
priority/readiness shapes are validated FIRST. The independent
full definitions are never rewritten, deleted or filtered. Fuel, all seven
control observations, original goal and original root hypotheses are unchanged.

For this pilot, once slot0's final comparison is complete its tag is dead;
comparison intermediates die after their actual Boolean consumer; after RETURN
no tag is needed by prefix-6. At ready-5 the actual slot5 tag remains live.
No slot number is baked into this selection: uses come from each received
side's own typed readiness/conclusion terms. This reduces postcondition size
and proof work, not the statements or premises accepted by the checker.

The filtered postconditions are INTERNAL helper conclusions. Every remaining
readback/tag fact and each transport is still derived with the same installed
lookup/projection/substitution rules. Their complete small-context derivations,
Horn composition and application to the complete original Def remain emitted.
An insufficient filtered summary must fail proof construction; it is not a
successful assertion, cached verdict or stronger accepted root assumption.
The endpoint observer still has to prove the complete, unchanged original B.

New data-only controls cover a future readiness use, a dead tag, an endpoint
reverse-equality use, endpoint persistence through an earlier step, a
no-remaining-use endpoint, and absence of proof-node
emission during liveness planning. Existing hostile binding, lifecycle,
ownership, quiet expected-refusal and exact wire diagnostics remain unchanged;
receipt counts, arena/work/node/final-byte grants are not increased.

Rebuild/check BOTH existing program-specific INPUT_PINs. First generate and
independently replay exact P132 singleton s8 (prefix-6) and s14 (ready-5), then
run their lifecycle controls. Preserve all21 previous singleton passes and
original P113 fragment9 as regressions; original aggregate fragments remain
required separately. Retain the exact final-wire, retained-node and work
profiles. Expected direction is fewer live tag proofs and smaller helper
formulas, but no new measured byte/node result or replay success is claimed.

Live Bool payload construction, witnesses s41/s48 and ordered events/outputs
are deliberately NOT changed in this pilot freeze. They need a subsequent
proved value-observation layer, not a local evaluator or free payload premise.
No local builds, tests, project execution, Git operations or peer work were run.
Writer released after this narrow freeze for the owner's representative probe.
