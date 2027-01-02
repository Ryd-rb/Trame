# CPU | !k2 | Write a complete scalar program

No-input Windows program: keep **all four fields**, even `const ()`.
Write `neg 1`, never `-1`; `-` alone is false. No `else` keyword:
return from `if` and dedent, or see `loops`. For tests see `testing`.

Save exactly this as `sum.trame` (also in `sdk/examples/sum.trame`):

```text
!k2 (
name series
entry main
const (Limit 11)
decls :
  fn total i upper ::
    let acc 0
    for k 1 upper ::
      set acc add acc k
    return acc
  fn main i ::
    return total Limit
)
```

For `windows-x64`, use a no-argument entry returning `i` like this.
After a successful development build, expect **program exit code 55**,
not console output: the loop adds 1 through 10, excluding 11. The
builder itself must exit 0. For source tests see `sdk/examples/sum.test.trame`.
For checks built into a separate test executable see `selftest`.

- Use the exact `!k2 (` header. The map needs a module name, entry
  function name, constants (`const ()` if none), and ordered declarations.
  Keep the space before `:` and `::`. Indent siblings equally with spaces,
  never tabs. Dedent to close a block. One statement per line works.
- `fn name result parameters ::` defines a function. Result: `i` signed
  32-bit, `b` Boolean, `v` void. A plain parameter is i32; use `flag:b`
  for Boolean, `a:r` for a read-only word view, `a:m` for a mutable buffer.
  Return explicitly on every path: `return value` or `ret` for void.
- Prefix notation: `add x mul y 2` means x + (y * 2). No commas, call
  parentheses, square brackets or infix operators. Define helpers before
  calling them. Arity determines grouping. No recursion. Consume nonvoid
  results; only void calls can stand alone.
- `let x 0` declares a scalar; `set x add x 1` updates it. No shadowing.
  Arithmetic here is checked. `if lt x 10 ::` takes an indented body;
  comparisons return Booleans. Use `if`, not eager `select`, to guard
  operations that may fault.

Next cards: `loops` for branches, `arithmetic` for exact numeric behavior,
`arrays` for borrowed storage. Sources: `bootstrap/source/README.md`,
`bootstrap/kernel/README.md`, `sdk/examples/sum.trame`.
