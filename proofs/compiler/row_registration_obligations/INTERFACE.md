# P144: bounded actual row-registration judgments

Independent source-only obligations. P126, P136 A and their public independent
closure remain unchanged/read-only. No proof producer, candidate, derivation,
verdict, new trusted rule/evaluator or release result is consumed. The author
runs no builds/tests; all runtime/kernel checks are exclusively owner-run.

## Build and commands

Copy the selected closure and local tools.trc into private scratch, with its
copy at bootstrap/host/tools.trc. Never replace the original host manifest.
Build and separately admit both programs using independent source-input pins:

```text
start build row_registration_obligations NEW.exe
start check row_registration_obligations NEW.exe REGISTRATION_INPUT_PIN
start build row_registration_cases NEW_cases.exe
start check row_registration_cases NEW_cases.exe CASES_INPUT_PIN
```

Run from the original frozen source root. P136_DIRECTORY is a complete original
P136 A generated closure, containing its unchanged P126 closure as well. Choose
an absent output directory OUTSIDE P136_DIRECTORY and outside all input closures:

```text
NEW.exe dependencies NEW_DEPS.trc
NEW_cases.exe
NEW.exe setup generate compiler.trc ACTUAL_COMPLETE_CODE NEW_DEPS.trc P136_DIRECTORY NEW_DIRECTORY
NEW.exe setup compare compiler.trc ACTUAL_COMPLETE_CODE NEW_DEPS.trc P136_DIRECTORY DIRECTORY

# For EVERY window W listed in phases/setup.trc, ascending, no omissions:
NEW.exe window generate compiler.trc ACTUAL_COMPLETE_CODE NEW_DEPS.trc P136_DIRECTORY DIRECTORY W
NEW.exe window compare compiler.trc ACTUAL_COMPLETE_CODE NEW_DEPS.trc P136_DIRECTORY DIRECTORY W

NEW.exe finalize generate compiler.trc ACTUAL_COMPLETE_CODE NEW_DEPS.trc P136_DIRECTORY DIRECTORY
NEW.exe finalize compare compiler.trc ACTUAL_COMPLETE_CODE NEW_DEPS.trc P136_DIRECTORY DIRECTORY
```

DEPS and the setup-generate destination must be absent. The supervisor starts
each invocation in a fresh process, with identical frozen input/tool/peer bytes,
captures its stdout/stderr/exit and retains the complete ordered provenance.
Trame never spawns another process. The former monolithic generate/compare CLI
is removed. A window result is explicitly PARTIAL, never packet acceptance.
All windows and their corresponding comparisons are mandatory. Finalization
writes the mandatory publication envelope LAST; an interrupted or unenveloped
tree is not complete. See the P144-05 protocol below, especially its explicit
trusted-supervisor provenance gate: completion-record hashes are not proofs.

The original compiler.trc SHA256 must be
1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff.
No current module/site/class count or entry coordinate is hardcoded. Executable
admission/provenance pins must come from the admitted route, not candidate digests.
Old executables are retained DATA; this CLI never executes them.

## Exact retained binding

The CLI uses r_read_frozen for complete original bytes, positive part boundaries,
manifest pins and independently typed graph. It independently regenerates P126
and P136 dependency descriptors and their complete bundles using selected full
actual CODE and the retained original tool bytes. Every supplied P136 member is
read, compared and required to belong to the exact closed directory. No proof
or verdict member is imported. Both independent source/CODE reconstructions and
complete actual decodes through the final sentinel/EOF are retained unchanged.

All original P136/P126 bytes, roles, paths and original goal/problem records are
copied unchanged under retained/. Their original relative scopes now start at
retained/. Nothing supersedes or silently rebinds their statements. The new
problem namespace uses p136-<old-role> aliases, with a separately pinned bundle-root
path table. Alias syntax and root-relative paths are validated.

shared/dependencies.trc is a real trame.row-registration-sources/1 descriptor,
with ordered [path byte-count sha256] rows. It includes local manifest, every
selected source/helper/CLI/control, this guide and the entire P136/P126 public
dependency/doc/reference closure. Generate/compare reread and regenerate it
exactly. shared/generator.bin binds the current executable separately from both
retained executables. All actually consumed files are byte/count/SHA256-bound.

## Output scheme and mandatory IDs

```text
DIRECTORY/
  retained/                     exact original P136 closure
  shared/
    dependencies.trc
    generator.bin
    schema.trc
    prefix.trc
  classes/g0/ ... classes/gC/
    goals.trc problem.trc uses.trc roles.trc
  sites/g0/ ... sites/gS/
    goals.trc problem.trc uses.trc roles.trc
  phases/
    setup.trc setup-checked.trc
    window-W.trc window-checked-W.trc   for EVERY scheduled W
  packet.trc                    ordered class/site group envelope
  envelope.trc                  mandatory publication, written last
```

Group numbering is zero-based, consecutive, with no gaps. Class groups contain
up to 8 actual classes. Site group g contains exactly [64*g,min(N,64*(g+1)))
original sites. If this fixed group exceeds a byte grant, fail unresolved rather
than split, omit a row or change its ID. ALL groups are mandatory. Each goals file
contains exactly ONE ordered root:

```text
!1 [[row-reg-class-pack-N [[] [] B]]]
!1 [[row-reg-site-pack-N  [[] [] B]]]
```

Thus D=[] and H=[] for every new root. No prior goal, selector result, complete
row condition, membership claim, safety predicate or expected verdict is assumed.
Root IDs are not file paths. Global group-file IDs are row-reg-class-goals-N,
row-reg-class-problem-N, row-reg-class-uses-N, row-reg-class-roles-N and the site
variants. Kernel problem references use exact goals role LAST, with that group's
roles table resolving it to its own goals.trc.

roles.trc declares base=bundle-root. Do NOT resolve its paths relative to the
individual group directory. It records exact unique role/path pairs for prior
references and its own roles file, then exact goals LAST. Its own non-reserved
problem-file ID/path is separately pinned by the mandatory envelope, not self-bound
as a prior artifact.
All IDs use lowercase letters/digits/hyphens, alphanumeric endpoints, <=96 bytes;
exact prior roles problem/derivation/verdict are forbidden. Actual source paths
remain paths, never role identifiers.

shared/prefix.trc pins every retained artifact plus the three new shared inputs
(dependencies, generator, schema), each with actual count/SHA256 and safe path.
It excludes itself. This full prefix fits the inherited 128-artifact bound.
Every group problem pins this prefix, direct original bytes/partition/manifest/
CODE, old source/tool closures, exact P126/P136 origins, relevant contiguous
original cell/instance shards, new shared inputs, local uses/roles, needed class
goal files and finally exact new goals. At most 64 references occur per problem.
Every selected successor-row use names its exact artifact alias in the directly
bound full prefix, whose single authoritative entry pins path/count/SHA256.
Thus distant target shards are fully bound without repeating their hashes at
every use or enlarging kernel reference arrays; no consumed shard is omitted.

Shared class GOALS are statement/input identities, NOT proved assumptions of a
site root. All relevant group proofs and their lawful composition remain required.
packet.trc pins all four files for every group, complete ranges/counters and full
prefix. envelope.trc additionally pins this packet and EVERY mandatory setup/
window manifest and comparison record. Both are ordinary bounded records, not
giant kernel problems or added inference rules. No derivation/verdict or
self-referential problem hash is included as a prior proof fact.

## Closed class factors, once per actually encountered class

The P126 paired class table is parsed in its complete original encounter order.
For each c, with separately selected original source/actual-target opcodes sc,tc,
let tag=word(8,c), k=actual class count. Its exact closed class body is:

```text
and(lt(uint(tag),z(k)),
    and(eq(n(sc),Ls(tag)), eq(n(tc),Lt(tag))))
```

Ls/Lt are the unchanged public P111 balanced numeric-interval lookup constructors,
using their SEPARATE source/target fields. No selector tree is emitted per site.
A class pack is the P59 midpoint-balanced conjunction of these bodies in ascending
class order, at most eight. Every class is retained; there is no used-class filter
after collecting the full original/actual site inventory.

## Closed site factors and real data alignment

The site count/order is independently derived by iterating EVERY typed original
function/block/instruction/terminal, including cold sites. Complete original P126
cell shards are then parsed and matched to those exact fi/bi/ii/global-block
coordinates. The compact numeric capture has exactly 34 u64 fields/site: the
16 original info fields followed by the 18 original cell columns. It is capped
at 131072 sites; no current count is embedded. Source block/function entry maps
and separately observed actual block/function-ID entry maps are built independently.

For each original site p, emit:

```text
B_p = and(EXACT_ORIGINAL_P126_INSTANCE_BODY_p,
          midpoint_balanced_and(EXTRA_FACTS_p))
B_site_pack = midpoint_balanced_and(B_first,...,B_past-1)
```

The original instance has D=[],H=[]; its body bytes are copied VERBATIM from its
validated original parser span. Original full records remain available unchanged.
P126's existing class bound, opcode equality, applicable successor legality/IP
mapping and CALL caller/destination literals are reused, not replaced by a weaker
condition or described as universal H2.

The extra facts deliberately compare distinct actual data origins rather than
manufacture repeated X=X wrappers. Their exact initial order is:

```text
0  eq(tuple(word8(class_p), typed_source_opcode_p, actual_header_opcode_p),
      tuple(word8(class_p), selected_class_source_opcode,
                           selected_class_target_opcode))
1  typed original instruction word = actual captured first word
2  cell IP = actual captured first word
3  typed source opcode = original info source opcode
4  actual raw header opcode = original info target opcode
5  typed source qualifier = original info source qualifier
6  actual raw header qualifier = original info target qualifier
7  source function ordinal = actual function ID
8  original global block ordinal = actual block ID
9  cell source opcode = typed source opcode
10 cell target opcode = actual raw header opcode
11 actual first word < actual past word
12 actual past word <= complete CODE sentinel word index
13 actual function-header word < actual block-header word
14 actual block-header word < actual first instruction word
```

All numbers are closed n/z/word literals extracted from their own bound origins.
Nat orders use explicit toZ and Int lt/le. These are encoding/position judgments,
not arithmetic-operation semantics or a proof that the independent decoder itself
implements the intended runtime semantics.

If p+1<N, the next facts are past(p)<=IP(p+1), then IP(p)<IP(p+1), and the
next row's cell-IP equals its independently captured actual IP. The pair
belongs to p EXACTLY ONCE, including cross-block/function, pack and original
4096-row shard boundaries. A final row of a pack references the next original row
outside that pack when needed. The last site has no invented next-site fact.

At the selected entry row, closed facts additionally link the original selected
entry function ordinal to actual CODE word 1 and both captured/cell entry IPs to
the independently resolved target entry. The source span identifies the selected
original function DEFINITION (not a fabricated manifest-token offset).

Subsequent facts retain their emitted order and explicit half-open fact-index
ranges in uses.trc:

- Every nonterminal: original result destination versus actual independently
  decoded destination; result count and each original type versus actual CODE
  type word. Destinations are implicit register positions, not invented encoded
  destination words.
- RET/CALL: original typed operand records versus actual canonical target operand
  records, counts, and raw tag alignment. Each operand equality uses a FIXED
  Tuple Nat Nat Nat Nat: type, local-or-u64-sentinel, low bits, high bits. No
  variable-length tuple types or signed-value reinterpretation are introduced.
- IF: its condition binding and both edge argument lists are registered similarly.
- GO: its edge arguments are registered similarly.
- Local operand tags additionally use closed Int rawTag = 16 + localIndex; literal
  tags use their exact type-code equality. Raw literal word spans remain bound;
  canonical bit identity is not a new signed arithmetic/normalization theorem.
- Ordinary arithmetic operands retain exact source/target coordinates and raw
  target spans, with EMPTY new fact ranges: this task does not duplicate their
  value/operation correspondence proofs. Their full originals remain bound.

Each applicable continuation is independently resolved on both sides, then linked
to the original cell values and actual selected row IP:

- fallthrough: next original same-block instruction versus actual past boundary;
- GO: typed successor block versus actual encoded target block-ID entry;
- IF true and false: separate source edge tokens, argument positions and actual
  target-ID words, EVEN WHEN the resolved targets coincide;
- CALL: typed callee entry versus actual header qualifier's function entry,
  explicit saved resume, caller and destination slot alignments.

Source/target block and function IDs are not word IPs. Resolution preserves the
actual first-instruction address, NOT the function/block header. Complete source
part, definition/block spans and names, original site label/ordinal/fi/bi/ii,
actual header coordinates and exact first/past words make the use index readable.
Every selected source-index -> actual-IP use also binds that referenced row's
cell-IP to its independently captured actual IP. Its witness includes both field
selectors, not an assumed abstract map lookup, and the exact original cell
artifact alias and row/field selector, including distant jumps. uses.trc explicitly
names registration-prefix: its unique entry supplies that alias's verified
count/SHA256/root-relative path. Original-instance references use the same
nonduplicating scheme. These are provenance links, never logical lookup axioms.
No cross-product of all potential RETURN/CALL pairs is fabricated.

## Exact positions, logical links, and RETURN residuals

A small position-only reader follows each selected actual encoded instruction
through its known past boundary. P126/P136 already performed complete independent
typed decode/identity checks; this reader records exact raw word intervals rather
than inventing replacement semantics. It handles every result/operand terminator,
128-bit literal payload width, condition and both ordered edge payloads.

Position kind numbers are fixed:
0 header; 1 result type; 2 main operand; 3 IF condition; 4 edge ID;
5/6 edge-0/edge-1 operand; 7 unused; 8 result terminator;
9 main-argument terminator; 10/11 edge-0/edge-1 terminator.
Each use carries source part-relative span, target half-open word span and exact
raw words. Source-less encoded terminators explicitly use source=~.

Fallthrough/saved-resume target-position is the zero-width PAST BOUNDARY, because
no target word is encoded there. CALL entry points to its header qualifier word;
GO/IF positions point to encoded block IDs, with resolved actual IP separate.
CALL frame metadata also binds the actual function-header word and result-type
region for implicit caller/destination interpretation. Native frame application
remains residual, not proved by these numeric alignments.

For every RETURN, register its site/opcode/class, both payload encodings and exact
positions. Emit kind=return-dynamic, row-clause=~, residual=saved-resume-selection-open.
There is NO compile-time selected dynamic return IP to fabricate. All concrete
CALL saved resumes are independently registered; selecting a saved frame, nested
versus outermost return, faults and execution must still be proved elsewhere.
RETURN is never relabelled as fallthrough, GO or stutter.

The independently checkable P136 link is explicit:

- class factor plus extra fact 0 supports RowCoherence clauses 0/1/2;
- fall/resume -> clause 3; GO -> 4; IF true -> 5; IF false -> 6; CALL entry/frame -> 7;
- RETURN has no static continuation clause; its opcode/class contribution remains.

Clause indices refer to the unchanged midpoint-balanced eight-clause conjunction
inside P136 table-schema.trc's row-coherence (under its own original R/U domain).
Class-factor metadata gives its exact class group and conjunct position. Per-site
facts refer to the balanced extra conjunction (row child 2); the verbatim original
instance is row child 1; pack leaves are ordered original site rows. No metadata
link itself supplies a kernel inference or proves an abstract row-map lookup.

## Strictly retained OPEN gates

These are finite closed registration judgments only. Even complete successful
replay of all groups would NOT automatically establish:

- lawful composition of class factors/site factors into full ground row conditions;
- configuration of P136's abstract correlated row maps from the registered data;
- finite-to-universal RowCoherence or address-geometry lifting;
- realization of P136 insertion histories or application to P126 H1/H2;
- actual PC/state/event/stack/operand/flag/output execution connections;
- dynamic RETURN selection, native caller/frame behavior, progress or global history.

The original conditional P126/P136 statements, terminal alternatives and open
application contracts remain available and unchanged. No sample, equal count,
opaque digest, favorable verdict or data-only reflexivity is promoted to a giant
proof, native fault finding, whole-function/compiler correctness or release claim.

## Resource and ownership contract

All existing helper/parser/work/kernel/memory/artifact limits remain unchanged.
New groups use singleton roots, <=64 problem references, ordinary records <=4 MiB,
parser nesting <=128, <=8 classes or <=64 sites and <=512 KiB EACH for goals/uses.
Each row/group is rejected on exhaustion; never truncate, omit a cold site or
strengthen a logical premise. Exact role/path uniqueness is checked per context.

Site packing checks BOTH goal and use-index bytes, reserving 2048 bytes for group
wrapping. Maximum 2048 site groups, 32 class groups, 128 MiB of new shared/group
payloads PLUS the envelope. Retained original bytes retain their existing bounds
and are not charged as newly generated records. Envelope/prefix are <=4 MiB.
Directory namespaces are bounded separately; no kernel problem contains the
thousands of packet members as artifact references.

Each setup/window process has bounded preflight and rendering passes. It derives
all records/hashes/paths for its assigned phase before that phase writes data,
retaining only compact plan pins/ranges and a <=16 MiB class-goal cache. Every
window is at most 128 groups/8192 sites, with full grammar/canonicality checking
in both passes. Finalization checks the full ordered union, actual file hashes,
membership, phase chain and aggregate grant BEFORE writing packet/publication.
Earlier phase outputs are incomplete scratch, not a complete accepted packet.
OS failures do not promise rollback; a partial tree has no complete envelope.

The new numeric capture is <=272*131072 bytes (34 u64 fields/site). Only two
current original <=4 MiB shard parsers are cached; caches are dropped at shard
switches and pass boundaries. Group/row buffers and fixed-size flow-position
records are released explicitly. Inherited reconstruction helpers still have
some process-lifetime allocations: use a bounded process lifetime, retain the
existing host memory grant, and report exhaustion rather than increase it.
No runtime/memory/proof-node/sort/operation measurements or passes are asserted.

## Unrun controls

Controls independently check closed D/H, ordered singleton IDs, original P126
instance subterms, class bounds/separate selectors, exact actual intervals,
complete site/adjacency coverage, equal-target IF alternatives and RETURN residuals.
They check every descriptor against actual captured bytes, exact goals last,
role/path ordering, file pins, reserved roles, path collisions, budget exhaustion,
selected-edge/class-side mutations and real source/dependency closure.

A small six-site CALL/RET/cold-GO/IF fixture covers control alternatives. A fully
typed 66-site generated source exercises the 64-site pack boundary and its outgoing
adjacency. A separate minimal parser-cache UNIT fixture exercises 4095/4096
selectors; its unselected rows are placeholders and it is NOT an admissible packet
or evidence for actual compiler coverage. Actual generation validates EVERY row.
No controls execute the proof kernel, import a proof producer, or claim a result.
All program builds, controls, selected generation/compare, full envelope audit and
kernel replays are for the owner. No generated packet/build output belongs in Git.

## P144-02 owner diagnostic pilot (retained context)

CLI arguments, roots, bindings, acceptance and all existing limits are unchanged.
The P144-02 executables emitted flushed stderr trame.row-registration-trace/1 records:
count, failed, family, group, item, pass, sequence, stage. A 64-byte snapshot is
allocated before substantive work. Updating/dumping it uses only existing scalar
storage, constant text, preallocated number scratch and host writes/flush; no
source-level allocation occurs on the failure-dump path. The most recent phase
is dumped with failed=+ before the unchanged recovery error reporter exits.
No RSS estimate is fabricated; correlate these records with the owner's profiler.

Families: 0 driver, 1 P126 rebuild, 2 P136 rebuild, 3 numeric capture, 4 class,
5 site, 6 controls, 7 output. Passes: 0 setup, 1 preflight, 2 generate second pass,
3 compare second pass, 4 controls. Stage/count units are explicit:

- 10/11 frozen read, 12 own dependencies, 14 CODE read.
- 20/21/22 P126 input/rebuild-start/rebuild-end; start count is original sites,
  end count is retained artifacts. 23/24/25 are the corresponding P136 stages.
- 26/27 retained closure/member checking (item=file ordinal, count=files).
- 30/32 capture start/allocation, 35 row capture (item=site, count=sites;
  emits at each 4096-row boundary), 36 coordinate review, 38 hashing retained
  members (emits every 16), 39 capture complete, 40 shared preparation.
- 500 class group; 600 site group; 601/602/603 mark exact current row before
  capture/after position scan/before copying its instance. These row marks do
  not emit per-row chatter, but are retained for failure diagnostics.
- 700 group serialization; 703 canonical record parse (item=file slot 0..3,
  count=record bytes); 750 envelope; 800/810/899 output start/group/completion.
- 900/910 controls/dependency and structural-boundary phases. Controls then use
  the same rebuild/capture/group markers, with pass=4.

The directly diagnosed control defect was a string read of numeric positional
kind records. The control now distinguishes string and numeric kinds and checks
the latter's kind range, instruction bounds and exact raw CODE words. Emitted
records/formulas were not changed. Success-path cleanup now drops temporary
control hashes and obsolete P126 row/vector WRAPPERS after P136 has copied their
references; all shared payloads remain retained. No claim is made that these small
cleanup repairs explain or fix the measured OOM. No allocator/host change, larger
grant, process split or speculative retention rewrite has been introduced.

## P144-03 lossless use metadata, version 2

Only use metadata and its profile/version identities change. Every new goal's
D/H/B, its order/ID, all class/site eligibility, actual words/positions, labels,
residuals, original P126/P136 bytes and all limits remain as before. Problem and
envelope hashes necessarily change because they bind the changed use/schema and
source/tool bytes. No old packet or receipt is interchangeable with this packet.

P144-03 introduced use metadata version 2. P144-05's shared profile is now
trame.row-registration-profile/3 and explicitly names both uses/2 and the required
trame.row-registration-phases/1 process profile. The uses outer fields are unchanged;
kind=class still has the original named class rows. For kind=site, each row is
the following exact ordered tuple (positions are zero-based):

```text
[class [class-group class-position] fact-count
 [instance-artifact [instance-row 1 2]] ORIGIN USES]

ORIGIN = [block-definition-span block-label block-source block-target
          function-definition-span function-label function-source function-target
          [function-header block-header] instruction-index instruction-label
          ordinal part instruction-source-span [target-first target-past]]

WITNESS = [actual-ip artifact cell-ip [local-row 2 0] ordinal [local-row 1 8]]
```

Every span is the original explicit half-open pair; ~ remains explicit where
the corresponding source field is absent. Artifact aliases, complete selectors,
both independent IP fields, labels and part offsets are NOT elided or inferred.
USES is an ordered list of these tagged tuples:

```text
0 [0 [fact-first fact-past] numeric-kind position source-span-or-~
   [target-first target-past] [actual-raw-words...]]
1 [1 [fact-first fact-past] payload-kind ~ ~]
2 [2 actual-ip [fact-first fact-past] control-kind row-clause source-span
   source-index [target-position-first target-position-past] WITNESS]
3 [3 [fact-first fact-past] WITNESS]
4 [4 [fact-first fact-past] ~ source-definition-span
   selected-entry-definition [1 2] WITNESS]
5 [5 [fact-first fact-past] saved-resume-selection-open ~
   instruction-source-span [target-first target-past]]
6 [6 [source-caller target-caller] [caller-first caller-past]
   [source-destination target-destination] [destination-first destination-past]
   [fact-first fact-past] native-frame-application-open
   source-destination-span [target-first target-past]]
```

The leading numeric tag is a schema discriminator, not a proof fact or class tag.
Tags 0..6 respectively recover the former named record kinds: numeric positional
use, empty-payload, the explicit control-kind, adjacent, entry, return-dynamic,
call-frame. Tag 1's payload-kind is the former position field and its final two
nulls are source/target. Tag 3's WITNESS is the former next field; tag 4's null is
row-clause; tag 5's null is row-clause. All remaining fields appear in the exact
order written above, so expansion back to the former named metadata is lossless.
Numeric kinds remain exactly the unchanged target-position-kinds array in the
shared profile. The original source-relative and CODE-word coordinate units do
not change. No semantic condition, origin, selected use, true/false distinction
or null/residual is removed to meet the byte grant.

Controls independently check tuple arities, exact origin spans/labels/coordinates,
class-factor coordinates, all witness fields/selectors, actual raw word intervals,
fact-range bounds, polarity/clause pairs, both IF alternatives, CALL frame spans
and explicit RETURN residuals. Negative tuple controls change an interval,
true-edge clause and RETURN residual and require rejection. Existing exact
canonical parse/regenerate checks still run for EVERY emitted group record;
this compaction is not a lossy substitute for parser or canonicality checks.

## P144-04 public stage diagnostics and owner measurement

The unchanged selected bootstrap/host/memory.trame has monotone 32-byte handle
headers, acquired in 65536-byte pages by rt_header. drop releases an owned
payload and subtracts its bytes, but does not recycle its header or subtract
header pages. This is different from a reachable row/parser-payload leak.
The public r_parse_string creates a builder/ref/state/data and finished copy
even for a short quoted decimal. Repeated full grammar checks therefore consume
headers after their parser payloads are correctly dropped. Row fact builders,
flow buffers and retained-shard re-parses contribute additional headers too.
No local payload lifetime change can reclaim those host headers. The author
has not executed a measurement or asserted that metadata compaction fixes OOM.

P144-04 restores the complete P144-02 trame.row-registration-trace/1 record:
count, failed, family, format, group, item, pass, sequence, stage. There is NO
allocator-state access or private host-helper call. The rejected P144-03 charge
fields are removed, not approximated. The owner measures process/header costs
independently. Writes/flush still allocate no source-level memory. Existing
stages retain their meaning; these additional public phase boundaries remain:

- 704: exact parse completed, before structural/canonical checks.
- 705: canonical reconstruction/comparison completed, before cleanup.
- 706: canonical bytes and complete parser dropped. 703..706 retain slot as
  item and original record bytes as count for correlation with owner measurements.
- 707: group payloads released into a compact preflight plan; count is cumulative
  new packet bytes, excluding envelope, and item is zero.
- 708: a second-pass group has been written/compared and completely dropped;
  item is its group index and count is its exclusive site/class end.

P144-05 implements the owner-authorized bounded supervisor-invoked phases below.
All caps and full canonicality checks remain. Any phase may still exhaust the
grant; exhaustion remains unresolved, never truncation or unchecked fallback.
No subprocess launch, automatic retry, allocator reset/private access or pooled
replacement grammar is implemented. No runtime/memory success is author-asserted.

## P144-05 mandatory finite-process protocol

phases.trame is a local !s2 library source selected by the local tools.trc and
included in the real dependency descriptor. No source outside this folder changes.
Build/admit both programs afresh and regenerate DEPS. Do not mix previous tools,
descriptors, partial trees or phase records with this profile.

For N independently derived original sites, let G=ceil(N/64), W=ceil(G/128).
The existing N<=131072 limit implies G<=2048 and W<=16. Window w has group range
[128*w,min(G,128*(w+1))) and exact original-site range
[8192*w,min(N,8192*(w+1))). All classes, functions, blocks, cold sites, terminal
rows, source/target positions and cross-group/window/shard adjacency remain.
No count for the selected compiler is embedded. Fixed boundaries also prevent
a supplied window or shard label from changing membership or order.

1. setup generate freshly reads/decodes the complete compiler and complete CODE,
   regenerates and compares the entire supplied original P126/P136 closure,
   captures every numeric site, binds dependencies/executable and plans all
   classes. It creates a new root, copies retained/shared bytes unchanged and
   writes every class group plus phases/setup.trc. No completion record exists
   until setup compare separately performs the same reconstruction and comparison.
2. setup compare checks all setup/class bytes and exact/subset directory names,
   then writes phases/setup-checked.trc (or compares an identical existing record).
3. For each scheduled w in ascending order, window generate and then window
   compare each repeat the complete input/peer reconstruction, numeric inventory,
   class generation and exact retained/shared/class comparisons. They independently
   reconstruct every earlier window manifest from its actual files, rehash every
   consumed file, require all predecessor comparison records and verify the chain.
   Only CURRENT window goal/use ASTs are rendered/parsed: at most 128 groups in
   preflight and 128 in the second pass. All four records in EVERY current group
   retain exact full-parser, canonical reconstruction and byte comparison checks.
   Generate checks that all current group/phase paths are absent before writing;
   compare regenerates each current goal/record and byte-compares every member.
   Only a successful current comparison can emit its checked record. Each
   successful invocation reports status partial, not acceptance of a whole packet.
4. finalize generate repeats full input/peer/class binding and requires ALL G
   site directories and ALL 2+2W phase records. It reads every actual group file
   to exact EOF within its original grant, computes fresh byte counts/SHA256,
   independently constructs all expected role/path/range pins and all setup/window
   manifests/completion records, and byte-compares the supplied metadata. It
   checks exact root/subdirectory membership, global order, complete coverage,
   preceding-record links, safe aliases and aggregate bytes, including all phase
   records. It regenerates packet.trc and publication envelope.trc, checks their
   complete canonical form and cap, then writes packet and envelope LAST.
5. finalize compare performs that same full physical/metadata reconstruction and
   exact comparison of the published files. Only this completes the required
   supervisor sequence. The kernel still needs each exact class/site goal proof
   and lawful composition; no phase record discharges a mathematical gate.

Every phase stdout identifies its action, phase and explicit provenance gate;
window stdout also identifies w. Setup/window and finalize-generate report
status partial. Only finalize-compare reports status open, still conditional on
the required supervised provenance and all mathematical/operational open gates.

During finalization or prerequisite reading, prior group GOAL ASTs are NOT all
reparsed/regenerated in one process. That would recreate the measured permanent
header exhaustion. Instead the separately mandatory window comparisons do ALL
such regeneration and full canonical checking, with matching fresh input/tool
pins. Finalization rehashes every byte and reconstructs every reference/manifest.
No supplied digest is trusted as the digest of a file: pins are recomputed from
actual captured file bytes, then the supplied records must equal reconstruction.

### Explicit provenance assumption, not an authenticated proof handoff

Completion records are ordinary untrusted data. Their status=compared does NOT
authenticate who ran a program, prove an execution occurred or import a kernel
verdict. A party able to fabricate matching metadata can fabricate a completion
record. Therefore profile/manifest/publication and final stdout ALL retain
provenance=trusted-supervisor-required. Operational use requires the supervisor
to preserve independently admitted executable/input pins, run EVERY command in
the required order in fresh processes, join every job, retain logs/exit evidence
and protect all frozen bytes between/after invocations. Without that externally
established provenance, the publication proves only physical consistency of its
ordinary files, NOT that all goal regenerations/canonical checks occurred.
Absence of an error or possession of hashes alone is never execution evidence.
This process assumption is additional to, not a replacement for, every existing
decoder, finite-to-universal, row configuration, state/execution and proof gate.

### Exact phase record contracts

PIN is always [role safe-root-relative-path actual-byte-count actual-sha256].
ROLE/PATH are independently constructed, not copied from supplied labels.
PLAN is [global-group first-site past-site PIN_goals PIN_problem PIN_uses PIN_roles].

```text
setup.trc:
(class-groups [CLASS_PLAN...] format trame.row-registration-setup/1
 group-width 64 prefix PREFIX_PIN provenance trusted-supervisor-required
 site-count N site-groups G window-count W window-groups 128
 windows [[w first-group past-group first-site past-site]...])

window-w.trc:
(format trame.row-registration-window/1 groups [PLAN...]
 index w prefix PREFIX_PIN previous PREVIOUS_CHECKED_PIN
 provenance trusted-supervisor-required
 range [first-group past-group first-site past-site] setup SETUP_PIN status open)

setup-checked.trc / window-checked-w.trc:
(checked EXACT_MANIFEST_PIN format trame.row-registration-phase/1
 phase [setup] or [window w] prefix PREFIX_PIN
 previous ~ or PREVIOUS_CHECKED_PIN provenance trusted-supervisor-required
 setup SETUP_PIN status compared)

envelope.trc:
(format trame.row-registration-publication/1 packet PACKET_PIN
 payload-before-publication B phases [SETUP_PIN SETUP_CHECKED_PIN
 WINDOW_0_PIN WINDOW_0_CHECKED_PIN ...] prefix PREFIX_PIN
 provenance trusted-supervisor-required status open)
```

The sketches omit only the exact !1 header, not fields. Alternatives shown as
"or" are schema alternatives, not literal generated tokens. All actual records
are canonical compact bytes without a final LF. CLASS_PLAN has the same plan
shape with class ranges rather than site ranges. Setup's previous is explicit ~;
window zero's previous is setup-checked; later windows link to the preceding
window-checked. The chain is ordered and complete, never a set of selected receipts.

New phase roles are registration-setup, registration-setup-checked,
registration-window-W, registration-window-checked-W; packet role is
registration-packet. They use the displayed phases/ paths and packet.trc.
Existing group roles/paths/IDs are unchanged and consecutive. Phase records
are separately pinned by publication, not smuggled into kernel goals as facts.

packet.trc retains the ordered trame.row-registration-envelope/1 structure.
Its new-payload-bytes field counts shared/group/phase bytes before packet and
publication; publication's payload-before-publication also includes packet.
The final cap check adds publication's own exact bytes. Retained originals stay
under their existing bounds and remain excluded from NEW payload, as before.
All files, new records, parsing depth, 512 KiB goal/use, 4 MiB ordinary record,
8-class/64-site, 32-class-group/2048-site-group, 128 MiB and host grants stay
unchanged. No current-phase goal bytes survive beyond that group's needed plan;
prior windows retain only compact pins, never prior goal ASTs or payloads.
Files are read one at a time for hash/EOF validation and released immediately.

Setup/window directories intentionally allow ONLY the scheduled subset while
incomplete; finalization requires exact membership. Generation refuses existing
current paths; no overwrites/deletion/rollback are attempted. A failed tree has
no valid complete publication. Start a fresh OUT for a new full attempt; do not
copy a receipt forward to repair a failed provenance chain. Once published,
setup/window commands refuse the extra final root files; final compare is the
read-only physical publication check. A full generation replay uses a fresh OUT
and the complete supervised sequence again, not a final-only success shortcut.

### Owner validation and controls

New unrun controls check phase schemas, predecessor-pin/outer-alias mutations, all small
fixture rows in their windows, complete nonmultiple tail, source/group range
order, explicit provenance field, invalid index/spelling and the 8192 boundary.
The 8193-site schedule-only unit is NOT a source packet or actual coverage claim.
The existing actual small CALL/RET/cold/equal-target fixture and 66-site typed
pack-boundary fixture retain full goal/metadata/descriptor checks.

Owner checks: rebuild/admit both sources; regenerate dependency descriptor; run
controls separately; execute/log setup pair, ALL ordered window pairs and final
pair from original source root with identical inputs. Independently audit the
final publication, every phase chain, all G group members, 34-field captures and
unchanged D/H/B against originals, then replay all mandatory kernel roots.
Negatives should reject missing/changed predecessors, omitted/reordered windows,
wrong index/source/CODE/DEPS/tool/peer, modified hashes or files, stale setup,
existing current output paths, extra/aliased members, oversize fixed groups and
aggregate-byte exhaustion before publication. No owner success is author-asserted.
Trace v1 remains public-only. New stages 920/930/940/950 mark setup schedule,
current window, earlier-window actual-byte reconstruction and final aggregate.

## P144-06 checked subdirectory versus simple leaf

The owner-observed first prior-window read selected sites/g0/goals.trc. The
P144-05 caller passed that complete relative path as ht_load's name argument;
ht_load correctly rejected it because hp_file_safe requires a SIMPLE leaf.
That guard is unchanged. P144-06 constructs the fixed sites/gN directory,
checks it is an ordinary closed four-member directory, retains that directory
through the read loop, and calls the same ht_load with ONLY goals.trc,
problem.trc, uses.trc or roles.trc. Each file retains its exact EOF/ordinary-file
checks and original per-slot byte grant. rr_file_pin still independently emits
the unchanged bundle-root-relative sites/gN/FILE path and actual count/SHA256.

The other local ht_load calls remain original P126/P136 flat-closure leaf reads;
none receives a new nested path. Full relative paths elsewhere use rr_io's
existing r_path_relative guard and explicit root join, not the simple-leaf API.
The new narrow unrun control covers nested g0 and g128 directories and ALL four
leaves, checks their exact fixed placement, and requires that the full nested
artifact paths remain REJECTED as simple leaves. It performs no filesystem I/O
and does not claim an end-to-end reload result. The owner window-1/finalization
rechecks exercise actual prior-window rehashing from these checked subdirectories.
No CLI, 128-group window, process schedule, cap, goal, pin format, canonicality,
provenance, stale-predecessor or alias rule changes. Rebuild/admit, regenerate
DEPS and use a fresh OUT for the full mandatory sequence; do not mix -05 receipts
or inputs into this newly source/tool-bound attempt.
