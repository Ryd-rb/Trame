# Web | distinguish W1 computation from W2 applications

**W1** takes a UM16 program (card `um16`). Its Wasm export `run` takes
one i32 restricted to 0..65535 and returns four i32s: three ordered
results plus logical ticks. No imports or linear memory.

Exercise the prebuilt **split** example from the checkout root, Node.js 24:

```sh
node --input-type=module -e "
import { readFileSync } from 'node:fs';
import { deepStrictEqual } from 'node:assert';
const file = 'progress/provisional/wasm/module-03/work/results/binary.wasm';
const { instance } = await WebAssembly.instantiate(readFileSync(file));
for (let k = 0; k < 65536; k++) {
  const want = k <= 2048 ? [0, k, 2048 - k, 6] : [1, 0, 0, 5];
  deepStrictEqual(instance.exports.run(k), want, 'k=' + k);
}
console.log('65536 cases passed');
"
```

A failure reports the first k. At 2049 the error path skips subtraction:
expect five ticks, not six. This compares only exported results. See the
adjacent `split-replay.trc` for separate stage evidence. Editing
`examples/split.trame` does **not** rebuild this file or extend the replay.

**W2** uses `!w1 ` then a compact named record with ABI `web-mailbox/1`,
bounds, capabilities, lifecycle, logic, nodes, observables, progress and
routes. Use `examples/palette.trame` as a complete finite rules example.
These are fragments of a route and its success step, not a whole file:

```text
(bad malformed from word ok commit trigger commitHex4)
(emit [] guard + on commit redraw + writes [[packed arg] [invalid -]])
```

For each reachable state and event exactly one guard must hold. Evaluate
writes in the incoming state, commit simultaneously, emit in the new
state, then append the view on redraw. `F800` commits red. `F80` must
dispatch malformed **without** arg; preserve the committed color, mark
invalid and request focus. Test duplicate copy while busy and completion
with denial. A capability name grants nothing.

Use `design/spec/14-web-format.md` for semantics, not legacy transport;
see `progress/0001-compact.md` for current syntax. Public examples are
not a Web build service, browser qualification or release authorization.
Do not use the protected UM16 client as a web compiler.
