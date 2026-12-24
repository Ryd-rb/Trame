# Trame

Trame is a language and verification toolchain for turning a human objective into a checked program. In the first profile, a program takes one unsigned 16-bit input and returns three unsigned 16-bit results. The verifier can check every input, including both sides of each branch.

[Language guide](../COMPACT.md) · [Standard library](../stdlib/README.md) · [Rust comparisons](../benchmarks/collections/README.md) · [Build and verify](../DEVELOPMENT.md)

## Full compiler draft

The [Trame compiler source](../progress/provisional/self-host/compiler-01/work/README.md),
[ordered input files](../compiler.trc) and
[command inventory](../progress/provisional/self-host/compiler-01/work/COMMANDS.md)
are on this draft branch. The [reconstruction guide](../bootstrap/verify/README.md)
describes the independent bootstrap, Windows compiler generations,
application checks and clean installation. At [checkpoint 41](../progress/provisional/self-host/compiler-01/checkpoint-0041.json)
both bootstrap routes reproduced the full Windows x64 compiler through C3.
All eleven files matched across both chains and replays. C0 and C2 also
produced identical freight and GPU scan packages. The installed compiler
rebuilt itself and all eight positive device probes passed. The six fault
cases exposed diagnostic errors. This draft has no release approval.

## Earlier UM16 compiler

The [UM16 compiler](../progress/provisional/self-host/encoder-01/work/encoder.trame) reads raw compact source and emits exact instruction bytes. It calls [five scanner routines](../stdlib/bytes/scan.trame) written in the same language. Rust currently runs the compiler and builds the independent checker.

```powershell
cargo run --release --locked --offline --manifest-path progress/provisional/self-host/encoder-01/work/Cargo.toml --target-dir .trame-build/encoder-01 -- examples/split.trame
```

This prints the candidate bytes and their identities. The [bootstrap guide](../progress/provisional/self-host/encoder-01/work/INTERFACE.md) shows how to write a new candidate and independently audit it. See [the complete 65,536-input replay](../progress/provisional/self-host/encoder-01/work/example/audit.trc). Self-rebuilding compiler generations and verified publication are still in development.

## A complete program

This [split program](../examples/split.trame) returns `(0, k, 2048 - k)` for inputs up to 2048 and `(1, 0, 0)` for larger inputs. Register 0 starts with the input. The other registers start at zero.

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

The [objective](../examples/split.objective.trc) carries the words. Its [contract](../examples/split.contract.trc) gives the exact output expression and a 16-tick limit. The source occupies 84 bytes and encodes to a 40-byte UM16 image. The compact successor preserves all instruction encodings and logical observations.

## Reproduce the public check

With Node, Rust and locked dependencies available, run these commands from the repository root.

```powershell
node tools/verify.mjs
cargo run --release --locked --offline --manifest-path implementation/exchange/Cargo.toml --target-dir .trame-build/exchange
```

The second command checks the public example across five stages. Expect `verification checked`, `status reject` and `released ~`. The example lacks authenticated human intake and independent approval. This deliberate refusal is part of the exercise.

## Project status

The [development guide](../DEVELOPMENT.md) explains how to inspect accepted work, outstanding tasks and independent reviews. Compact transport 1 is the only live language and exchange format. The [successor decision](../progress/0001-compact.md) defines it. The original delivery, coordinator records and historical reviews retain their exact bytes for audit.

Development checks confer no permission to release an executable. A protected live trial and physical performance claims require separate evidence.
