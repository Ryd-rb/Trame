# P128: supplementary ITE first-fault obligations

Source-only delivery; no author builds, tests, proof derivations, producer/network
calls, configuration changes or Git operations. Sole write scope: this directory.
P105 and all earlier components remain unchanged. No new whole-function count.
Every original P105 obligation remains exact and mandatory, including open gaps.
This supplement neither replaces P105 nor turns logical equivalence into Boolean
value equality. All packages and the enclosing result remain `complete -`, open.

## Commands

In the owner's isolated scratch build source, copy this quoted local `tools.trc`
as the scratch host selection. Never overwrite the original host manifest.
From the original frozen source root, using independently admitted tools:

```text
start.exe build first_faults_ite OUT/first_faults_ite.exe INPUT_PIN_ITE
start.exe check first_faults_ite OUT/first_faults_ite.exe INPUT_PIN_ITE
start.exe build first_faults_ite_cases OUT/first_faults_ite_cases.exe INPUT_PIN_CASES
start.exe check first_faults_ite_cases OUT/first_faults_ite_cases.exe INPUT_PIN_CASES
start.exe pack first_faults_ite_library OUT/first_faults_ite_library.bin INPUT_PIN_LIBRARY
OUT/first_faults_ite_cases.exe
OUT/first_faults_ite.exe dependencies OUT/dependencies.trc
OUT/first_faults_ite.exe generate compiler.trc CODE OUT/dependencies.trc OUT/package
OUT/first_faults_ite.exe compare compiler.trc CODE OUT/dependencies.trc OUT/package
```

The optional final argument to START `build`, `check` and `pack` is the lowercase
SHA256 of the exact ordered source packet, not an executable hash. For each
command program, `build` and `check` receive the SAME independently reviewed
profile-0 input pin. The cases program has its own source closure and pin; the
library needs its own distinct profile-2 input pin. START selects the profile
from the named manifest program, with no extra profile flag. `check` then rebuilds
and compares the supplied executable byte-for-byte; it does not interpret the
optional argument as the executable SHA256. A packed library is not a `check`
executable; independently validate its retained packet/profile. The library exports
the composition/package helpers without a promised C ABI or new trusted API.

Explicit reconstruction-only mode, in a different fresh directory:

```text
OUT/first_faults_ite.exe pilot-generate compiler.trc OUT/dependencies.trc OUT/pilot
OUT/first_faults_ite.exe pilot-compare compiler.trc OUT/dependencies.trc OUT/pilot
```

CODE must be the separately selected **complete raw TCODE01** image. Every byte
must match the independent source reconstruction before the read-only P105/P51
decoder independently validates all actual instructions, signatures, qualifiers,
operand/literal/local identities, destinations, branch polarity/targets, simultaneous
payloads, ordered returns and exact EOF, including cold code. There is no fragment,
sampling, supplied goal-tree or result input. Pilot mode labels the retained
inventory reconstructed-only and leaves producer match OPEN.

The compiler manifest SHA256 remains exactly
`1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff`.
Original bytes and original part boundaries are retained, never normalized.
P105's same generic first-eligible selection/profile is regenerated; no routine
names or function/block ordinals are hardcoded. Its complete checked-site inventory
and exclusions remain byte-exact. The owner previously reported 3105 checked sites
and four in the selected original block; these counts are not generator assertions.

## Dependency-key ownership

`ff_input` borrows each path as a deduplication-map key; it does not copy or own
that key. The nine dynamically composed P105 paths stay in an explicit fixed
nine-reference owner table through every dependency lookup. The map is dropped
first, then each path and its owner table, then the parser and original manifest
bytes that back the remaining borrowed keys. Snapshot-only temporary paths never
escape their iteration. Other P128 maps use constant-lifetime keys; returned
package bytes do not borrow parser text or dependency-map keys.

The controls execute the actual `fi_inputs` capture, including subsequent map
lookups, and check that all nine frozen paths occur exactly once with in-bounds
runtime slices and exact original bytes, byte counts and SHA256s. They free the
capture only after those checks. This is a dependency/lifetime regression, not
a new proof obligation, changed formula or enlarged construction limit.

## Frozen reuse and bounded overlay

The nine P105 files are pinned by the exact read-only snapshot digest
`cd62d5f0898cb7530519e7c39cb1be333e1f6175d2ac02763f014074eab9e349`.
Recipe: ordered `cli.trame, controls.trame, goals.trame, model.trame, package.trame,
profile.trame, README.md, sharing.trame, tools.trc`; each row is basename, ASCII
space, actual byte count, space, lowercase file SHA256, LF, including the last LF.
Any changed old file refuses the run even with a newly regenerated dependency
descriptor. Every file's actual bytes are also retained in the runtime capture.

No copied source/word reader, scalar math implementation or broad trace model.
P128 calls P105's original model and acyclic typed sharing APIs read-only. For
each body site it preserves the exact independently generated d and V trees and
the exact typed register-slot schedule. A separate structural reader verifies each
old success/failure mask's constructor, actual argument order and bindings, including
P105's existing literal folds. It does not regenerate the expected mask through
P105's conjunction builder; failure/false-edge negation is constructed separately
as the exact implication-to-false (with literal negations handled explicitly).

Only a **dynamic guard conjunction** with neither argument a literal is changed:

```text
C = [and A P]       I = [ite A P -]
success: P = actual d
failure: P = [imp actual_d -]
true IF edge: P = actual condition
false IF edge: P = [imp actual_condition -]
```

Already-folded literals/aliases stay byte-exact; no new ITE eta law is assumed.
In particular, the total widening cast's existing success alias is retained,
rather than introducing an opaque `ite A + -` that would require inversion.
There is **no** added reflection `ite P + -`, no blind rewrite of every `and`,
and no change to Boolean source operations, arithmetic range predicates, eager
operand evaluation or the logical conjunctions in the conclusions.

Both source and target d/V remain independently generated from their actual
typed source/decoded operands. Later source operands still read padded prior
results; target operands still read raw SSA values. Only the shared mask definition
fields change. No intermediate/result equality or safety condition becomes an H.

Body/terminal event layouts and all bank observations are reused without mutation.
For every declared edge, a small typed register reader reconstructs the exact
ordered operands from input-bank entries and original definition identities,
separately on source and target. The **entire old edge event** is reconstructed and
compared before its guard and guarded payload are rebuilt using I. Any changed
binding, ordering, payload, type or old layout refuses. Source and target complete
trace types must agree. No edge, unused instruction, disabled value, presence,
success/failure, bank, completion or credit field is dropped.

Event/typed-zero/opaque-pointer conventions remain P105's. Credits are its abstract
local attempted-event observations, not machine ticks or billing. Source banks
remain sequential padded state; target banks remain guarded raw-SSA readback.
No pointer semantics, interpreter transition, path feasibility or execution claim.

## Exact primary goals

There are three separately bound families. `original/` contains all nine original
P105 **goal byte strings**, directly regenerated by its frozen `ff_goals`; there
is no translation of these goals and no externally supplied tree. Their problem
bindings are freshly generated for the actual P128 generator/dependency closure,
so original proof/problem hashes are not silently reused.

`ite/` contains these nine single-root shards, in order:

```text
f0.ite-construct-primary
f0.ite-prefix
f0.ite-first
f0.ite-late
f0.ite-success
f0.ite-first-witness-construct
f0.ite-first-witness
f0.ite-late-witness-construct
f0.ite-late-witness
```

They use P105's exact D/H and conclusions through its public helpers, interpreted
over the ITE dictionary. General D is interleaved typed S0,T0,S1,T1,...; H contains
exactly their paired input equalities. Witness D/H are empty. No decision, successful
operation, matching event or desired state is assumed.

Each conclusion shard is `[D H [all T [imp Defs B]]]`: B is P105's original prefix,
First/Late/Success or closed-witness conclusion over complete traces/banks. Defs
retains every exact d/V and the normalized mask equations. Construction shards
use P105's sequential paired existential witnesses and final explicit flat-T
existence. Thus definitions cannot be used vacuously. Required construction/
conclusion pairs are (0,1),(0,2),(0,3),(0,4),(5,6),(7,8), all separately bound.

Inactive masks can now reduce to false by the existing `branch` rule regardless
of distinct padded/raw predicates. This is a new extensional trace obligation,
not a claim that the old conjunction-valued traces have thereby been proved.

## Exact actual-site bridge goals

`bridges/` inventories **every** body success/failure mask and every declared edge,
including unchanged literal/alias cases. Order: source body masks (success then
failure per instruction), source edges, target body masks, target edges.
Each ordinal k retains all seven roots in the logical inventory order below.
D/H are the same general paired inputs; every root B is `all T (imp Defs Law)`
over the same exact normalized dictionary used by `ite/`'s general case. The
generator compares dictionary/mask tables byte-for-byte across the primary family
and every bridge shard. Physical shard order is the two-class registration below;
no root, hypothesis, actual mask condition or statement has been changed.

Let A be the actual activation, C the exact old mask expression and I its new
expression **at one common valuation of those same actual A/P terms**. F and L
are the actual same-side P105 First/Late conditions, not guessed path facts:

| Root | Law |
| --- | --- |
| `fK.forward` | `imp C I` |
| `fK.reverse-active` | `imp A (imp I C)` |
| `fK.reverse-inactive` | `imp (imp A -) (imp I C)` |
| `fK.reverse-decision` | `imp (or A (imp A -)) (imp I C)` |
| `fK.first-agreement` | `imp F (and (imp C I) (imp I C))` |
| `fK.late-agreement` | `imp L (and (imp C I) (imp I C))` |
| `fK.reverse-open` | `imp I C` |

No Boolean excluded-middle rule or hypothesis is added. Decision is explicitly
discharged in the fourth law. The fifth/sixth require the actual local fault
condition to supply sufficient activation facts; no derivation is supplied here.
The last law is deliberately emitted as **unconditional, not presumed**. Some
actual constant/always-active cases may close; no generic reverse agreement is
credited without a checked proof. All roots remain declared, not silently skipped.

These are logical implications, **not** `eq C I`. They do not prove full cross-mode
Boolean-valued trace equality. Inactive original `and` values retain the original
inference gap; all original nine remain mandatory. New source/target banks also
require their own extensional proofs. In the Success case, a later checked operation
may fail: no success assumption is added to bypass source padding versus target
raw edge operands. Raw edge-payload padding/dominance is a named OPEN gap.

## Mapping, bounds and verification

`masks.trc` in `ite/` contains three context records (general, first witness, late
witness), whose payload strings retain exact standalone compact mask tables.
The bridge family retains the general table directly. A table is:

```text
!1 [trame.first-fault-ite-mask-terms/1 D T Defs rows]
row = [side instruction kind edge changed A P C I]
```

Kind is 0 success, 1 failure, 2 edge; no-edge is U64_MAX. Expressions are scoped
under D plus one T binder. Side, original instruction/edge IDs and type/operand
bindings resolve through the preserved source mapping and complete selected CODE.
The original-mode mask file is an empty data list, not an asserted ITE dictionary.

The bridge registration is `trame.first-fault-ite-bridge-index/2`. It has exactly
two required classes within the existing `bridges/` directory, in this order:

1. `forward-guarded`: the first SIX listed laws for every mask, in mask/law order.
2. `reverse-open`: EVERY seventh (`fK.reverse-open`) law, in mask order.

Each class is independently split into consecutive shards of at most 16 roots.
An unresolved reverse-open root therefore cannot block replay of a forward/guarded
shard. The six other laws are not presumed proved either. All reverse-open roots
remain mandatory; neither their absence nor a failed search closes the package.
For M masks the total is `ceil(6*M/16)+ceil(M/16)`, which must remain <=24 or the
run refuses. No artifact or per-job cap is raised and no alternate block is chosen.

Exact registration shapes (numbers are zero-based, counts/positions explicit):

```text
classes [[forward-guarded 0 NF] [reverse-open NF NR]]
laws [[K law-tag class global-shard root-position status] ...]
shards [[global-shard class class-local-shard root-count charged-work] ...]
```

The `laws` list still retains the complete seven-per-mask logical order. NF is
`ceil(6*M/16)`; NR is `ceil(M/16)`. For law j<6, the class index is `6*K+j`; for
reverse-open it is K. Divide that index by 16 for the class-local shard, take its
remainder for the exact root position, and add NF to reverse-open shard numbers.
Each physical shard belongs to exactly ONE class. A forward/guarded row retains
`conditional-or-forward`; a reverse-open row retains `unconditional-not-presumed`.
Fresh comparison binds this full table and the actual ordered goals for each job.

The top registration becomes `trame.first-fault-ite-envelope/2`, still exactly
three family directories plus its manifest, requiring `original-nine`, `ite-nine`,
`forward-guarded-shards` and `reverse-open-shards`. Existing problem/role/goal schema
and all goal IDs remain unchanged. Original/ITE families each keep nine single-root
shards. Every shard is kernel sequent/type checked during construction; this emits
**no proof nodes**.

Each family's exact ordered problem roles are:

```text
originals partition compiler-manifest code dependencies generator
runtime runtime-parts inventory scope mapping masks gaps roles goals
```

`goals` is the exact final role. Other artifact IDs are unique lowercase/digit/
hyphen role-local names <=96 bytes, not paths. `roles.trc` separately maps role IDs
to exact filenames, including each problem's final goals role. Byte counts and
SHA256s are computed from actual bytes. Each family manifest hashes every member
except itself; the top manifest binds all three family manifests and requires all
families. Missing/changed/surplus/renamed members are rejected by fresh exact
comparison. No problem/proof/verdict self-reference. Original nine cannot disappear
because a supplement closes. Output directories must be fresh; partial output is
invalid. Every emitted file is read back. No generated outputs belong in Git.

All consumed files are captured: local selection, selected/reused sources, all
nine frozen P105 files, P33 interface, relevant P51/P93 public contracts, kernel/
systems/compact specifications, this README, actual generator executable and exact
original compiler manifest/parts/CODE. Fresh dependencies must equal the independently
recomputed descriptor. Source capture is not binary provenance or proof authority.

### Sealed wrapper construction and diagnostics

Only the P128 root wrapper is constructed differently. It still emits exactly
`all T (imp Defs B)` or P105's unchanged constructive sequential existence formula.
The original P105 nine continue through the unchanged P105 API. The ITE nine stay
ONE cumulative bounded job; no root, witness or context gets a fresh work counter.

After `fi_pair` and `ff_share_finish` have completed, the definition and type terms
are immutable proof-owned trees. A fixed two-entry cache, local to that one witness
context and proof-term context, retains checked expanded node/depth summaries for
those two exact node IDs. The cache is never applied to a growing list, a different
sharing context, an externally supplied tree or caller-provided summary. No sealed
node is mutated or extended. Each conclusion body is independently measured once.

P128-local checked builders accept only `imp` and `all`. They validate child bounds
before arithmetic, require `2+left_nodes+right_nodes <=8192` and
`1+max(left_depth,right_depth) <48` before allocating a wrapper, and charge every
actual measurement visit, cache lookup and constructor operation to the SAME work
counter. No size is a DAG-size discount: summaries count every expanded occurrence.
Definitions are not reserialized/copied for each wrapper. Every complete wrapped
result still undergoes full `cg_check`, full sequent/type validation and the same
4MiB serialization bound. Thus repeated child walks are avoided, not verification
of the completed root. All actual masks, full dictionaries and context records stay.

Base stages 610..618 still identify the nine ITE roots in listed order. For closed
witness conclusion base 616 or 618, instruction submarkers 0..4 distinguish left
failure, right failure, joining those predicates, full abort conclusion and final
joining. Wrapper phase markers are base plus these offsets (instruction zero):

| Offset | Stage |
| --- | --- |
| 10000 | Measure the complete conclusion body |
| 11000 | Obtain sealed definition/type summaries |
| 12000 | Build exact implication wrapper |
| 13000 | Build exact universal wrapper |
| 14000 | Full final wrapped-tree check |
| 15000 | Full sequent/type validation and serialization |

Constructive roots still use P105's base+2000 sequential-existence stage and its
actual remaining-instruction counter, then the same final stages above. In
particular base 618 denotes `f0.ite-late-witness`, NOT the late existence root 617.
Capacity errors preserve the actual last phase, work and expanded-node counts.
Forward/guarded bridge jobs use base 700+class-local shard; reverse-open jobs use
800+class-local shard, with separate named scopes in diagnostics and registration.
No prior cap is raised: P105's 12 body steps/32 typed bank slots, 8192 nodes and
depth <48 remain. The original-nine job and normalized-nine job each enforce one
500000 cumulative construction-check budget; each independent bridge problem-shard
job has its own 500000 budget, including model regeneration and all its roots.
No counter resets within a job. This is an explicitly larger **batch of separate
obligations**, not a claim that the entire supplement costs 500000 units. The same
source/word image is decoded once and remains immutable. Each bridge job's builder
context is joined/dropped before the next; complete final roots retain full checks.

Ordinary files <=4MiB; runtime capture <=16MiB; executable <=32MiB; each family
<=64 artifacts (14 common, at most 48 goal/problem files, manifest). The envelope
contains only its manifest and three closed family directories. Generated compact
records are canonical UTF-8 without final LF; original bytes remain unchanged.
Capacity refuses the run, never truncates or chooses another block. P128 capacity
errors include the family/shard and P105 stage/work/node/function/block details.

Synthetic controls (unrun by this author) exercise original-goal byte preservation,
same selected checked pair, every mask/unused/cold event, unchanged source Boolean
AND and repeated operand identity, exact non-reified ITE predicates, literal/alias
retention, all nine primary contexts/IDs, every ordered law/shard with no added H,
wrong/reordered masks, changed terminal/cold CODE, frozen-source pins and work-cap
refusal. Added controls compare both sized wrapper forms byte-for-byte against
P105's original wrapper, independently remeasure constructed size/depth, verify
cumulative work and final-stage markers, and refuse excessive size/depth/work or
an unapproved constructor or sealed-cache rebinding while preserving failure markers. Registration controls
verify every mask's exact seven laws, class membership, physical shard/root position,
root count, open status, D/H and actual statements; no reverse-open root is dropped.
Existing P105 controls remain required; none was edited or replaced.

## Witness and remaining interpretation gates

Both witness assignments are exactly P105's **full typed local block-entry**
assignments with all other inputs zero/false and untouched pointer token zero.
They are not feasible function/parser paths. In the frozen selected example,
`n=i=0` is already EOF before this block can be reached. The local arithmetic
witnesses do not override that earlier behavior or claim global reachability.

Likewise the checked `i+1` after the selected multiply/add pair can overflow in
the general local domain. It remains in the trace and fault masks; pair success
does not imply whole-block continuation. Keep original inference gaps, direct
reverse/Boolean-value transport, paired bank/edge readback, enclosing reachability,
source/word/model interpretation, concrete execution/faults/costs, pointer
interpretation, production and release OPEN until independently established.

Owner validation: fresh exact build/check/library pins; all old and new controls;
real and explicit pilot generate/compare; inspect every inventory/mask/requirement
row; independently replay all original and supplementary roots, distinguishing
proved conditional laws from unresolved direct reverse/general-success goals.
No success, feasible path, derivation or release result is claimed by this delivery.
