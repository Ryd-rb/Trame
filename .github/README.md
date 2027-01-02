# Trame

**Trame is a low-level language for AI-written software, with a compiler written in Trame.** A program describes how to compute an answer. A separate contract specifies the result, allowed effects and logical time budget. An independent checker can then test the compiled bytes against that contract.

[Run an example](#run-an-example) · [Language guide](../COMPACT.md) · [Standard library](../stdlib/README.md) · [VS Code](../editors/trame/README.md) · [Progress & roadmap](../progress/ROADMAP.md)

**New to Trame?** Open the [Trame AI SDK](../sdk/SKILL.md). Choose a task
and read one card, no model training or index build required. In Codex,
use `$trame` in this checkout. To use it in another project,
[install the portable `trame-sdk` skill](../sdk/README.md#install-the-skill).
For a first program, compare
[sum.trame](../sdk/examples/sum.trame) and [its tests](../sdk/examples/sum.test.trame).
With the [Windows SDK CLI](../sdk/README.md) run
`trame-ai test sdk/examples --coverage` from the root. Expect 4 passing
groups, 2/2 branch directions. [Write a test](../sdk/cards/testing.md).

## Run an example

Split 2,048 units between two people. The first gets `k`, the second gets the rest. What happens when someone asks for **2,049**?

From the repository root, run the included **130-byte WebAssembly module** with Node.js 24. No package install, compiler or network required.

```sh
node --input-type=module -e "
import { readFileSync } from 'node:fs';
const path = 'progress/provisional/wasm/module-03/work/results/binary.wasm';
const { instance } = await WebAssembly.instantiate(readFileSync(path));
const { run } = instance.exports;
console.log(run(2048), run(2049));
"
```

```text
[ 0, 2048, 0, 6 ] [ 1, 0, 0, 5 ]
```

The first three numbers are **status, first share, second share**. The fourth counts logical ticks, not elapsed time. The invalid request returns an error one tick sooner, without ever subtracting.

### Eight instructions, 65,536 inputs

Here is the complete [Trame source](../examples/split.trame). `!u1` selects the 16-bit profile of TrameVM. Register 0 holds the input; all other registers start at zero.

```text
!u1
const 1 2048
ule 2 0 1
br0 2 6
subw 3 1 0
mov 4 0
ret 6 4 3
const 5 1
ret 5 6 6
```

`ule` tests whether the request fits. If it doesn't, `br0` jumps to instruction 6, counting from zero. That branch matters: `subw` wraps at 16 bits, while the [contract](../examples/split.contract.trc) uses mathematical integers.

The [replay record](../progress/provisional/wasm/module-03/work/results/split-replay.trc) covers **every unsigned 16-bit input** at five stages, from source to WebAssembly. It records both paths: 2,049 valid requests and 63,487 errors. [Try the full input range yourself.](../examples/README.md)

## What else can Trame express?

| Example | What to look for |
| --- | --- |
| [Leap years](../progress/provisional/self-host/compiler-01/work/cases/native/calendar.trame) | Count the 97 leap years in a 400-year cycle using typed functions and a half-open loop. |
| [Guarded store](../examples/put.trame) | The same boundary has a different answer: offset 2,048 is **outside** a 2,048-byte buffer. The rejected path never writes. |
| [DEFLATE](../stdlib/compression/README.md) | Compress and decompress into caller-provided storage, with explicit capacity limits. |
| [Clock](../bootstrap/surface/sample/main.trame) · [GPU scan](../bootstrap/surface/compute/main.trame) | Follow an input event through a frame, or dispatch compute work across [Vulkan buffers](../bootstrap/gpu/COMPUTE.md). |
| [The compiler itself](../progress/provisional/self-host/compiler-01/work/README.md) | Trame compiles Trame. See how successive compiler builds are checked against the original [source list](../compiler.trc). |

## Building with Trame

**Development preview · Windows x64.** The [checked development kit](../bootstrap/verify/DEVELOPMENT-KIT.md) provides `trame-dev.exe` for local Windows programs, kernels and applications. [Build the leap-year example](../examples/README.md#build-a-native-program) with a separately verified installation. A source checkout alone cannot bootstrap the compiler; the [reconstruction guide](../bootstrap/verify/README.md) lists the required trust inputs.

**Release requests are separate.** The [protected `tramec.exe` client](../bootstrap/verify/INSTALLED.md) accepts UM16 requests only. No authenticated service is configured, so it exits with status 5. Running the public example demonstrates behavior, not approval to ship it.

[Development guide](../DEVELOPMENT.md) · [Contributing](../CONTRIBUTING.md) · [Share the examples](../DEVELOPMENT.md#share-the-examples) · [Research and release milestones](../progress/ROADMAP.md)

<details>
<summary>Source languages</summary>

<!-- languages:start -->
🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦

🟦 **Trame 100.0%** · 1,725 files · 15,072,904 bytes
<!-- languages:end -->

[Counted on push](workflows/languages.yml) by tracked source bytes. Records, documentation and archived binaries are excluded.

</details>
