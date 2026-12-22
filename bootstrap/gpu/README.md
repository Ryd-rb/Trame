# Trame graphics development profile

`!g1 ` uses the compact value grammar. Each source produces one SPIR-V 1.3 module with named vertex and fragment entry points. The emitter writes the binary instruction stream directly. It uses the SDK's enumerant definitions from the locked `spirv` crate, the SPIR-V extended instruction set `GLSL.std.450` for standard math operations and no external shader frontend. The Vulkan device compiles the resulting stages to its own machine code when creating graphics pipelines.

```text
!g1 (name demo bindings [[words data 16]]
 entries [[vertex screen] [fragment shade]]
 decls [
  [fn screen [vertex i32 instance i32] f4 [
   [let p [f2 [float [and [shl vertex 1] 2]] [float [and vertex 2]]]]
   [ret [f4 [sub [mul p f2] f1] f0 f1]]
  ]]
  [fn shade [sv f2 instance i32] f4 [
   [let gain [div [float [get data instance]] f255]]
   [ret [f4 gain f0 [fract [mul sv.x f.01]] f1]]
  ]]
 ])
```

From the Trame root, use `cargo run --locked --offline --manifest-path bootstrap/gpu/Cargo.toml --target-dir .trame-build/ember-gpu --bin tramec-gpu -- games/ember/optics.trame new.spv`. The output path must be new. Validate it with `spirv-val --target-env vulkan1.2 new.spv` and inspect with `spirv-dis new.spv`. The tests require the Vulkan SDK validator on PATH.

* A vertex receives vertex and instance indices and returns clip coordinates. A fragment receives framebuffer coordinates in pixels from the upper left and the flat instance index, and returns RGBA at location zero.
* Bindings in list order occupy set zero. Use `[words name count]` for a read-only storage buffer of 1..16777216 signed words, or `[image name]` for a combined floating-point 2D image and sampler. `[get name index]` guards the physical address and returns zero out of range. `[sample name uv level]` requires normalized coordinates and explicit level of detail. The compiler records transitive resource use by entry for the device linker.
* Functions take alternating names and types. Use `i32 bool f32 f2 f3 f4`. Nonnegative bare numbers are i32. Prefix a finite floating literal with `f`, as in `f1 f-.5`. `+` and `-` denote true and false. Float vector constructors concatenate matching components or broadcast a scalar. Read components with `v.x` or `v.yzx`.
* Local variables use `let` and `set`. Conditional branches use `if` with an optional else list. At least one path must continue to a final `ret`. The compiler constructs typed merge values. `for` unrolls a bounded literal half-open range. Counter variables are immutable. Call only previous functions. Expansion, call depth, identifiers, declaration counts and instruction IDs have hard limits.
* Scalar Boolean and integer operators, comparisons and eager `select` follow [expr.rs](src/expr.rs). Integer arithmetic wraps, shifts mask to five bits and conversion from an out-of-range float gives zero. Componentwise floating-point arithmetic broadcasts scalar operands. Math follows the target's SPIR-V floating-point rules. Avoid undefined math domains and do not assume cross-device bit identity.

## Enforced storage lemma

The [binary audit](src/audit.rs) independently scans every instruction. It runs at compilation and again in the surface build alongside the Vulkan SDK validator. The latter is a necessary premise for well-formed types, IDs and dominance. For each storage block the audit reconstructs the descriptor set and slot, exact positive word count, member offset, read-only qualification and four-byte stride. Every address must select its own index when that index is unsigned-less-than the declared array length, and zero otherwise. The selected index is therefore in range for every defined 32-bit input, including a negative signed input. The following load must use that address and its fallback must select zero under the same condition. The allowlist rejects unmodeled instructions and all stores outside shader outputs. [Mutation checks](tests/check.rs) exhibit valid SPIR-V programs that the address proof rejects.

The same scan checks every shift against its five-bit mask and each floating-point to signed conversion against ordered lower and upper bounds. The lower bound is inclusive at −2³¹. The upper bound is exclusive at 2³¹. Both comparisons must refer to the converted value, with zero selected before conversion outside this interval. A sample must directly load a combined 2D sampler and use explicit LOD. Unsupported precision and memory decorations fail.

The [binary stage reader](src/audit/stages.rs) decodes export names, models, fragment coordinate origins, calls and descriptor references from the final instructions. A function may use only previously completed callees. Following all calls and taking the union over both branch arms reconstructs every stage's declared resource set. A changed set invalidates the device link. The audit checks the set, not the intended meaning of each read within that set.

The claims assume the linked extents are actually bound, the Vulkan validator accepts the exact module, and the operations have defined SPIR-V behavior. This opt-in profile has no formal model of filtered image results, visual intent, host synchronization, driver translation or machine execution. These are development checks and confer no release authority.
