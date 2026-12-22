# Trame

Trame is a language and verification toolchain for turning a human objective into a checked program. In the first profile, a program takes one unsigned 16-bit input and returns three unsigned 16-bit results. The verifier can check every input, including both sides of each branch.

[Read the compact language guide](../COMPACT.md) · [Build and verify](../DEVELOPMENT.md) · [Read the implementation contract](../AGENTS.md)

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
