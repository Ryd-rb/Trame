# Trame graphics development profile

`!g2 ` uses the [prefix and layout source grammar](../source/README.md). Legacy `!g1` source must be migrated explicitly. Each source produces one SPIR-V 1.3 module with named vertex and fragment entry points. The emitter writes the binary instruction stream directly. It uses the SDK's enumerant definitions from the locked `spirv` crate, the SPIR-V extended instruction set `GLSL.std.450` for standard math operations and no external shader frontend. The Vulkan device compiles the resulting stages to its own machine code when creating graphics pipelines.

```text
!g2 (
bindings ::
  words data 16
decls :
  fn screen f4 vertex instance ::
    let p v2 float and << 'vertex' 1 2 float and 'vertex' 2; return vec4 sub mul p f2 one zero one
  fn shade f4 sv:f2 instance ::
    let gain div float get data instance f255; return v4 gain zero fract mul sv.x .01 one
entries ::
  vertex 'screen'; fragment 'shade'
name demo
)
```

From the Trame root, use `cargo run --locked --offline --manifest-path bootstrap/gpu/Cargo.toml --target-dir .trame-build/surface-gpu --bin tramec-gpu -- bootstrap/surface/sample/dial.trame new.spv`. The output path must be new. Validate it with `spirv-val --target-env vulkan1.2 new.spv` and inspect with `spirv-dis new.spv`. The tests require the Vulkan SDK validator on PATH.

* A module exports 1 to 32 distinct entry points and declares up to 256 functions and 16 resource bindings. The emitter, the independent stage checker and the source translation checker enforce these bounds.
* A vertex receives vertex and instance indices and returns clip coordinates. A fragment receives framebuffer coordinates in pixels from the upper left and the flat instance index, and returns RGBA at location zero.
* Bindings in list order occupy set zero. Use `words name count` for a read-only storage buffer of 1..16777216 signed words, or `image name` for a combined floating-point 2D image and sampler. `get name index` guards the physical address and returns zero out of range. `sample name uv level` requires normalized coordinates and explicit level of detail. The compiler records transitive resource use by entry for the device linker.
* Functions use `fn name result parameters body`, with `name:type` parameters and i32 defaults. Types are `i32 bool f32 f2 f3 f4`, with the short result aliases documented in the source guide. Nonnegative bare numbers are i32. `zero`, `one`, `f2`, `.5` and `-.5` are finite floating literals; a decimal dot distinguishes the fractional forms. `+` and `-` denote true and false. Fixed prefix constructors `v2`, `v3`, `v4` consume exactly two, three, four expressions. Row-tail constructors `vec2`, `vec3`, `vec4` concatenate mixed-width components or broadcast a scalar. Read components with `v.x` or `v.yzx`.
* Local variables use `let` and `set`. Conditional branches use `if test ::` for one arm or `otherwise test ::` with two indented arm blocks. At least one path must continue to a final `return value`. The compiler constructs typed merge values. `for` unrolls a bounded literal half-open range. Counter variables are immutable. Call only previous functions. Expansion, call depth, identifiers, declaration counts and instruction IDs have hard limits.
* Scalar Boolean and integer operators, comparisons and eager `select` follow [expr.rs](src/expr.rs). Integer arithmetic wraps, shifts mask to five bits and conversion from an out-of-range float gives zero. Componentwise floating-point arithmetic broadcasts scalar operands. Math follows the target's SPIR-V floating-point rules. Avoid undefined math domains and do not assume cross-device bit identity.

## Translation validation

The [validating decoder](src/audit/translation.rs) consumes the original shader source and the actual SPIR-V words. It uses no emitter state, source map or generated reference shader. It requires the storage checks below with descriptors taken directly from the source. Every function, stage adapter and body instruction must then match, even in an unexecuted arm. It relies on the Vulkan SDK validator for binary type rules, dominance, SSA identity and instruction grammar. The frontend and checker share the source grammar reader, compact scalar reader and standard SPIR-V enumerants.

The correspondence invariant associates each in-scope Trame variable with the ID holding its value on the current incoming edge. Constants must have identical type and bits. The decoder reads ordinary arithmetic back as source operators and checks every operand in order. It checks vector components, broadcasts, masked shifts, guarded conversions, storage access, explicit samples and lane-wise selection by matching their constituent operations. Calls must name the already matched callee and supply its arguments. The reader visits the two conditional arms independently. It checks merge values against the ID produced on each particular predecessor, omits returning arms and restores lexical scope after each unrolled iteration. An adapter must invoke the declared function on the exact builtins or varying and direct its result to the correct output.

The relation is intentionally strict. Reordering two operations, even when legal, requires a new validation rule before admission. [Negative examples](tests/check.rs) change arithmetic, branch targets, merge operands, component order, argument order, constants, storage indices and descriptor choices. They pass ordinary SPIR-V validation and the storage checks but fail correspondence. No shader is executed to perform these translation checks.

## Enforced storage lemma

The [binary audit](src/audit.rs) independently scans every instruction. It runs at compilation and again in the surface build alongside the Vulkan SDK validator. The latter is a necessary premise for well-formed types, IDs and dominance. For each storage block the audit reconstructs the descriptor set and slot, exact positive word count, member offset, read-only qualification and four-byte stride. Every address must select its own index when that index is unsigned-less-than the declared array length, and zero otherwise. The selected index is therefore in range for every defined 32-bit input, including a negative signed input. The following load must use that address and its fallback must select zero under the same condition. The allowlist rejects unmodeled instructions and all stores outside shader outputs. [Mutation checks](tests/check.rs) exhibit valid SPIR-V programs that the address proof rejects.

The same scan checks every shift against its five-bit mask and each floating-point to signed conversion against ordered lower and upper bounds. The lower bound is inclusive at −2³¹. The upper bound is exclusive at 2³¹. Both comparisons must refer to the converted value, with zero selected before conversion outside this interval. A sample must directly load a combined 2D sampler and use explicit LOD. Unsupported precision and memory decorations fail.

The [binary stage reader](src/audit/stages.rs) decodes export names, models, fragment coordinate origins, calls and descriptor references from the final instructions. A function may use only previously completed callees. Following all calls and taking the union over both branch arms reconstructs every stage's declared resource set. A changed set invalidates the device link. The separate translation check also binds each individual read to its source operands.

The claims assume the linked extents are actually bound, the Vulkan validator accepts the exact module, and the operations have defined SPIR-V behavior. This opt-in profile has no formal model of filtered image results, visual intent, host synchronization, driver translation or machine execution. These are development checks and confer no release authority.
