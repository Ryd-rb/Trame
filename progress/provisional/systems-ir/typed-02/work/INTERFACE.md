# Provisional UM-S systems IR, typed-02

Owner: `sol-system2`. Task: `systems-ir`; official prerequisite `trial` is outstanding.
Allowed output: this `work/` tree. Development fixtures are the unchanged chapter 03/13
put semantics in `design/`. The source is accepted `implementation/wire/vectors/put.trame`; local `fixtures/contract.trc` and `fixtures/traces.trc` port immutable public values offline. Historical JSON is read only by a source-refusal regression. No independent reviewer has approved this
attempt. The parent lead owns durable checkpoints and integration. This library supplies
no release, universal safety, hardware or physical performance claims.

`Module::decode(&[u8])` requires exact `!s1 ` source bytes and parses `trame.systems/1`, `UM-S` into typed declarations,
layouts, bindings, values, operations and terms. It rejects decoded duplicate object keys,
unknown fields, malformed Unicode, trailing values, numeric tokens in decimal-text fields, noncanonical decimal
strings, unknown qualifiers and malformed tuples. Input is limited to 4 MiB inclusive; the producer compact parser limits open containers to 128 and reports excessive nesting as unsupported. Exact original bytes
are consumed without rewriting; the caller must retain and authenticate their identity.

`Module::validate(&Contracts)` indexes every declaration and block, including unreachable
blocks. The supplied development registry binds names to exact input/output types and
device port declarations. It checks all chapter-13 operation signatures, result counts,
local scopes, all edge signatures, entry/return tuples, import kinds, unique sites and
linear moves independently on both branch arms. `try_alloc` prepends its implicit ptr or
u16 only to the respective destination signature. No program can gain authority merely
by satisfying this static check. Contracts here are typed development registry entries;
registered immutable Artifact length/digest/authority binding and proof-kernel predicates
are future integration work, not implemented admission checks.

`Layout::abi` computes little-endian portable size, alignment and ordered record field
offsets with checked u64 arithmetic. `check_image` checks exact image length, Boolean bytes
and zero padding. Raw layouts exclude pointers and handles. `arithmetic::Int` and the
arithmetic functions use exact BigInt intermediates for all ten integer types, checked
and wrapping arithmetic, checked casts, bit reinterpretation and shifts. There is no
float-based parsing or arithmetic narrowing before validation.

`Machine::new` validates the module and concrete entry types and receives explicit live
allocations and effect ranges. Entry ordinary bytes have one full share held by root task
0. Pointer copies carry identity/offset only. Every access separately checks lifetime,
alignment, closed-position versus positive-width bounds, current held shares, initialized
bytes for reads and the instantiated effect ranges. Same-byte writes still emit events.
`Share` validates canonical exact dyadics, with an explicit unsupported exponent bound
4096. Fractional-share splitting and transfer protocols are not executable in this attempt.

`step(actor)` executes one enabled source instruction; successful calls/returns/terms cost
one tick each. Call continuations are stored in each task's own frame stack. Pure child
tasks can be spawned, scheduled explicitly, called recursively within the frame bound and
joined. Join is disabled before completion. `run_isolated(budget)` executes only when
exactly one task is enabled; ambiguity requires an explicit schedule. Exhaustion is
unresolved; an enabled-set deadlock is diagnosed. Explicit bounds are 256 frames, 1024
tasks and caller-supplied step budget. The evaluator is private development machinery,
not an exhaustive liveness or reachability checker.

`Event` carries tick, actor, function, site and effect. `first_difference` reports the
first differing ordered event, including unequal trace lengths. Callee return and task
exit are distinct effects. No I/O event execution is currently admitted; the generic
ordered trace comparator is exercised with synthetic observable commands A and B.

`put::replay(source,index,byte,initial)` executes the source against the frozen concrete
guarded-write contract. It requires Buffer/put, any initialized 2048-byte entry array,
instantiates allowed effects from the original u64 index, and checks exact branch/store/
exit effects, statuses and ticks. It accepts store tick 5/exit tick 6 below 2048, and no
write/exit tick 3 otherwise. The inclusive guard fails at 2048 with `memory.bounds` before
committing the invalid instruction. Split positions separately admit 2048; 2049, 4097
and u64::MAX produce `InvalidSplit` before conversion. These are concrete observations.

Runtime stack allocation, globals, pools, free/reuse, windows, channels, atomics, devices,
foreign procedures, interrupt/fault transitions and ownership handoffs deliberately
return `unsupported.*`. `transfer` validates its bounded input then refuses an unbound
protocol; it never silently moves permissions. Static types for these operations exist,
but their protocol/precondition/effect/progress proof obligations remain open. No target
ABI refinement, symbolic proof, coverage closure, hidden trial, allocator linkage audit,
device visibility or universal certification is claimed. Chapter 03's five differential
profile-enabling gates remain outstanding.

Reproduce from repository root with `CARGO_BUILD_JOBS=3` and the exact manifest below:

```powershell
cargo fmt --check --manifest-path progress/provisional/systems-ir/typed-02/work/Cargo.toml
cargo test --offline --locked --manifest-path progress/provisional/systems-ir/typed-02/work/Cargo.toml --target-dir .trame-build/typed-02
cargo test --release --offline --locked --manifest-path progress/provisional/systems-ir/typed-02/work/Cargo.toml --target-dir .trame-build/typed-02
cargo clippy --offline --locked --manifest-path progress/provisional/systems-ir/typed-02/work/Cargo.toml --target-dir .trame-build/typed-02 --all-targets -- -D warnings
cargo run --offline --locked --manifest-path progress/provisional/systems-ir/typed-02/work/Cargo.toml --target-dir .trame-build/typed-02 --example put -- 2048 17
```

Dependencies are exactly pinned in Cargo.toml and transitively locked in Cargo.lock.
Tests create no files and use no JS evaluator or automated image checks. The immutable
source/vectors are read with `include_bytes!`. No generated scratch directory is needed. `transport::record` accepts only `!1 ` ordinary records, and `transport::systems` only `!s1 ` source; there is no historical decoder or fallback. Compact values retain decimal-text and Boolean distinctions, and maps never substitute for tuples. Machine example stdout is one compact ordinary record.
