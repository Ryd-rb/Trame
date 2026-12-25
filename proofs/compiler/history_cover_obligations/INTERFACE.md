# P94 history family coverage at selected opcode pairs

Source-only candidate; no builds, tests, proof derivations or release authority.
P75/P59/P33 are linked read-only. Only this directory is new. No producer or
candidate-proof inputs are read. Original compiler bytes and full selected CODE
remain required; this is not another assumption of family membership.

## Owner commands

Copy the selected closure and local tools.trc into private scratch, with its
manifest at bootstrap/host/tools.trc. Never edit the original host manifest.
Build/admit each closure using its distinct independently obtained input pin:

```text
start build history_cover_obligations NEW.exe
start check history_cover_obligations NEW.exe COVER_INPUT_PIN
start build history_cover_cases NEW_cases.exe
start check history_cover_cases NEW_cases.exe CASES_INPUT_PIN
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
`r_read_frozen` checks and independently types every original module and exact
positive part boundary. Actual CODE is a separately supplied complete raw TCODE01,
not a fragment or silently substituted reconstruction. P59 si_bundle/si_inventory
first checks every reconstructed byte and independently consumes actual headers,
all instructions/operands/results/terminals and sentinel through exact EOF.
Every original site, including cold sites, and its actual word interval,
qualifier, destination, definitions and ordered identities remain in sites.trc.
No expected module/site/opcode totals are hardcoded.

`hc_bundle(c,frozen,actualCode,checkedDependencies,toolBytes)` is the standalone
library entry, assuming caller authentication identical to the CLI. Inputs are
caller-owned. Use a bounded host invocation: intermediate allocations (also on
failure) are not completely reclaimed. No new evaluator or kernel rule exists.

## Exact conditional paired-opcode theorem

After complete decoding, a second original-graph traversal reads source opcode
from its typed instruction and target opcode independently from the actual CODE
word at that validated boundary. Encounter order includes every terminal and
cold site. Deduplicate ONLY by ordered `(source-opcode,target-opcode)` pair.
Each encountered pair gets root ID `history-cover-sS-tT`, where S/T are exact
natural decimal opcodes. Each root applies to arbitrary valuations of the exact
17-sort P59 D plus fresh Nat n (de Bruijn `[v 0]`). No full history H is copied
as an assumption. Hypotheses, in exact order:

1. `LT = n < h`, exactly P59's instantiated interval guard.
2. `DS[n] = DT[n]`.
3. `DS[n] or not DS[n]`, explicitly supplied current flag decidability.
4. `Active -> (kind(X[n]) = n(S) and kind(Y[n]) = n(T))`, using literals
   from the two actual selected opcode fields at this row.

`Active = not DS[n] and not DT[n]`; `not P = imp P -`. The opcode equalities
are NOT unconditionally asserted: stutter never depends on the selected opcode.
No membership, exclusivity, family coverage or terminal decidability is a premise.
Actual operands, flags, execution and reachable PC correspondence are not inferred
from those static literals. Their semantic connection remains an explicit bridge.

Let C0..C6 be byte-identical public P59 `si_case(n,1,k)` expressions. C6 is
`DS[n] and DT[n]`; C0 is the integer 8..30 family, C1 GO, C2 IF, C3 RET,
C4 CALL, C5 LOAD/STORE. Their guards and original event-field interpretations
are not changed. In particular fault and halt fields are NOT relabeled as opcode
families. The first conclusion conjunct is exactly the original H[3] body:

```text
or(or(C0,or(C1,C2)),or(or(C3,C4),or(C5,C6)))
```

This balanced tree comes directly from P59 `si_join`. Let E be the source opcode's
static family index (not a logical membership assumption). Remaining conjuncts:

```text
(C_E or C6)
and (C_E -> balanced-and(not C_j for j != E, increasing j))
and (C6  -> balanced-and(not C_j for j != 6, increasing j))
```

Thus an enabled active case or stutter excludes ALL other cases. Source and target
families are independently classified; a different target family is not hidden or
assumed equal. If supplied standalone to the term constructor it changes the
literal hypotheses, potentially leaving an unprovable conditional claim. The real
input gate refuses any actual CODE substitution against frozen originals.

## Four auxiliary roots (always mandatory)

Appended after all encountered pair roots:

* `history-cover-terminal-decidable`: D+n; H contains LT and the explicit
  decidability of X.fault, X.halt, Y.fault, Y.halt, in that order. B is EXACTLY
  original P59 H[4]'s instantiated body: decidable(fault OR halt) for each side.
  Terminal decidability itself is not assumed; no arbitrary Boolean split rule.
* `history-cover-source-successor-decidable` and
  `history-cover-target-successor-decidable`: D+n; H contains LT, the exact
  per-side equation `DSide[succ n] = (DSide[n] or terminal(EventSide[n]))`,
  decidability of current done, fault and halt. B is decidability of next done.
  This is P59's successor-done recurrence, not a stronger update or an assumed
  next flag. Its ordered transition-law instantiation remains OPEN.
* `history-cover-initial-decidable`: original D; H is exactly P59's initial
  conjunction; B is decidability of DS[0] and DT[0]. No history laws are assumed.

These are conditional logical components only. Establishing component flag
representation/decidability on an actual execution remains OPEN. Each per-site
application must supply PC-to-site binding and correlated opcode reachability,
current flag equality/decidability and interval. No collection of static roots
alone supplies all-n P59 H3/H4. A checked lift/composition and all actual ordered
laws/preservation are still required. No blanket compiler/history claim follows.

## Use index, original links and byte binding

cover-uses.trc is a readable record in original encounter order. Each row is:

```text
[ordinal part function-index block-index global-block-index local-site-index
 actual-word-index original-begin original-end site-name source-op target-op root-id]
```

Spans are half-open offsets into that original part. The validated full P59 site
map retains the additional actual interval, original syntax, definition identities
and qualifier data. The derived site-count is not an acceptance count. Every use
names its paired root; no cold/dead exemption and no dropped terminal alternative.

The original P59 16-artifact bundle is retained byte-for-byte, with only its old
external manifest path renamed p59-manifest.trc so the new root can be manifest.trc.
Old compact/expanded goals are retained as OPEN originals, not read as derivations
or credited from earlier reports. cover-link.trc binds exact P59 schema and expanded
history-step goal bytes, names premise indices [3 4], and lists remaining bridges.
The original instantiation, P59 role table and complete original/dependency closure
are also externally bound. No earlier acceptance is silently carried forward.

New roots use balanced contiguous shards: S=ceil(root-count/16), boundaries
floor(j*root-count/S). Every shard is mandatory and has 1..16 roots; no filter for
only easy cases. Up to 96 roots / six shards is an explicit capacity limit, never
partial success. Current encountered counts are derived, not embedded. Package
size is `20 + 2*S` flat artifacts. cover-roles.trc is finalized from paths before
problems; external manifest pins all complete bytes with computed counts/SHA256.

Each new problem is a bare list with 14 exact kernel roles, in this order:

```text
originals partition compiler-manifest dependencies generator code sites shapes
roles cover-uses cover-link cover-roles history-step-goals goals
```

The final role is exactly goals and binds that shard's bare canonical list. Names
are distinct lowercase/digit/hyphen role IDs, alphanumeric endpoints, <=96 bytes,
not paths. The old P59 problems retain their original bytes and ten roles. There
is no problem/verdict/proof input or circular self-hash. New compact files have
no final LF. Original input bytes are retained, never silently normalized.

Dependencies are regenerated exactly from local manifest, every selected new and
read-only P33/P59/P75 module, the three interfaces and the original P59/P75 host
manifests. Every actual file is hashed; compare rejects a different descriptor
rather than trusting supplied hashes. The executing binary is separately bound.
Compare regenerates all artifacts from actual originals/code/deps/tool and checks
the entire closed directory. No supplied site/goal/count is authoritative.

## Controls / residual validation

Unrun controls cover every legal opcode constructor, asymmetric side/op mutation,
exact balanced H3 and H4 subterms, opcode-independent stutter, fault-only/halt-only
terminal mutations, exact per-side successor recurrence, canonical D/H/B and bare
problem/goals, goal count/digest role binding, synthetic cold/terminal retention,
pair dedup and mandatory auxiliary roots, and full-stream/cold-op substitution.
They generate no proof derivations. Owner must build/admit both closures, execute
controls, generate/compare from the actual complete selected CODE, independently
type/prove every mandatory root and validate exact lifting/composition. Mutate
source/dependency pins, flags, use-index rows, roles and shards in isolated scratch.

Limits inherit P59/P33: original/CODE/dependency captures 4 MiB each; executable
32 MiB; complete inventory/use index 64 MiB each; compact goals/link/roles/problem
4 MiB each; 40 artifact slots. Resource failures stay failures/unresolved. Kernel,
host, OS, compiler admission and source/logic bridges remain trust inputs. Source
inspection, regeneration agreement or any proved subset is not global correctness
or release authority. No generated compiler artifacts belong in Git.