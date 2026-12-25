# P75 conditional prefix-history components

Source-only candidate. Prior P59/P33 originals stay read-only and unchanged.
No author builds/tests, proof derivations, producer input or release authority.
The local library links P59 terms, complete source/CODE inventory and dependency
capture, plus P33 binding helpers; no long helper is reimplemented.

## Commands (owner-run)

Copy the selected closure and local tools.trc into private scratch (manifest at
bootstrap/host/tools.trc). Never overwrite the original shared manifest. Build
and independently admit the two closures with their distinct input-packet pins:

```text
start build history_obligations NEW.exe
start check history_obligations NEW.exe HISTORY_INPUT_PIN
start build history_cases NEW_cases.exe
start check history_cases NEW_cases.exe HISTORY_CASES_INPUT_PIN
```

Run from the original frozen source root, with absent dependency/output paths:

```text
NEW.exe dependencies NEW_DEPS.trc
NEW.exe generate compiler.trc ACTUAL_COMPLETE_CODE NEW_DEPS.trc NEW_DIRECTORY
NEW.exe compare compiler.trc ACTUAL_COMPLETE_CODE NEW_DEPS.trc DIRECTORY
NEW_cases.exe
```

Pins must come from the admitted route, not a candidate or product hash.
CODE is separately supplied complete raw TCODE01, never silently replaced by
source reconstruction. The original compiler manifest must hash to
1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff.
P59 si_inventory checks full source reconstruction equality and independently
consumes actual functions, blocks, instructions, ordered typed operands/results,
destinations, terminal alternatives and sentinel through exact EOF. Its complete
original definition/site/TCODE mapping is retained, including all cold sites.
No expected compiler counts or reachability optimization are used.

hi_bundle(c,frozen,actualCode,checkedDependencies,toolBytes) is the standalone
library entry, assuming caller authentication identical to the CLI. Inputs are
caller-owned. Use a bounded host invocation: intermediate allocations, including
on failure, are not fully reclaimed. This is not a new evaluator or kernel rule.

## Exact four mandatory local roots

Let D,H,B be the original P59 history-step sequent, recovered from si_concrete(+).
Let I be the original history-instantiation sequent from si_concrete(-). Both
original sequents' D and H must agree literally, with arities 17 and 11. Neither
original is replaced by these components. Under appended Nat binder n:

```text
LT    = B[2][1]
Inv   = B[2][2][1]
Next  = B[2][2][2][1]
Match = B[2][2][2][2]
S     = H[1][2][2]
T     = H[2][2][2]
Dich  = H[4][2][2]
Rnext = Next[1][1][1]
DoneS = [read [v 5] [v 0]]
DoneT = [read [v 4] [v 0]]
not X = [imp X -]
```

These positions are zero-based, exactly the authorized public contract. No LT or
additional safety, completeness or history premise is silently inserted. Each
shard has exactly one `[id [D H B]]` root, in mandatory order:

| Shard | ID | D | H (exact order) | B |
| --- | --- | --- | --- | --- |
| 0 | history-component.active-update | D + Nat | Inv, S, T, (not DoneS and not DoneT), (Rnext and Match), Dich | Next and Match |
| 1 | history-component.terminal-stutter | D + Nat | Inv, S, T, (DoneS and DoneT) | Next and Match |
| 2 | history-component.initial | D | original H[0] only | Inv opened at n=0 |
| 3 | history-component.induction | D | original H[0] only | original B implies I.B |

S and T retain the full per-side instantiated definitions, not just state
recurrences. Dich retains both sides' explicit terminal OR negated-terminal
alternatives. Initial generation expands P59's invariant at zero; an independent
structural binder-opening control checks the exact literal result. All terms
remain expanded kernel syntax, with no opaque new symbol or proof derivation.

## Binding and OPEN originals

The complete original P59 bundle is regenerated through si_bundle with the exact
current source/dependency closure and selected CODE. Its 16 artifact byte strings
are retained unchanged. Only the external name/path of its old manifest becomes
p59-manifest / p59-manifest.trc so the new external manifest can be manifest.trc.
Its original roles/schema, compact goals/problem and expanded history-step and
history-instantiation goal/problem byte strings remain untouched. Existing P59
roles paths still point at the retained original flat files. The old compact
roots and both expanded claims remain OPEN; retaining bytes is not replay.

Eight additional files are mandatory goals-0..3.trc and problem-0..3.trc. Together
with open-link.trc, component-roles.trc and the new manifest.trc there are exactly
27 artifacts. No derivation/verdict input is read. The open link pins the nine-role original/source/dependency/CODE closure and the exact
recovered history-step-goals and history-instantiation-goals Artifacts and states
status open and subset-entails-whole false. The pinned original schema retains
its full dependency/OPEN-obligation descriptions. There is no assertion that a
successful subset or even all four component proofs establish the whole program
without separately checked composition and the actual required premises.

Each new problem is a directly usable bare list of 15 kernel Artifacts, with
computed counts/SHA256 and exact order:

```text
originals partition compiler-manifest dependencies generator code sites shapes
roles p59-manifest component-roles open-link history-step-goals
history-instantiation-goals goals
```

The last role is exactly goals and binds that shard's exact bare goals bytes.
These are distinct lowercase/digit/hyphen role IDs, alphanumeric endpoints,
<=96 bytes, never paths. Original P59 problems keep their original ten records.
component-roles.trc maps every pre-manifest artifact role to its flat path;
finalize it before component problems. The new external manifest pins that table,
all preserved original artifacts, the open link and every mandatory shard. There
is no self-hash/circular problem binding. Goals-0..3 must all be present even if
only one proof is attempted; compare requires the entire closed directory.

Dependency generation reuses P59 file capture and hashes the new local manifest,
every listed P33/P59/new source, this interface, and the original P59 interface
and host manifest. Generate/compare regenerate and byte-compare the exact
canonical descriptor; every actual selected file is hashed, not trusted from a
submitted digest. Complete original bytes/positive partition and manifest,
actual CODE, inventory and running executable bytes are pinned. No personal paths
are emitted. New compact files use canonical emission without final LF; original
input bytes are retained. The closure must remain frozen while validating.

## Controls and limits

Owner-run controls compare all four literal D/H/B sequents against an independent
expansion: explicit public domain schema, seven per-side laws, both terminal
alternatives, full invariants/event matching, independent zero substitution, and
independently expanded induction conclusion. Every D/H/B part is mutated and
must differ/refuse. Controls assert the four IDs/order, singleton shards,
canonical bare goals/problem arrays, and the independent literal 15-role order
with every byte count/digest checked against actual artifact bytes. A synthetic
source with cold return exercises the real complete capture/packaging path.
These controls supply no derivations and have not been run by the author.

Bounds inherit P59/P33: original closure, CODE and dependencies each 4 MiB;
executable 32 MiB; complete inventory 64 MiB; each compact goal/problem/schema
4 MiB; 32 artifact slots. Resource failures are not success. Parser cleanup
precedes release of borrowed originals. Matching regeneration is one generator's
reconstruction, not a second audited implementation or a theorem.

All component proofs, both original expanded claims, semantic/caller/state-history
instantiation, event chronology, ownership/validity, progress and global compiler
correctness remain OPEN until exact independent replay/composition establishes
them. Owner validation must build/check each closure, run controls, generate and
compare against actual complete CODE, independently type/prove all mandatory
roots, mutate dependency/source/code/role/shard bindings and retain diagnostics.
No generated class-specific artifacts belong in Git. Failed proof is unresolved,
not fault finding, and no subset grants release authority.