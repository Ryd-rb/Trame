# Trame source revision 2

The CPU, graphics, application and build source headers are `!k2 `,
`!g2 `, `!a2 ` and `!b2 `. The [compute profile](../gpu/COMPUTE.md) adds
`!c2 ` modules and `!d2 ` device graphs. Compilers reject revision 1. This is a
source grammar change only: compact transport, UM16, UM-S, proof schemas
and binary formats keep their existing identities and checks.

```text
!k2 (
name demo
entry sum
const ()
decls :
  fn sum i a b ::
    let total add a b; return total
)
```

Values are scalars, maps, fixed-arity prefix operations, counted data lists,
or indented lists. Maps use `(key value ...)`; duplicate fields fail. Ordinary scalar
spellings and quoted-string escaping follow compact transport 1; profile-specific
GPU literals and CPU read forms are defined below. A quoted word is
always a scalar, including a word that also names an operation or function.
Brackets outside quoted text fail. Tabs fail. Input is bounded to 4 MiB and
nesting to 128, before semantic checking.

An isolated `:` starts a nonempty list of values on the following line.
`::` starts a list of rows, each of which is itself a list. A row
starts with a head and consumes expressions until its line or
semicolon ends; nested branch blocks continue at the same row indentation.
This infers label, verification, binding and statement widths without counts. Every child
starts at the same greater indentation. Dedenting ends that list. A line
contains one value, or several values separated by `;`. A semicolon must
have a following value on that line. Indentation is measured in ASCII
spaces. Blank lines have no meaning. `:0` is the empty list; `:N` consumes
exactly N following values for flat data or explicit calls. Counts are
canonical unsigned decimals. No closing list delimiter is used.

Fixed-arity prefix expressions consume exactly their specified number of
values. For example `add x mul y 2` is an addition with a nested multiplication.
The operation table in `src/lib.rs` defines their full spelling and arity.
`ret` returns no value; `return x` returns one. `if condition body` has one
arm; `otherwise condition yes no` has two. `for index first end body` and
`while condition body` preserve the existing loop semantics. The existing boolean literals `+` and `-` remain unambiguous.

Functions use `fn name result parameters body`. Result type aliases are `i`
for i32, `b` for bool, `v` for void, `m` for buf, and `r` for view; GPU types
keep their existing spellings. Parameters continue on the declaration line
until the body `:` or `:N`. A plain parameter defaults to i32; `p:m` declares
a buffer parameter. Operation heads are profile-specific: a CPU function named `mix` is not a GPU operation. Calls to functions already declared in the same source
infer their arity. Other calls can use an explicit counted list. No imported
signature is inferred. Semantic readers still enforce argument and result
types, declaration order, ownership, control flow and proof obligations.

`vec2`, `vec3` and `vec4` construct the corresponding shader vector from all
remaining values on their line, up to a semicolon or map close. They must be
the final expression on that line. They cannot be confused with scalar
float literals such as `f2`. An explicit counted constructor, such as
`:3 f4 color f1`, remains available in a nonfinal expression position.

Offline migration is explicit and checks exact value equality after parsing
the generated source. It does not execute programs or change their meaning.
Use a distinct destination to avoid truncating the input:

```powershell
cargo run --manifest-path bootstrap/source/Cargo.toml --locked --offline --bin trame-migrate -- old.trame > new.trame
```

The formatter packs short statements into lines of at most 100 columns when
possible. Long indivisible expressions can exceed that width. Its output
preserves every field and nested value, including names that need quoting.
Historical mutation tests invoke migration explicitly before calling current
front ends; migration is never a runtime source fallback.

Canonical arithmetic heads `++`, `--`, and `**` are wrapping add, subtract
and multiply. Checked arithmetic keeps `add`, `sub`, and `mul`. `>>>` is
logical right shift, `>>` is arithmetic right shift, `<<` is left shift,
and `*/ a b c` is the existing wide multiply followed by one checked divide.
These forms lower to the exact original operation names; overflow and shift
bounds are unchanged. Atomic CPU reads use `buffer.index` (including a
constant index). More complex addresses use the ordinary prefix `get`.
GPU fractional literals omit only the leading `f`: `.5`, `0.5`, and `-0.25`
retain their exact original spelling after reconstruction. `zero` and `one`
represent `f0` and `f1`. Quoted identifiers distinguish variables with those
names. GPU swizzles remain unchanged.

Use [the private reconstruction stager](../verify/RECONSTRUCTION.md) for `kernel/1`,
`graphics/1` and application exports (including build programs).
These paths enforce the same revision boundary. Lower-level `!s1` typed UM-S
modules and `!w1` application IR are compiler/checker interchange formats,
including the existing stdlib and bootstrap corpus. They are not revision-1
CPU/GPU/app/build source and are not rewritten by this migration. The `!1`
exchange records, UM16 `!u1`, immutable schemas and frozen design examples
retain their existing readers and byte identities. Historical replay uses
its pinned old compiler; the explicit offline migrator reads old authored
source solely to produce checked revision-2 text.

Unquoted operation heads in rows enforce their exact profile-specific arity, including `ret`, `return`, `if`, and `otherwise`. Quoted heads are literal data; labels named `return` in app source are not CPU return operations. Malformed old structures can still be migrated as explicit literal data for negative controls, and remain subject to the unchanged semantic gates.

A shader function with a reserved scalar name can be called explicitly, for example `:1 'zero'` for a zero-argument function named zero. Quoting the name distinguishes the call from the float literal.

CPU modules can declare explicit nonlocal call widths before their root map:
`!k2 uses helper:2 other:0` followed by the map. A declaration reserves its
name as a prefix call, so scalar uses of that name must be quoted. Arity is
canonical unsigned decimal, at most 64; reserved operation names, duplicate, unused and locally
redefined imported signatures fail. Every signature must occur in a function
body call, and the unchanged linker, source evaluator and type checker resolve
the actual callee and check its argument types and arity. No signature is
inferred from a data array or from variadic `bits`. The migrator writes this
explicit prelude only for consistent call widths repeated at least three times in nested expression positions. Standalone row calls already carry their argument list without a width marker. Long preludes wrap at 100 columns.
Standalone compilation still rejects an unresolved callee.

GPU `v2`, `v3` and `v4` consume exactly two, three and four expressions,
respectively. They permit compact constructors in nonfinal operand positions;
the unchanged GPU checker still validates the resulting lane count and types.
The row-tail `vec2`/`vec3`/`vec4` forms support splats and mixed-width operands.

`uses` loads no file and grants no foreign-call capability. It declares syntax widths for same-program functions supplied by the existing app kernel list; ordinary standalone kernels must still be closed.

CPU `bits` in a final expression position consumes 1–32 expressions through
the end of its line, semicolon or map close. It preserves the exact ordered
bit-position checks. A nonfinal bit set keeps an explicit count, for example
`add :3 bits 0 2 bits 1 7`. In a counted node a leading `bits` is its literal
tag; an atomic variable named bits is quoted as `'bits'`. No call width is
inferred for this variadic operator.
