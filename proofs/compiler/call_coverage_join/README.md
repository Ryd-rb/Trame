# CALL / RETURN data coverage join (P99)

Independent !s2 library, CLI, local build manifest and controls. This source
freeze is UNBUILT / UNTESTED by its author. No proofs, derivations, checker
results or release authority. P27/P57 are read-only dependencies. P72, P98,
P71, the compiler producer, kernel and shared wiring are neither read nor changed.

## Exact scope and staged algorithm

The only admitted runtime inputs are the original frozen compiler.trc, separately
supplied COMPLETE-TCODE01 (for example code.words), and the ORIGINAL complete
selected output directories under PEERS/call/ (P27) and PEERS/pointer/ (P57).
There is no reconstruction fallback, proof/derivation input, acceptance flag,
or authenticated provenance input. The mandatory protocol consists of FOUR
separate invocations of the SAME independently admitted P99 executable; process
exit releases each heavy host heap. The supervisor must pin tools/inputs, enforce
unchanged files throughout, log each invocation and retry the entire protocol
after ANY mutation. selected/check_selected alone are NOT evidence of rechecks.
Regenerated-byte identity and external execution provenance remain explicitly
OPEN INSIDE THE JOIN; no supplied count, digest, success flag or record proves
that an independently admitted process was actually executed.

1. recheck-call invokes unchanged p27_package_at in selected/check mode against
   PEERS/call/, independently regenerating and byte-comparing EVERY member and
   the complete original catalog. It then exits. No snapshot or join is built.
2. recheck-pointer similarly invokes unchanged p57_package against
   PEERS/pointer/ and exits. Both commands keep complete original package/model,
   capped index/role/goal/problem checks. They use the actual original manifest
   and separately supplied complete CODE, not digest-only substitution.
3. selected or check_selected binds the actual join source closure/interfaces,
   snapshots BOTH original catalogs and every named actual member, verifies
   actual byte counts / SHA256, safe paths and bounded roles, and revalidates
   bytes/identities before and after output. It does NOT repeat heavy package
   generation, infer execution authority, or authenticate peer catalog claims.
   No duplicate regenerated directories or fabricated evidence interface exists.
   p99_package is this data-only library entry; p99_read_peer / p99_snapshot and
   lower-level p99_join cannot certify that the external rechecks occurred.
4. Read the original inputs again with independent p27_frozen / r_read_frozen /
   r_source_decode. Check complete actual CODE against r_source_words, then decode
   the actual target separately with p27_target. Compare both peer original source
   bytes, original manifest/part boundaries and complete selected CODE to these
   exact inputs. The compiler manifest SHA256 is enforced by the unchanged P27
   helper: 1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff.
5. Read each byte-bound actual goal shard once. Check contiguous canonical IDs
   transport-K, exact range/count, unique membership and original pair names;
   regenerate each paired problem from the unchanged common prefix and exact
   goals Artifact, comparing its actual bytes, including exact goals role LAST.
   Build a bounded direct ID lookup from the ACTUAL goal rows, not just ranges.
   Emit one compact pair-dictionary row per pair, never repeat whole problem
   artifacts per site. The common prefix is constructed once per peer, not hashed
   repeatedly. Goal lookup refuses missing IDs. Every actual root must be used.
6. Walk ALL original functions, blocks and sites, including cold sites, alongside
   separately decoded target sites and both fragmented site-table cursors. Check
   every function signature, block identity/ordered parameters, site boundary,
   span, ordinal and original site name. No count can replace this ordered walk.
   Compare each actual CALL/RETURN peer row exactly with the corresponding P27 /
   P57 public row constructor on independently decoded source/target operands:
   aliases, literals, order, local bindings, all result types, destination,
   arities, caller/callee, imported declaration and contract binding are retained.
   P57's block-map and expanded-model inputs are already fully regenerated in
   the mandatory external recheck-pointer stage; pointers are identity+offset, not an offset-only callee assumption.
7. Link every exact single-block CALL/immediate-RETURN adapter on both profiles;
   compare its actual spans/words/ordered returns and binding, and reject surplus
   or missing adapter rows. Other shapes remain local-only, explicitly. Link every
   CALL/RETURN exactly once, with scalar-only P57 omissions and P27 pointer-model
   partiality explicit. All other classes are counted and OPEN, never proved.
8. Revalidate exact original inputs, code and ALL consumed peer bytes + file
   identities before and after new-package write/readback or whole-package check.
   An error, resource exhaustion or mutation yields failure/unresolved, never a
   successful partial join. No root is removed to avoid an unsupported theorem.

The complete protocol performs three fixed source reconstructions in separate
processes: one per full peer recheck, then one lightweight join walk. No compiler
reconstruction per shard, duplicate long checker or modified peer partitioning.
Unknown unconsumed directory files confer no credit and are not deleted.

Errors emit a trame.call-join-error-context/1 record on stderr immediately before
the unchanged detailed P27 diagnostic: active_peer and phase survive inner helper
stage changes. Fine-grained snapshots identify the member Artifact; cursor,
source/target, typed row, adapter, pair and final revalidation phases are explicit.
Recheck context distinguishes call from pointer even inside shared call-model.

## Public output contract

All new generated records are canonical !1 UTF8, no BOM or final LF; original
input/code/catalog copies retain their exact bytes. Decimal suffixes start at0;
use ordered index ranges rather than filename sorting. All Artifact names are
lowercase letters/digits/hyphens, alphanumeric endpoints, <=96 bytes, not paths.
Peer Artifact roles have their original peer-local namespaces; call/pointer are
explicit separate contexts, never one conflicting role pool.

package.trc is the root trame.call-join-package/1 catalog. Every member is an
actual byte-count / SHA256 Artifact plus relative path. roles.trc separately
pins the unique output role/path table. No cyclic catalog or self hash.

- manifest-input.trc, source-input.bin, source-parts.bin, source-part-N.trame,
  modules.trc / modules-parts-N.trc and target-input.tcode bind complete originals.
- call-package.trc and pointer-package.trc are exact original peer root catalogs.
  They bind EVERY actual peer file in PEERS/call/ and PEERS/pointer/, respectively;
  the original directories remain required attachments, not flattened into a
  giant duplicate matrix or mistaken for derivation evidence.
- code-manifest.trc, code-index.trc and code-part-N.trame bind the actual selected
  join program's source/host closure, including all reused recovery/P27/P57 files.
  call-tools.trc, pointer-tools.trc and all three public interfaces are separately
  bound. Disk snapshots do not attest the running executable; admitted build
  pins, OS, compiler and digest implementation trust remain external.
- join.trc contains actual derived counts and four indexed partitions: sites,
  adapters, call_pairs, pointer_pairs. Each index descriptor is the P27 public
  [first count Artifact path] format and pins its complete subordinate bytes.
- join-sites-N.trc, join-adapters-N.trc, call-pairs-N.trc and pointer-pairs-N.trc
  are unwrapped ordered row lists. No new goals or problem files are created.
- dependencies.trc binds code/interfaces/peer roots and states the open boundary.

The counts vector is [all-sites calls returns adapters other-sites unused-zero],
derived from the complete actual walk. No frozen compiler census is hardcoded.

Pair dictionary row (peer-local context):

```
[pairIndex firstK count actual-goals-Artifact goals-path
 actual-problem-Artifact problem-path]
```

Goal link: [K pairIndex rowWithinActualGoalsFile]. Its actual original name is
transport-K, at exactly that row in that exact goals file, paired with that exact
problem. Every goal file is the original bare !1 [[id [D H B]] ...]; every original
problem is the bare ordered Artifact list ending exact local role goals. This
join neither alters D/H/B nor states or guesses whether any root is proved.

Site coordinate: [global-table-row fragment-index row-within-fragment]. The
fragment and its Artifact/path are resolved through the corresponding original
peer coverage.trc index, itself bound by that peer's complete root catalog.

Site join row:

```
[global-site-row function block site-index opcode source-word target-word
 call-site-coordinate pointer-site-coordinate call-goal-link pointer-link-or-null
 model-status adapter-shape callee-entry-or-null transport-metadata]
```

callee-entry is [source-callee-ordinal target-callee-ordinal
source-callee-first-instruction-word target-callee-first-instruction-word]. It is
present for CALL only, derived independently on each side. Function declarations
and contracts, exact argument/result TYPE order and operand/value/alias bindings
are in the referenced exact peer rows and their function/block-map catalogs,
not duplicated here. Source spans / part boundaries are the referenced original
peer row fields3..6; the join rechecks them against actual original instructions.

transport-metadata is [source-destination target-destination source-argc
 target-argc source-result-count target-result-count]. RETURN destination fields
are raw decoded unused metadata, NOT an asserted result-placement convention.
Ordered RETURN operands and their types are in the exact referenced peer rows.

model-status is p27-identity-only-p57-expanded-conditional for pointer-bearing
sites, otherwise p27-scalar-conditional-p57-outside-pointer-profile with null P57
link. P27 pointer identity transport alone is explicitly partial; P57 adds exact
identity+offset components and scalar correlation, still conditional. Shape is
exact-forwarding-adapter or local-only-not-exact-adapter. An adapter whose CALL is
scalar-only but RETURN is pointer-bearing still has its expanded composed link.

Adapter join row:

```
[function global-call-site-row global-return-site-row
 call-adapter-coordinate call-composed-goal-link
 pointer-adapter-coordinate-or-null pointer-composed-link-or-null model-status]
```

The two global site indices refer to the full site census (not the filtered join
row position), so all cold/other sites keep their exact places. Original adapter
coordinates resolve through peer coverage adapters partitions. All original local
CALL/RETURN roots remain linked as well as the composed adapter root.

## Limits, controls and honest status

Unchanged source/CODE/record4MiB, peer/output64MiB, members4096, modules1024 and
P27/P57 model/resource limits remain. Join table/pair partitions use at most256
rows and64KiB soft target; indivisible rows stay whole under the4MiB hard cap or
refuse. The direct goal lookup has at most262144 entries and4MiB location bytes.
No larger host grant, trusted rule or runtime/termination claim is introduced.
Memory and throughput have NOT been measured for this freeze. Raw peer snapshots
can add up to128MiB in the lightweight join. Heavy rechecks have isolated process
heaps; no heavy generation runs in selected/check_selected. If that still exceeds capacity, it remains
unresolved and must be diagnosed, not accepted as partial coverage.

Unrun controls include positive typed pointer/scalar/multiple-result alias and
literal transport, exact adapters, scalar-only omissions, cold CALL/RETURN,
void/no-arg, and imported-callee/contract binding; nonempty complete census,
original goal uses and actual target census; fully reconstructed same-count
literal and reordered-RETURN substitutions, pointer-peer substitution and changed
actual target; rebound corrupt paired problem, unknown goal, invalid/truncated
CODE; contiguous single-row fragmented cursors and a same-size coverage-index gap.
Every negative control has a fresh error slot, not a stale previous exception.

In-memory controls use explicitly marked synthetic-unadmitted common metadata
only to exercise public construction/linkage interfaces without filesystem writes.
They do NOT exercise the fixed compiler manifest pin or authorize fixture
packages as current original selected output. The CLI has no fixture entry or
validation bypass. The supervisor must additionally mutate private copies of
ACTUAL full original peer output directories (including recomputed count/digest
and same-count substitutions) and require complete selected/check_selected refusal.
Also check determinism, missing/extra named members, part boundaries, map refs,
roles, coverage fragments, last goals role and wrong goal/problem pair rejection.

A successful DATA check means exact byte-bound linkage under implementation
trust only, with regenerated-byte identity and external execution provenance
OPEN inside the join. The supervisor must discharge the mandatory recheck protocol. Callee contracts, machine/value/logic embedding, stack and control
correspondence, memory/grants/faults, termination and kernel proof/replay remain
OPEN. No acceptance flag, whole-compiler verification or release is emitted.
GO/IF (P98), computations (P71) and stack semantics (P72) are outside scope.

## Supervisor handoff

Copy only this tools.trc into the scratch bootstrap/host/tools.trc, selecting the
listed sources unchanged. The actual host manifest and old components stay frozen.
Build/check both programs with SEPARATE actual input pins, not product digests:

```
start build call_coverage_join NEW.exe
start check call_coverage_join NEW.exe JOIN_INPUT_PIN
start build call_coverage_join_cases NEW_cases.exe
start check call_coverage_join_cases NEW_cases.exe JOIN_CASES_INPUT_PIN
```

After independent tool admission, run from the original source root:

```
NEW_cases.exe
NEW.exe recheck-call compiler.trc COMPLETE-TCODE01 PEERS
NEW.exe recheck-pointer compiler.trc COMPLETE-TCODE01 PEERS
NEW.exe selected compiler.trc COMPLETE-TCODE01 PEERS NEWJOIN
NEW.exe check_selected compiler.trc COMPLETE-TCODE01 PEERS NEWJOIN
```

PEERS contains the original complete call/ and pointer/ directories composed by
the supervisor. NEWJOIN must be fresh for generation and unchanged for checking.
P99 never deletes or rewrites catalogued peer bytes. Run the entire pass, inspect every data index
and link, and retain exact input/build/output pins with validation evidence.
There is no kernel invocation in this handoff. No author builds/tests, network,
Git staging/commit/push or release actions were run.

## Retained integration evidence and approved boundary (P99-01)

Supervisor reports both programs built/checked. Cases refused duplicate site IDs
in the start fixture (offset602, part0); only those fixture site names are now
made function-unique. New controls remain unrun by the author. Real selected
refused host allocation at call-model/function316/block0/site2, part37/word68827,
reported counters calls1500/returns10/schemas486/sites6520 and peak working set
1663451136 bytes. Original staged peer membership was independently checked by
the supervisor (1152 call members,1120 pointer members); those are this attempt's
observations, not hardcoded acceptance counts or results for changed sources.

Static lifetime finding: host drop frees the specified allocation only, not the
children of a refs table. Returning from p27_package_at / p57_package exposes
only stats, not destructor handles for the source/target graphs, goal bank,
package members and indexes. Thus p99_validate_peer's drop(stats) does not retire
these heavy structures before the next stage. The call-model label is shared
and overwritten inside either checker; the supplied diagnostic alone cannot
identify which peer stage was active. No runtime, allocator or cap edit is made.

Owner APPROVED same-executable multi-process rechecks, with external invocation
and unchanged-input enforcement owned by the supervisor. The source change now
implements that boundary; no recheck receipt or authenticated provenance interface
is invented. Both original full rechecks remain mandatory, each isolated in its
own process. No heap/allocator/cap/runtime or old component is changed. All old
exact linkage checks remain; join-only execution cannot close regeneration trust.
