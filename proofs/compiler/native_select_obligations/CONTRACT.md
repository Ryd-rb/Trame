# Native SELECT product slice v1

## Scope and input authority

This development component independently rereads a frozen original compiler,
reconstructs ALL its typed code.words and native body/map, and then decodes
each actual SELECT row with a separate bounded byte reader. It never imports
the protected compiler implementation as a library, consults a producer goal
or certificate, launches assembly, or accepts supplied expected identities.
Only public independent recovery modules supply source/word reconstruction.

The original compiler.trc must hash to
`d2ee4b6c172ed333afaa41e7fc5d9e0fd550749c73cbf964fdca4fcc646ce487`.
Every listed source is reread and checked against its original manifest
digest, preserving order and exact positive part boundaries. Historical authoring
metadata recorded 250 listed files totaling 3211146 bytes and an estimate of
1735 SELECTs; neither is a current binding or current SELECT total.
The currently pinned manifest lists 250 parts totaling 3335868 original bytes.
The runtime typed decoder determines any SELECT count. The original authoring
claim that no count had been measured by running this component remains scoped
to those original inputs; this clarification claims no new run or proof.

The product directory supplies the COMPLETE program.exe (up to 64 MiB),
map.bin (up to 16 MiB), and code.words (up to 4 MiB). Oversize inputs are
unsupported/unresolved, never truncated. Directory provenance is an external
gate: this tool cannot establish that the supplied product is the independently
verified C0. Its status always says provenance unverified and released null.

Source reconstruction checks every cold source operation. Whole code.words
must equal reconstruction byte for byte. The independent recovery native
reconstruction supplies the complete ordered map and body; both must equal
the actual artifacts, not just SELECT rows or sampled fingerprints. The
separate SELECT reader then consumes the actual row completely. Thus an
extra/missing/wrong/cold site or misleading map cannot silently disappear.
At least one SELECT must exist. Unhandled source/result/target forms refuse
the complete run, not produce a partial successful inventory.

## Supported byte binder

The supported Windows x64 profile has an AMD64 PE identity, PE offset 128,
text RVA and raw-file start 8192, native source body RVA/file offset 20480,
and the exact independently reconstructed body extent in text VirtualSize.
These are supported placement checks, NOT a full PE/header/loader proof.
File bytes and RVA coincide for every decoded source site in this profile.
Instruction fields and PE header scalars are read explicitly bytewise in
little-endian order; no alignment of a file field is assumed. The control
fixture's rel32 fields are written bytewise too. Native map/word tables and
typed internal metadata retain their declared aligned u64 strides.
All headers/fixed regions before body, tail bytes after body, and all
non-SELECT native rows are explicitly semantically unmodeled, although
non-SELECT body bytes and rows must match independent reconstruction.

All typed SELECTs with result type codes 1..12 (Bool, pointer, signed and
unsigned scalar integers) are supported. Other representations are refused.
There must be three operands, one result, Bool condition, and matching
candidate/result types according to the independent source checker.

Every actual row is decoded in exact order:

1. `MOV EBP, original-word-offset`; TEST RBX and the exact fuel-fault branch
   to 0x3020. Destination bank extent guard for `(destination+1)*16`, with
   exact registers and fault branch to 0x3030.
2. Both condition lanes into RAX/RDX, both true-candidate lanes into
   RCX/R8, both false-candidate lanes into R9/R10. Local operands require
   exact R14-relative slot displacements `16*k` and `16*k+8`. Literal
   operands require exact low/high 64-bit immediates read independently
   from the original typed operand records. Every load precedes stores.
3. `48 85 c0` TEST RAX,RAX; `49 0f 44 c9` CMOVE RCX,R9;
   `4d 0f 44 c2` CMOVE R8,R10; `48 89 c8` MOV RAX,RCX;
   `4c 89 c2` MOV RDX,R8. The two CMOVEs use zero to choose FALSE,
   otherwise TRUE. Wrong condition register, polarity, lane, or move fails.
4. Exact low/high R14-relative stores to destination and destination+8.
   The semantic bank poststate is at this boundary, BEFORE commit/hook code.
5. Exact decrement/hook-enable/skip/kind-0/CALL sequence, with the CALL's
   rel32 resolving to 0x4000. The whole row ends immediately after it.
   Hook behavior, fuel sufficiency and actual guard outcomes are NOT proved.

The fragment semantics used for the symbolic translation are standard
64-bit TEST-zero, CMOVE-on-ZF, flag-preserving MOV, and little-endian lanes.
Their model validity/admission remains an explicit target-ISA semantic gate,
not a new kernel rule or hardware measurement. Byte equality with the
reconstructor alone is not used as a proof of these semantics.

## Supported value/bank binding

One incoming functional local bank maps Nat slot numbers to ordered pairs
of Word64. Each use retains the complete original operand tuple
`[type-code local-index literal-low literal-high]`; all-ones local-index
means literal, otherwise both symbolic lanes are projections of the SAME
incoming bank at that index. Literals bind to the two actual matched
immediates. The condition's low limb c and abstract typed Bool p obey Hc
below; canonical Bool high limb zero and typed integer/pointer representation
validity remain explicit incoming-representation premises. No arbitrary
noncanonical machine value is assumed to denote a Bool.

True/false values have separate symbolic names but may coincide, share
local slots, or alias the destination. They are eager incoming values;
loads happen before output stores. No result-equality or disequality
hypothesis narrows correctness. The two consecutive stores are modeled as
one pair-valued functional bank update at the post-second-store boundary;
no intervening actor/hook/observation claim is made. Original allocation
identity, valid bank backing, read/write grants and no conflicting accesses
are NOT established by this abstract bank. Per-use read/write byte ranges
are retained as obligations for a later admitted memory/ABI binding.

## Exact positive kernel contract

Bare goals are an ordered `!1 [[id [D H B]] ...]`, seven roots. Define:

```text
D = [Bool [Word 64] [Word 64] [Word 64] [Word 64] [Word 64]]
p=[v 5]; c=[v 4]
T=[tuple [v 3] [v 2]]; F=[tuple [v 1] [v 0]]
Hc=[or [and [eq p +] [eq c [word 64 '1']]]
       [and [eq p -] [eq c [word 64 '0']]]]
Rt=[ite [eq c [word 64 '0']] F T]
Rs=[ite p T F]
```

This is the positive exact canonical paired-input representation, not an
assumed output match or tested polarity. It permits installed orE without
double negation, Bool enumeration, or a new inference rule.

| ID | Sequent |
|---|---|
| select-result | `[D [Hc] [eq Rt Rs]]` |
| select-true | `[D [Hc [eq p +]] [eq Rt T]]` |
| select-false | `[D [Hc [eq p -]] [eq Rt F]]` |

For bank roots append `[Map Nat [Tuple [Word 64] [Word 64]]] Nat Nat`
to D. The newest variables are bank=[v 2], destination=[v 1], key=[v 0].
Lift ALL preceding expressions/variables by three (p=[v 8], c=[v 7],
T=[tuple [v 6] [v 5]], F=[tuple [v 4] [v 3]]):

```text
select-bank:
 [Db [Hc_lifted]
  [eq [put [v 2] [v 1] Rt_lifted] [put [v 2] [v 1] Rs_lifted]]]
select-frame:
 [Db [Hc_lifted [imp [eq [v 1] [v 0]] -]]
  [eq [read [put [v 2] [v 1] Rt_lifted] [v 0]] [read [v 2] [v 0]]]]
```

Finally select-witness-true and select-witness-false have D=[], H=[]. Use
T=(word64(1),word64(2)), F=(word64(3),word64(4)). For true set p=+,c=1;
for false p=-,c=0. Conclusion is `[and Hc_closed [eq Rt_closed T_or_F]]`.
These show both arms and both different limbs are non-vacuous in the
unrestricted pair theorem, not that these literal pairs inhabit every
narrow source type. The universal theorem also covers equal candidates.

One exact two-limb copy schema is shared across accepted types/shapes,
without numeric operations on candidates. Per-use inventory instantiates
all five universal schemas with the original typed bindings, slot/literal
lanes, destination, original source origin, full raw map row, word interval,
and ordered byte boundaries. Aliasing is permitted. Every root remains open
until a separate author supplies derivations and the unchanged kernel replays
them against the independently regenerated exact goals and problem.

Each use's twelve ordered instruction boundaries are condition-load start,
true-load start, false-load start, TEST start, low CMOVE start, high CMOVE
start, low output-move start, high output-move start, low store start,
high store start, commit/hook-boundary start, and row end. Full paired-load
and store immediates/offsets are checked, not inferred from these endpoints.
The exact SELECT word span is opcode + result type + type sentinel + all
three encoded operands + value sentinel; local operands occupy one word,
scalar literals two, and 128-bit literals three. Adjacent block/function
headers are not mislabeled as part of the SELECT. The actual word bytes,
word endpoints and explicit original part-relative source span are retained.

## Artifacts, order and exclusions

CLI/library: `ns_generate(c, compilerManifest, productDirectory)` returns
the exact goals, problem, inventory byte handles in that order. CLI:

```text
native_select_obligations emit compiler.trc VERIFIED_PRODUCT_DIR NEWDIR
native_select_obligations check compiler.trc VERIFIED_PRODUCT_DIR DIRECTORY
native_select_obligations controls
```

Output files are goals.trc, problem.trc, inventory.trc, canonical compact
ordinary records with no final LF. Inputs retain original bytes. Emit
requires a new directory; failed creation may leave partial output, never
accepted on mere existence. Check regenerates and compares all three bytes.

Problem is a bare array of exact `(bytes N name ROLE sha256 DIGEST)`
Artifacts. Role IDs never contain paths, underscores, uppercase or dots.
Fixed order: compiler; each source-N in original manifest order; source-parts;
source-stream; words; map; image; input-list; dep-N in installed inputs.trc
order; generator-N for decode/goals/binder/main/tools/CONTRACT/README in that
order; inventory; exact goals LAST. The ordered role-to-logical-path table
is retained inside the bound inventory, separately from Artifact.name.
Compiler/product arguments resolve those logical roots; no machine-specific
absolute path is emitted. A cache needs identical actual dependencies and
all regenerated artifacts, not a supplied fingerprint. Installed dependency
list identity is pinned in code; runtime own-source identities retain revision
identity, not self-authentication of the executable. Independently admit and
externally freeze the generator build packet/product before consumption.

Returned artifacts are owned canonical byte buffers, not borrowed parser
text. Dependency path/digest views are consumed while their parser lives;
paths/names are serialized into owned buffers before any parser drop.
Original source owners and module parsers stay live throughout per-use
serialization. No r_text view is retained in returned refs after releasing
its parser/input. The decoder returns its own boundary array and drops only
its reader state, never the caller's image owner. Controls cover output
survival after explicitly dropping the input image/text owners.

Inventory status always remains conditional, provenance unverified, release
null. It reports every SELECT and total non-SELECT row count, original map
rows, exact binder inputs, stage boundaries and bank grant/range obligations.
Unmodeled scope is explicitly all opcode-not-26 map rows, image prefix and
tail intervals, reachability, guard/fuel, memory validity/ownership, hook
semantics, fixed regions, PE loader, real hardware and whole-product claims.
No success proves C0 provenance, concrete execution or compiler correctness.
No new drivers, tools, protected sources, host wiring or kernel rules change.
