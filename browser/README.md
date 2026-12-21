# Build a browser preview

Open [Colorfield.html](Colorfield.html) directly in a modern browser with JavaScript, WebAssembly multi-value results and Canvas 2D enabled. It is an offline, single-file example. Changing a channel, swatch or bit sends a new word to the same compiled Trame function. The page uses the result to show a hexadecimal color, RGB values and a rendered landscape. The export button encodes the current image as a 1440 × 1200 PNG. Copy and save depend on browser permission.

| Action | Expected result |
|---|---|
| Open the original page | 427D becomes #424DEF, RGB (66, 77, 239), 16 logical ticks |
| Enter F800, 07E0 and 001F | Pure red, green and blue in sequence |
| Enter G123 | An error appears. The last committed color stays. Escape restores its word. |
| Set all bits, then clear the low bit | FFFF becomes FFFE. Blue drops from 255 to 247. |
| Export immediately after a change | The encoded image uses the most recently committed word. |

## Build your own preview

The tools use Node.js 24 and no packages. Run commands from the **Trame project root**. Use fresh output filenames. The commands refuse to overwrite existing files. All generated files are local experiments.

```sh
node browser/preview.mjs design/examples/split/split.trame split.html
node browser/preview.mjs browser/rgb565.trame colors.html
node browser/compiler.mjs browser/rgb565.trame colors.wasm
node browser/build.mjs landscape.html
```

Open `split.html`. At 2048 the displayed words should be 0, 2048 and 0 in six ticks. Press 2049 and they should become 1, 0 and 0 in five ticks. The preview accepts any well-formed [UM16 program](../design/spec/02-um16.md) whose instructions and branch outcomes are all reachable. Supply your own `.trame` path to the preview command. The source remains on your computer. Each generated page contains its own WebAssembly bytes. A static server is optional.

For example, save this program outside the reference directories. It returns the input, its complement within 16 bits and the upper byte. The fourth value in the preview is the logical clock.

```json
{
  "format": "um.program/1",
  "profile": "UM16",
  "code": [
    ["const", 1, 65535],
    ["xor", 2, 0, 1],
    ["shr", 3, 0, 8],
    ["ret", 0, 2, 3]
  ]
}
```

For k = 4660 the result is 4660, 60875, 18 in four ticks. The command `node browser/preview.mjs example.trame example.html` builds an interactive input field, slider, four quick values, bit displays and outputs. No Rust toolchain is needed to run the browser workshop.

## Where each part runs

| File | Role |
|---|---|
| [rgb565.trame](rgb565.trame) | Actual UM16 instructions for channel extraction and bit replication |
| [compiler.mjs](compiler.mjs) | Parse a UM16 source file and lower all 16 opcodes to Wasm using i32 registers and forward blocks |
| [preview.mjs](preview.mjs) | Generate a standalone interface for any admitted UM16 function |
| [colorfield.json](colorfield.json) and [build.mjs](build.mjs) | Bind the color program to this particular visual template and verify its outputs against the arithmetic color law |
| [shell.html.in](shell.html.in), [host.js](host.js) and [landscape.js](landscape.js) | Fixed demo markup, control bindings, artwork and PNG export. These are handwritten host code. |
| [Colorfield.html](Colorfield.html) | Reproducible local demo with the compiled function embedded |

To use a raw module in an adapter, instantiate its bytes with an empty import set, check the argument as an exact unsigned 16-bit integer, then call `instance.exports.run(k)`. It returns three numbers and the logical tick count. The lab backend compares every one of the 65,536 inputs to the reference machine and rejects missing source instructions or branch outcomes. It uses the public reference evaluator. A valid Wasm module and successful comparisons alone cannot establish developer intent, independent target coverage or correct application behavior.

## Reproduce the checks

```sh
node browser/test-compiler.mjs
node browser/test-preview.mjs
node browser/test-app.mjs
node browser/test-app.mjs colorfield-smoke.html
```

Open the last file in a browser. Its additional harness reports PASS or FAIL at the top after checking controls, rejection, redraw and PNG encoding. It intercepts the link click so no file is downloaded. The earlier commands check the compiler, the generated script against a DOM test double, exact sample regeneration and the packed color mapping. The optional sibling test cannot stand in for testing the sealed package. For browser qualification use the clean original and record browser engine, version, viewport, keyboard behavior, permissions, focus, layout, color results and failures.

The [product specification](../design/spec/11-browser.md) distinguishes closed W1 computations from W2 apps with Trame-defined state, events and view commands. Both production checkers, the general typed UI generator and cross-engine release evidence remain implementation work. The three lab commands that create previews or modules are separate from the release compiler.
