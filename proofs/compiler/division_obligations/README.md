# Unsigned literal division obligations (P39)

Independent `!s2` library (`model.trame`, `io.trame`) and isolated command.
No derivations, producer internals, new trusted rules, linked interpreter,
real-state admission, physical claims or release authority. Every generated
root and every source/machine bridge is initially **open**.

## Build and run

The owner builds selected sources with this directory's `tools.trc` copied
only to the scratch `bootstrap/host/tools.trc`. Preserve the original manifest.
Every host-manifest source path is single-quoted. Program/group names use
underscores, not hyphens. With the independently bound startup reading the
scratch closure:

```text
./PRIVATE/start.exe build division_obligations PRIVATE/division_obligations.exe
./PRIVATE/start.exe check division_obligations PRIVATE/division_obligations.exe <DivisionInputPin>
```

`<DivisionInputPin>` must be the independently established input pin for this
exact program and local manifest, not another program's pin or the executable
hash. Keep startup identity, input pin/build receipt and final executable
identity in owner evidence. No build/test has been executed by this author.

Use an independently installed startup at the explicit path shown above; do not
invoke the Windows `start` command or a shell alias. Run from the source root
whose `compiler.trc` matches the installed pin; `REPO` may be `.`:

```text
./PRIVATE/division_obligations.exe controls REPO
./PRIVATE/division_obligations.exe emit REPO NEWDIR
```

NEWDIR must not exist. Source failures occur before directory creation.
I/O failure can leave partial evidence; retain it and use another fresh output.
Exit zero means completion of the development operation, not a proof verdict.
Usage returns 2; input/I/O/resource failures use independent recovery diagnostics.
Do not refresh sources during execution. Join owner checks, record commands,
settings, frozen identities, start/end/stage durations, exits and failures.

## Current binding and historical scope

This P253 integration rebinds only the shared manifest pin and updates these
instructions. Static byte review found the current `compiler.trc` is 33,242
bytes with SHA256
`d2ee4b6c172ed333afaa41e7fc5d9e0fd550749c73cbf964fdca4fcc646ce487`.
All 250 listed parts are positive-length, total 3,335,868 bytes, and match their
listed SHA256 digests. This is a byte-identity audit, not a decoded census,
build, control run, kernel replay or semantic equivalence result.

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

The original P39 source revision was
`6080ea2d874b780df47a1633ca994de011b37029`, with manifest SHA256
`1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff`.
Its observations and any earlier results remain historical to those exact
inputs; they do not validate the current manifest or its derived inventory.
The selection rules, formulas, roles, controls, limits and open gates are
unchanged. Regenerate and independently validate this suite and consumers of
its shared pin, including bit splitting, against the current exact closure.
The owner alone performs validation, integration and release decisions.

## Frozen source inventory

`dv_frozen` independently pins the installed `compiler.trc` to
`d2ee4b6c172ed333afaa41e7fc5d9e0fd550749c73cbf964fdca4fcc646ce487`, then uses
existing independent `r_read_frozen`. It compares the reread manifest bytes,
checks every module's actual digest, preserves original part byte boundaries,
and obtains the independently decoded and typed original program. No candidate
placements, optimized code, proofs or verdict enter this path. All functions,
all blocks (including cold blocks), all instruction sites are visited in source
order. `r_read_frozen` limits the complete source closure to 4 MiB; exceeding
that or any independent decoder limit refuses the run, never silently truncates
coverage. Full unselected instructions are still independently decoded/typed.

Inventory includes every decoded opcode 11 (`div`) and 12 (`rem`). Each row
retains original part, function, block, site ID, census ordinal, half-open site
byte span **relative to its original part**, operation, result destination/type,
width and both mapped typed operands in their original order. Each operand is
`[typeCode local low high]`; `local=18446744073709551615` means literal, and
low/high are exact u64 limbs (no floating-point conversion). Nonliteral local
indices are block-local independent-decoder indices. Type codes 3..7 mean
u8,u16,u32,u64,u128; 8..12 mean i8,i16,i32,i64,i128. All raw original bytes remain
available to recover operand spelling, result names and exact typed site form.

Only positive *literal* divisors of unsigned typed operations instantiate goals.
Divisors are obtained from the independently mapped second operand, **not** by
assuming a bound or guessing from source text. Both limbs are honored; canonical
decimal formatting uses existing independently implemented wide arithmetic.
Signed, dynamic and literal-zero cases retain inventory rows and no mathematical
class claim: `signed-open`, `dynamic-open`, `zero-open`; overlap flags `signed`,
`dynamic`, `zero-literal` remain explicit. Unknown typed shapes stay open or
refuse in the closed independent decoder; no unsupported site is dropped.

At the historical P39 revision above, read-only textual inspection found the
first-seen positive unsigned divisor order 256,10,2,5,3,4,120,1000,100,8, with both u64 and
u128 instances for 10 and 1000. This observation is not hardcoded as an acceptance
verdict: the executable derives classes/order from actual typed inputs. It does
not substitute this list for inventory. The initial text inventory had 31 div
and 20 rem sites, including unsupported cases; owner validation must reconcile
these with emitted typed rows rather than crediting this prose as evidence.

## Exact public kernel schema

No deviation from the owner-agreed interface. `goals.trc` is the unwrapped
ordinary compact value `!1 [[id [D H B]] ...]`, one whole ordered shard.
Let `Z(j)=[z 'j']`, `z(x)=[toZ x]`,
`e(x,y)=[and [le x y] [le y x]]`,
`sum(q,r)=[add [mul Z(d) z(q)] z(r)]` and
`Rel(n,q,r)=[and e(z(n),sum(q,r)) [lt z(r) Z(d)]]`.
These are documentation abbreviations only; emitted terms expand them fully.

For every distinct positive unsigned literal d:

```text
id: div.d<d>.exist
D: []
H: []
B: [all Nat [some Nat [some Nat Rel(n,q,r)]]]
```

Inside the three binders n,q,r have newest indices 2,1,0 respectively.
This covers every natural dividend, including zero, with no artificial bound
or result premise. It is not a finite test or a quotient primitive.

```text
id: div.d<d>.unique
D: [Nat Nat Nat Nat Nat]  (oldest to newest: n,q,r,Q,R)
H: [Rel(n,q,r) Rel(n,Q,R)]
B: [and e(z(q),z(Q)) e(z(r),z(R))]
```

Indices are n=4,q=3,r=2,Q=1,R=0, including in both hypotheses. This proves
uniqueness of both components, not just quotient or remainder. Equality is
expressed in both order directions, not an assumed arithmetic normalization.

For each distinct unsigned width w/divisor d pair:

```text
id: div.d<d>.u<w>.safe
D: [Nat Nat Nat]  (n,q,r, indices 2,1,0)
H: [[le z(n) Z(2^w-1)] Rel(n,q,r)]
B: [and [lt Z(0) Z(d)]
        [and [le z(q) Z(2^w-1)] [le z(r) Z(2^w-1)]]]
```

Nat supplies nonnegativity; no Word-to-Nat premise or correspondence is silently
added. Exact maxima for 8/16/32/64/128 bits are decimal integer strings, including
340282366920938463463374607431768211455 for u128. No host-sized wrapping
approximation is used. Divisor positivity is a conclusion about the actual
literal, not a caller assumption or a divisor bound in H.

Ordering: first encounter of d emits d.exist, d.unique, immediately followed by
d.u<w>.safe for that first pair. Every later first width/d pair emits only its
safe root at that site encounter. Later duplicate sites add no duplicate roots.
Inventory `goals` fields give the exact three IDs instantiated at each eligible
site, including shared classes. Div and rem share the same mathematical pair
contract; a site does not assume another operation was executed to obtain it.

The relation uses only existing Int arithmetic, Nat/toZ, order and quantifiers.
It describes Euclidean unsigned division by a positive literal, including d=1
and n<d. It does not invent a kernel quotient primitive, a proof rule, a hidden
bounded dividend, a result safety assumption, or real-state input admission.
Existence and uniqueness must still be proved; bounds alone cannot replace them.

## Scope and open obligations

`open.trc` keeps eager definedness, typed Word/Nat correspondence, nonzero-divisor
and unsigned truncation correspondence at actual machine execution, source/state
admission and transitions, result representation, unsupported signed/dynamic/zero
operations, caller substitution, physical lowering, kernel proofs and host
executable provenance explicitly open. Even complete mathematical root proofs
would establish only the stated Nat facts. Mapping an actual source input to n,
recovering the source div/rem result, showing eager operands valid, observing
faults/traces and certifying any real caller require their own checked bridges.
No callee, source site, whole compiler or physical artifact is automatically
marked verified. No signed claim, Word-to-Nat claim or dynamic-divisor theorem
is generated by this slice. No source/RNG/lifecycle or image tests are altered.

## Exact bindings and replay

`problem.trc` is the actual unwrapped ordered Artifact list
`!1 [(bytes COUNT name ROLE sha256 DIGEST) ...]`, with exact role **goals last**.
It contains no problem/derivation/verdict self-reference. Original input order:

1. input-0: exact original compiler manifest;
2. input-1: exact concatenated compiler parts in manifest order;
3. input-2: original little-endian u64 part lengths from `r_read_frozen`;
4. input-3 onward: local tools manifest, README, UM-S/kernel/source-format and
   compact specifications, then every source module selected by that local
   tools manifest, in group/file order;
5. bindings, inventory, open, goals (derived files with those `.trc` names).

Every consumed text/source file is thus actually byte-bound, not merely named.
Each original input has a retained `input-N.bin` snapshot. `bindings.trc` maps
role to original relative path (or explicit combined-source/length role) and
snapshot separately, and lists `[part path begin end sha256]` entries for the
source concatenation. Artifact names are distinct lowercase role-local IDs with
internal hyphens, beginning/ending letter/digit and under 96 bytes, never paths.
Every count/digest is computed from actual bytes; no claimed or hardcoded
compiler-source hash substitutes for the frozen reader's module checks.

Retain source snapshots without normalization. Generated compact records use
the existing canonical emitter: sorted map keys, shortest atoms, one-space
separation and **no final LF**. Maintained code is LF-only UTF-8 without BOM.
There are no generated class artifacts, derivations or verdicts in Git. Changing
any code, spec, source, manifest, inventory or open-gate bytes invalidates the
problem and requires regeneration. Installed startup/OS provenance remains an
external trust input despite binding their selected source files.

Owner replay should run the controls, emit twice to fresh destinations, compare
exact bytes, independently validate every sequent's context/sort and IDs, check
all Artifact references/part boundaries and reconcile every raw div/rem site with
its inventory row. Preserve all failures; do not treat successful generation as
proof checking or source certification. No mutation should refresh a frozen
module digest during a run. Replacing the compiler manifest must fail its pin.

## Controls (supplied, not executed)

`controls REPO` exercises synthetic positive literal divisors 1,2,255,u64 max,
2^64 and u128 max; div and rem; zero, signed and dynamic exclusion with retained
rows; cold-block inventory and div/rem class deduplication; exact independently
written d2 existence schema; deterministic replay of the actual frozen typed
inventory; and no generated final LF. The real input binding audit constructs
the retained inputs after both asset/tool parsers have been dropped, checks
asset and source path survival, every emitted role/path/snapshot row, computed
Artifact counts/digests and the complete part boundary sequence. Retained path
names are owned byte copies, not borrowed parser strings; original source bytes
remain borrowed from the still-live frozen bundle during binding/emission.
Malformed/refusal mutations include u8
256, wrong result width, mismatched operand width, noncanonical leading zero
and trailing data. Literal mutation changes the class binding instead of
reusing another divisor's roots. These fixtures are public synthetic typed
sources, not private trial inputs or proof outcomes. Unsupported operations
remain open rather than receiving a success claim. Owner must additionally
check the unique/safe root schema and actual inventory counts/order, all
bindings, source mutation/frozen-hash refusal and final output contents.
