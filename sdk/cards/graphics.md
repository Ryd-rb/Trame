# graphics | !g2 vertex and fragment shaders

Read `bootstrap/surface/sample/dial.trame` for a complete module. Its
`!g2 (` ... `)` map declares `name dial`, bindings, functions and entries.
The host graph (card app or compute) names the module with `graphics dial`.
From dial:

```text
bindings ::
  words time 4
decls :
  fn triangle f4 i instance ::
    let p v2 float and << i 1 2 float and i 2; return vec4 sub mul p f2 one zero one
```

The vertex takes two i32 indices, vertex then instance. The prefix
expression constructing p converts each masked integer to float. For
three vertices the result covers the viewport. Return clip coordinates
as f4. The fragment receives pixel coordinates from the upper left and
the flat instance index, then returns RGBA. Its declaration starts:

```text
  fn face f4 sv:f2 instance ::
    let resolution v2 float get time 1 float get time 2
```

After both functions, expose the matching names:

```text
entries ::
  vertex 'triangle'; fragment 'face'
```

- `:` opens values, `::` opens rows, `;` separates rows. Indent with
  spaces. Define helpers before use. A path must reach a final return.
  Use `let` to declare and `set` to update. `for` unrolls literal
  half-open ranges; do not use a runtime loop bound.
- `sv:f2` means a two-float vector, but `f2` in an expression means
  scalar 2.0. Use `one`, `zero`, `.5` for floats; `1` is i32. `v2`,
  `v3`, `v4` take fixed component counts. `vec4` joins mixed widths
  or broadcasts a scalar; put it last on its row. Read `sv.x` etc.
- Integer arithmetic wraps; shifts mask to five bits. `select` is
  eager. Keep both branches in domain. Don't assume float bits match
  across devices.
- Match word counts to the app. A graphics `get` is read-only and
  returns zero out of range; unexpected black output can be an index
  bug. Declare `image panel` for `sample panel uv zero` (normalized UV,
  explicit LOD). Produce panel in an earlier pass; never sample the
  active attachment. Check calls transitively in both stages.

See `bootstrap/surface/compute/graph.trame` for two passes and
`bootstrap/gpu/README.md` for semantics. Use the checked application
build, not historical standalone commands. Shader validation is not a
test of visual intent.
