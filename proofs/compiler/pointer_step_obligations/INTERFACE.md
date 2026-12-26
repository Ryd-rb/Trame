# P53 pointer-step correspondence

Frozen author sources; not built/tested by the author. No proofs, new kernel
rules, producer imports, generated outputs in Git or release authority.
Only this directory is writable. P33 is reused read-only: `decode.trame`,
`terms.trame`, `driver.trame`; no P33 CLI, controls or proof candidates.

Original authoring disclosures above are historical. The refreshed pin below
selects the same fixed stream-enabled compiler as P33; regenerate dependencies
and selected artifacts for that identity. Prior artifacts and proof results do
not acquire the refreshed identity.

## Commands / owner validation

Copy the listed closure to scratch and this local manifest to scratch's
`bootstrap/host/tools.trc`. Do not change the original host manifest.

```text
BOUND_START build pointer_steps NEW_TOOL
BOUND_START check pointer_steps NEW_TOOL POINTER_STEPS_PROFILE_0_INPUT_PIN
BOUND_START build pointer_steps_cases NEW_CASES
BOUND_START check pointer_steps_cases NEW_CASES POINTER_CASES_PROFILE_0_INPUT_PIN
BOUND_START pack pointer_steps_library NEW_PACKET POINTER_LIBRARY_PROFILE_2_INPUT_PIN
```

Distinct independently admitted program/profile input pins are required.
The library has no entry: pack it, do not add a dummy entry. From the original
source root, using admitted products and fresh destinations:

```text
NEW_TOOL dependencies NEW_DEPENDENCIES.trc
NEW_TOOL generate compiler.trc CODE NEW_DEPENDENCIES.trc NEW_DIRECTORY
NEW_TOOL compare compiler.trc CODE NEW_DEPENDENCIES.trc DIRECTORY
NEW_CASES compiler.trc CODE NEW_DEPENDENCIES.trc
```

CODE is the actual complete selected raw TCODE01, as in P33. No fragment or
reconstruction-only success mode exists. Compiler manifest SHA-256 must equal
`d2ee4b6c172ed333afaa41e7fc5d9e0fd550749c73cbf964fdca4fcc646ce487`.
Every original module is authenticated and typed by recovery `r_read_frozen`.
Before site selection, the full actual CODE image must equal the independent
recovery reconstruction. P33's separate bounded reader then consumes every
function/block signature, opcode/qualifier, result type, local/literal,
destination, terminator payload and sentinel through exact EOF, including cold
instructions. Pointer locals need no scalar literal reinterpretation; pointer
literals are forbidden by the typed source and model.

Dependencies have canonical format `(files [[path bytes sha256 raw-text] ...]
format trame.pointer-dependencies/1)`: include the exact local manifest and all
its declared source files. UTF-8 raw source text is reversibly escaped, never
normalized; byte counts/SHA-256 refer to the original bytes. Thus the bound
descriptor retains dependency inputs, not merely supplied digest assertions.
Generate/compare recompute it independently, require exact bytes and the exact
compiled manifest structure, and reject omitted/extra/aliased source paths.
Originals, CODE, dependency bytes/closure and executing binary are revalidated
before and after output. This is snapshot checking, not locking or startup
provenance proof; the protected compiler/host/OS/kernel remain trust inputs.

## Membership and exact mappings

Inventory all OFF27, POS28, EQ24 and SELECT26 occurrences before mathematical
goal generation, with no reachability filter. Member signatures are:

- OFF: `(ptr,i128)->ptr`;
- POS: `(ptr)->u64`;
- EQ: `(ptr,ptr)->bool`;
- SELECT: `(bool,ptr,ptr)->ptr`.

Other EQ/SELECT types retain `outside-pointer-profile` rows. Invalid source
signatures fail typing. Other opcode classes are not covered. Inventory rows:

```text
[module function block instruction begin end word destination opcode qualifier
 source-operands target-operands source-results target-results source-operation
 reason [component-class-ids]]
```

Source spans are half-open module-relative original byte offsets; original
manifest and positive little-endian u64 part lengths bind each module boundary.
Operands use P33's `[type local-or-U64_MAX low high]` rows with all exact fields.
The separately decoded target operands/results must match originals, including
alias/local identities, literal low/high words and sequential destinations.
Source operation metadata is canonically displayed; original bytes remain in
`originals.bin`. Shape keys are `[component P33-shape]`; P33 shape keys retain
all types/literals and repeated-local correlations. Exact original local
indices also remain in sites. Both IDs are required for a pointer result,
even if its two roots occupy different shards. No result component alone
constitutes a complete pointer correspondence claim.

## Precise D/H/B schema

Pointers expand to `(allocation identity:Nat, offset:[Word 64])`, not tuples.
Nonpointer operands keep their original P33 sort: Bool or `[Word 128]` for OFF's
displacement. Let E be the number of expanded fields per operand side, in
original operand order (identity before offset). Each component sequent's D,
oldest to newest, is:

```text
[source operand fields, target operand fields,
 [Map Nat [Word 64]], [Map Nat [Word 64]],
 [Map Nat Bool], [Map Nat Bool], [Map Nat Nat], [Map Nat Nat],
 [Map Nat resultSort], [Map Nat resultSort], Nat, Nat]
```

Source expanded field j is `[v (2*E+9-j)]`, target field j `[v (E+9-j)]`.
The remaining variables are source/target length ledgers `[v 9]/[v 8]`, live
ledgers `[v 7]/[v 6]`, permission ledgers `[v 5]/[v 4]`, component register
frames `[v 3]/[v 2]`, arbitrary other-key `[v 1]`, destination `[v 0]`.

H contains, exactly in order: corresponding source/target operand field
equalities; source then target literal equalities and repeated-local equalities
with every earlier same local (both pointer fields, including SELECT's untaken
input); then equalities of paired length, live, permission and component frames.
There are **no result variables or result/definedness assumptions**. Different
locals may alias the same Nat allocation identity; map reads then share the
same length/liveness entry. No freshness, nonalias or nonzero-identity premise.

Per side, with pointer `(id,offset)`:

```text
sum = [add [uint offset] [sint displacement]]
OFF-defined = [and [read live id]
                    [and [le [z '0'] sum] [le sum [uint [read lengths id]]]]]
OFF-result = (id, [wrap 64 sum])
POS-defined = [read live id]; POS-result = offset
EQ-defined = +; EQ-result = [and [eq id0 id1] [eq offset0 offset1]]
SELECT-defined = +; SELECT-result =
  ([ite condition yes-id no-id], [ite condition yes-offset no-offset])
```

OFF uses mathematical addition, not prewrapped arithmetic; the closed bound
allows one-past and zero-length allocations. Both pointer component goals use
the identical predicate, operands, branch condition and allocation-ledger
variables. No cast truncates the signed128 displacement. POS does not invent
an identity or grant access. EQ/SELECT need no assumed liveness to compare/copy.
Incoming allocation validity is a separate OPEN gate, not silently inferred
from declared ptr type; in particular this model does not assert that every
arbitrary incoming offset is within its ledger length.

For component result V, resultSort is Nat (pointer identity), Word64 (pointer
offset/POS), or Bool (EQ). Post-frame is `[ite defined [put F destination V] F]`.
B is a right-associated conjunction of:
1. equality of source/target definedness;
2. equality of their fault predicates (`[imp defined -]`);
3. result equality conditional on both being defined;
4. equality of constructed post-frames, including fault/no-write cases;
5. under destination/other-key disequality, separate success and fault
   implications for each side's unchanged read, retaining its actual ite;
6. equality of the unchanged paired length/live/permission ledgers.

### Clause 5: exhaustive branches, OPEN unconditional join

Let ds/dt be source/target definedness, Q=`[imp [eq destination other] -]`,
and Rs/Rt the respective read-preservation equalities on the actual post-frame
`[ite d [put F destination V] F]` and incoming frame. New clause5 is exactly:

```text
[imp Q [and
 [and [imp ds Rs] [imp [imp ds -] Rs]]
 [and [imp dt Rt] [imp [imp dt -] Rt]]]]
```

Both success and fault arms remain mandatory. No H entries change. No ite is
removed from either arm's consequent. Clause4 remains the unconditional
post-frame equality, without branch splitting. Clauses1/2/3/6, sites, shapes,
component IDs, operand correlations and ledger constructors are unchanged.

Boolean definedness makes these cases semantically exhaustive. The public
kernel supplies no general excluded-middle `p or not p`, however, so checked
branch goals must NOT be advertised as a kernel discharge of the previous
unconditional read-preservation theorem. That kernel-level join stays OPEN.
The original clause5 (including its original `[eq other destination]`
disequality orientation) and the entire previous sequent construction are
retained by `ps_join_sequent`; `ps_sequent` emits the branch version.
`ps_sequent_mode` selects these at generation time, not through an assumption
or variable in D/H. No additional inference rule or logical premise is added.

Every bundle also emits `join-goals-K.trc` / `join-problem-K.trc` pairs with
those exact original unconditional constructor sequents, same component IDs,
source membership and 1..16-root boundaries. These pairs follow all ordinary
goal/problem pairs and precede the external manifest; roles include both
families before role bytes and both families' problems are finalized. Their
problems use the same nine common artifacts and exact final `goals` role.
The new executable, dependencies and expanded roles table necessarily change
problem identities; only the original theorem statement construction is
preserved, not old bundle/proof hashes. Regenerate descriptors and all products.

The manifest explicitly records
`frame-policy boolean-exhaustive-branches-open-kernel-join` and lists
`unconditional-other-key-join` among unproved gates. Neither branch-family
proofs nor a successful generate/compare can close that gate. Original
unconditional goals are available for future independent kernel discharge;
they have not been abandoned, weakened, or silently marked proved.

All terms are chapter-12 Bool/Nat/Int/Word/Map constructors, no new rule.
Allocation and permission ledgers are returned unchanged by these constructors:
SELECT, EQ, POS and OFF do not create an allocation or permission. This is a
local constructor correspondence statement, **not** an operational proof that
an interpreter implements the constructors. In particular pointer copy grants
no permission and does not discharge memory-access ownership obligations.
Eager operand definedness and untaken-selector dependencies remain required.

## Packaging / proof author interface

Each supported component class contributes `[pointer-N [D H B]]` to bare
canonical `goals-K.trc` arrays. Shards contain 1..16 roots, in class order:
S=ceil(classes/16), bounds floor(K*classes/S). No expected compiler totals.
Identical class shapes reuse goals; source site membership retains both pointer
components coherently. The common P33 packaging helpers are reused directly.

The first nine artifacts/roles are `originals partition compiler-manifest
 dependencies generator code sites shapes roles`. `roles.trc` binds each
lowercase ASCII role ID to its relative flat path and is pinned by the external
manifest. After its bytes are finalized, each `problem-K.trc` is computed as
exactly ten canonical Artifact records `(bytes N name ROLE sha256 DIGEST)`:
the nine common roles, then exact role `goals` binding that shard's actual bytes.
No problem, proof, verdict or other shard is a problem-input role. The external
manifest pins every role's actual length/digest, including both branch and open-join goal/problem pairs;
there is no self-hash/cycle. Original source/CODE/tool/dependency inputs are
retained exactly. New records have no BOM, no final LF and canonical keys.

```text
RECOVERY derivation DIRECTORY/problem-K.trc DIRECTORY/goals-K.trc DERIVATION
```

No proof inputs or claimed hit counts are consumed by generate/compare.
Compare regenerates every artifact and requires a closed directory with exact
names, ordinary files and byte identities. Invalid, stale or capacity-limited
inputs cannot produce a positive correspondence/release decision.

## Controls, limits and remaining gates

Owner-run controls use the real frozen compiler and selected CODE, no expected
verdicts. They exercise deterministic full artifacts, three full-stream byte
mutations, every emitted component's D/H/B parse, pointer-local identity
substitution, identity/offset non-collapse, shard size1..16, and exact final
`goals` role length/digest. They supply no derivations. Additional independent
kernel typing, semantic countermodels for live/dead/negative/one-past cases,
disjoint/aliased identities and SELECT correlations, actual dependency and
source pin mutations, and operational bridges remain owner verification gates.
Controls also compare D/H and clauses1/2/3/4/6 between the two modes, check
that all four branch consequents retain the original ite read, and check exact
legacy constructor bytes in open-join shards. No author build/test or measured
outcome is claimed.

Inherited P33 limits apply: source/CODE/dependency descriptor<=4 MiB each,
executing binary<=32 MiB, inventory<=64 MiB, shapes/shards<=16 MiB,
sequent<=1 MiB, <=65536 component classes, <=16384 artifacts (10+4*S including both families; excessive S refuses). Bounded-process
lifetime is required: inherited graph/term error allocations are not fully
reclaimed, and revalidation reconstructs originals. Resource exhaustion fails
closed, never truncates cold sites or silently removes a component.

Always OPEN: allocation validity and ledger/ownership invariants, permission
accounting, eager prefix/source execution, failure and control bridges, source
and target operational semantics, complete functions and global proof. Matching
CODE, a checked constructor theorem or a self-bound generator cannot close them.