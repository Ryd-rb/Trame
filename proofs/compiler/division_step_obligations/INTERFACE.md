# P54: relational DIV/REM step obligations

Source-only candidate. No build, test, derivation or proof verdict was produced
by the author. All prior proof folders are unchanged. Authorized read-only P33
library reuse supplies full TCODE01 decoding, operand/literal handling, original
site spans/definition identities and kernel Artifact binding. Conversion's public
binding/packaging surface is adapted locally; no decoder or long scalar driver
is duplicated. The local manifest selects P33 modules directly.

## Owner commands

Copy the selected closure and local tools.trc to scratch as bootstrap/host/tools.trc;
never replace the original host manifest. Build/admit each program separately:

```text
start build division_steps NEW.exe
start check division_steps NEW.exe PROGRAM_INPUT_PIN
start build division_steps_cases NEW_cases.exe
start check division_steps_cases NEW_cases.exe CASES_INPUT_PIN
```

Pins are the independently admitted selected-source input identities, not product
hashes and not invented values. Then run from the original frozen source root:

```text
NEW.exe dependencies NEW_DEPENDENCIES.trc
NEW.exe generate compiler.trc ACTUAL_COMPLETE_CODE NEW_DEPENDENCIES.trc NEW_DIRECTORY
NEW.exe compare compiler.trc ACTUAL_COMPLETE_CODE NEW_DEPENDENCIES.trc DIRECTORY
NEW_cases.exe
```

CODE is the separately selected actual complete raw TCODE01, not a reconstruction
substituted for the selected target. The original manifest SHA256 is fixed at
1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff.
`r_read_frozen` independently parses/types every original module and retains full
bytes, exact manifest and part boundaries. P33's ss_walk first compares every CODE
byte against independent source reconstruction, independently decodes the complete
actual stream through exact EOF, and inventories all scalar sites including cold
DIV/REM before P54 mathematical deduplication. No expected compiler totals are
hardcoded. P54 revisits every original DIV/REM, decodes its actual target operands,
result type, opcode/qualifier and sequential destination with ss_decode_step, and
constructs both sides separately. All ten integer types and dynamic operands are
supported; no value domain is prefiltered to safe inputs.

`dv_bundle(c,frozen,actualCode,checkedDependencyBytes,toolBytes)` is the standalone
library entry; callers validate dependencies and the fixed manifest pin as the
CLI does. Inputs remain caller-owned. Use a bounded host process lifetime:
intermediate decoder/term allocations, particularly on failure, are not fully
reclaimed. There is no new evaluator, proof rule, division term or proof search.

## Exact theorem / proof-author interface

Each bare canonical `goals-N.trc` contains `[division-ID [D H B]]` entries. No final
LF and no proof nodes. IDs are first-occurrence `division-0`, `division-1`, etc.
Dedup uses the *entire exact sequent bytes*, including both independently built
sides, literal values, signed interpretation, width, alias constraints, and output
coupling. Different but mathematically equivalent shapes need not deduplicate.

D, oldest to newest, is:

```text
[[Word w] [Word w] [Word w] [Word w] Int Int [Word w]]
```

These are source n,d; target n,d; arbitrary mathematical q,r; arbitrary result word.
Source operands use `[v 6]`, `[v 5]`; target `[v 4]`, `[v 3]`; q=`[v 2]`,
r=`[v 1]`, result=`[v 0]`. There are no frame variables or execution assumptions.

H, in order: two paired operand equalities; then source, then target literal and
repeated-local equalities in operand order, as in P33. No definedness, nonzero,
representability, quotient, remainder or output-match premise is added. Literal
constants use P33's exact trimmed typed Word decoding. Distinct locals remain
independent. H does not assert a quotient exists or is unique.

Each side independently interprets its own operands as `uint` or `sint` according
to the decoded integer type. Let those integers be n,d, bounds L,U for that type.
Zero-fault is d=0. Signed-overflow-fault is n=L and d=-1; unsigned overflow-fault
is false. Definedness ds/dt is the conjunction of negations of those two faults.
Negation is `imp P -`; no unsupported `not` or division operator is introduced.

Each side's exact admissible relation is the conjunction of:

* that side's definedness;
* n = d*q + r, with the product retained as mathematical `mul`;
* abs(r) < abs(d), where abs(x) is `ite (x<0) (0-x) x`;
* r=0 or sign(r)=sign(n), written with `ite`, not an unsupported operator;
* L <= q <= U and L <= r <= U;
* result word = `wrap w q` for actual DIV, or `wrap w r` for actual REM.

B is an ordered conjunction of equalities: ds=dt; zero-faultS=zero-faultT;
overflow-faultS=overflow-faultT; total-faultS=total-faultT; and **Boolean equality
of the entire two admissible relations**. The last relation is not replaced by
an implication with an assumed quotient or an opaque output function. q,r and
result are arbitrary domain variables on both sides. Source/target terms are
built separately from their own decoded inputs and actual operation.

This proves only a candidate pointwise equivalence of specified relations after
independent kernel checking. Existence/uniqueness of q,r, quotient construction,
operand-state bridges, source/target semantic bridges, safety, state/frame,
execution, whole-function behavior and global compiler correctness remain OPEN.
In particular no safe-execution theorem, fault witness, P39/P40 positive literal
Nat witness, or termination theorem follows. Failed proof search is unresolved.

## Inventory / binding / shards

`sites.trc` is a closed record with division-sites, format, full-inventory fields.
The embedded P33 full-inventory retains original part/function/block/site spans,
original spelling, literal keys, local definition identities, result binding,
source/target types, actual word offsets and destinations. P54 division-site rows
are `[function-index block-index step-index actual-word-index destination class-id]`;
these link to those complete originals and full-inventory entries without copying
all identity fields again. Non-DIV/REM classes remain unproved.

Packaging follows the public P33 interface: originals.bin, partition.bin, exact
compiler.trc, checked dependencies.trc, captured generator.bin, actual code.bin,
sites.trc, shapes.trc, separately pinned roles.trc, paired goals-N/problem-N files,
and external manifest.trc. The nine non-goal roles are exactly originals,
partition, compiler-manifest, dependencies, generator, code, sites, shapes, roles;
last problem role is exactly goals. Actual byte counts and computed SHA256 bind
all consumed files. Names are distinct role IDs (lowercase/digits/hyphens,
letter/digit endpoints, <=96 bytes), never paths. The roles table maps flat paths;
manifest pins it. Finalize roles before problems: no self-hash/circular binding.
Dependency descriptor must cover exactly local manifest and every listed source;
every digest is recomputed from actual bytes, including reused P33 sources.

Shards use S=ceil(class-count/16), boundaries floor(j*class-count/S), 1..16 roots
per shard, covering every class exactly once; 1..65536 classes supported. Compare
regenerates all artifacts from originals and actual selected CODE, requiring a
closed directory and exact byte equality, not trusting supplied inventory/goals.
Matching regeneration is not an independent second implementation or proof.
Limits inherit P33 (4 MiB original closure/CODE/dependencies, 32 MiB tool image,
64 MiB inventory, 16 MiB shapes/goals, 1 MiB single sequent, 16384 artifacts).
No machine paths, generated compiler-specific output or derivations belong in Git.

Controls (owner-run only) cover all integer widths/signedness, unsupported types,
no safety/output premises, canonical D/H/B, DIV/REM coupling mutation, unsigned
exception gate, dynamic and literal/exceptional operands, cold-site inventory,
canonical bare goals/problem arrays, exact ten problem roles/counts/digests,
complete stream and cold-op mutations, and 1..16 shard bounds. They are synthetic
format/contract controls, not image tests or proof derivations. Owner integration
must additionally mutate source pins, dependencies, signed literal limbs,
destinations, aliases, roles and shard files against the actual complete selected
code, independently type/check every emitted goal and obtain external proofs.
All runtime/control/proof outcomes remain outstanding until actually observed.