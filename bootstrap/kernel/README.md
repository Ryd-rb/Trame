# Structured Trame kernels

`!k2 ` is the current CPU source header for the [prefix and layout grammar](../source/README.md). Legacy `!k1` source must be migrated explicitly. It supplies structured control flow and indexed signed-word buffers. Its expansion is a complete `!s1` module, read back and validated by the current [UM-S development implementation](../../progress/provisional/systems-ir/typed-02/work/). Existing readers keep their own headers and acceptance rules. No hidden runtime or external calls are added.

```text
!k2 (
const (
start 0
)
decls :
  fn prefix i a:m n ::
    let sum 0
    for i start n ::
      set sum add sum a.i; put a i sum
    return sum
entry 'prefix'
name scan
)
```

From the project root, run `cargo run --offline --locked --manifest-path bootstrap/kernel/Cargo.toml --target-dir .trame-build/surface-kernel --bin tramec-kernel -- bootstrap/surface/sample/clock.trame` to print the expanded module. Use the library's `expand` to retain the module and signature table alongside its text. The [clock sample](../surface/sample/) builds this way with the checked native bootstrap.

The [independent expansion checker](../finite/src/source/correspondence.rs) reads the original source again and reconstructs its contracts. It follows every block of the serialized UM-S, checks ordered operands, branch arguments, loop backs, calls, array addressing and returns, and rejects extra operations. Both expansion and native compilation require this check. The checker has no access to the emitter's internal symbol table or control-flow builder.

## Large control graphs

The compiler first emits the usual block parameters `p0`, `p1`, and so on. If that spelling would exceed the 4 MiB output bound, the compiler retries once with `a` through `z` for the first 26 parameters of each block. Further parameters start at `p26`. This leaves the bytes of previously accepted expansions unchanged. Every reference uses the same local name as its binding. Function, block, contract, instruction result and observation site names keep their original spelling.

The retry uses the same size bound and validation. The independent checker follows the shortened parameters through every incoming edge. A module that still exceeds the bound fails with `expanded module size`.

## Semantics

* Supply exactly `name`, `entry`, `const` and ordered `decls`. A constant is a nonnegative i32 literal, Boolean or fixed bit set. Identifiers are UM-S names of at most 64 bytes. Define each function before use as `fn name result parameters body`. Word parameters omit their i32 type; other parameters use `name:type`. Bodies are indented `::` rows. No recursion. Calls use prefix `function arg ...` with a known local or declared `uses` width; a one-off nonlocal call can use an explicit `:N function arg ...` list.
* Scalar values are `i32` and `bool`. `buf` is a pointer for reading and writing i32s. `view` permits reads only. A buffer may be lent as a view. No pointer binding, arithmetic, mutation of pointer parameters or return of pointers. Each indexed operation evaluates its operands in order, widens the index to i128, scales by four (always exact), uses checked `off`, then loads or stores. The host still supplies the actual region grants. Use base pointers and exact extents for standalone arrays.
* Use `let` to declare and `set` to update scalars. No shadowing. `if test ::` starts one indented arm; `otherwise test ::` supplies two indented arm blocks. `while test ::` rechecks before every iteration. `for i lo hi ::` evaluates the two limits once from left to right and counts up by one over the half-open interval. Its counter is immutable. Locals in nested lists expire at list exit. Each transfer passes the enclosing environment simultaneously. Every function requires an explicit `return value` or `ret` for `void` on all syntactic exits.
* `add sub mul div rem` are checked. `++ -- **` wrap at 32 bits. `<< >>> >>` require a count in 0..31. Literal counts are checked during expansion, computed counts by checked conversion and shift. Other operations are `neg abs min max lt le gt ge eq ne inv and or xor select get put`. Negation and absolute value fault at i32 minimum. Boolean operators and select are eager. Use `if` to guard an access. Expression arguments evaluate once, left to right. Only void expressions can be standalone statements.
* `hex 'ffa070'` is a word literal with one to eight hexadecimal digits, including in the constant table. Bit 31 is the sign bit. `hex 'ffffffff'` has the value −1.
* `*/ x y d` computes a signed i64 product of i32 inputs and divides by d, truncating toward zero. It checks the divisor and the final i32 conversion. This preserves precision in fixed-point transforms.
* `:4 bits 0 2 7` gives the i32 word 133. Supply 1 to 32 positions in 0..31. Repeated positions are harmless. Position 31 sets the sign bit. In `const`, positions can also name integer literals from that same map, in any order. The expression form evaluates all operands first, then converts and shifts in order with the same checks as `<<`.
* The expanded instructions, including calls and transfers, define all ticks and fault ordering. See [native semantics](../native/README.md). No tick waiver, implicit permission, heap, allocation or service. The 4 MiB source input and compact IR output limits apply. A linked CPU program admits up to 1024 functions, each with at most 64 parameters and a call depth of at most 64. Both the expander and the independent source checker enforce the declaration bound. Live bindings, blocks, instructions and predicate evaluation retain their own limits. Translation or resource failure gives no program. Bind the original bytes separately even if two expansions coincide.

## Dense arrays on the CPU

`compile(source)` returns both the same expansion and an additional native implementation for untraced calls with whole, initialized, exclusive word loans. The generated wrapper accepts a remaining instruction budget and borrowed slices of four-byte words. The wrapper supplies region ordinals in argument order. Passing the same buffer more than once inside the guest preserves that identity. No guest operation can fabricate a pointer or a loan. A caller that needs restricted views, independent initialization marks, nonzero base offsets or a trace uses the ordinary backend. Faults invalidate the private run in both modes.

The lowering reads only the freshly decoded and validated expansion, including its original transfers. Direct branches and loops reuse the native layout planner. The word lookup folds four operations. Widening from i32 to i128 and multiplying by four always fit. A negative index or one past the legal pointer range faults after these two ticks. The one-past pointer itself is valid, so the subsequent access faults after three. An in-range operation with sufficient fuel spends four ticks, even on a write just before exhaustion. A fuel stop takes precedence if the failing operation could not start. All reads and writes are explicitly little endian. Unobserved infallible arithmetic can be computed early, with its charge grouped up to the next fault, transfer, effect or call without a proven scalar cost. No unbounded loop can run without spending fuel.

A straight-line bit set built entirely from masked word reads can use one checked slice. The [recognizer](src/direct/window.rs) follows every edge of the expression from two parameters to the sole return. All reads must use the same array and constant displacements from one index. Each mask must bound the bit position to 0..31. On each call the guard checks the entire offset range in i64 against both the i32 domain and the loan. It must also cover all nine ticks per input, including the final return in that total. The original code handles wraparound, short loans, missing fuel and every unrecognized shape from the first instruction.

## Native scalar calls

The whole-array native path groups the instruction costs of short, total scalar functions. The [cost calculation](src/direct/scalar.rs) admits a single return block with no memory, dynamic shift, unchecked conversion or possible arithmetic fault. It checks literal arithmetic before folding it. Each call costs one tick in addition to the callee and its return. A function can contribute at most 56 ticks, including all of its nested calls.

The generated scalar helper has no access to the run state. Computing it early cannot write memory, consume input or choose a fault. A group with insufficient fuel returns `Limit` with zero remaining. Sufficient fuel pays exactly the sum of the individual costs. The compiler charges the group before a control transfer and keeps the existing order for potentially faulting operations and memory accesses. A new call starts another group if adding it would cross 64 ticks.

For a one-word function that depends only on the low three input bits, the compiler can evaluate all eight representatives at compile time. Wrapping and bitwise operations preserve congruence modulo eight. A bitwise mask in 0 through 7 establishes full equality. The compiler requires that equality at the return and declines any operation that could expose unconstrained high bits. If every result lies within 15 of the minimum, one 32-bit constant stores the eight offsets. Wider results use the original body. Both paths charge the original cost.

The [arithmetic kernel](tests/scalar.trame) and [native tests](../surface/src/scalar_test.rs) check nested calls, budget boundaries, partial stores, signed overflow, shift faults and low-bit specialization, including fallback for wide values. A separate replay compares 480 executions with the UM-S machine, including the first fault, completed ticks and stored data. The ordinary checked UM-S expansion, tracing and partial-loan paths are unchanged.

## Packed words

The whole-array lowering tracks a conservative mask of possibly set bits for
each block-local value. Parameters and loads start with every bit possible.
Constant shifts, AND, OR, XOR and conditional selection propagate masks.
Only total straight-line helpers can supply a return mask to callers. When
the mask fits in five bits, a conversion to an unsigned byte and the following
word shift cannot trap. The native prefix still charges both operations.
An unresolved count retains the checked conversion, shift and fault order.

The inlining hint now counts the full transitive size at each call site.
Repeated calls each consume the expansion allowance. This brings short
address helpers into the caller alongside packed loads and stores. All access
checks and effects retain their positions. The ordinary UM-S graph and
partial-loan implementation stay unchanged.

Run `node tools/verify.mjs --surface` on Windows. The sample tests include
packed replacement and extraction at all byte offsets, failing addresses,
partial fuel before and after the store, a five-bit union and a six-bit
alternative that can still trap.

## Development status

This temporary Rust bootstrap supplies signature checks and development execution. It does not prove contracts, optimization, exhaustive paths, progress, devices or final machine bytes. It has no publication authority. Test with `cargo test --locked --offline --manifest-path bootstrap/kernel/Cargo.toml --target-dir .trame-build/surface-kernel` and repeat with `--release`. See [the checked expansion tests](tests/expand.rs) for bounded reference replay.

## Counted loops

For an ascending two-block loop, the direct emitter can pay the exact
body and header cost once and traverse a single slice. The end and buffer
must be invariant. Every access must address the current counter in that
buffer. Each intervening scalar fragment must be total, including the
transitive cost of any helper, with no intermediate charge. The recognizer
bounds each fragment to 64 ticks and the body to 64 steps independently.
The last false header is included. Exit steps still pay their own charges.

The guard requires a positive, nonnegative-index interval within the full
loan and sufficient remaining budget. A declined guard reaches the normal
loop without changing memory or fuel. An instruction that can fail inside
the body, a second buffer, or an unproved address keeps the ordinary path.

For a pure wrapping update of one i32 state, the same counted-loop
check permits a different shortcut. At 16 or more iterations, compose
the invariant multiply and add by repeated squaring modulo 2^32.
The counter advances to the exact bound and the final header runs
normally. Signed endpoints are widened before subtraction. An early
budget stop spends the remaining fuel without exposing intermediate
state. Checked arithmetic and varying coefficients keep the original loop.

For longer wrapping recurrences the [counted-loop recognizer](src/direct/counted.rs)
also accepts two changing i32 values, or one value and the index. It checks
every operation before treating the update as affine. Only wrapping sums,
differences and products with at least one invariant operand qualify. With
two changing values the payload must be independent of the index. For up
to 32 payload steps and at least 256 trips, the generated code recovers the
map from the origin and two basis vectors and squares it modulo 2^32.
The original one-value shortcut has priority. Both leave the last header
and exit transfer intact.

The [wrapper tests](tests/range.rs) compile the generated Rust with the
host compiler. They compare array effects, errors and fuel with UM-S and
check wrapping updates against independent arithmetic. To reproduce the
array comparison, run the release [stream example](examples/stream.rs)
with a fresh output path ending in `.rs`. Compile that file with
`rustc --edition=2024 -O -C overflow-checks=yes`. Use `--check` for
UM-S replay and `--sample` for the separate paired measurements.
