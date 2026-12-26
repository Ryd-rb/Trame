# Fixed-width radix splitting (P47)

Independent `!s2` library and command for mathematical existence, uniqueness,
joining and the bit leaf. No derivations or trusted-rule changes. It consumes
original typed bitwise/shift sites, not proofs, producer output or verdicts.
All generated roots and all operation/source/machine bridges remain **open**.
P39 input/formatting/binding helpers are reused; their selection and model
rules are unchanged. The shared input pin is rebound as described below.

## Build and run

Use this directory's quoted-path `tools.trc` as the scratch build closure's
`bootstrap/host/tools.trc`, never overwrite the original host manifest.
With an independently bound startup reading the selected scratch closure:

```text
./PRIVATE/start.exe build bit_split_obligations PRIVATE/bit_split_obligations.exe
./PRIVATE/start.exe check bit_split_obligations PRIVATE/bit_split_obligations.exe <BitSplitInputPin>
```

`<BitSplitInputPin>` is specific to this exact selected program, manifest and
source packet, not P39's input pin or an executable hash. Preserve startup and
product identities, build/check receipts and exact final source identities.
The author has executed no build or test.

Use an independently installed startup at the explicit path shown above; do not
invoke the Windows `start` command or a shell alias. Run from the source root
whose `compiler.trc` matches the shared installed pin; REPO may be `.`:

```text
./PRIVATE/bit_split_obligations.exe controls REPO
./PRIVATE/bit_split_obligations.exe emit REPO NEWDIR
```

NEWDIR must not exist. Source/goal preparation precedes directory creation;
retain partial evidence after I/O failure and use another fresh destination.
Exit zero means completion of the selected development operation, not proof
acceptance or admission. Bad usage returns 2; recovery diagnostics distinguish
input, I/O and unresolved resource/closed-decoder limits. Do not refresh source
bindings during a run. Owner evidence must retain command, settings, frozen
inputs, start/end/stage durations, exits, diagnostics and the final artifacts.

## Current binding and historical scope

This P253 integration uses the current pin in the shared division `io.trame`;
there is no separate bit-split compiler pin. Static byte review found the
current `compiler.trc` is 33,242 bytes with SHA256
`d2ee4b6c172ed333afaa41e7fc5d9e0fd550749c73cbf964fdca4fcc646ce487`.
All 250 positive-length source parts match their listed SHA256 digests and
total 3,335,868 bytes. This byte audit does not decode or recount operations,
validate width sets, run controls, check proofs or establish source semantics.

The P238 byte audit used manifest SHA256
`88d0bf88f7d8abefd6af469ab0a6b22aeb84bb7d7d8e13be493b437dd1381f18`
and 3,290,127 source bytes; that identity and any results remain historical.

The P220 byte audit used manifest SHA256
`7bd298c8aa8db62cbf556b53e48826bdd7ae3f4b8ff0d9bbe5241383db84adf7`
and 3,221,299 source bytes; that identity and any results remain historical.

The P196 byte audit used manifest SHA256
`9cc4c62a0b46d5117d639b7fbed75329addbb27064a29fe1e9f092584335cefc`
and 3,214,196 source bytes; that identity and any results remain historical.
Changed compiler/dependency bytes require fresh package bindings and owner
validation; this metadata update establishes no new decoded or proof result.

The original P47 source revision was
`6080ea2d874b780df47a1633ca994de011b37029`, with compiler manifest SHA256
`1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff`.
Earlier observations and results apply only to their exact historical inputs,
not the current inventory, masks, width closure, goals or installed products.
Selection, radix formulas, role/part binding rules, helper reuse, controls,
limits and open gates are unchanged. The owner must regenerate and independently
validate both suites with fresh program-specific build/check input pins and
exact final outputs; only the owner handles integration or release decisions.

## Actual input and complete typed coverage

`bs_frozen` uses the independent `r_read_frozen` through P39's pinned wrapper.
It requires the installed compiler manifest SHA256
`d2ee4b6c172ed333afaa41e7fc5d9e0fd550749c73cbf964fdca4fcc646ce487`, exactly
250 positive original part lengths and every source part's actual digest.
The original concatenated bytes, manifest and original boundaries are retained.
A changed manifest, source hash, malformed source, unsupported typed construct
or resource limit refuses the run; no source is repaired, omitted or normalized.
The independent closed source decoder checks all declarations/instructions,
including cold blocks; no second interpreter is introduced.

`inventory.trc` is a compact ordered list of every decoded opcode 16..22:
shl, lsr, asr, and, inv, xor, or. Traversal is original function/block/site
order over all 250 parts, without reachability filtering. Each row retains:

- original part, function, block, site ID, census ordinal and half-open byte
  span relative to that original part;
- operation, result `[destination,typeCode]` and ordered mapped operands;
- classification, operation width and one low-mask count per operand.

An operand is `[typeCode,local,low,high]` in compact sequence notation (commas
here are explanatory only). `local=18446744073709551615` means a literal;
otherwise it is the independent decoder's block-local register index. The
low/high fields are exact u64 limbs. Types 1/2 mean Bool/pointer, 3..7 mean
u8/u16/u32/u64/u128, and 8..12 mean i8/i16/i32/i64/i128. The complete retained
source/spans recover exact site spelling, literal text and variable names.
No literal is confused with a local or with a different-width representation.

`integer-math-open` is not a source-operation success. Bool has its own
`bool-open` status and width zero; Bool is not treated as an integer bit-vector
premise. `unsupported-open` is explicit if the typed decoder admits a future
noninteger selected operation. Currently invalid pointer/other bitwise shapes
are refused by the independent decoder before inventory, never skipped while
reporting complete success. The closed compiler's valid original inputs must
all decode; unsupported inputs cannot receive an affirmative site claim.

For matching integer AND operands only, each literal's **typed bit pattern**
is examined for a nonzero contiguous low mask: exactly k low one-bits, followed
by zero bits through the operation width. The record's corresponding count
is k. Zero, noncontiguous literals and variable operands record zero; their
original type/local/limbs remain explicit, so these cases remain distinguishable.
Both literal positions are considered, not just the right operand. Signed
literals use the independently decoded two's-complement pattern; interpreting
that pattern as a signed arithmetic value is still an open bridge. A full-width
signed -1 pattern is therefore a full-width mask, not a proof of signed AND.
No symbolic/variable mask value is guessed or propagated.

At the historical P47 revision above, read-only textual inspection found
integer operation result types u8,u16,u32,u64,u128,i64,i128, and many separate
Boolean sites. This observation is
not a typed acceptance result. The executable derives the actual width sets
from typed operands/results rather than using a hardcoded list or this prose.

## Width closure and site linkage

`widths.trc` has four increasing numeric sets:

- `operation-widths`: the integer first-operand/operation widths;
- `integer-widths`: every integer operand/result width, including u8 shift
  counts (even though count width is distinct from the shifted value width);
- `low-mask-widths`: actual nonzero k counts from literal AND masks;
- `split-widths`: their recursively closed split tree, including 1.

Every used integer width w and every actual nonzero mask width k is added to
the closure. Each w>1 recursively adds floor(w/2),ceil(w/2) until 1. Numeric
sets deduplicate shared nodes, not source sites. `trees` is a sequence of
`[w,[floor,ceil],[existId,uniqueId,joinId]]`; leaf 1 is `[1,[],[split.bit]]`.
Inventory operation width and per-operand mask counts link each source use to
these exact nodes. Other integer operands (notably shift counts) link by their
recorded type width. This is the complete combinatorial tree/instantiation
**manifest**, not a checked proof that every recursion instance is valid at
an actual source state. Full proof composition/instantiation remains open.

The bit leaf is emitted even if a synthetic input has no integer operation.
It is an independent bounded-Nat theorem, never a Bool/Word bridge.

## Exact agreed kernel interface

`goals.trc` is one unwrapped ordinary compact list
`!1 [[id [D H B]] ...]`. There is a single problem/goal pair. For every closed
width w>1, goals occur in increasing numeric w order as exist, unique, join;
**split.bit is last**. No class-specific generated outputs are kept in Git.

Notation (expanded completely in actual emitted expressions):

```text
N_i = [toZ [v i]]
J(t) = [z 't']
LE(x,y) = [le x y]
LT(x,y) = [lt x y]
E(x,y) = [and LE(x,y) LE(y,x)]
m = 2^floor(w/2)
h = 2^ceil(w/2)
Split(n,q,r) = [and E(n,[add [mul J(m) q] r])
                    [and LT(r,J(m)) LT(q,J(h))]]
```

The decimal representations of m,h and m*h are exact single integer strings.
`bs_pow2` computes decimal powers through 2^128 by bounded digit doubling;
it does not truncate at a host/Word128 boundary. In particular 2^128 is
340282366920938463463374607431768211456, not zero or 2^128-1.

```text
split.w<W>.exist
D = []
H = []
B = [all Nat
     [imp LT(N_0,J(m*h))
      [some Nat [some Nat Split(N_2,N_1,N_0)]]]]
```

The antecedent is evaluated under just n (index 0); inside both existential
binders n,q,r have indices 2,1,0. Neither bits nor quotient/remainder witnesses
are supplied as hypotheses. This proves existence from an arbitrary bounded
Nat carrier, not reconstruction from given bits.

```text
split.w<W>.unique
D = [Nat Nat Nat Nat Nat]  (oldest to newest: n,q,r,q',r')
H = [Split(N_4,N_3,N_2) Split(N_4,N_1,N_0)]
B = [and E(N_3,N_1) E(N_2,N_0)]
```

Both bounded quotient and bounded remainder are included in each relation.
Equality is both non-strict inequalities, never a new inferred equality rule.

```text
split.w<W>.join
D = [Nat Nat]  (oldest to newest: q,r)
H = [LT(N_1,J(h)) LT(N_0,J(m))]
B = LT([add [mul J(m) N_1] N_0],J(m*h))
```

This is the reverse range direction. Forward existence and reverse joining
are distinct obligations; neither assumes the other's conclusion.

```text
split.bit
D = []
H = []
B = [all Nat
     [imp LT(N_0,J(2)) [or E(N_0,J(0)) E(N_0,J(1))]]]
```

Nat/toZ supplies natural nonnegativity in the public mathematical semantics;
there are no Word, uint, sint, supplied-bit, eager-validity or real-state
premises added. All quantification and Int operations are existing chapter-12
terms. No new trusted rule, quotient primitive or proof producer is imported.
The semantic authorities are design/spec/12-proof-kernel.md (Nat, toZ, Int,
order, conjunction, quantifiers), design/spec/03-systems.md (bitwise, shifts,
two's complement, eager validity) and the original source-format rules. This
is not an encoding proof, instruction interpreter or physical lowering model.

## Open gates and nonclaims

`open.trc` explicitly preserves all kernel proofs, Word/uint/sint and signed
representation bridges, actual AND mask correspondence, bitwise/shift execution,
shift-count definedness, eager operand validity, real source-state admission,
reachability/callers, full recursive tree instantiation, native lowering and
host executable provenance. All outputs have unresolved/open statuses.

For example a typed `shl u8` with count 8 can be inventoried and contribute
its width, but its source execution is invalid until a valid-count contract is
established; the width theorem never admits it. Bool is not certified by the
Nat bit leaf. A mask's k-bit shape alone proves no result of actual AND. A
bounded carrier is not presumed to be a source Word's unsigned denotation.
Even complete roots would prove only the stated integer decomposition facts,
not execution, source reachability, caller correctness or machine equivalence.

## Exact role/part bindings

P39's public binding helper is reused without modification. `bindings.trc`
therefore intentionally retains the shared schema tag
`trame.division-bindings/1`: its content is the generic exact part/role mapping,
not a division verdict. It is an independent problem input alongside the new
bit-split inventory/width/open records. No shared checker is edited; the current
shared-pin update is described above.

`problem.trc` is the actual bare ordered Artifact list
`!1 [(bytes COUNT name ROLE sha256 DIGEST) ...]`, with **goals last**. It excludes
itself, derivations and verdicts to avoid circular identities. Original role
order is input-0 (original compiler manifest), input-1 (original concatenated
parts), input-2 (original u64 little-endian lengths), then seven assets: local
tools manifest, this guide, P39's public helper guide, UM-S/kernel/source-format
specifications and compact specification. Then every selected source module
in local tool group/file order, including all read-only P39 helper sources.
Derived roles follow: bindings, inventory, widths, open, goals.

Every consumed file is byte-bound with computed size/SHA256; no digest is
fabricated or borrowed from another program. Original roles map separately to
relative path and retained `input-N.bin` snapshot. The part table gives exactly
250 `[part,path,begin,end,sha256]` entries over the original source concatenation;
commas here again only explain tuple fields. Module identity, exact bytes and
source spelling remain reconstructible through the immutable manifest and
part boundaries. Paths are not Artifact names. Role names are unique lowercase
letters/digits with internal hyphens, beginning/ending letter/digit, <=96 bytes.

Retained path strings are owned copies, valid after tool/asset parser teardown.
Frozen source bytes remain live through binding/emission. All source snapshots
retain exact input bytes, including original line endings. New maintained code
is LF-only UTF-8 without BOM. Generated records use the existing independent
canonical emitter: sorted map keys, shortest atoms, one-space separation,
**no final LF**. Bare arrays use `r_parse_data`; only named manifests/mappings
use `r_parse_record`. Toolchain, installed executable, OS and host adapter
provenance remain explicit trust inputs, not established by source hashes.

## Controls and owner validation

The supplied controls (not run by this author) cover exact powers 1,2^64,2^128;
zero/noncontiguous/full/high-limb masks; unsigned and signed integer masks,
variable operands, Bool, every selected operation kind, dynamic shifts, a
known-invalid eager count retained open, malformed operand/shift types, pointer
refusal, out-of-width literals and trailing data. Mask mutation 7 vs 5 changes
eligibility rather than reusing a low-mask fact. Width 3 exercises unequal
floor/ceil children. Controls check increasing deduplicated root order, exact
arbitrary bounded-Nat leaf schema, the forward all/imp/some/some binder structure,
no generated final LF, cold-block coverage and deterministic actual inventory,
width closure and goals. Width zero and powers beyond 128 are refusal cases.

Real binding controls run after local tool/asset parsers are dropped. They
check retained asset/source paths, every role/path/snapshot, computed Artifact
counts/digests, all 250 original path/digest/boundary entries against retained
source bytes, and exact final partition coverage. This exercises the actual
binding route, not a synthetic substitute.

Owner validation should build/check with this program's input pin, run controls,
emit twice to fresh destinations, compare exact outputs, independently sort-check
all generated terms and contexts, reconcile every selected source site and
literal mask with inventory, check both high limbs and signed patterns, and
verify every problem reference and snapshot/part boundary. Retain all failures
and rerun affected checks after edits. A successful generator/control run is
not a kernel proof, source certificate, native verification or release decision.
