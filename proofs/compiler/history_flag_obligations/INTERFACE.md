# P101: byte-represented history flags

Source-only candidate. All previous components stay unchanged, linked read-only
through the local manifest (P59/P75/P94/P33). No builds/tests, proof derivations,
producer inputs, new kernel rules/evaluator or release authority. These are
mathematical representation bridges, NOT a claim about actual runtime statuses.

## Owner commands

Copy the selected closure and local tools.trc into private scratch, with its
manifest at bootstrap/host/tools.trc; never replace the original host manifest.
Build and separately admit both closures with distinct independent input pins:

```text
start build history_flag_obligations NEW.exe
start check history_flag_obligations NEW.exe FLAG_INPUT_PIN
start build history_flag_cases NEW_cases.exe
start check history_flag_cases NEW_cases.exe CASES_INPUT_PIN
```

Then from the original frozen source root (new/absent dependency and output paths):

```text
NEW.exe dependencies NEW_DEPS.trc
NEW.exe generate compiler.trc ACTUAL_COMPLETE_CODE NEW_DEPS.trc NEW_DIRECTORY
NEW.exe compare compiler.trc ACTUAL_COMPLETE_CODE NEW_DEPS.trc DIRECTORY
NEW_cases.exe
```

Pins must come from the admitted route, not from candidate/product digests.
The original compiler.trc SHA256 must be
1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff.
All complete original modules/manifest/positive part boundaries are independently
checked by r_read_frozen. P59 si_bundle/si_inventory first compares all actual
selected raw TCODE01 bytes with reconstruction and independently decodes every
function, block, instruction, operand/result and terminal alternative through
exact EOF. The complete original site/definition/actual-word mapping, including
cold sites, stays bound unchanged. No expected compiler/site counts are embedded.
No native image, source-only reconstruction or proof producer substitutes for CODE.

hf_bundle(c,frozen,actualCode,checkedDependencies,toolBytes) is the standalone
library entry; callers authenticate as the CLI does. Inputs remain caller-owned.
Use a bounded process lifetime because intermediate allocations, also on failure,
are not completely reclaimed. Structural lifting is syntax/binder manipulation,
not an evaluator or trusted inference. No proof derivations are generated.

## Concrete total Word8 profile

For arbitrary t:[Word 8], define expanded terms:

```text
F(t) = or(eq(t,word(8,'1')), eq(t,word(8,'3')))
H(t) = or(eq(t,word(8,'2')), eq(t,word(8,'3')))
M(t) = or(eq(t,word(8,'1')), or(eq(t,word(8,'2')),eq(t,word(8,'3'))))
Dec(P) = or(P,imp(P,-))
```

Tag 1 is fault only, 2 halt only, 3 BOTH, and every other code (including 0 and
4..255) explicitly has BOTH FALSE. No priority, invalid-code exclusion, lossy
normalization or fault/halt relabeling. Both simultaneous flags are preserved.
The profile does not restrict t to 0..3 or assume any Boolean decidability.

## Seven mandatory single-root shards

IDs/order below correspond exactly to goals-0..6.trc and problem-0..6.trc. The
bare goals record is `!1 [[id [D H B]]]`, canonical without final LF.

0. `history-flag-tag-pair-status`: D=`[[Word 8]]`, H=`[]`, t=`[v 0]`.
   B is the P59-balanced conjunction of four Boolean iff (`eq`) laws, in order:
   `(not F and not H) iff not M`; `(F and not H) iff t=1`;
   `(not F and H) iff t=2`; `(F and H) iff t=3`.
   The false/false class is NOT incorrectly restricted to tag 0.
1. `history-flag-tag-terminal`: same D, empty H. B=`eq(or(F,H),M)`.
2. `history-flag-tag-decidability`: same D, empty H.
   B=`and(Dec(F),and(Dec(H),Dec(or(F,H))))`. There is no decidability premise,
   arbitrary Bool split or assertion of the desired conclusion as an axiom.
3. `history-flag-four-witnesses`: D=`[]`, H=`[]`. B is the balanced conjunction
   of four closed tuple equalities `(F(word8(k)),H(word8(k))) = (f,h)`, k=0..3,
   yielding (-,-), (+,-), (-,+), (+,+). These explicit nonvacuity witnesses prove
   profile support for all four flag combinations, including simultaneous events;
   they are not an execution witness for the compiler or arbitrary histories.
4. `history-flag-original-h4`: exact P59 D followed by
   RX,RY:`[Map Nat [Word 8]]`, giving 19 domains. H contains ONLY the following
   four equations, in source-fault/source-halt/target-fault/target-halt order:

```text
all Nat (imp(n<h, eq(get(read(X,n),3),F(read(RX,n)))))
all Nat (imp(n<h, eq(get(read(X,n),4),H(read(RX,n)))))
all Nat (imp(n<h, eq(get(read(Y,n),3),F(read(RY,n)))))
all Nat (imp(n<h, eq(get(read(Y,n),4),H(read(RY,n)))))
```

   B is the EXACT original P59 H[4] universal terminal-decidability term, lifted
   over the two appended raw histories. It is not replaced by a weaker per-site
   result. No flag equality across sides, no original history laws, no initial
   condition and no decidability assumption appears in this root's H.
5. `history-flag-source-done-prefix` and
6. `history-flag-target-done-prefix`: same 19 domains. H in exact order:
   original H[0] lifted over RX/RY; original H[1] (source) or H[2] (target),
   lifted WITHOUT dropping/reordering any of its seven per-side laws; then the
   SAME four universally guarded field-representation equations above. H has
   exactly six entries. B is `all Nat (imp(n<=h,Dec(read(DSide,n))))`, including
   prefix 0 and every prefix through arbitrary horizon h. No current/successor
   done decidability is assumed. The intended independent proof uses the existing
   kernel's Nat induction on prefix, the exact initial false-done clauses and the
   exact original per-side update law. This delivery supplies the statement, not
   a claimed proof, producer, new induction rule or successful search result.

For the 19-domain roots, RX=`[v 1]`, RY=`[v 0]` outside a binder. Under each
fresh n binder, n=v0, RX=v2, RY=v1, horizon h=v19; all original P59 histories
have their original indices shifted by two plus that binder. Representation
expressions use si_read/si_within at depth 3. No capture is repaired by changing
the statement: the original H4/initial/laws are structurally lifted with bound
indices preserved and free indices incremented by exactly 2, checked for overflow.

These laws establish a total mathematical flag representation with iff/status
mapping and witnesses for all four combinations. They do NOT identify native
fault codes, interpreter records, actual Boolean layout, or concrete reachable
history traces. The actual runtime connection, correlated PC/site instantiation,
all ordered transition laws/preservation and global P59 H3 alignment remain OPEN.
A proved subset does not establish a global history or release claim.

## Binding and retained originals

The complete original P59 bundle is regenerated read-only and its 16 artifact
byte strings are preserved. Only its old external manifest path becomes
p59-manifest.trc so the new external manifest can be manifest.trc. Its original
schema, compact roots, both expanded history-step/instantiation goal/problem pairs
and role table remain unchanged and OPEN for this new problem; no prior result
is silently reused as evidence. flag-link.trc binds the exact schema and both
expanded original goal artifacts and explicitly lists remaining obligations.

There are exactly 33 output artifacts: those 16 originals, flag-link.trc,
flag-roles.trc, seven mandatory goal/problem pairs and external manifest.trc.
Each new problem is a bare list of 13 Artifacts with exact role order:

```text
originals partition compiler-manifest dependencies generator code sites shapes
roles flag-link flag-roles history-step-goals goals
```

The final role is exactly goals and binds that shard's exact singleton bytes.
Role IDs are distinct lowercase/digit/hyphen strings, alphanumeric endpoints,
<=96 bytes, never paths. Original P59 problems retain their ten-role lists.
The new role/path table is finalized before new problems; external manifest pins
all bytes with actual counts and computed SHA256. No self-hash/circular problem,
proof body or verdict input. Every shard is mandatory; compare requires the entire
closed directory and regenerates all bytes independently of submitted goals.

Dependencies are regenerated exactly from local manifest, every selected linked
P33/P59/P75/P94 and new source, the four interfaces and original P59/P75/P94
host manifests. Every selected file is read/hashed, not trusted from a supplied
pin. All compiler originals/partition/manifest, actual CODE/site map, dependencies
and executing tool bytes are bound. Original bytes are retained, never silently
canonicalized. Only new compact emission is canonical, with no trailing LF.

## Controls, limits and outstanding validation

Unrun controls compare canonical D/H/B, exact independent depth-3 expansion of
original H4, all four literal representations with H count/order, independently
expanded lifted initial conjunction and all seven lifted laws per side. They
inspect all 256 byte tags, explicit other-code false/false and all four supported
flag states; a synthetic cold return exercises complete P59 capture. Packaging
controls assert seven singleton roots/order, closed counts, canonical bare goals
and problems and final exact goal length/hash binding. No derivation is supplied.

Owner must build/admit both closures, run controls, generate/compare from actual
selected full CODE, independently type/prove every singleton and replay the
Nat-induction roots. Mutate tag 3, side/field labels, binder indices, guards,
initial/update equations, source/dependency/code pins and role/shard descriptors
in isolated scratch. All such runtime/proof observations are outstanding.

Limits inherit P59/P33: original/CODE/dependency captures 4 MiB each; tool image
32 MiB; complete inventory 64 MiB; each new goal/link/roles/problem 4 MiB; 40
artifact slots. Allocation/limit failures are not success. Parser cleanup precedes
borrowed original buffers. No CPU-intensive verification or Trame builds were run
by the author. No generated compiler artifacts belong in Git, and no acceptance,
physical execution, runtime status authority or release permission follows.