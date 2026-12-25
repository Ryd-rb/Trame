# P62: exact native conditional-branch boundaries

Independent !s2 library and CLI, authored only in this directory. No edits to
P44/P52, native/protected code, compiler emitter or checker. P44 boundary.trame
and its small goal constructors are imported read-only, together with independent
recovery typing/native/PE/ownership modules. The P44 CLI is not imported because
it defines an OS entry; this component supplies its own short selection/binding
adapter rather than copying its long byte helpers. No P41 internals are needed.
No derivations, new trusted rules, machine execution, PE loader interpretation,
acceptance verdict or release authority. All author build/control/selected-product
and kernel checks are unrun; static inspection is not compilation.

## Commands, inputs and required external gates

From the original frozen repository root, not scratch:

```text
native_branch_obligations controls
native_branch_obligations emit compiler.trc VERIFIED_PRODUCT_DIR OUTDIR
native_branch_obligations check compiler.trc VERIFIED_PRODUCT_DIR OUTDIR
```

Emit requires an absent directory. Check performs full regeneration from the
original inputs, requires a closed four-file directory, and compares all exact
bytes. It never refreshes inputs or rewrites evidence. Every output status is
open, including after successful comparison. No caller assertion or file name
proves C0 selection, source binding, executable provenance or proof acceptance.
The owner must independently check-bound the selected immutable C0 package and
admit startup/tool provenance. Those gates remain explicit even after byte
agreement. Use protected quiescent paths; concurrent-adversary filesystem
changes are outside this component's defense.

The original compiler manifest must have exact SHA256
`1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff`.
Independent `r_read_frozen` verifies every selected source part/hash, original
partition, imports, types, edges and cold instruction. The selected complete
product is retained from these actual members in order:

`sources.bin lengths.bin linked.trame code.words sites.tsv origins.bin map.bin
program.exe build.bin input.trc manifest.trc`.

Compare the complete sources/partition and independently reconstructed linked
source, TCODE01 words, sites and origins. `r_check_pe` independently reconstructs
and compares the entire PE/map/native body, cold code and every arm, fixed
startup/fault/trace service bytes, imports/relocations/unwind and padding. This
is structural byte checking, not PE interpretation or ISA execution. The final
three product context files are bound but not treated as authenticated receipts.
No favorable producer verdict is read. No expected IF count is supplied or
embedded: the typed graph and exhaustive map walk determine the inventory.

PE reads allow 64 MiB, maps retain their existing 16 MiB checker bound, retained
product bytes 256 MiB. Source/CODE reconstruction and helper limits are unchanged.
All binary field reads use P44's bytewise little-endian `nf_le`/`r_pe_get`,
including unaligned immediates and signed rel32 fields. No raw get64 on unaligned
machine bytes. Binding and output caps fail closed, never drop sites or arms.

## Exact decoder and independently resolved targets

Before selecting IF sites, walk **every** mapped source row in typed original
function/block/instruction order. Check word/part/source-span/opcode fields,
contiguous unique native extents and exact final native-body end. Decode the
leading P44 guard at every mapped start B: MOV EBP exact source word, TEST RBX,
and JZ to fixed exhausted target 0x3020. All rows/cold instructions contribute
to the complete byte and mapping checks even when not an IF.

Resolve each typed block's entry RVA from its own first actual map row and
original global block ordinal. Both IF destinations are independently looked
up from their actual typed edge block indices, not inferred from relative
ordering or copied from the other arm. Forward, self-loop and backward targets
are accepted via signed rel32 arithmetic. No distinct-target assumption is made.

Every actual op5 must have one Bool condition and two ordered edges. At B+14,
independently decode the actual condition's ordered low/high load:

* Local: 14-byte R14-frame low/high loads, at exact displacements 16*local and
  16*local+8, into RAX/RDX.
* Literal: 20-byte immediate RAX/RDX loads matching the original exact low/high
  words. No source operand is substituted for an unchecked machine immediate.

Then decode TEST RAX and unmodified JZ (0F84). Fallthrough is the true-arm start;
the actual signed relative displacement must land at the map's exact false-arm
cut. Unsupported/inverted/counting/extra/truncated/nonunique layouts refuse the
run, not a silently reduced inventory. No generic pattern search.

Decode both full edge segments to their exact separate ends, even when they
share a target address. For each operand in original ordered argument order:
check type against the target block's corresponding parameter, decode its
low/high load, and decode the two R13 temporary writes at 16*i and 16*i+8.
Retain exact source type/local/literal records and all load/temporary cut points.
After all staging, if count>0, decode the exact destination frame guard
(R14+16*count against capacity, failure to 0x3030), then R13-to-R14 REP MOVSQ
setup and exact count 2*count. Zero-argument edges have neither guard nor copy.
The ordered temporary bindings and copy bytes are recorded, **not** a proof
that temporary/source/destination regions are valid, disjoint or implement
simultaneous substitution. That alias/payload/ISA bridge stays open.

The completed edge must contain exactly: DEC RBX; optional-hook flag check and
skip; MOV ECX arm kind 1 for true or 2 for false; CALL 0x4000 when enabled; and
one final JMP rel32. Decode the call target and JMP target independently. The
JMP must reach that edge's independently resolved typed block entry. No extra
bytes can hide between the validated cuts. Thus observed byte order is one
charge, chosen arm kind before optional hook, then transfer. Failed precommit
work, frame-guard failure, hook outcomes and physical observations remain open.
Even equal destination PCs keep both arm segments and distinct event kinds.

Canonical Bool representation is an explicit residual: the full loaded RAX
must equal the zero-extended canonical byte (0 or 1), RDX/unused upper bits must
be valid/zero as appropriate, and the original source Bool must correspond to
that code. Merely checking its low byte or the source type does not establish
this fact. Actual local-frame validity, original definition histories and ISA
meaning of loads/TEST/JZ are not assumed as completed proofs.

## Exact public kernel goals

All seven ordered goals are in one small, unwrapped
`!1 [[id [D H B]] ...]` array. There is no per-site proof receipt or derivation.
The common family is installed only after every actual IF row has the decoded
polarity, arm kinds 1/2, charge 1, exact cuts and complete use-site bindings.
Those observed constants are not proof hypotheses. ISA/state application of the
mathematical family remains open.

Abbreviations, expanded before kernel entry:

```text
Z(n)   = [z 'n']                 (exact canonical signed decimal string)
W8(n)  = [word 8 'n']
E(a,b) = [and [le a b] [le b a]]
C(c)   = [le [uint c] Z(1)]
L(c)   = [eq c W8(1)]
N(c)   = [eq [uint c] Z(0)]
MAX    = Z(18446744073709551615)
```

1. `native-branch.bool-arms`: D=`[Bool Int Int]`, H=`[]`.
   b=`[v 2]`, T=`[v 1]`, F=`[v 0]`, Q=`[ite b T F]`.
   B=`[and [imp b [eq Q T]] [imp [imp b -] [eq Q F]]]`.
   Both guarded logical cases are explicit; no arbitrary Bool split is required.
2. `native-branch.canonical-pc`: D=`[Int Int]`, H=`[]`.
   B=`[all [Word 8] [imp C(c) [eq [ite L(c) T F] [ite N(c) F T]]]]`.
   Under the binder c=`[v 0]`, T=`[v 2]`, F=`[v 1]`.
3. `native-branch.relative`: D=`[Int [Word 32]]`, H=`[]`.
   next=`[v 1]`, delta=`[sint [v 0]]`.
   B=`E([sub [add next delta] next],delta)`.
   This is exact mathematical signed-rel32 cancellation, not a physical-address
   validity or an assumed next-PC equality. Actual bits/next/target are decoded
   and checked separately; overflow/base/address representation stays open.
4. `native-branch.event-choice`: D=`[]`, H=`[]`.
   B=`[all [Word 8] [imp C(c)
       [eq [ite L(c) Z(1) Z(2)] [ite N(c) Z(2) Z(1)]]]]`, c=`[v 0]`.
5. `native-branch.charge`: D=`[Int]`,
   H=`[[le Z(1) [v 0]] [le [v 0] MAX]]`.
   B=`[and [le Z(0) [sub [v 0] Z(1)]]
          E([add [sub [v 0] Z(1)] Z(1)],[v 0])]`.
6. `native-branch.ordered-observation`: D=`[Int Int Int]`, oldest fuel, T, F.
   H=`[[le Z(1) [v 2]] [le [v 2] MAX]]`.
   B=`[all [Word 8] [imp C(c)
       [eq [tuple [sub fuel Z(1)] [ite L(c) Z(1) Z(2)] [ite L(c) T F]]
           [tuple [sub fuel Z(1)] [ite N(c) Z(2) Z(1)] [ite N(c) F T]]]]]`.
   Under the binder fuel=`[v 3]`, T=`[v 2]`, F=`[v 1]`, c=`[v 0]`.
   Tuple order is [remaining,eventKind,successorPC], an abstract ordered
   observation, not a proved machine trace, optional hook execution or payload.
7. `native-branch.nonvacuity`: D=`[]`, H=`[]`. B is balanced AND of exactly
   nine closed equalities, in this order:
   for c=W8(0), then c=W8(1):
   `eq(ite(L(c),Z4096,Z8192),Z8192/Z4096 respectively)`,
   `eq(ite(L(c),Z4096,Z4096),Z4096)`,
   `eq(ite(L(c),Z1,Z2),Z2/Z1 respectively)`;
   then for encoded Word32 values 16, 0, 4294967280:
   `eq(add(Z20480,sint(word32(encoded))),Z20496/Z20480/Z20464 respectively)`.
   Balance splits `[first,past)` at `first+floor((past-first)/2)` recursively.

These examples show both arms, different/equal PCs, distinct ordered arm events,
forward/self/backward signed displacements. They are public mathematical
nonvacuity examples, not witnesses that any actual source branch is feasible.
The PC variables are arbitrary and need not differ. For canonical Word8 roots,
the installed Word8 enum rule has 256 cases; only 0 and 1 satisfy C. Cases >1
must be eliminated from the closed negated canonical guard with ordinary
implication/absurd reasoning, not evaluated under invented large shared
contexts or by adding successful decisions as H. No new trusted Bool/branch rule.
All terms are elementary chapter-12 terms, at shallow bounded depth.

## Ordered site evidence, binding and open gates

Mapping metadata has canonical fields `format gates inputs sites status`.
Each IF record is:

```text
[originalRow functionIndex blockIndex siteName
 word part sourceBegin sourceEnd opcode nativeBegin nativeEnd falseArmCut
 conditionRecords conditionLoadBegin conditionLoadEnd jzRaw32 trueArmBegin
 trueEdge falseEdge commonUses open-marker]
```

conditionRecords retain `[type localIndexOrU64Max literalLow literalHigh]`.
Each edge record retains:

```text
[arm targetBlockIndex globalBlockOrdinal independentlyResolvedRVA
 [[argumentIndex loadBegin temporaryBegin temporaryEnd] ...]
 [[type localIndexOrU64Max literalLow literalHigh] ...]
 [orderedDestinationTypeCodes ...]
 frameGuardBegin commitBegin jmpRaw32 decodedJmpTarget eventKind charge hookTarget]
```

commonUses explicitly instantiates the deduplicated family as
`[truePC falsePC [jccNext jccRaw32 falseArmCut]
  [trueJmpNext trueJmpRaw32 truePC] [falseJmpNext falseJmpRaw32 falsePC]
  trueEventKind falseEventKind charge]`.
Raw fields are separately re-read from the exact anchored locations. Each
[next,raw32,target] triple is produced by signed relative decoding checked
against the independent cut/block destination, not copied from an unverified
claim. The canonical-code parameter is the original Bool condition's separately
decoded local/literal load, subject to the explicit full-state canonical bridge.
Thus every actual row binds both PC choices, all three relative transfers,
both ordered events and the charge to the common family; addresses need not
differ. These use-site bindings are observations, not proof assumptions.

The end of the last temporary and explicit count/types determine the complete
copy cut (17-byte guard plus 14-byte copy when nonempty); commitBegin is checked
against that decoded cut, not supplied independently. Arm ends are the false
cut and native row end. Every record is regenerated from exact selected bytes
and original typed operands. Sharing a destination never merges an arm, its
arguments, temporary sequence, copy count or event. Non-IF source rows still
participate in exhaustive map and PE checks. Derived IF count is the actual
sites-array length; there is no hardcoded expected count or acceptance threshold
other than requiring at least one IF before emitting nonvacuous family metadata.

Outputs: goals.trc, mapping.trc, lengths.bin, problem.trc (last). Check rejects
missing/extra/renamed/changed members. Every new compact output is canonical:
byte-sorted map keys, shortest atoms, one space separators, no trailing LF.
Stdout alone uses LF framing. Original subjects retain exact bytes.

Problem reference order is compiler-manifest, ordered original part-0..part-N,
part-lengths, generator, product-0..product-10, dep-0..dep-38, branch-sites,
exact **goals** last.
The generator role hashes the actual separately read tool file at argv0 (<=32 MiB),
but its input-table label is always the public logical name
`native_branch_obligations.exe`, never the caller/executable path. Likewise
compiler-manifest always uses logical label `compiler.trc` while hashing the
actual selected manifest bytes. CLI directory/manifest/executable paths are
not serialized. Part and dependency labels are normalized public relative paths;
product labels are fixed public basenames. Moving identical inputs therefore
does not change these bindings through a user/machine-specific path.
Its self-image hash does not establish loaded-code identity or provenance; the
owner must still verify the program-specific source packet and executable.
The 39-entry installed dependency list is explicit in main.trame: all selected
host and independent recovery sources, read-only P44 boundary/goal helpers,
all four owned modules, local manifest/interface, P44 interface, original host
manifest/profile, specs03/12/13 and compact decision. Every consumed file is
actually bound. References have exactly canonical fields
`(bytes N name ROLE sha256 DIGEST)` computed from actual bytes; role IDs are
unique lowercase ASCII letters/digits/hyphens, <=96 bytes, never paths.
`inputs` separately maps roles to stable logical paths and byte counts. The
manifest/tool labels above are not filesystem authority or provenance. Product paths resolve
within the selected product; part paths within the original manifest directory;
dependencies from the original source root. The generated part-lengths role
is also saved as lengths.bin. No problem/derivation/verdict/result or self-digest
enters its own identity. The mapping holds paths and observations, not its hash.

Always-open gates: external check-bound and C0 selection; executable/startup/OS
provenance; canonical Bool/local state relation; complete ISA denotation;
temporary/source/destination aliasing and payload substitution; fault/safety and
partial work; pointer/provenance; hook observations/failure/reentry; caller and
history; progress, actual feasibility and complete coverage. Equality of bytes
or kernel proofs of this family alone closes none of those gates. There is no
claim of whole-function/compiler correctness or actual execution.

## Owner reproduction and authored controls (unrun)

Freeze inputs. Copy only local-manifest-selected relative paths into fresh
private scratch; copy local tools.trc to scratch bootstrap/host/tools.trc.
Do not modify the original/shared manifest or any peer folder. From scratch,
with separately admitted startup/executable provenance:

```text
start build native_branch_obligations NEW.exe
start check native_branch_obligations NEW.exe NATIVE_BRANCH_PROGRAM_INPUT_PIN
```

The pin is the independently established input identity of this exact program's
selected source packet, not startup/product/another program's pin. From the
original root use the controls and emit/check commands above. Keep settings,
input identities, start/end/durations/exits, diagnostics and all failures.
Independently verify every ordered reference, actual site/arm binding and exact
kernel typing/replay. Do not refresh bindings as part of build or replay.

Authored controls use only public synthetic source/buffers: local and literal
Bool flags, forward/backward/self targets, shared targets with distinct arms,
ordered temporary/copy counts, changed JZ polarity/cut, changed event and JMP
target, corrupted temporary slot/copy count, signed unaligned rel32 reads,
canonical seven-goal encoding and all 256 byte-code cases. Helpers reconstruct
synthetic bodies but never execute them; synthetic minimal byte containers do
not satisfy full PE admission and cannot be selected as verified C0 inputs.
No fixtures are rewritten, no expected real-compiler totals are embedded, and
no proof derivations are generated. All builds/controls/C0/kernel validation
remain owner-run. Intermediate term allocations follow the existing bounded
host process lifetime; resource exhaustion remains open, never partial credit.
