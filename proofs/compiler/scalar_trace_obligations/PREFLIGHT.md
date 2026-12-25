# Structural preflight companion

The complete bounded trace generator is documented in README.md. These commands
remain useful for the full structural census, without generating proof goals.
The preflight's `open-trace-composition-required` reason is not a trace verdict.
The final generator records whole-function eligibility in separate functions.trc.

Build/check `scalar_trace_preflight` and `scalar_trace_preflight_cases` using the
same scratch-only local manifest and distinct reviewed program input pins.
Run from the original source root:

```text
scratch/scalar_trace_preflight.exe dependencies scratch/p51-dependencies.trc
scratch/scalar_trace_preflight_cases.exe
scratch/scalar_trace_preflight.exe pilot-preflight compiler.trc scratch/p51-dependencies.trc scratch/p51-preflight
scratch/scalar_trace_preflight.exe pilot-compare compiler.trc scratch/p51-dependencies.trc scratch/p51-preflight
scratch/scalar_trace_preflight.exe preflight compiler.trc inputs/code.words scratch/p51-dependencies.trc scratch/p51-selected-preflight
scratch/scalar_trace_preflight.exe compare compiler.trc inputs/code.words scratch/p51-dependencies.trc scratch/p51-selected-preflight
```

Inventory function rows are `[ordinal part begin end name blocks reasons order]`.
Blocks are `[local_index global_ordinal label sites]`; sites are
`[name begin end word opcode qualifier destination typed_operands edges]`.
Edges are `[target_local_block_index ordered_typed_payloads]`; operand rows are
`[type local_or_U64_MAX literal_low literal_high]`. Original bytes retain all
signature and binding spellings. The census includes all cold and excluded code.
Its deterministic reasons include excluded-p37, open-unsupported-type-or-operation,
open-static-capacity, open-cycle and open-trace-composition-required. Static census
planning bounds are64blocks,256instructions,128registers/block; final trace limits
are independently stricter and include expression expansion bounds.

The companion retains exact originals/partition/compiler manifest, complete code,
checked dependency descriptor, generator, captured runtime/index, inventory and
role/path table under an external hash manifest. It emits no goals/problems.
Pilot mode is reconstruction-only. All normal binding, fresh-output, exact replay,
closed-directory, 4MiB compact record,16MiB runtime and32MiB executable restrictions
remain enforced. No source/control run was executed by the final implementation's
author; earlier companion admission was reported by the owner. Prior artifacts
must be regenerated because source/manifest identities changed.
