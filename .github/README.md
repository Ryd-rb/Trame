# Trame

Trame is a low-level language for AI-written programs. Its design separates the human objective, the formal contract and the executable. An independent checker tests the compiled bytes against the contract. If the objective is ambiguous, the system must ask the human rather than guess.

The [development compiler](../progress/provisional/self-host/compiler-01/work/README.md), `tramec`, is written in Trame. It runs on Windows x64 and produces standalone Windows applications, WebAssembly modules and checked CPU code regions. The RV64I, x86-64 and AArch64 regions are not standalone executables.

[Language guide](../COMPACT.md) · [Syntax highlighting](../editors/trame/README.md) · [Standard library](../stdlib/README.md) · [Compiler commands](../progress/provisional/self-host/compiler-01/work/COMMANDS.md) · [Development guide](../DEVELOPMENT.md)

**New to Trame?** Open the [Trame AI SDK](../sdk/SKILL.md). Choose a task
and read one card, no model training or index build required. In Codex,
use `$trame` in this checkout. To use it in another project,
[install the portable `trame-sdk` skill](../sdk/README.md#install-the-skill).
For a first program, compare
[sum.trame](../sdk/examples/sum.trame) and [its tests](../sdk/examples/sum.test.trame).
With the [Windows SDK CLI](../sdk/README.md) run
`trame-ai test sdk/examples --coverage` from the root. Expect 4 passing
groups, 2/2 branch directions. [Write a test](../sdk/cards/testing.md).

## Source languages

<!-- languages:start -->
🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦

🟦 **Trame 100.0%** · 1,725 files · 15,072,904 bytes
<!-- languages:end -->

[Updated on push](workflows/languages.yml) by tracked source bytes, including `.trame`. Compact records, documentation and archives are excluded.

## A complete program in eight instructions

The [objective](../examples/split.objective.trc) asks `split` to divide 2,048 units into two parts. Given an unsigned 16-bit input `k`, return `(0, k, 2048 - k)` if `k ≤ 2048` and `(1, 0, 0)` otherwise. The [contract](../examples/split.contract.trc) sets a limit of 16 logical ticks and forbids data memory and external services.

In the 84-byte [`split.trame`](../examples/split.trame) program, `!u1` selects UM16, the finite profile of TrameVM. Register 0 holds `k`; the other 15 registers start at zero.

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

`ule` tests whether `k ≤ 2048`. When `k` is larger, `br0` jumps to instruction 6 (counting from zero), skipping the subtraction that would wrap around.

| Input | Returned values | Logical ticks |
| ---: | --- | ---: |
| 100 | `(0, 100, 1948)` | 6 |
| 2048 | `(0, 2048, 0)` | 6 |
| 2049 | `(1, 0, 0)` | 5 |

The [public exchange](../bootstrap/verify/exchange.trame) checks the 40-byte UM16 image and replays **all 65,536 inputs** at five stages: source, before and after optimization, target and binary.

**Why does a successful run say `status reject`?** The program meets its numerical contract (`verification checked`), but a public example lacks authenticated human intake and independent approval. The check passes only if publication is refused (`refusalVerified +`, `released ~`). A [blind trial](../handbook/TRIAL.md) requires a fresh objective.

## Export the example to WebAssembly

With a [verified Windows x64 installation](../bootstrap/verify/INSTALLED.md), copy `examples/split.trame` into an `input` directory in a private workspace. From that workspace, use the full path to `trame-export.exe` and replace `PIN` with the SHA-256 of `install.trc` from the external installation report. Choose unused output and evidence paths.

```text
trame-export.exe --source input/split.trame --target web-um16/1 --product split-web --evidence split-checks --installation-pin PIN
```

The exporter checks the original input and replays the product before writing `split-web/program.wasm`. Keep `split-checks` separately. This is a development build, not a release authorization.

For simultaneous Windows x64 scalar builds, use the [top-level `tramec.exe`](../bootstrap/verify/INSTALLED.md#incremental-project-builds). Share a private queue and the external installation pin, but give each caller a fresh output directory. This is a development path, not checked delivery.

The local compiler, `bin/tramec-native.exe`, needs no Rust, Cargo, Node.js or external linker, but calling it directly bypasses the isolated launcher. The separate `bin/tramec.exe` client requires a protected service.

## Rebuild the compiler

A checkout alone cannot bootstrap the compiler. Follow the [reconstruction guide](../bootstrap/verify/README.md) for the reviewed startup and campaign executables, external identities, full Git history, vocabulary and validators. From the repository root, use a fresh session name and substitute the startup digest and vocabulary path:

```text
campaign All --session fresh01 --start-pin STARTUP --jobs 2 --vocabulary FILE
```

An independent interpreter reads the [ordered Trame sources](../compiler.trc) to build C0. Each admitted compiler rebuilds the same sources through C3. Two builds can repeat the same bug. The verifier checks the original inputs, execution events and complete packages, and must reject a deliberately repeated wrong result. See the [trust boundaries](../bootstrap/recovery/TRUST.md) and [historical comparison](../progress/provisional/self-host/compiler-01/checkpoint-0043.json).

After the campaign succeeds, find the tools in `private/self-host-SESSION/installed-recovery/Trame`. Keep the expected installation digest outside that directory.

## Explore the repository

| Start here | What to look for |
| --- | --- |
| [Guarded store](../examples/put.trame) · [Standard library](../stdlib/README.md) | How the UM-S systems profile handles bounds checks and caller-provided storage. |
| [Application syntax](../bootstrap/source/README.md) · [Clock](../bootstrap/surface/sample/main.trame) | A Windows application loop that handles input, updates state and draws a clock. |
| [Vulkan compute](../bootstrap/gpu/COMPUTE.md) · [Scan](../bootstrap/surface/compute/main.trame) | A device graph that schedules work on GPU buffers. Running it requires Windows and Vulkan 1.3. |
| [Freight pricing](../progress/provisional/self-host/compiler-01/work/cases/native/freight.trame) | A native program that imports checked arithmetic from the standard library. |

Trame 1.5 uses `.trame` for programs and `.trc` for [compact records](../progress/0001-compact.md). The [root README](../README.md) preserves the original 1.4 handoff. See [historical replay](../DEVELOPMENT.md#historical-replay) to reproduce older results.
