# Unconditional natural point projections (P79)

Independent `!s2` library + CLI. Source reading, typed census, exact powers,
formatting and bindings reuse P39/P47/P61 algorithmic helpers read-only.
No prior proof, verdict, named lemma or supplied decomposition is imported.
All mathematical roots, actual-operand correspondence and execution gates
remain open. No builds/tests have been executed by this author.

## Build and run

Use this directory's quoted-path `tools.trc` only as scratch
`bootstrap/host/tools.trc`, preserving the original host manifest. With an
independently bound startup reading the selected scratch source closure:

```text
start build point_projection_obligations PRIVATE/point_projection_obligations.exe
start check point_projection_obligations PRIVATE/point_projection_obligations.exe <PointProjectionInputPin>
```

The input pin must be independently established for this exact program,
manifest and packet, not another program's pin or the executable hash.
Run the resulting command from the original frozen source root; REPO may be `.`:

```text
PRIVATE/point_projection_obligations.exe controls REPO
PRIVATE/point_projection_obligations.exe emit REPO DIR
```

DIR must not exist. All source/goal preparation precedes directory creation.
Keep partial outputs after an I/O failure and retry in another fresh directory.
Zero exit means development completion, never kernel proof or source admission.
Usage returns 2; recovery diagnostics retain input/I/O/unresolved-resource
failures. Freeze sources; retain command, settings, input/tool identities,
start/end/stage durations, exits, diagnostics and final output evidence.
The optional regenerated-compare command is not implemented: owner replay can
emit twice to fresh locations and compare exact files, without another driver.

## Exact public schema, names and order

`N_j=[toZ [v j]]`, `J(t)=[z 't']`, and
`E(x,y)=[and [le x y] [le y x]]`. For every position i, including zero,
A=2^i and T=2^(i+1) are exact single decimal integer literals. Define:

```text
R_i(n,q,b,l) =
 [and E(n,[add [mul J(T) q] [add [mul J(A) b] l]])
      [and [lt b J(2)] [lt l J(A)]]]
```

All variables are Nat, projected with toZ before Int arithmetic. The generator
expands this notation completely. There is no Word->Nat premise and no
assumption that a bit, low prefix or quotient already exists.

For increasing i, emit precisely these three roots in this order:

```text
point.i<I>.exist
D = []
H = []
B = [all Nat [some Nat [some Nat [some Nat R_i(N_3,N_2,N_1,N_0)]]]]
```

Inside the three existential binders, n,q,b,l are indices 3,2,1,0.
Existence is unconditional over **every natural dividend n**, not only a
bounded machine integer, and has no named theorem hypotheses or given bits.
The high quotient is intentionally unbounded here. At i=0, l<1 forces the
natural low prefix to zero; the boundary is not dropped or replaced.

```text
point.i<I>.unique
D = [Nat Nat Nat Nat Nat Nat Nat]  (n,q,b,l,Q,B,L)
H = [R_i(N_6,N_5,N_4,N_3) R_i(N_6,N_2,N_1,N_0)]
B = [and E(N_5,N_2) [and E(N_4,N_1) E(N_3,N_0)]]
```

This applies to arbitrary two valid decompositions, not only witnesses
constructed by a chosen algorithm. Both bit and low-prefix bounds are in
both relations; no uniqueness property is silently assumed.

```text
point.i<I>.endpoint
D = [Nat Nat Nat Nat]  (n,q,b,l)
H = [R_i(N_3,N_2,N_1,N_0) [lt N_3 J(T)]]
B = E(N_2,J(0))
```

The endpoint is a meaningful conditional arithmetic statement for every i.
It does not replace unconditional existence with a bounded domain. It also
does not assert that a real source Word has this natural denotation.

No named prerequisite sequent, div-by-A theorem, div-by-2 theorem, imported
proof or new kernel inference rule is placed in any H. Proof producers must
construct the existence/uniqueness results separately; division by A and then
2 is an available mathematical strategy, not an accepted proof fact. Nat,
toZ, exact Int literals, arithmetic, order, conjunction and quantifiers follow
design/spec/12-proof-kernel.md; actual bitwise/shift validity remains governed
by design/spec/03-systems.md and the frozen typed source rules.

## Exact shard package

Let M be the maximum width from the actual P47 recursive width inventory.
Positions 0..M-1 are partitioned into consecutive half-open ranges
[8*s,min(8*s+8,M)). Shard s emits `shard-S-goals.trc` and its own
`shard-S-problem.trc`. Goals are the bare list `!1 [[id [D H B]] ...]`,
not a named record. Each shard has at most eight positions/24 small roots.
For M=128 this is exactly sixteen eight-position shards; no positions or
endpoints are omitted. Each i+1 threshold is exact through and including
2^128 = 340282366920938463463374607431768211456, never Word128 truncation.

Each problem is the actual bare ordered Artifact list
`!1 [(bytes COUNT name ROLE sha256 DIGEST) ...]`, with exact role **goals last**.
Every count/digest is computed from actual bytes. It references all captured
original inputs, then shared bindings, inventory, widths, coverage, open,
roles, then this shard's goals. It excludes itself, the package index,
derivations and verdicts to avoid circular identities. No problem reference
is fabricated from another shard's goals.

Shared artifacts are stored once, not copied into every shard. `manifest.trc`
(format trame.point-package/1) lists each shard as
`[shard,first,past,problemPath,problemArtifact,goalsPath,goalsArtifact]` and has
unresolved status. Commas in this guide are explanatory only. The package
index's problem Artifact roles are problem-S; each goals reference has role
goals within its shard. `roles.trc` explicitly maps original/shared role IDs
to flat package paths, and maps each shard's problem/goals roles to its
particular filenames. Paths are not Artifact names. Role IDs are distinct in
each problem, lowercase letters/digits with internal hyphens, beginning/ending
letter/digit, <=96 bytes. Recording a file path in roles creates no proof fact.

All records and snapshots are bounded by the existing 4 MiB parser/output
limit; exceeded limits refuse rather than truncate the goal population.
Per-position formulas and kernel contexts are constant-sized, avoiding full
128-bit witness vectors in every proof node. No proof-size/performance result
is asserted without checking the actual independent derivations and artifacts.

## Source grounding and complete use linkage

Read-only `bs_frozen`/`r_read_frozen` pin compiler.trc SHA256 to
1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff, retain
exactly 250 original part boundaries, and verify every original module's actual
bytes against its manifest digest. No source binding refresh is performed.
The original manifest, complete concatenated original parts and original
little-endian u64 lengths are retained through shared helpers.

P47's complete typed `inventory.trc` is retained unchanged in shape: every
selected and/or/xor/inv/shl/lsr/asr site, including cold blocks and Bool/open
cases, original part/function/block/site identity and half-open original span,
result type/destination, literal/variable linkage and both exact operand limbs.
The assignment's 3642 inventoried uses must be reconciled against these exact
rows; no favorable count alone constitutes coverage evidence. The generator
never replaces the typed census with a hardcoded count or a text-only scan.
`widths.trc` retains actual integer, operation, low-mask and recursive widths.

`coverage.trc` has maximum-width, correspondence-open status and `uses` tuples
`[inventoryOrdinal,kind,operandIndex,width,firstPosition,pastPosition]`.
Every integer operand, result and actual nonzero literal low-mask use has an
entry, with firstPosition=0 and pastPosition=width. That precise half-open range
links all of its positions to point.i<I> roots, with shard floor(i/8). This
compact universal range avoids repeating every source use hundreds of times.
Low masks and odd widths retain their actual widths, not rounded powers of two.
Bool/unsupported cases remain explicit in inventory without an unproved integer
projection claim. The typed local index and original span, not just a site name
that may repeat in other functions, identify the exact source occurrence.

## Input closure and byte preservation

`pp_inputs` reuses P61's retained input/helper closure and adds this local
manifest, this guide and every source selected by the local manifest. All
selected P39/P47/P61 algorithmic helper sources and public guides consumed in
that chain are bound; their files remain unchanged. Some helper paths have
multiple role-local snapshots from successive closures, intentionally bound
as actual input bytes, not substituted authorities or shared writable outputs.
The local manifest is parsed from its retained snapshot, not an unbound reread.
Retained path names are owned copies that survive parser teardown.

`bindings.trc` reuses P39's generic public mapping schema
trame.division-bindings/1. It records `[part,path,begin,end,sha256]` entries for
all 250 original parts and `[role,path,snapshot]` for original inputs. Each
input-N Artifact corresponds to its exact retained input-N.bin bytes. Shared
frozen byte owners remain live during problem construction and emission.
No actual source bytes are reconstructed from canonical syntax or normalized.

New maintained files are LF-only UTF-8 without BOM. Generated compact records
use the existing independent canonical emitter: sorted map keys, shortest atoms,
one-space separators and **no final LF**. Bare arrays use r_parse_data; named
manifests/mappings use r_parse_record. No generated class outputs or proof art
belong in Git. Installed startup, executable, hashing/host adapters and OS
provenance remain explicit trust inputs despite binding their selected sources.

## Controls, replay and remaining gates

Supplied controls (not executed here) cover the zero-position relation, exact
root order/arity and absence of existence hypotheses, all/three-some Nat binder
structure, tiny/partial/first/final shards, position 127's high-limb threshold,
empty/oversized/out-of-profile shards and missing roots. Actual frozen replay
checks every shard, deterministic goal bytes, complete 0..width coverage ranges,
source-path survival after parser drop, role-path mapping, all actual problem
Artifact role order/counts/digests, goals-last and no generated final LF.
The same full shared material builder is used by emit and these controls.

Owner validation should build/check with this program's pin, run the supplied
controls, emit twice to fresh directories, independently validate each shard's
kernel sorts/contexts/formulas and package/role references, reconcile every
original source occurrence and mapped operand, and check original part
boundaries and final exact bytes. Negative source/manifest-pin mutations must
refuse without regeneration of expected source hashes. Preserve all failures.

`open.trc` keeps every kernel proof; Word/Nat/Int and actual-operand
correspondence; adjacent projections into one vector; eager definedness;
source-state validity and reachability; actual execution/refinement; native
lowering; and host executable provenance unresolved. Mathematical point
existence/uniqueness is not an assembled bit-vector theorem, real-state
admission, source certificate, safety verdict, physical result or release.
