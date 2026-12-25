# P68 byte_at guarded extensional trace

Author sources only, unbuilt/untested by author. No proofs, new kernel rules,
producer code, candidate proofs, expected verdicts or release authority.
Only this directory changes. P33 decode/term/artifact helpers, P52 memory
condition/reason constructors and P53 full-code decoder/dependency-row helpers
are imported read-only. No peer CLI, controls or derivations are imported.

## Owner build/run

Copy the selected closure and local manifest to scratch, installing the copied
manifest as scratch `bootstrap/host/tools.trc`; leave the original unchanged.
Paths are quoted, program/group names use underscores. Use independent pins:

```text
START build byte_at_trace NEW_TOOL
START check byte_at_trace NEW_TOOL BYTE_AT_PROFILE_0_INPUT_PIN
START build byte_at_cases NEW_CASES
START check byte_at_cases NEW_CASES BYTE_AT_CASES_PROFILE_0_INPUT_PIN
START pack byte_at_trace_library NEW_PACKET BYTE_AT_LIBRARY_PROFILE_2_INPUT_PIN
```

The library is entry-free. Do not add a dummy entry. From the original root:

```text
NEW_TOOL dependencies NEW_DEPENDENCIES.trc
NEW_TOOL emit compiler.trc CODE NEW_DEPENDENCIES.trc NEW_DIRECTORY
NEW_TOOL check compiler.trc CODE NEW_DEPENDENCIES.trc DIRECTORY
NEW_CASES compiler.trc CODE NEW_DEPENDENCIES.trc
```

CODE is separately supplied complete raw TCODE01 (code.words), never a fragment
or source-only reconstruction. Exact compiler-manifest SHA-256 is enforced:
`1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff`.
Every original part/hash and positive little-endian u64 length is retained.
The entire actual code image must equal independent recovery reconstruction;
P53/P33 separately decode all code through EOF, including cold instructions.
A second reader decodes byte_at's actual function/block signatures, every
instruction/result/local/literal/qualifier, word position/destination and RET.
IF successor ordinals and all simultaneous edge payloads are separately read
and compared, not reconstructed from a proposed site list.

This is a deliberately strict slice of function ordinal0, part0, byte_at in
stdlib/bytes/scan.trame. Its complete typed canonical declaration must match:
start comparison i<n; true edge read(s,i), false edge eof(); read's cast.i128,
OFF, LOAD.u8, cast.u16 and RET; EOF's literal u16(256) RET. Names, all def-use,
block order, arities, exact literals and return links are checked. Any source
alteration refuses, even an equivalent rename. Any CODE alteration refuses
before goals. This is not a generic interpreter or classifier/P14 replacement.
Both model sides instantiate that verified finite graph separately, using
separate state variables and the separately decoded EOF literal. No source
result is assumed as a target result. The read block receives the old s/i
values simultaneously; n remains only in the start-branch predicate.

Dependencies are recomputed from actual files: exact own manifest/closure,
specs03/12/13, compact decision, public P33/P52/P53 interfaces. Each descriptor
row retains relative path, byte count, SHA-256 and reversibly escaped raw UTF-8
text. No submitted hash is trusted. The executable is separately retained.
Own manifest structure must equal the admitted compiled closure. Inputs and
outputs are reread/revalidated before/after emission/check; paths must be fresh
for emission and the directory closed for check. Snapshot checking is not a
concurrent-adversary lock or startup/host/OS provenance proof.

## Exact D and baseline H

Each side has slots0..11 in this order; source precedes target:

```text
[Word 64] [Word 64] Nat [Word 64] [Word 64] Bool Bool
[Map Int Bool] [Map Int Int] [Map Int [Word 8]] Int [Map Nat [Word 16]]
```

Meanings: i, n, allocation identity, offset, length, live, ordinary byte
representation, initialization map I, scaled grant map P, arbitrary byte map M,
positive scale Q, logical return bank F. Append arbitrary other-key k:Nat and
destination d:Nat, for total26 variables. Slot s is `[v (25-s)]`.
Original start parameters `[s,n,i]` map to `(id,offset)`, n and i respectively.
Allocation state describes that selected allocation; identity-to-ledger and
physical-address representation remain explicit OPEN bridges.

Baseline H lists equality of each of the 12 paired slots, in order, followed
only by `[lt [z '0'] [v 15]]` (source Q). No success, branch, permission, live,
ordinary, initialization, return value, range or result-bank update is assumed.
Maps are arbitrary, not one selected byte or a finite fixture.

## Actual finite path construction

Per side (actual casts are retained, not replaced by assumed identities):

```text
C = lt(uint(i),uint(n))
W = wrap(128,uint(i)); displacement = sint(W)
castOK = -2^127 <= uint(i) <= 2^127-1
SUM = uint(offset)+displacement
pointerOffset = wrap(64,SUM)
offOK = live and 0<=SUM<=uint(length)
O = uint(pointerOffset); A = O
```

The P52 LOAD.u8 ordered condition template is instantiated by capture-free
substitution, rejecting template binders/unexpected free variables. Its O/L/A
are O/uint(length)/O; live/ordinary/I/P/M/Q are the actual side's state; byte
alignment is + (alignment1), not an assumed arbitrary alignment fact. This
retains P52's ordinary representation, nonnegative/nonwrapping ranges,
positive <=Q read share, initialization and effective-address checks. A=O is
a *logical offset address*: physical/base-address correspondence is OPEN.
The actual read key is `add(O,0)`, preserving the template arithmetic.

```text
B = read(M, add(O,0)) : Word8
extendOK = 0<=uint(B)<=65535
V = wrap(16,uint(B))
G = castOK and offOK and loadOK and extendOK
D = ite(C,G,+)                         -- also the normal RETURN flag
E = C and castOK and offOK and loadOK  -- successful read occurrence
R = ite(D, ite(C,V,actualEOFLiteral), word16(0))
```

First-fault stage is zero on EOF/success; otherwise the first failed predicate
in actual execution order: widen=1, OFF=2, LOAD=2+P52 first-failed-condition
index (one-based), extend=3+number-of-LOAD-conditions. These are abstract stage
identities, not unproved native fault-code numbers. LOAD's ordered first-fault
reason comes from P52. No later failure can hide an earlier one. A successful
read is still recorded if extension were to fail. Conditional read identity,
offset and byte payload are `ite(E,actual-value,zero)`. Zeros with absent read
or absent RETURN are mathematical placeholders, not fault ABI claims.

The only state update is logical return-bank `ite(D,put(F,d,R),F)`. Source data,
initialization, permissions and allocation inputs are returned unchanged; this
is no-write constructor semantics, not an imported interpreter proof. Both
success/fault implications preserve the actual ite's read at every k!=d.
Neither an untaken EOF path nor a symbolic total-map term counts as an actual
memory read: E explicitly controls the observable occurrence and payload.

## Fourteen unchanged mandatory judgments

All use chapter12 Bool/Nat/Int/Word/Map terms, no tuples or new evaluator.
Root IDs are stable ASCII names. Baseline D/H apply except as stated below.

- `branch`: equality of actual source/target C.
- `inside-trace`: C_source implies equality of D, first-fault stage, E,
  conditional read identity/offset/byte, R, immutable state, constructed return
  bank and fault predicates; includes each side's success/fault other-key frame
  implications, retaining the actual ite.
- `eof-trace`: (C_source implies false) implies the same extensional assertions.
  These separate implications do not introduce excluded middle. Boolean cases
  are semantically exhaustive; the unconditional kernel join stays OPEN.
- `read-contract-S`, S=0,1: C implies D implies
  `R = wrap(16,uint(read(M,uint(offset)+uint(i))))`. This is a genuine arbitrary
  memory contract, not just byte-versus-sentinel discrimination.
- `eof-contract-S`: not C implies D and no read and R=word16(256).
- `path-normalization-S`: G implies `sint(W)=uint(i)` and
  `add(uint(wrap(64,SUM)),0)=uint(offset)+uint(i)`. These explicit obligations
  expose, rather than assume, the remaining Word/Int/Word normalization.
- `interval-safety-S`: C implies G with **separate extra H**: that side's live
  and ordinary flags; `uint(offset)+uint(n)<=uint(length)`; and
  `all k:Int, (uint(offset)<=k<uint(offset)+uint(n)) implies
  (I[k] and 0<P[k]<=Q)`. No branch/success is assumed in H. This is the meaningful
  initialized positive-grant interval, separate from baseline correspondence.

`nonvacuity-0/1/2` use D=`[Map Int Word8], [Map Int Bool], [Map Int Int], Nat,
[Map Nat Word16]`, H=[], B=`some i:Word64, scenario(actual-model)`. Under that
binder base data/init/permission/id/bank are v5/v4/v3/v2/v1; i is v0. Construct
n=1, offset=0, length=1, live=+, ordinary=+, scale=1, I=put(baseI,0,+),
P=put(baseP,0,1). Data and return bank remain universally arbitrary.
Scenario0 requires actual inside, actual D and E. Scenario1 instead sets n=0
and requires actual EOF, D, no read and R=actual256. Scenario2 instead sets
live=- and requires actual inside, not D, first-fault=OFF stage2 and no read.
These are existential full model executions with constructive grants, not
assumed success hypotheses or opaque witness flags. i=0 is an available witness;
no proof/derivation is generated. Invalid is an explicit modeled fault scenario,
not asserted to satisfy a caller's valid-entry contract. Physical/source-entry
admission and actual execution/coverage witnesses remain OPEN.

## Artifacts and controls

Fourteen mandatory single-root pairs retain all original judgments verbatim.
No D/H/B term, assumption, root ID or judgment order changes. The original P33
first-nine roles are `originals partition compiler-manifest dependencies
generator code sites shapes roles`; `shapes` names scope.trc (function0 scope).

| K | goals-K.trc / problem-K.trc sole root |
| ---: | --- |
| 0 | branch |
| 1 | inside-trace |
| 2 | eof-trace |
| 3 | read-contract-0 |
| 4 | eof-contract-0 |
| 5 | path-normalization-0 |
| 6 | interval-safety-0 |
| 7 | read-contract-1 |
| 8 | eof-contract-1 |
| 9 | path-normalization-1 |
| 10 | interval-safety-1 |
| 11 | nonvacuity-0 |
| 12 | nonvacuity-1 |
| 13 | nonvacuity-2 |

Each `goals-K.trc` is exactly `!1 [[ID ORIGINAL_SEQUENT]]`: the original
judgment's bytes are inserted directly, not reserialized or reformulated.
There remains one closed sites inventory, one full original/CODE binding and
one scope. Artifact order is the common nine, then goals-K/problem-K pairs in
numeric K order, then manifest.trc (38 files total). All37 non-manifest roles
are finalized before computing problems and sealing the external manifest.
Every pair is mandatory, including currently unreplayable Word-normalization
and existential judgments. There is no selection, reassumption, deletion or
substitute statement. Separate replay enables partial evidence collection,
not partial acceptance: every unresolved judgment remains OPEN, and the
manifest always remains status open regardless of partial proof results.
Each problem has those nine actual length/SHA-bound Artifacts and final exact
role `goals` for bare goal bytes. A separately pinned roles.trc maps roles to
flat paths; external manifest pins all artifacts and lists OPEN gates. No
self-hash, proof/verdict or circular problem input. New records are canonical,
no BOM/final LF; input bytes are not normalized. No count/proof is consumed.

```text
RECOVERY derivation DIRECTORY/problem-K.trc DIRECTORY/goals-K.trc DERIVATION_FOR_K
```

Sites retain block/instruction, original word/begin/end/result-count/arg-count,
opcode/qualifier/destination, source/target result sorts and exact operand
fields, plus every actual successor and simultaneous payload. Function/module
are fixed0 with the complete original part table retained. Whole-CODE validation
also covers all other compiler functions, but does not prove their semantics.

Controls are authored, not run: deterministic complete artifacts; mutation of
every declared word in the actual byte_at encoded function must refuse; EOF
literal mutation in copied model input must change the EOF trace statement;
all14 original judgments' exact bytes/order, D/H/B signatures, single-root
closure and all ten problem-role lengths/digests are checked for every pair.
Controls also require all37 role/path and manifest pins, including OPEN items,
and an unchanged open status. These controls are authored, not run by author.
They do not supply derivations or accepted real-compiler totals.

All original limits apply (source/CODE/dependencies4 MiB, tool32 MiB,
individual terms1 MiB, goal array16 MiB, inventory4 MiB here). Bounded process
lifetime is required: inherited graph/template/term intermediates are not fully
reclaimed, especially on failure. Resource exhaustion refuses, never truncates
paths or silently removes a safety/nonvacuity root. No author timing/memory
measurement or build/test result is claimed.

Always OPEN until separately discharged: Word/Int/Word normalization roots;
unconditional Boolean/frame joins; allocation identity/representation and
physical-address maps; ordinary/grant/ownership interpretation and valid entry;
source/target operational and first-fault/RETURN ABI bridges; actual mode/path
coverage and source execution; logical tick/cost and complete compiler claims.
A checked extensional constructor theorem alone closes none of these bridges.