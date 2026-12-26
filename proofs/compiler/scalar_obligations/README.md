# Independent scalar obligations

P17 originated at source subject base
`6080ea2d874b780df47a1633ca994de011b37029`. The earlier resolved baseline
gate (intervening peer-proof-only changes, unchanged compiler/non-proof inputs)
applies to that historical installation, not to the current compiler manifest.
No earlier package pin, shape ID, goal count or replay result transfers merely
because this tool is installed again.
This source-only component requires fresh installation validation.
No proofs, new kernel rules, producer imports or release authority.

## Current installation binding (P251)

The independently hashed current `compiler.trc` is 33242 bytes, SHA-256:

```text
d2ee4b6c172ed333afaa41e7fc5d9e0fd550749c73cbf964fdca4fcc646ce487
```

Static byte/hash review matched all 250 ordered manifest rows to installed files
(3335868 module bytes total). Both declared tool closures were hashed; their local
manifests and the four bound systems/typed-format/kernel/compact references retain
their P218 identities. This stream-support refresh establishes no new
semantic, ABI, platform-support or proof result for these components.

The main `bootstrap/host/tools.trc` installation identity is 42843 bytes, SHA-256
`24fd070b11b88f2f684dc3b603ef2aaf987f5b94867d47b8ff17945f86c57f42`.
This is installation context, not either component's standalone build manifest
or an executable/packet pin. Continue to use the copied local manifest below
and independently selected current program/profile input pins.

Historical P236 used compiler manifest
`88d0bf88f7d8abefd6af469ab0a6b22aeb84bb7d7d8e13be493b437dd1381f18`,
33242 bytes, with a static match of 250 module rows totaling 3290127 module bytes.
Its Linux product-support installation used main host manifest SHA-256
`c7e5862785fce1e948abd6baf87cb6a789debe4dab174f21117fc55b0c42a34a`
(42803 bytes). These identities and disclosures are historical, not validation
of this stream-support refresh.

Historical P218 used compiler manifest
`7bd298c8aa8db62cbf556b53e48826bdd7ae3f4b8ff0d9bbe5241383db84adf7`,
33242 bytes, with a static match of 250 module rows totaling 3221299 module bytes.
That refresh changed compiler pe/startup/invoke/files and recovery
file_services/pe/pe_container/control_package_legacy. Those identities and static
disclosures remain scoped to P218 and do not validate this installation.

Historical P191 installed manifest identity was
`9cc4c62a0b46d5117d639b7fbed75329addbb27064a29fe1e9f092584335cefc`;
its recorded manifest check and 250 matching parts remain scoped to that
installation. They do not validate this refresh. Current typed obligation/site/
shape, unsafe, infeasible and no-success counts, builds, controls, packages and
replay require fresh validation. No prior counts or verdicts transfer.
The implementation takes the selected manifest pin explicitly at every CLI call;
it does not hardcode the historical or current manifest identity. Use the current
pin above as `MANIFEST_SHA256` below, never a historical compiler pin.

Regenerate both shards and the complete unfiltered site census against the actual
current typed graph. Keep all unsafe, unsupported and noncovered sites OPEN.
Source changes can change shape ordering/IDs even when a theorem shape survives.
Use fresh command-profile-0 and library-profile-2 input pins selected for their
exact current source closures and artifacts; do not copy old tool/packet pins or
reuse old generated packages. Only integration can establish current results.

## Build and run

Copy the selected sources and this local `tools.trc` into an isolated build
root, installing the copied manifest as `bootstrap/host/tools.trc`. All its
source paths are single-quoted for the frozen host driver. Do not edit the
original host manifest. With an independently bound startup compiler, from
that build root:

```text
BOUND_START build scalar_obligations NEW_TOOL
BOUND_START check scalar_obligations NEW_TOOL COMMAND_PROFILE_0_INPUT_PIN
BOUND_START pack scalar_obligations_library NEW_PACKET LIBRARY_PROFILE_2_INPUT_PIN
```

The documented build syntax is `start build PROGRAM NEW [INPUT-SHA256]`:
the build pin is optional, so the short example above is valid. The check command
requires its program-specific input pin to bind the exact command artifact; pack
binds the entry-free library profile separately. A compiler-manifest SHA-256 is
not either packet pin.

Use independently bound, program- and profile-specific input pins; the
command-profile-0 pin and library-profile-2 pin are not interchangeable.
The library is an entry-free reusable source group, not a standalone
executable: pack its profile-2 input rather than build/check an entry point.
Do not add a dummy entry or remove the library or controls.

Run the built CLI from the **original source root**, not the build root:

```text
NEW_TOOL generate compiler.trc MANIFEST_SHA256 NEW_DIRECTORY
NEW_TOOL check compiler.trc MANIFEST_SHA256 PACKAGE_DIRECTORY
NEW_TOOL controls compiler.trc MANIFEST_SHA256
```

`MANIFEST_SHA256` is the independently selected lowercase SHA-256 of the
exact manifest, not a value accepted from a proposed proof. Outputs must be
new. A failed write can leave an incomplete directory; never reuse it.
Success exits 0 but reports `status OPEN` and `released ~`. Recovery refusal
codes are retained: invalid 4, unsupported/resource/internal 5, I/O 6.
No command runs a compiler, solver, submitted proof or generated executable.

## Scope and exact goals

`so_freeze` authenticates the ordered manifest, each module, distinct ordinary
file identities and the complete source partition, then calls the existing
independent recovery `r_source_decode`. It uses that typed graph and retained
AST spans, not regexes, generated compiler output or producer implementation.
The AST/graph census checks every function, block, step and terminator,
including cold blocks. Module/import/type/edge errors stop the whole run.

For every nonidentity integer `cast.T`, and every `shl`, `lsr` and `asr`,
generate the exact local scalar definedness condition. `X` is either `[v 0]`
with `D=[Int]` and the two *source* type bounds in `H`, or `[z LITERAL]` with
`D=[]`, `H=[]`. Bounds and signed literals cover all 8/16/32/64/128-bit types.
Sequent valuations universally quantify arbitrary source-typed values.

```text
cast:  [D H [and [le [z TARGET_MIN] X] [le X [z TARGET_MAX]]]]
shift: [D H [and [le [z '0'] X] [lt X [z WIDTH]]]]
```

The metavariables above are explanatory, not emitted names. Actual decimal
strings use canonical compact quoting. No path assumptions, reachability
filter, runtime sample, assumed cast success or assumed shift bound is used.
The shift condition does not constrain the shifted value: high-bit discard
is defined. All other scalar/function/translation properties remain separate.

- `OPEN.proof`: condition holds over its typed envelope, still needs a proof.
- `OPEN.unprovable`: a typed-envelope valuation falsifies this condition;
  its exact goal is retained in the open shard. This is **not** a program
  counterexample: necessary path/invariant facts are not modeled here.
- `OPEN.unsupported`: checked arithmetic/division, pointer, memory or call
  obligations have no translation in this slice.
- `OPEN.noncovered`: remaining operations, terminators and identity casts.
  Identity casts deliberately earn no nontrivial goal merely from their type.

Unknown decoder constructs/opcodes, empty overall shape sets and capacity
exhaustion stop without a usable package. No status means proved/closed.

## Package and kernel interface

Exactly eight files are admitted, in this order:

1. `inputs.bin`: unmodified inputs concatenated in captured order.
2. `subjects.trc`: `(format trame.scalar-subjects/1 inputs ROWS scope
   trame.scalar-definedness/1)`, each row `[role logical-path offset bytes sha256]`.
3. `sites.trc`: complete mapping described below.
4. `goals.trc`: kernel array `!1 [[scalar-gN SEQUENT] ...]`, `OPEN.proof` shapes.
5. `problem.trc`: ordered kernel Artifact array for `goals.trc`.
6. `open-goals.trc`: same goal syntax, all `OPEN.unprovable` shapes.
7. `open-problem.trc`: ordered kernel Artifact array for `open-goals.trc`.
8. `manifest.trc`: `(files [[filename Artifact] ...] format
   trame.scalar-obligations/1 scope trame.scalar-definedness/1 status OPEN)`;
   lists the preceding seven files only.

Artifacts have exactly `(bytes N name ROLE sha256 DIGEST)`. Roles are short
lowercase ASCII identifiers, never file paths. Each problem orders: exact
compiler manifest; modules in manifest order; systems, typed-format, kernel
and compact specifications; local tool manifest; its complete ordered source
closure; running tool bytes; generated subjects; sites; other goal shard;
finally the selected shard with exact role **`goals`**. The other shard role
is `open-goals` or `pending-goals`. No derivation/verdict/problem circular input.
All originals and tool bytes are retained in `inputs.bin`; absolute paths,
file identities and machine-specific names are not emitted.

Both shards share global IDs: number shapes by first occurrence in complete
module/function/block/instruction order, intern **identical sequents**, then
filter each shard without renumbering. Repeated sites reference the same ID
and therefore need no duplicate theorem. Every site records the operand
instantiation. `check` independently regenerates and compares all eight
files exactly, rejecting missing/surplus/linked members and stale dependencies.
Always run it before giving the exact problem/goals bytes to a proof author.
The installed kernel may consume the pending shard directly:

```text
RECOVERY derivation PACKAGE_DIRECTORY/problem.trc PACKAGE_DIRECTORY/goals.trc DERIVATION
```

A checked pending shard never closes open/unimplemented sites or compiler
correctness. Both problem and goal identities must be preserved verbatim.
All new compact outputs are canonical, UTF-8, no BOM and no final LF;
submitted source/input bytes are never normalized.

## Site mapping

`sites.trc` is `(format trame.scalar-sites/1 functions F sites S totals T)`.
Function rows: `[global-function module begin end name contract]`.
Site rows (zero-based ordinals, module-relative half-open byte spans):

```text
[module function block instruction begin end opcode qualifier family status goal operand shard]
operand = [operand-index type-code local-or-U64_MAX low-bits high-bits] | ~
shard   = goals | open-goals | ~
```

Block ordinals are function-local. `instruction` includes the final terminator.
Type/opcode/qualifier encodings are those of recovery `program.trame` and
`wide.trame`. Families name every admitted operation class. Nonemitted sites
have `goal=~`, `operand=~`, `shard=~`; they are not discarded.
`T` is `[modules functions blocks sites casts shifts emitted-sites
unprovable-sites nonemitted-sites unique-shapes unsupported-sites]`.
Unsupported is a subset of nonemitted; `sites = emitted + nonemitted`.

## Library, controls and limits

The library exports the same `so_*` functions without `main` or controls.
Call `so_freeze(c, manifest, pin, runtime-path)`, `so_package(c, frozen)`, then
`so_write` or `so_check`. `runtime-path` must identify the caller's frozen,
independently bound executing artifact. Dispose successful objects with
`so_package_drop` then `so_frozen_drop`. Internal graph handles are immutable.
Revalidate originals after inspection and immediately before consuming results.
This uses recovery's raised diagnostic convention; rejected decoding must run
in a disposable bounded process (the decoder has no partial-graph destructor).
Snapshot revalidation is not a filesystem lock or a compilation-correctness proof.

`controls` is read-only and derives mutations from the supplied live compiler,
not synthetic programs or function lists. Its 12 checks cover deterministic
regeneration; stale manifest pin; module mutation; missing partition; reordered
modules; malformed source header; omitted site; omitted goal; weakened goal;
omitted input in each problem shard; and a live typed literal-count shift
changed between 0 and 255. The last check redecodes the mutated source in
memory and requires a changed resolved goal and correct OPEN shard/class.
Controls require at least two real modules and a literal-count shift.

Limits: 256 modules, 512 captured input files, 4 MiB total compiler source,
64 MiB retained inputs, 131072 sites, 8192 unique shapes, 4 MiB per generated
compact file. Recovery parser/word/tuple/register limits also apply.
Capacity refusal is unresolved, never truncation or success. No generated
packages or class-specific goals are checked into this directory.