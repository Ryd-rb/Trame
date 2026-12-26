# Wide memory candidate (P143)

Untrusted ordinary Trame `!s2` construction, owned only in this directory.
Compiler base: `6080ea2d874b780df47a1633ca994de011b37029`. Earlier producers,
protected sources, independent generators/checkers and host wiring are untouched.
No author builds/tests, project-code execution or replay. Status is **candidate**,
not checked/released; earlier replay is not proof authority for this packet.

## Interface and pending exact inputs

```text
wide_memory_candidate PROBLEM GOALS NEW_DIRECTORY
wide_memory_candidate_controls PROBLEM GOALS
```

Library `r_wmc_package(c,problem_raw,goals_raw)` returns owned refs[3]: exact
unchanged problem bytes, exact unchanged goal bytes, canonical compact derivation
without final LF. Drop once using `r_wmc_package_drop` (nil allowed). Inputs are
borrowed; outputs do not borrow the proof arena. CLI requires a fresh directory,
rechecks both input identities/bytes and requires successful write/flush/close.
Use frozen files and a privately controlled parent. Partial outputs confer no
credit; concurrent path replacement is not defended.

Exactly one received root per package; goal AND problem shards <=128 KiB;
derivation <=4 MiB. All ordered roles are retained without folding/filtering.
The final goals Artifact binds received bytes; derivation binds actual original
problem bytes. Constructed D/H/B must match literally. Existing 32,768 proof-node,
8M proof-value arena, work/context/depth and integer limits are unchanged. No
emission adapter or registration-cap increase is used. Final pruning retains
precisely root transitive closure. Unsupported/resources mean unresolved, not
impossibility. General recoverable-OOM cleanup of imported temporaries is unproved.

**Public-record refreeze:** the exact 93 public P142 goal records (0..92) have
now been inspected read-only: load/store byte and aggregate/denial roots for
widths8/4/2, four envelopes per width, then cut0..40. The largest supplied goal
is 128846 bytes, within the unchanged 128 KiB cap. No statement or received file
was edited; no proof logic change was required by the inspected shapes. Problem
records and mandatory inventory/application index remain coordinator-authenticated
runtime inputs and were not inspected here. No selected coverage or replay is
claimed. All selected singletons, including untouched OPEN residuals, must be
attempted and independently replayed exactly. No ID has a special verdict route.
Complete source/CODE inventory, signed/unsigned classes, cold sites, substitutions
and the existing 1024-file registration route remain the independent generator/
compare's responsibility. No 66/95 census is used.

Public P142 scope: actual LOAD31/STORE32 widths2/4/8 retain exact P52 D/H plus
SOURCE success or denial only. Positional roots compare the full ordered observed
bytes and separate contributions `256^i*uint(byte)`; STORE also checks guarded
initialization writes. Aggregates additionally conclude Dt. Target outcomes are
derived, never added to H. Cut factors have explicit prior conditions and first
negation with arbitrary tail. Generic envelope inputs include paired packets,
guards/reasons/paid/OS/done, both active, mapped sites and paired opcode, never
FS=FT. Those factor premises are not inserted into actual memory judgments.

## New proof preparation

The quoted-path manifest imports [P121](../memory_event_candidate/README.md), P01
factories and the existing producer-side offset/map helper closure READ-ONLY.
No oracle, inference checker, independent generator, machine interpreter or old
certificate is linked. Heavy proof modules are not copied; only small transport/
CLI/lifecycle adapters are local. Every used inference is generated anew and
must pass the separate installed kernel.

`prepare.trame` follows the requested component of a literal observation tuple,
then actual guarded update spines, stopping at an identical hit key. It proposes
actual proofs of `not(eq(BASE+i,BASE+j))` for distinct canonical literal offsets
on the SAME Int base. Imported `r_msc_different` uses equality/substitution and
lin under a discharged equality assumption: no alias exclusion is assumed and
paired inequalities never become an equality. Unsupported key shapes yield no
invented fact. Int key separation does NOT establish physical nonwrapping.

Proved negative-key indices enter the exact D/H-scoped fact memo. Ordinary
branch/proj/lookup/subst nodes can then traverse later writes and reach each
actual byte. Guards are proved from received facts when available, never chosen
by an evaluator. The original root/H are unchanged. Preparation does not cross
all/some binders under the outer D; any missing bound-context proof still refuses
the FULL unchanged quantified root. Low-level r_wmc_prove requires scoped q
metadata; the public package API installs/cleans it.

Ordered packet and separately constructed LE-sum equality use positional
congruence from actual byte readbacks/input correlations. There is no inference
from equal packed Ints to equal bytes, packing injectivity or signed/wide decoding.
Symbolic Int cancellation is not an equality rule of lin: an unavailable exact
arithmetic-equality bridge must remain unresolved, not be replaced by two le.

## Aggregate compression refreeze (unrun)

The coordinator reported 91/93 exact kernel replays for the preceding packet;
only load8/store8 aggregate construction exhausted the 8M arena, with substantial
work remaining. That evidence is NOT a replay of this changed packet. All 93
received singleton statements, order, assumptions and caps remain unchanged.

`cuts.trame` factors aligned ordered byte packets and little-endian expressions
using small symbolic congruence lemmas. Every differing Word8 pair is first
proved in the ORIGINAL D/H from actual guarded readbacks and input correlations.
A separate lemma uses fresh Map Int Word8 parameters for common non-variable
read maps, and one balanced conjunction of explicit byte-pair equalities.
Ordinary congruence via subst proves the packet/sum equality in that context.
The single temporary conjunction is discharged with impI, all map parameters
with allI. The result is weakened into original H one appended hypothesis per node,
then instantiated oldest-first by
allE with the actual map terms and applied by one impE to the balanced andI
combination of already-proved byte equalities. Exact reconstructed premises/conclusion are compared structurally.
No temporary hypothesis survives in a received root. No equality is inferred
from integer bounds, an external theorem reference, packet/Int injectivity or
assumed target success. Only aligned add/mul/uint and ordered byte tuples enter
this bounded strategy (at most16 differing pairs and32 map parameters);
unsupported shapes retain
the earlier ordinary proof search/refusal path. Leading guarded payloads use
proved branch equalities, not a chosen outcome. Imported scoped caches reuse
identical actual readbacks and symbolic lemmas. No special ID or verdict route
was added. New failure sites are wide.cut-readbacks / wide.cut-symbolic /
wide.cut-instantiate-maps; the existing actual arena/work counters remain unchanged.

Only this directory's quoted manifest substitutes the immutable P114 factory
`../concrete_run_candidate/persistent_data.trame`, SHA256
`8164c4e290893ebf754e217bfe2848a7b1adc1cb93bd416070981eb0f33e88b4`.
It replaces proof_values, not the parser, checker, grammar or serialization.
No P114 file or shared import was edited. This is a producer-owned in-memory
record-free child-chain sharing representation, not a proof/inference rule or
wire reference. Copies own their root headers; append detaches immediate child
headers; a borrowed published child refuses mutation. Cross-arena parsed inputs
remain deep copies and original parser source offsets are not private flags.
Records containing mutable field maps retain independent deep copies. The same
arena,8M node cap, work caps,32,768 proof-node cap and fully expanded4MiB wire
cap apply; sharing does not authorize an oversized serialized certificate.

Read-only closure audit found direct proof-value node mutations only at fresh
record/key/scalar construction in the existing factory; imported proof builders
append to fresh/copied owning lists, not borrowed r_p_at children. The local
builders follow that contract too. This static audit is not runtime validation.
New local hostile ownership controls exercise published/nested forks, unchanged
canonical snapshots, exact borrowed-header refusal, self-append pre-write
snapshotting, and independent record field maps/chains. A contribution corrupted
by +1 is a separate required rejection control. Existing binding/lifecycle
controls, randomizedBindings32 and successful stdout are unchanged.

Coordinator next checks: reconstruct/check BOTH program-specific INPUT_PINs;
pilot exact s8,s22,s52 plus controls, then regenerate ALL93 packages and replay
every selected singleton. Preserve unexpected diagnostic failures; do not treat
a prior packet's91 checks or lifecycle result as validation of this refreeze.

## Retained wire profiling refreeze (-03, unrun)

Coordinator -02 evidence: both programs admitted; s52 and controls passed.
Both aggregate roots constructed fully below the existing arena/work limits,
but the ordinary canonical serializer refused its unchanged4MiB byte grant.
This -03 batch changes ONLY retained-wire instrumentation/package plumbing and
this documentation; it does not change proof search, congruence cuts, controls,
received statements, output grammar or budgets. Compression is deferred until
the dominant retained field/rule is measured, not guessed from arena size.

`serialization.trame` counts the exact canonical byte length of the ALREADY
pruned/remapped ordinary derivation, including the three-byte `!1 ` prefix and
no trailing LF. It counts shortest atom quoting/escapes, decimal unsigneds,
scalar literals, container delimiters and separators; record key order changes
no length. It neither evaluates logical expressions nor constructs/checks a
proof. Its temporary scalar memo is indexed by the frozen existing arena IDs
and costs at most8*(used arena nodes+1) bytes; it creates no proof-value nodes.
Each newly counted value spends the existing selector work grant. Temporary
memo/stats allocations are owned by the package state and dropped on both
success and failure. The ordinary bounded serializer is still authoritative:
no oversized serialized record is stored, streamed or admitted. Successful
serialization additionally must agree with the measured length exactly.

Only an UNEXPECTED failure after completed counting emits the additional bounded
`trame.wide-memory-wire-diagnostic/1` stderr record. It contains numeric totals:
full document, retained node rows, D/H/B, arguments, rule atoms, premises, other
container/metadata overhead, kept-node count and largest row/conclusion sizes
with retained ordinals. Field totals include each field's own delimiters; row
and document overhead remain separate. Counts measure expanded canonical bytes,
not backing allocation or an estimate. No proof term, value, path, oversized
record or new claimed theorem is printed. Expected-negative controls stay quiet;
success stdout and existing failures/diagnostics are preserved.

`rule-totals` rows are `[code count rowBytes DBytes HBytes BBytes argsBytes]`:
0=hyp,1=weak,2=allE,3=allI,4=impE,5=impI,6=subst,7=lookup,8=branch,
9=andI,10=andL,11=andR,12=refl,13=proj,14=lin,15=other.
The counter does not increase any grant or authenticate executable provenance.
Next: coordinator rebuild/admit both programs, rerun s8/s22 for retained-wire
measurements and s52/controls as regressions; use those exact measurements to
authorize one narrowly targeted proof-compression batch, then replay all93.
No author build/test or project-code execution was performed for this refreeze.

## Map-parametric compression refreeze (-04, unrun)

Coordinator -03 measured the exact retained load8/store8 certificates as
6,991,074 / 6,026,787 bytes. Large allE and impE conclusions dominated;
s52 and controls passed. Those measurements apply to -03, not this packet.
This batch changes only cuts.trame and this explanation. Retained-wire profiling,
persistent factory, all controls, full root statements and grants stay intact.

The previous cut generalized each byte separately and kept eight curried
readback assumptions. Repeated allE/impE conclusions therefore repeated most of
the large guarded read forest many times. The revised cut generalizes the common
non-variable MAP beneath byte reads instead. Actual byte equalities are still
proved first in the original D/H. The generic lemma retains the original D
(lifted for its fresh maps), reads those maps at the original literal-offset keys,
and has ONE balanced conjunction of its actual byte-pair equality schemas as H.
The ordinary congruence proof is followed by one impI, map allI, single-append weak chains,
map allE and one impE. The latter premise is an explicit balanced andI proof of
all original byte equalities, not a supplied assumption or cited external root.
Each instantiated premise and final equality must reconstruct literally.

There is no byte tuple witness substituted once per projection: that would
replicate the entire tuple in every get and fail to solve the measured problem.
Only shared non-variable Int-to-Word8 maps are abstracted, with exact sort checks;
existing compact map/offset/input variables remain in D with correct lifting.
The normal actual aggregate leaf has one or two such maps, rather than sixteen
separate byte instantiations. No alias, success, codec or map equality premise
is added to the received goal; functional reads remain ordinary kernel terms.
Templates do not traverse binders. A missing constructible pair proof still
refuses the whole root. No conclusion, H or residual is weakened or skipped.

Next coordinator check: freshly reconstruct/admit both programs, pilot exact
s8/s22 with retained-wire measurements plus s52/controls, then all93 exact
singletons and independent kernel replays. Whether the revised closure fits
4MiB and replays remains unverified until that check. No author build/test or
project-code execution was performed; no files outside this directory changed.

## Exact weakening and grouped separation refreeze (-05, unrun)

Coordinator -04 reported s8=4,239,093 bytes (44,789 above the unchanged cap),
s22=3,883,428 bytes, and a real kernel rejection: proof.context, because the
local cut emitter attempted to weaken from empty H to all original assumptions
in one node. That was INVALID. Construction/lifecycle success was not proof
acceptance; -04 must not be credited as a checked aggregate certificate.

The local cut now calls the existing r_msc_weaken producer helper: start with
an empty-H theorem, copy the exact next H prefix, append exactly ONE original
hypothesis, emit weak, and repeat. No weak is emitted for an empty suffix.
Its D and B remain unchanged. No implied multiweak or checker relaxation exists.
The selected imported weak emitters were reviewed read-only: selector reuse and
byte/domain weakening already loop over individual prefixes; the refutation/
implication branches append one local hypothesis per step. No shared file was
changed. All owned weakening sites now use the same single-append helper.

To pay the measured wire cost rather than raising a grant, literal-offset key
separations are factored independently of the large received H. The unchanged
r_msc_different factory uses no original H fact: it recognizes SAME Int base and
distinct canonical literal offsets, appends the temporary key equality, derives
ordered contradictions by lin/subst, then discharges it by impI. These same
proofs are now constructed under original D and EMPTY H. Preparation collects
unique resulting proof nodes. One balanced andI conjunction is then transported
into the original H using the exact single-append weak chain, and ordinary
andL/andR derive each scoped negative-key fact for memo/readback use. These are
DERIVED facts, never new received hypotheses. An unsupported key shape supplies
nothing. There is no equality-from-bounds rule, physical alias exclusion,
nonwrapping claim or theorem import. The actual statement/D/H/B are untouched.

This targets the measured1.9MiB of repeated H and uses source evidence that the
key factory's derivation does not depend on it. It avoids keeping original H on
every local equality/substitution/linear separation step, without discarding any
required literal-key proof. All closed group members remain real predecessors;
final ordinary closure pruning still retains every used predecessor exactly.
New failure site: wide.separations-close. Existing wire counters remain intact.

Controls add width8 full readbacks/packet/LE under TWO consistent, non-output
hypotheses, exercising a nonempty weakening suffix; a wrong-byte variant under
the same consistent H must refuse. No checker is implemented in controls;
independent replay must still validate every emitted node, including each weak.
Existing ownership, corrupt-contribution, binding, lifecycle and randomized32
controls/stdout are preserved. No author build/test or project code was run.
Next: rebuild/admit both programs, exact s8/s22 generation AND kernel replay,
s52/controls regression, then every one of the93 selected singleton replays.
Both wire fit and proof validity of -05 remain unverified until those checks.

## Separation lookup reuse refreeze (-06, unrun)

Coordinator -05 measured s8/s22 selector-work exhaustion before serialization,
with roughly52k/48k diagnostic marks and substantial proof-value work/arena
remaining; s52 and lifecycle passed. The old grouped-fact publisher had inserted
all derived negative key equalities into the GENERAL facts list. The imported
contradiction-first search then considered each such negative as a possible
contradiction and recursively tried its structurally different key equality.
That publication was unnecessary for lookup and created the measured speculation.

This batch changes only prepare.trame and this explanation. The grouped empty-H
proofs and exact one-hypothesis weak chains remain. After transport, a direct
recursive andL/andR construction projects the actual negative-key leaves. Each
projected node's literal D/H is compared with the requested original D/H before
publication; only a negative-equality leaf is admitted by this producer path.
Its exact B and emitted node index enter the existing kind2 memo under that
same D/H. There is NO addition to the general facts list, no structural equality
search to recover a proved separation, and no fabricated theorem or permission.
The ordinary lookup constructor's known-negative demand retrieves this scoped
proof directly. The memo is only a construction cache of actual predecessor
nodes; the independent kernel still checks every inference and root normally.

New bounded site wide.separation-leaf identifies transport/memo publication;
all retained-wire counters and other failure profiles stay intact. Received
D/H/B, literal-key proofs, rules, control meanings, grants and93 attempted roots
are unchanged. No source/checker/host/shared import or other directory was edited.
No author build/test or project code was executed. Next coordinator check:
fresh admission, s8/s22 exact generation AND replay with timing/wire evidence,
s52/controls regression, then all93 selected roots. No -06 success is claimed.

## Controls and diagnostics (unrun)

Control terms quantify arbitrary Map Int Word8, Int base and independent Word8
inputs at widths2/4/8. They assert every readback across the complete put chain,
the ordered packet and separately constructed LE sum. These are symbolic
mathematical controls, not finite byte samples or machine executions. A denied
width8 update freezes the map; substituting the wrong final byte must refuse.
Unrelated maps and bare false must refuse too.

Lifecycle controls build twice, compare all package bytes, dispose/reconstruct
state, retain inputs, reject malformed/missing bindings and exercise 32 seeded
stale-binding mutations. Expected invalid-input failures are quiet. Unsupported
negatives must match native unsupported AND the exact construction-unresolved
reason; resource/IO/internal and unexpected failures keep diagnostics and are
rethrown. Stdout remains candidate-only. Separately check missing CLI args/files
and an existing destination, preserving it.

Imported bounded failure-only diagnostics retain goal/cut ID, stage/site, D/H,
depth, proof/work/arena data and unresolved-leaf operator tags. New sites are
wide.read-spine / wide.key-separation. No terms, runtime values or personal paths
are dumped. No post-construction timing or diagnostic execution is claimed.

## Owner replay

Copy the complete manifest-selected closure to private scratch and place this
manifest at scratch bootstrap/host/tools.trc; never edit protected wiring. Use
separately admitted absolute startup/checker paths. Each program needs its OWN
independently bound source INPUT_PIN from its build receipt, not its product hash
or the other program's pin.

```powershell
& $Start build wide_memory_candidate $Candidate
& $Start check wide_memory_candidate $Candidate $CandidateInputPin
& $Start build wide_memory_candidate_controls $Controls
& $Start check wide_memory_candidate_controls $Controls $ControlsInputPin
& $Controls $Problem $Goals
& $Candidate $Problem $Goals $NewDirectory
& $Checker derivation "$NewDirectory/problem.trc" "$NewDirectory/goals.trc" "$NewDirectory/derivation.trc"
```

Check every exit before dependent commands. Independently generate/compare the
complete exact P142 bundle, then attempt ALL mandatory singleton pairs in order,
including application/residual roots. Never substitute an equivalent human
formula. Require kernel exit0, trame.derivation-result/1, checked, released ~.
Retain exact bytes/digests, pins, commands and failures. Candidate construction
alone is not proof acceptance. Kernel negatives should alter a later key, byte
position/order/value, contribution coefficient, denial update, cut/tail, site,
clock, prior-F selection, premise or dependency. Missing/reordered inventory,
shards, applications or residuals must fail independent bundle comparison.

## Explicit open joins

Factor replay alone does not close actual substitutions/applications or H10.
Signed/unsigned value decoding, canonical wide encoding/injectivity, full event
codec, physical allocation/heap identity, permission/history transport, physical
clock/fault chronology, opaque state/R/TS/TT interpretation and actual coverage/
reachability stay open. No P91 ledger is regenerated, STORE equality weakened,
target outcome assumed or prior FS/FT equated. Other types/opcodes stay residual.
Source/executable/build correspondence, translations and kernel/host/runtime/
hash/OS are trust boundaries. No whole-compiler, total execution, native/physical
result or release claim follows.
