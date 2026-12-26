# P111: active, invariant-scoped finite dispatch

Approved design, source-only candidate. Prior P59/P75/P94/P101/P33 components
remain unchanged and linked read-only. No proof producer/candidate is consumed;
no builds/tests or derivations were run by this author. No new trusted rules.

## Owner commands

Copy the selected closure and local tools.trc into private scratch, with its
manifest at bootstrap/host/tools.trc; never replace the original host manifest.
Build/admit the two programs separately using their independent source-input pins:

```text
start build history_dispatch_obligations NEW.exe
start check history_dispatch_obligations NEW.exe DISPATCH_INPUT_PIN
start build history_dispatch_cases NEW_cases.exe
start check history_dispatch_cases NEW_cases.exe CASES_INPUT_PIN
```

Then from the original frozen source root, using absent dependency/output paths:

```text
NEW.exe dependencies NEW_DEPS.trc
NEW.exe generate compiler.trc ACTUAL_COMPLETE_CODE NEW_DEPS.trc NEW_DIRECTORY
NEW.exe compare compiler.trc ACTUAL_COMPLETE_CODE NEW_DEPS.trc DIRECTORY
NEW_cases.exe
```

The manifest must have SHA256
1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff.
Pins come from the admitted route, not product/candidate digests. Actual CODE is
separately supplied complete raw TCODE01. P59's unchanged full capture first checks
all original hashes/positive boundaries, independently types all modules, compares
every selected CODE byte with reconstruction and decodes every instruction,
operand/result, edge/terminal and final sentinel. All cold sites, source/target
identities, aliases, qualifiers and actual word intervals remain in sites.trc.
No expected 28-class or compiler site count is accepted or hardcoded.

hd_bundle(c,frozen,actualCode,checkedDependencies,toolBytes) is the standalone
library entry; callers authenticate as the CLI does. Inputs are caller-owned.
Use a bounded host process lifetime: intermediate allocations (also on failure)
are not completely reclaimed. Independent kernel typing/replay remains required.

## Concrete typed class table, without covering membership premises

After complete P59 decoding, traverse every original site again and independently
read its source opcode and the actual target CODE opcode at its validated boundary.
Deduplicate only the ordered opcode pair, retaining EVERY concrete use. Table
indices are first-occurrence Word8 class tags. M is derived, must be 1..256.
Overflow refuses rather than drops data. No class-count premise is in the theorem.

dispatch-table.trc is the bare list `[class-index source-opcode target-opcode]`.
The two literal opcode columns independently construct LookupS and LookupT.
Lookup over interval [first,past) recursively splits at
`mid=first+floor((past-first)/2)` with test `uint(tag)<mid`, using Nat opcode
literal leaves. Depth is logarithmic. Tags >=M alias the last encountered class;
there is NO tag-range/covering-membership H. Every actual class still has a tag,
and no actual site is omitted. This totalization is not an assertion that an
unused tag is a legal runtime class index.

dispatch-uses.trc contains one row per original site, in encounter order:

```text
[ordinal part function-index block-index global-block-index local-site-index
 actual-word-index original-begin original-end site-name source-op target-op class]
```

The unchanged P59 inventory supplies full syntax, definitions, operands, first/past
CODE words and destination data. Spans are half-open offsets into that original
part. Counts are derived, not acceptance evidence. Same-class or same-opcode sites
remain distinct uses. Literal/local alias information is not deduplicated away.

## Exact final expanded sequent

D is original P59 D followed by:

```text
K  : Map Nat Word8
RX : Map Nat Word8
RY : Map Nat Word8
```

There are 20 domains. Under fresh n, n=v0, K=v3, RX=v2, RY=v1, h=v20;
original histories use si_var/si_read at depth 4. Every original free index is
lifted by exactly 3, with bound indices preserved and overflow checked.

H has EXACTLY 15 entries, in this order:

1. Original P59 H[0], H[1], H[2], H[5]..H[10], each retained literally except
   capture-avoiding lifting. This includes every ordered side-law clause and
   each original family obligation. Original H[3] and H[4] are absent.
2. Four universally interval-guarded P101 representation equations in order:
   source fault, source halt, target fault, target halt. With
   F(t)=(t=1 or t=3), Halt(t)=(t=2 or t=3):

```text
all n. LT(n) -> get(X[n],3) = F(RX[n])
all n. LT(n) -> get(X[n],4) = Halt(RX[n])
all n. LT(n) -> get(Y[n],3) = F(RY[n])
all n. LT(n) -> get(Y[n],4) = Halt(RY[n])
```

   All predicates expand to exact Word8 equality terms. Tag 3 keeps BOTH flags
   true, and every other tag explicitly keeps BOTH false; no priority or domain
   exclusion, no assumed flag/done decidability or across-side equality.
3. Two independent local decode contracts:

```text
G(n) = LT(n) and (Inv(n) and (not DS[n] and not DT[n]))
all n. G(n) -> get(X[n],0) = LookupS(K[n])
all n. G(n) -> get(Y[n],0) = LookupT(K[n])
```

   Dispatch is guarded by the ORIGINAL Inv, not strengthened Inv, and only at
   an active interval index. Nothing classifies events during done stutter.
   No case disjunction, covering membership or whole-successor invariant is H.

The final root B is the EXACT original P59 history-instantiation conclusion,
lifted by 3, not weakened or restricted to active indices:

```text
all n. (n<=h -> Inv(n)) and (n<h -> Match(n))
```

State relation, observations, faults, done, paid clock, saved first-terminal
fields and event matching retain their genuine original meanings. Original
family clauses are not rewritten to relabel faults as opcodes.

## Mandatory roots and composition boundary

Five singleton goal/problem pairs, in exact order:

0. history-dispatch-lookup-guards: D=[Word8], H empty. B is the balanced
   conjunction of explicit decidability of every internal lookup comparison,
   in tree preorder. For M=1 it is true. These are finite Word8 decisions,
   not arbitrary Boolean splitting assumptions.
1. history-dispatch-paired-family: D=[Word8], H empty. B is the balanced
   disjunction of six predicates saying BOTH separately built lookup opcodes
   satisfy a common original active family. Predicates use exact P59 numeric
   tests (8..30, GO, IF, RET, CALL, LOAD/STORE), without done flags. It is a
   computed-table coverage CONCLUSION, never a final-root hypothesis. Actual
   mixed-family data would leave the claim unproved; it is not repaired.
2. history-flag-tag-decidability: the byte-identical P101 Word8 statement,
   returned by its read-only constructor. Empty H; all tag states retained.
3. history-dispatch-strengthened-step: exact final D/H; define
   Inv*(n)=Inv(n) and (Dec(DS[n]) and Dec(DT[n])). B is
   `all n. LT(n) -> (Inv*(n) -> (Inv*(succ n) and Match(n)))`.
4. history-dispatch-prefix: exact expanded final D/H/B above.

Intended independent proof structure: finite Word8 decisions, guarded orE,
retained family laws, P75-style active-update/stutter reasoning, and Nat induction
on Inv*. Initial done decidability comes from retained initial false-done clauses;
successor done decidability comes from retained recurrences plus interpreted flag
bytes. It is not a gratuitous DS-decidability premise. There is no need to
reassert global unconditional H3 or H4.

No helper theorem is appended to final H. No receipt, old success report or
filename imports a theorem. Separate helper proofs are usable ONLY if mechanically
composed into a topologically renumbered, exact-context/instantiation-checked kernel
DAG and the exact final root is replayed. This obligation generator reads no
proofs and implements no proof producer/import rule. Helper generation and even
successful helper replay alone do not close the final root.

**Constructibility risk remains OPEN:** generated terms have bounded balanced
lookup depth and are parsed/canonical-checked before emission, but proof DAG byte
size/node/operation limits have not been measured. Shared small closed cuts must
avoid a 256-cubed enumeration or repeating the expanded final context in every
finite case. The finite Word8 enum rule requires all 256 ascending cases; no
sampling. If final exact replay exceeds existing caps, stop unresolved rather than
weaken H/B, add a membership premise or credit uncomposed component successes.

## Explicit OPEN semantic application contract

The mathematical final root is conditional on the two local decoding equations.
To apply it to real executions, an independent caller/legal-index proof must show,
at each LT/Inv/Active index, that actual source PC/site and target PC/site refer to
the SAME retained concrete paired row, K identifies its class, and the original
SiteMap/event-site interpretation agrees with that row's actual word identity.
Each side's event opcode must follow its own actual decoded instruction. Correlated
reachability, valid indices and this encoding cannot be inferred from equal
counts or a freely assigned K. Unused-tag aliasing does not discharge legality.

The actual runtime flag representation, all ordered transition-law and original
family-preservation instantiations and global state-history connection remain
OPEN. No blanket execution/compiler claim or operational acceptance is made.

## Binding and retained originals

The regenerated original P59 16-artifact bundle stays byte-identical, with only
its old external manifest path named p59-manifest.trc so the new root can be
manifest.trc. Its schema, compact and expanded goal/problem originals remain
available, not superseded or automatically accepted. Prior P75/P94/P101 folders
also stay unchanged. New artifacts are dispatch-uses.trc, dispatch-table.trc,
dispatch-link.trc, dispatch-roles.trc, five mandatory goal/problem pairs and the
new external manifest: 31 artifacts total.

The new link binds exact P59 schema and expanded originals, names all five roots
and marks checked-kernel-DAG-only composition and all semantic obligations OPEN.
The role table is finalized from paths before new problems; external manifest
pins actual complete bytes/counts/SHA256. New problems have 15 roles, exactly:

```text
originals partition compiler-manifest dependencies generator code sites shapes
roles dispatch-uses dispatch-table dispatch-link dispatch-roles history-step-goals goals
```

The exact goals role is LAST, binding that singleton's canonical bare goals bytes.
Role IDs are lowercase/digits/hyphens, alphanumeric endpoints, distinct, <=96 bytes,
not paths. No circular self-pin or proof/verdict/producer input. Old P59 problems
keep their original bytes. Compare regenerates all artifacts and requires the
complete closed directory; supplied inventories/goals/counts have no authority.

Dependencies are regenerated exactly from local manifest, every selected linked
module, all five interfaces and original P59/P75/P94/P101 host manifests. Every
actual selected file is read/hashed. The running generator is separately bound.
The original compiler sources/partition/manifest, actual CODE/site map, table,
uses and complete closure are bound. Original bytes are retained, never silently
normalized; new compact artifacts use canonical emission without final LF.

## Controls and outstanding owner checks

Unrun controls cover cold-site retention and paired dedup; independent two-leaf
lookup expansion; exact 20-domain/15-premise shape; retained original H indices
and order; strict LT/Inv/Active decode guards; independent depth-4 final prefix
expansion; unchanged P101 helper; mandatory singleton IDs/order and problem goal
length/hash binding; canonical byte forms; changed target class and complete CODE
refusal. They supply no proof derivations or fabricated runtime results.

Owner must build/admit both closures, execute controls, generate/compare from the
actual full selected CODE, independently type/prove all mandatory roots and replay
the exact composed final DAG. Add adversarial mutations for table leaves/default
aliases, guard deletion, flag tag 3/other codes, source/target swaps, binder lifting,
source/dependency pins, cold words and role/shard descriptors in isolated scratch.

Limits inherit P59/P33: original/CODE/dependencies 4 MiB each; executable 32 MiB;
full inventory/use index 64 MiB each; new term/record 4 MiB with shared expression
builders' tighter 1 MiB bounds; 128 container depth; 40 artifact slots; <=256 paired
classes. Refuse on cap/allocation failure, never truncate. Bounded process lifetime
is required. Source-level static review is not validation; all builds, runtime
controls, proof construction and final composition remain owner-run and OPEN.