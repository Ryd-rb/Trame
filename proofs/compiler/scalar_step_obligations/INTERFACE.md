# P33: local scalar-step obligations

Historical author scope: this directory only. Historical non-proof inputs were
owner-frozen at 6080ea2d874b780df47a1633ca994de011b37029. No author builds/tests, proof
candidates, producer implementation, peer proof internals or shared edits.
The implementation was unbuilt/untested at original authoring; this is a historical
disclosure, not a claim about later validation. No generated outputs belong in Git.

This binding refresh updates installation identity, not that historical author
base. The strict shared manifest pin below now binds the current main compiler
inputs. Static metadata review recomputed the complete manifest and all 250 named
original module hashes; every module matched its actual manifest row. No build,
execution, replay, new goal count, semantic correctness or closure is claimed.
Regenerate dependencies and all selected CODE/inventories/goals for the new inputs;
old generated artifacts or proof results do not acquire the new identity.

## Commands and binding

From the current manifest-selected source repository root, using separately admitted binaries:

```text
scalar_steps dependencies NEW_DEPENDENCIES.trc
scalar_steps generate compiler.trc CODE NEW_DEPENDENCIES.trc NEW_DIRECTORY
scalar_steps compare compiler.trc CODE NEW_DEPENDENCIES.trc DIRECTORY
scalar_steps_cases
```

`CODE` is the actual selected **complete raw TCODE01** byte stream, not a
fragment, normalized stream, source-only reconstruction, or machine image.
There is no reconstruction-only success mode. `r_read_frozen` captures all
manifest-selected originals, checks individual pins, and independently types
and reconstructs the complete source graph. The current installation manifest's computed
SHA-256 must equal
`d2ee4b6c172ed333afaa41e7fc5d9e0fd550749c73cbf964fdca4fcc646ce487`.
Before selecting any sites, compare every actual CODE byte against the
independent `r_source_words` reconstruction. A separate bounded binary reader
then consumes actual headers, signatures, every instruction, literal/local,
edge payload and final sentinel through exact EOF, including cold code.
Decoded scalar operands/results and sequential destinations must match the
original typed graph. Normalization of signed literal words is explicit
width trimming, not a substitution of source operands for target operands.
The original opcode spelling and source spans remain in every site row.

The dependency command writes a fresh canonical trame.sources/1 descriptor
for the local host manifest and every module in all its groups. Generate and
compare independently read and hash every listed file and require the complete
selected closure. Neither accepts supplied hashes without checking bytes.
The generator's own executable is captured and bound as a separate role.
The admitted compiler/host/OS and proof kernel remain trust inputs: source
pins and a self-image binding do not prove their semantics or provenance.

All inventory sites in op classes 8..15 and 23..26 are retained in original
function/block/instruction order **before mathematical goal generation**.
No expected totals are accepted or embedded. Unsupported members are explicit
`unsupported-type-or-division` rows, not omissions. No reachability filter.

Supported: eq/lt/le/select on bool where legal, and all signed/unsigned
8/16/32/64/128-bit integers; checked/wrapping add/subtract/multiply. Pointers
are excluded. Division/remainder stay inventoried and unproved because their
exact signed quotient/remainder and exceptional-pair lowering is not supplied
in this version. All other opcode classes remain unproved. No range-safety,
CALL/GO/RET/IF, bitwise, interpreter, complete-function or global claim.

## Exact D/H/B interface for the proof candidate author

Every `goals-N.trc` is canonical compact, no LF:

```text
!1 [[scalar-ID [D H B]] ...]
```

No proof nodes or derivations are generated. Only chapter-12 sorts and terms
are used: Bool, Nat, Int, Word, Map; v, word, z, uint, sint, add/sub/mul,
wrap, eq/lt/le, ite, and, imp, read and put. No new trusted rules/evaluator.

For n=2 arithmetic/comparison operands or n=3 eager select operands, D is:

```text
[source operand sorts in order,
 target operand sorts in order,
 [Map Nat resultSort], [Map Nat resultSort], Nat, Nat]
```

Integers are `[Word w]`; Boolean values are Bool. D is oldest to newest.
Source operand i has `[v (2*n+3-i)]`; target operand i has
`[v (n+3-i)]`. Last four variables are source frame `[v 3]`, target frame
`[v 2]`, arbitrary index `[v 1]`, and destination `[v 0]`.

H, in exact order:
1. For each operand i, equality of paired source and target variables.
2. For source, then target, visit operands in order: literal variables equal
   their exact typed constant; a repeated local yields equality with every
   earlier occurrence of that same local. Distinct locals remain independent.
3. Source and target frame equality.

All select candidates are independently bound, even the unselected one.
No operation's safety condition is introduced as a hypothesis.

Construct each side's math expression independently from its own decoded
opcode/operands. Integer arithmetic and ordering use uint or sint according
to the original/decoded type. eq uses typed Word/Bool equality; select is
ite over three already available values. Arithmetic result is wrap(w,math)
on success. Checked arithmetic definedness d is the conjunction
`min(type) <= math` and `math <= max(type)`; all other supported steps have
d=true. Bounds and constants use exact 128-bit decimal serialization, never
host numeric approximation. Let s/t denote source/target, Vs/Vt their result
terms, and Us=`put(sourceFrame,destination,Vs)`, Ut similarly. B is exactly:

```text
and(eq(ds,dt),
 and(eq(imp(ds,false),imp(dt,false)),
  and(imp(and(ds,dt),eq(Vs,Vt)),
   and(imp(ds,eq(Us,Ut)),
    imp(and(ds,imp(eq(index,destination),false)),
        and(eq(read(Us,index),read(sourceFrame,index)),
            eq(read(Ut,index),read(targetFrame,index))))))))
```

This describes one typed local-value bank and an arbitrary non-destination
index. It is not a full heterogeneous VM state, input-reachability theorem,
fault trace or interpreter transition. Connecting decoded operations,
abstract frames, concrete faults, ticks and observations to operational
semantics is an explicitly **unproved semantic bridge**. Correspondence
hypotheses are locally instantiated from exact original definition identities;
no source/target result equality is assumed. Matching fault predicates is not
a proof of range safety or absence of faults.

## Site identities, classes, shards and roles

`sites.trc` has format trame.scalar-step-sites/1, ordered sites and status open.
Each row is:

```text
[part functionOriginalBegin functionOrdinal blockOrdinal
 [stepNode begin end] siteName originalOpcodeTuple wordOffset destination
 [resultBindingSpan sourceResultType decodedTargetResultType]
 sourceOperands decodedTargetOperands [OperandBinding...] classOrUnsupported]
OperandBinding = [[operandNode begin end] ~|[definitionBindingNode begin end]]
```

Operands are ordered `[typeCode localIndexOrAllOnes lowBits highBits]`.
Type codes are Recovery's public codes (bool=1, ptr=2, unsigned=3..7,
signed=8..12 in increasing width). Literal register sentinel is all-ones.
Definition bindings include block parameters and prior step results; they are
looked up by original typed local indices, never by a guessed variable name.
Exact module bytes and positive source partition lengths seal the spans.

`shapes.trc` lists `[scalar-ID Shape]`. Shape contains source and decoded
opcode, result type, and for each operand its type plus either exact literal
bits or normalized first-equal-local position. Class lookup compares full
shape bytes; no digest-only equality or count-based admission. Every site
undergoes decoding and exact instantiation checks, even class duplicates.
IDs are scalar-0, scalar-1, ... in first-occurrence order; they are not paths.
There are at most 65,536 classes and 4,096 shards. Production shards are
balanced to 8..16 classes each: S=ceil(count/16), boundaries floor(j*count/S).
This preserves global order and covers every class without a short tail.
A bundle with fewer than eight classes is explicitly unsupported; the
in-memory format controls can still exercise smaller goal lists directly.
A changed opcode, signedness, literal, correlation, destination, cold site,
source partition, dependency, role path or selected code cannot be hidden
by a previous class. Compare regenerates all expected files independently
of supplied inventories/goals; this is one implementation's regeneration,
not a claim that two separate generator implementations were reviewed.

`manifest.trc` binds role IDs to actual byte counts and computed SHA-256s.
Artifacts: complete original concatenation, exact positive partition table,
original compiler manifest, checked dependency descriptor, generator executable,
complete selected code, sites, shapes, separately pinned roles table, then
paired goal/problem shards. `roles.trc` binds role IDs to flat paths; role IDs are lowercase
letters/digits/hyphens, distinct, <=96 bytes, and never paths. The roles table
has no self-hash: its bytes are pinned by the manifest. The manifest is the
external root, not its own artifact. For each shard N, `problem-N.trc` is the directly consumable kernel input:

```text
!1 [(bytes N name originals sha256 DIGEST) ... (bytes N name goals sha256 DIGEST)]
```

Its exactly ten named records each contain only `bytes`, `name`, `sha256`,
in that canonical key order. The first nine names, in exact order, are
`originals partition compiler-manifest dependencies generator code sites
shapes roles`; the last name is exactly `goals`, not the external `goals-N`
artifact ID or filename. Counts and SHA-256s are computed from those actual
artifact bytes and that shard's exact bare goals bytes. No problem, verdict,
derivation, proof body or other goal shard is a problem-input role.
The external roles table and manifest still bind `goals-N` and `problem-N`
filenames and bytes. Construct all path-only role entries first, finalize the
roles bytes, then compute problem rows, then seal the external manifest.
Thus problems bind the finalized roles table without any self-hash/cycle.
Neither goal nor problem arrays carry a verdict; metadata status stays open.
D/H/B terms and all semantics are unchanged by this packaging boundary.

Generation requires an absent directory and absent files. Compare requires
a closed directory and byte-for-byte regeneration of every file. Missing,
extra, altered or renamed files fail. No proof input or count is consumed.
No new compact output has a trailing LF; alternate original bytes are retained.

Limits: inherited originals/CODE <=4 MiB each; dependencies <=4 MiB; executable
<=32 MiB; inventory <=64 MiB; shape file and goal shard <=16 MiB each; individual
sequent <=1 MiB; <=65,536 local indices/block and classes; <=16,384 artifacts (including paired problems).
Host allocation/resource failure is unresolved or failure, never success.
Library functions in decode/terms/driver have no OS entry; ss_bundle takes
(c,frozen,actualCode,checkedDependencyBytes,toolBytes) and returns role/path/bytes
rows. Inputs remain caller-owned; use a bounded host invocation/process lifetime
because intermediate term/graph allocations are not fully reclaimed on error.

## Owner build and controls (not run by author)

Copy the listed closure to scratch and local tools.trc to scratch's
bootstrap/host/tools.trc. The frozen host manifest requires single-quoted
paths; underscore group/program names are used. Do not edit the shared manifest.
From scratch, using a separately bound start executable and absent destinations:

```text
start build scalar_steps NEW.exe
start check scalar_steps NEW.exe SCALAR_STEPS_INPUT_PIN
start build scalar_steps_cases NEW_cases.exe
start check scalar_steps_cases NEW_cases.exe SCALAR_STEPS_CASES_INPUT_PIN
```

Use each program's distinct, independently bound 64-digit INPUT_PIN for its
exact selected manifest/source packet (not the product digest). Obtain/verify
that program-specific input identity from the admitted build route and receipt;
never reuse the CLI pin for the controls closure or infer a pin from a candidate.

Join builds/checks, independently admit the products, then run the commands
above from the original frozen repository root, not scratch. Retain tool pins,
all commands/settings/start/end/exits and complete diagnostics. A matching build
or regenerate/compare result is not a compiler correctness proof.

Controls use in-memory synthetic source only. They exercise cold-site retention,
u64 and i128, eager selection, exact canonical bytes/DHB, deterministic goals,
target-op substitution, full-stream cold sentinel/header/opcode mutations,
literal-shape mutation, 128-bit decimal bounds and explicit exclusion gates.
Packaging controls exercise the emitted bare goals, exact ten problem records,
nine-role order, final goals binding, computed byte counts/digests, canonical
bytes without LF, binding mutation/refusal, and balanced8..16-class boundaries.
They do not supply derivations or expected real-compiler totals. Integration
must additionally mutate source/dependency pins, destination/operand words,
roles, shards and directory closure against actual selected complete CODE.
All builds, controls, independent kernel typing and end-to-end validations
remain owner-run and outstanding. No release authority.
