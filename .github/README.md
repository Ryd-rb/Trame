# Trame

Trame is a language for building and checking programs. Its compiler is written in Trame. It emits standalone Windows x64 applications, browser modules and checked CPU regions. Windows x64 is the native host. The RV64I, x86-64 and AArch64 region formats do not provide a Linux executable or a Linux-hosted compiler.

[Language guide](../COMPACT.md) · [Standard library](../stdlib/README.md) · [Compiler source](../progress/provisional/self-host/compiler-01/work/README.md) · [Commands](../progress/provisional/self-host/compiler-01/work/COMMANDS.md)

## Rebuild the compiler

Use a clean checkout and the [reconstruction guide](../bootstrap/verify/README.md). PowerShell 7.5, Git, MSVC and the Windows SDK build and verify the separate recovery tools. The campaign also checks signature handling and validates generated shaders. Use a fresh session in a private directory.

```powershell
$run = 'run-' + [guid]::NewGuid().ToString('N')
./tools/Verify-SelfHost.ps1 -Session $run -Mode All -Jobs 2
```

The independent source interpreter builds C0 from [the ordered modules](../compiler.trc). Each admitted compiler builds the next one from the same sources through C3. The verifier checks the original inputs, compares ordered execution events and checks the full packages and replay. A negative control supplies the same incorrect result twice and requires rejection. Agreement alone cannot establish compiler correctness.

[The comparison record](../progress/provisional/self-host/compiler-01/checkpoint-0043.json) preserves the results with the temporary bootstrap. See [historical replay](../DEVELOPMENT.md#historical-replay) for the corresponding revisions.

## Build an application

After the campaign passes, use the [installed tools](../bootstrap/verify/INSTALLED.md) in `private/self-host-SESSION/installed-recovery/Trame`. Retain the installation digest separately. The local compiler, `bin/tramec-native.exe`, writes PE32+ itself. It needs no Rust, Cargo, Node, LLVM or external linker. The separate `bin/tramec.exe` client requires a protected service.

The checked examples include [freight pricing](../progress/provisional/self-host/compiler-01/work/cases/native/freight.trame), a [clock](../bootstrap/surface/sample) and a [GPU scan](../bootstrap/surface/compute). Physical GPU execution requires the appropriate Vulkan driver and presentation environment.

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

The public exchange checks all 65,536 inputs across five stages. Its required outcome is refusal because the public case lacks authenticated human intake and independent approval.

## Project status

The [development guide](../DEVELOPMENT.md) explains how to inspect accepted work, outstanding tasks and independent reviews. Compact transport 1 is the only live language and exchange format. The [successor decision](../progress/0001-compact.md) defines it. The original delivery, coordinator records and historical reviews retain their exact bytes for audit.

Development checks confer no permission to release an executable. A protected live trial and physical performance claims require separate evidence.
