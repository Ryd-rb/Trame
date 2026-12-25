# Trame

Trame is a low-level language for AI-written programs. Its design separates the human objective, the formal contract and the executable. An independent checker tests the compiled bytes against the contract. If the objective is ambiguous, the system must ask the human rather than guess.

The [UM16 encoder](../progress/provisional/self-host/encoder-01/work/encoder.trame) is written in Trame. Rust hosts the encoder and builds the independent checker.

[Language guide](../COMPACT.md) · [Standard library](../stdlib/README.md) · [Development guide](../DEVELOPMENT.md)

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

## Run the public check

The [public exchange](../implementation/exchange/INTERFACE.md) uses a fixed copy of this example. A Rust producer builds the 40-byte UM16 image. A separate checker replays **all 65,536 inputs** at five stages: source, before and after optimization, target and binary. It compares results, control flow and logical ticks.

Run from the repository root in PowerShell. The reference setup uses Rust 1.98.1, Cargo and the Windows x64 MSVC linker. The two `cargo fetch` commands cache the locked dependencies for the exchange and its checker. Skip them if both are already cached.

```powershell
$exchange = 'implementation/exchange/Cargo.toml'
cargo fetch --locked --manifest-path $exchange
cargo fetch --locked --manifest-path implementation/inventory/Cargo.toml
cargo run --release --locked --offline --manifest-path $exchange --target-dir .trame-build/exchange
```

**Why does a successful run say `status reject`?** The program meets its numerical contract (`verification checked`), but a public example lacks authenticated human intake and independent approval. The check passes only if publication is refused (`refusalVerified +`, `released ~`). A [blind trial](../handbook/TRIAL.md) requires a fresh objective.

## Compile a file yourself

Unlike the fixed exchange, the Trame encoder reads the file you pass it. To try your own instructions, change the last argument to point to a copy of the example.

```powershell
$encoder = 'progress/provisional/self-host/encoder-01/work/Cargo.toml'
cargo fetch --locked --manifest-path $encoder
cargo run --release --locked --offline --manifest-path $encoder --target-dir .trame-build/encoder-01 -- examples/split.trame
```

This prints the candidate bytes in hexadecimal. See the [encoder guide](../progress/provisional/self-host/encoder-01/work/INTERFACE.md) to save and independently audit a candidate, or inspect the [recorded audit](../progress/provisional/self-host/encoder-01/work/example/audit.trc) without building anything.

## Explore the repository

| Start here | What to look for |
| --- | --- |
| [Guarded store](../examples/put.trame) · [Standard library](../stdlib/README.md) | How the UM-S systems profile handles bounds checks and caller-provided storage. |
| [Application syntax](../bootstrap/source/README.md) · [Clock](../bootstrap/surface/sample/main.trame) | A Windows application loop that handles input, updates state and draws a clock. |
| [Vulkan compute](../bootstrap/gpu/COMPUTE.md) · [Scan](../bootstrap/surface/compute/main.trame) | A device graph that schedules work on GPU buffers. Running it requires Windows and Vulkan 1.3. |
| [Portable compiler](../bootstrap/portable/README.md) · [Self-hosting plan](../progress/0009-self-hosting.md) | Two generations rebuild the linker and emitter. The checks still share the host parser and type checker. |
| [Native targets](../bootstrap/rivo/README.md) · [Collection benchmarks](../benchmarks/collections/README.md) | Checked CPU regions for RV64I, x86-64 and AArch64, and separate measurements against Rust. |

Trame 1.5 uses `.trame` for programs and `.trc` for [compact records](../progress/0001-compact.md). The [root README](../README.md) preserves the original 1.4 handoff. For current repository checks (`node tools/verify.mjs` with Node.js 24), follow the [development guide](../DEVELOPMENT.md) and its self-hosting verification schedule.
