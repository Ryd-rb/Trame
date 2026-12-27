# Trame after migration vs. stable Rust

**Capability audit and proposed roadmap · 25 December 2026**

**Verdict:** after a successful Trame-only migration, Trame would be a
self-hosting, specialized systems toolchain, not a general replacement for
Rust. It could build its compiler, closed Windows programs, checked finite
computations and a specific class of Vulkan applications. It would still
struggle to build something as ordinary as a reusable command-line file
indexer. The missing pieces are public data types, resource-safe composition,
portable I/O and a package workflow. A new CPU instruction selector alone
would not fix any of them.

Of **45 selected developer jobs**, **9 fit** a migrated profile directly,
**21 have partial support**, and **15 lack a public equivalent**. None of
the eight broad memory/concurrency/interop jobs is covered end to end.
That is the largest risk when moving from kernels to whole applications.

For example, the [freight program](https://github.com/Ryd-rb/Trame/blob/a3c171c8422f6d6b6ef110e41796e24ef015ab30/progress/provisional/self-host/compiler-01/work/cases/native/freight.trame)
already expresses the calculation: 514 items, 24 per box, three units per
box plus eleven gives **77**. The hard step is turning that into a library
that accepts arbitrary shipment records, streams them from files, reports
bad rows and can be upgraded independently by a second project.

**First product target:** ship that indexer as a reusable library and CLI
on Windows and Linux. In parallel, make independently checked incremental
builds fast for multiple agents. Aim to beat Rust first on **time and cost
to a verified change**, not on the number of language features.
The [mathematical verification milestone](#3a-mathematical-verification)
sets the build speed, safety and runtime targets for that comparison.

[Scorecard](#scorecard) · [Verification and performance](#what-can-actually-be-claimed) · [Roadmap](#roadmap) · [Acceptance workloads](#how-to-decide-when-trame-has-caught-up)

## What is being compared

- **Trame:** assume the replacement compiler, startup, host tools, library,
  independent verifier, build and replay paths work as specified **without
  Rust, Cargo, generated Rust, Node or JavaScript**. No retired implementation
  as a fallback. Count no new functionality just for rewriting an existing
  component. Only public program interfaces count for application features.
  Rust may run separately as a comparison subject, never as part of Trame.
- **Strict product boundary:** a standalone Wasm module qualifies; the
  current interactive `web-app/1` package contains `adapter.js`. It does
  **not** qualify, even when Trame emits every byte. Nor do the HTML
  previews. T5 is therefore a **constraint-driven exclusion**, not a
  missing browser compiler. Keep historical replay and the [browser obligation](../design/spec/11-browser.md)
  separate. A JavaScript-free interactive target needs a separately specified
  and demonstrated host binding, not a renamed adapter.
- **Rust:** [stable 1.101.0, released 24 December](https://blog.rust-lang.org/2026/12/24/Rust-1.101.0/)
  ([release notes](https://doc.rust-lang.org/stable/releases.html)).
  Compare the language, libraries, tools, supported targets and community
  packages separately. A community library is not a built-in feature.
  Nightly experiments do not count as stable. The local Rust 1.98.1 compiler
  is not the reference release.
- **Method:** source and contract review, manifest inventory, project
  journal, prior measurements and primary Rust documentation. This is
  a forward-looking capability audit, not a new build, benchmark, formal
  acceptance, or line-by-line compiler correctness review. A gap means
  no qualifying public route identified in the reviewed profiles, not that
  the program is mathematically inexpressible.

### Evidence boundary

The project baseline is `1dea739` for the [task graph](../design/tasks.json),
[80 acceptance cases](../design/acceptance.json) and journal. The implementation
projection uses the self-hosting draft `cc38e7817eb724d74bf1e2e0ec6ca48ffb74cb14`,
not the old kit README. The links below pin the common implementation inputs
at [the published draft snapshot](https://github.com/Ryd-rb/Trame/tree/a3c171c8422f6d6b6ef110e41796e24ef015ab30).
Later local checker and campaign integration is **not** assumed published.

| Evidence | What it establishes, and what it does not |
|---|---|
| [Compiler](https://github.com/Ryd-rb/Trame/blob/a3c171c8422f6d6b6ef110e41796e24ef015ab30/compiler.trc) and [client](https://github.com/Ryd-rb/Trame/blob/a3c171c8422f6d6b6ef110e41796e24ef015ab30/client.trc) | 250 and 40 ordered Trame source entries respectively, with overlap. The protected client has no service by default. These are not counts of public libraries. |
| [Command inventory](https://github.com/Ryd-rb/Trame/blob/a3c171c8422f6d6b6ef110e41796e24ef015ab30/progress/provisional/self-host/compiler-01/work/COMMANDS.md), [target contract](https://github.com/Ryd-rb/Trame/blob/a3c171c8422f6d6b6ef110e41796e24ef015ab30/progress/provisional/self-host/compiler-01/work/TARGET.md), [installed exports](https://github.com/Ryd-rb/Trame/blob/a3c171c8422f6d6b6ef110e41796e24ef015ab30/bootstrap/verify/INSTALLED.md) | Distinguish standalone products, instruction regions, interpreted jobs, and checked development exports. A command in the inventory is not an execution receipt. |
| [Host profile](https://github.com/Ryd-rb/Trame/blob/a3c171c8422f6d6b6ef110e41796e24ef015ab30/bootstrap/host/PROFILE.md) and [reconstruction](https://github.com/Ryd-rb/Trame/blob/a3c171c8422f6d6b6ef110e41796e24ef015ab30/bootstrap/verify/README.md) | Private `!s2` tools can have native privileges. Startup still requires an externally trusted executable or admitted compiler. Windows, system libraries and selected validators remain dependencies. Trame-only does not mean bootstrap from nothing. |
| [Checkpoint 46](https://github.com/Ryd-rb/Trame/blob/a3c171c8422f6d6b6ef110e41796e24ef015ab30/progress/provisional/self-host/compiler-01/checkpoint-0046.json) vs. draft checkpoint 57 in the same directory | The earlier Windows chain at `d256b731` rebuilt C0 → C1 → C2 → C3 and matched all 11 package members, using predecessor recovery tools. Checkpoint 57 records source review, **not** a new build or replay. Its results cannot be inferred from 46. |

## Scorecard

Each row asks whether a developer can do the **named job**, not whether an
equivalent keyword exists. **Fit** = a direct route in the assumed migrated
profile. **Part** = a narrower subset, model or manual equivalent; a material
piece is missing. **Gap** = no corresponding general public capability found.
Fit does not imply Rust's portability, speed, maturity or production approval.
The rows have different costs and overlap. Counting them is a way to expose
the denominator, **not a percentage of engineering completed**.

| Area | Fit | Part | Gap |
|---|---:|---:|---:|
| Language and abstraction | 2 | 4 | 5 |
| Memory, concurrency and foreign code | 0 | 7 | 1 |
| Libraries and ecosystem | 3 | 2 | 3 |
| Building, changing and shipping code | 1 | 6 | 3 |
| Targets and deployment | 3 | 2 | 3 |
| **Total** | **9** | **21** | **15** |

### 1. Language and abstraction

Compare Rust's [types](https://doc.rust-lang.org/reference/types.html),
[traits](https://doc.rust-lang.org/reference/items/traits.html),
[matching](https://doc.rust-lang.org/reference/expressions/match-expr.html),
[macros](https://doc.rust-lang.org/reference/macros.html) and
[constant evaluation](https://doc.rust-lang.org/reference/const_eval.html)
with Trame's [source profiles](https://github.com/Ryd-rb/Trame/blob/a3c171c8422f6d6b6ef110e41796e24ef015ab30/bootstrap/source/README.md),
[closed type reader](https://github.com/Ryd-rb/Trame/blob/a3c171c8422f6d6b6ef110e41796e24ef015ab30/bootstrap/recovery/trame/wide.trame)
and [systems type constructors](https://github.com/Ryd-rb/Trame/blob/a3c171c8422f6d6b6ef110e41796e24ef015ab30/bootstrap/recovery/trame/systems_types.trame).
The profiles are **not additive**: an operation in a shader or host tool
is not automatically available in a native user function.

| Job | Stable Rust | Migrated Trame | Result |
|---|---|---|---|
| L1 Fixed-width integer kernels | Signed and unsigned 8–128, explicit overflow operations | Closed `!s1` has the integer widths, bool, pointer, checked and wrapping operations | Fit |
| L2 General floating point | CPU f32/f64 and math APIs | Graphics binary32 and vectors; not a public CPU float model with conversions, exceptional values and target evidence | Part |
| L3 Direct calls and loops | Functions, branches, loops, recursion | Typed blocks, multiple results and calls; `!k2` has structured loops and conditionals. It forbids recursion and limits functions to 1,024; do not generalize this limit to UM-S | Fit |
| L4 Define records and stable layouts | Structs, tuples, arrays, representation controls, unions | Multiple return slots and manual offsets are not user-defined aggregate types with checked layouts | Gap |
| L5 Encode alternatives safely | Payload enums, exhaustive matching, destructuring | Explicit tags and branches; no general tagged type and exhaustiveness facility | Gap |
| L6 Write a container once for many types | Type, lifetime and const parameters; inference | Concrete typed procedures and specialized storage; no general checked type instantiation | Gap |
| L7 Abstract over behavior | Traits, associated types, bounds, static and dynamic dispatch | Exact procedure contracts bind calls, not generic interface resolution or a dynamic object model | Gap |
| L8 Compose callbacks and iterators | Function pointers, closures, iterator adapters | Named calls, loops and fixed host hooks, not first-class captures and reusable adapters | Gap |
| L9 Structure a multi-module API | Modules, visibility, paths, re-exports, crates | Ordered modules, explicit imports and contract checks; limited namespace, privacy and API evolution machinery | Part |
| L10 Compose recoverable failures | [Result](https://doc.rust-lang.org/std/result/), Option, propagation, panic policies | Explicit status tuples, failure edges and faults; private `raise` is not a public typed error abstraction | Part |
| L11 Derive code and evaluate constants | Declarative and procedural macros, derives, restricted const execution | Constants and fixed expansions, no general user-defined derivation or compile-time evaluation interface | Part |

### 2. Memory, concurrency and foreign code

Rust [ownership](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html),
[destruction](https://doc.rust-lang.org/reference/destructors.html),
[Send/Sync](https://doc.rust-lang.org/book/ch16-04-extensible-concurrency-sync-and-send.html)
and [FFI](https://doc.rust-lang.org/reference/items/external-blocks.html)
solve different problems from Trame's [UM-S rules](../design/spec/13-systems-format.md)
and [scheduled execution](https://github.com/Ryd-rb/Trame/blob/a3c171c8422f6d6b6ef110e41796e24ef015ab30/bootstrap/recovery/trame/systems_concurrency.trame).

| Job | Stable Rust | Migrated Trame | Result |
|---|---|---|---|
| S1 Share and mutate memory safely | Moves, shared/exclusive references, inferred borrows, slices | Explicit identities, initialization, alignment, region shares, views and linear handles. Missing routine automatic proof generation across general native APIs | Part |
| S2 Allocate and grow data | Stack, Box, Vec, Rc, Arc and allocator-backed containers | Caller-owned buffers and capacity errors; pools and `try_alloc` in systems jobs. Not a general native owned-container layer | Part |
| S3 Compose scoped cleanup | Drop and guards on normal scope exit and unwinding, not [abort](https://doc.rust-lang.org/std/process/fn.abort.html) or [leaked values](https://doc.rust-lang.org/std/mem/fn.forget.html) | Explicit transfer and disposal checks, no general automatic cleanup abstraction for user-defined resources | Part |
| S4 Run concurrent workers | Native threads, scoped threads, channels | Spawn, join, transfers and channels under a supplied schedule. Not a production multicore runtime | Part |
| S5 Synchronize shared state | [Atomics, locks, barriers and ordering](https://doc.rust-lang.org/std/sync/) | Cells, effect tracking and modeled ordering; no comparable verified native synchronization library | Part |
| S6 Serve asynchronous requests | Futures and async/await; [executors are separate](https://rust-lang.github.io/async-book/08_ecosystem/00_chapter.html) | Scheduled choices and event loops do not provide public futures, wakeups and nonblocking I/O | Gap |
| S7 Call and export native libraries | C/system ABIs, layout controls and unsafe contracts; native Rust ABI not stable | Selected Windows imports, callbacks and exports in privileged profiles; no general public foreign-call boundary | Part |
| S8 Target specific instructions | [Architecture intrinsics](https://doc.rust-lang.org/stable/std/arch/index.html), [assembly](https://doc.rust-lang.org/reference/inline-assembly.html), feature selection | Exact target pins and constrained selectors, not a general SIMD, dispatch or low-level ABI toolkit | Part |

### 3. Libraries and ecosystem

Rust separates [core](https://doc.rust-lang.org/core/), [alloc](https://doc.rust-lang.org/alloc/)
and [std](https://doc.rust-lang.org/std/). The migrated [Trame library](https://github.com/Ryd-rb/Trame/blob/a3c171c8422f6d6b6ef110e41796e24ef015ab30/stdlib/README.md)
contains **33 `.trame` modules in 20 directories**, all `!s1`. Its depth in
data structures is easy to underestimate. Its breadth in everyday services
is easy to overestimate by counting compiler internals.

| Job | Rust, including indicated ecosystem | Migrated Trame | Result |
|---|---|---|---|
| B1 Bounded collection operations | [Sequences, maps, sets and heaps](https://doc.rust-lang.org/std/collections/) | Caller-backed vectors, deque, heaps, bitsets, hash and ordered maps, with explicit capacity contracts | Fit |
| B2 Specialized indexes and graphs | Usually crates or custom implementations | AVL, red-black and B+ trees, Patricia, rank/select, rollback disjoint sets, shortest paths, topological order | Fit |
| B3 Parse bounded byte records | Byte slices and integer parsing | Byte cursors, checked decimal, short words, compact lexing and UTF-8 decoding helpers | Fit |
| B4 Manipulate application text | str, String, char, formatting, OS strings | Scanner and decoder operations, no comparable public text, formatting and OS-string suite | Part |
| B5 Write a portable streaming CLI | Arguments, buffered streams, files, paths, directory traversal, errors | Fixed compiler/file service and host helpers, not a grant-scoped public std I/O surface | Gap |
| B6 Use platform services | Time, environment, processes, child I/O, platform extensions | Selected clock, process and launcher services are private or modeled, not a portable program API | Gap |
| B7 Connect a network service | TCP/UDP in std; [Tokio](https://tokio.rs/) and [Axum](https://docs.rs/axum/latest/axum/) in crates | No public sockets, reactor, HTTP service stack or general client ecosystem identified | Gap |
| B8 Serialize and persist typed data | [Serde](https://serde.rs/) and [SQLx](https://docs.rs/sqlx/latest/sqlx/) are crates | Compact records, specific data projections and private SQLite storage; not generic codecs and database drivers | Part |

### 4. Building, changing and shipping code

Compare [Cargo](https://doc.rust-lang.org/cargo/), [rustup components](https://rust-lang.github.io/rustup/concepts/components.html)
and [profiles](https://doc.rust-lang.org/cargo/reference/profiles.html) with the
Trame commands above and its [agent context tools](https://github.com/Ryd-rb/Trame/blob/a3c171c8422f6d6b6ef110e41796e24ef015ab30/benchmarks/tokens/README.md).

| Job | Rust | Migrated Trame | Result |
|---|---|---|---|
| D1 Rebuild a closed multi-file program | Cargo packages and locked dependencies | Ordered `trame.sources/1`, original byte partitions, source pins, compiler and checked export paths | Fit |
| D2 Resolve packages across projects | [Resolver](https://doc.rust-lang.org/cargo/reference/resolver.html), [workspaces](https://doc.rust-lang.org/cargo/reference/workspaces.html), [features](https://doc.rust-lang.org/cargo/reference/features.html), lockfiles, vendoring | A pinned source list is not dependency solving, version selection or a reusable workspace model | Gap |
| D3 Discover and distribute libraries | [Registries including crates.io](https://doc.rust-lang.org/cargo/reference/registries.html), publishing and hosted API docs | Protected release packages serve a different purpose; no comparable third-party distribution channel demonstrated | Gap |
| D4 Test a user's package | [Unit/integration tests](https://doc.rust-lang.org/cargo/commands/cargo-test.html), [doctests](https://doc.rust-lang.org/rustdoc/write-documentation/documentation-tests.html), coverage tooling | Substantial campaign, controls, replay and counterexamples; no uniform downstream test/discovery and documentation workflow | Part |
| D5 Navigate and diagnose edits | Structured diagnostics, rust-analyzer, compiler spans | Original module/site maps, refusal diagnostics and focused source views; limited interactive type queries and refactoring | Part |
| D6 Format, lint and document APIs | rustfmt, Clippy, rustdoc | Syntax, migration and canonical forms; not a complete formatter, lint, API reference and fix workflow | Part |
| D7 Debug and profile native applications | Debug info and platform debuggers/profilers | Site/event maps, trace replay, disassembly and workload observations; no demonstrated general debugger integration | Part |
| D8 Reuse work after an edit | Incremental compilation and Cargo freshness checks | Campaign parallelism and host build receipts are not dependency-aware incremental application compilation | Gap |
| D9 Optimize general native code | [Optimization levels, LTO, codegen units, target options](https://doc.rust-lang.org/rustc/codegen-options/index.html) | Bounded finite rewrites, checked selection and specialized application training, not a broad general optimizer | Part |
| D10 Maintain a supported release | [Channels](https://rust-lang.github.io/rustup/concepts/channels.html), [editions](https://doc.rust-lang.org/edition-guide/editions/index.html), [compatibility](https://doc.rust-lang.org/cargo/reference/semver.html), [security policy](https://rust-lang.org/policies/security/) | Versioned formats, explicit migration, pins and replay. Needs a user support policy, upgrades, advisories and tested rollback | Part |

### 5. Targets and deployment

Rust's [tier table](https://doc.rust-lang.org/stable/rustc/platform-support.html)
lists **seven Tier 1 targets with host tools** and one without at this
baseline. Tier 2 guarantees builds, not the same runtime test coverage.
Compare host, executable, library availability and actual hardware evidence
independently. Trame has **one development host** in this projection, not
one Rust-equivalent support tier.

| Job | Rust | Migrated Trame | Result |
|---|---|---|---|
| T1 Produce a closed standalone Windows x64 executable | Native Windows targets | Direct PE output and a checked multi-module export route | Fit |
| T2 Host the compiler and run general programs on Linux and macOS | Tested host triples on both | No corresponding complete host, OS runtime and export combinations identified | Gap |
| T3 Deploy across CPU families | Multiple x86, Arm and RISC-V targets at varying tiers | RV64I, x86-64 and AArch64 finite regions; monitored x64 code is **not** a standalone OS executable | Part |
| T4 Ship a pure finite Wasm computation | [Minimal Wasm target](https://doc.rust-lang.org/stable/rustc/platform-support/wasm32-unknown-unknown.html), limited OS services | `web-um16/1` emits a Wasm module for a single u16 domain, not general UM-S or WASI | Fit |
| T5 Ship a general interactive browser application | Wasm plus external host integration; Rust alone does not remove DOM glue | Rule and module packages exist but require JavaScript at runtime; excluded under this audit's boundary | Gap |
| T6 Run a bounded GPU compute pipeline | Community [wgpu](https://wgpu.rs/) and lower-level bindings | `!c2` compute, `!d2` graphs, `!g2` graphics, SPIR-V, Windows Vulkan player. [Specific profile](https://github.com/Ryd-rb/Trame/blob/a3c171c8422f6d6b6ef110e41796e24ef015ab30/bootstrap/gpu/COMPUTE.md), not arbitrary devices | Fit |
| T7 Program bare metal | [no_std](https://doc.rust-lang.org/embedded-book/intro/no-std.html), target-specific runtimes and hardware crates | Device grants, ports, DMA and completion models, not board startup, interrupts, toolchain and driver support | Part |
| T8 Ship mobile applications | Android/iOS targets with separate platform SDKs and integration | No complete target, platform bindings or packaging route identified | Gap |

## What can actually be claimed

### Assurance is a separate axis

Safe Rust prevents important classes of memory errors and data races,
assuming a sound implementation and sound unsafe dependencies.
[Unsafe code remains bound by the language rules](https://doc.rust-lang.org/reference/behavior-considered-undefined.html).
That guarantee does not establish an application's intended answer,
termination or deadlock freedom. Rust also has [Miri](https://github.com/rust-lang/miri/)
for dynamic checks, [Kani](https://model-checking.github.io/kani/) for model
checking and [Verus](https://verus-lang.github.io/verus/guide/) for proofs.
Compare against these where applicable, not just `cargo test`. They are
not mandatory whole-product proofs in a stock Cargo build.

| Potential Trame advantage | Concrete basis | Remaining burden before claiming superiority |
|---|---|---|
| Verify the compiled result, not only the source | UM16 has 16 registers, 1–64 instructions and one u16 input. For `split`, the exchange checks 65,536 inputs at each of five stages, including paths and logical ticks. | Reject a changed binary even when two compiler generations agree. This finite result cannot establish correctness of unrestricted systems programs. |
| Verify permissions and effects across boundaries | UM-S distinguishes a pointer from authority. A subrange can transfer before a task ends; freeing still requires the whole allocation. DMA completion, visibility and return of the loan are distinct. | Independently regenerate obligations, cover faults and schedules, check final native accesses and prove required progress. An accepted trace is not a proof over all traces. |
| Optimize for real inputs without narrowing the specification | Observed, batch and guarded specialization paths distinguish captured data from the full domain. | Replay the exact snapshot and a changed snapshot, stale guard, outside-domain input and full fallback. No deletion from a sample. |
| Make AI changes reviewable | Compact modules, focused views, named sites, contract proposals, adversarial checks and refusal paths. | A smaller prompt is not a cheaper correct solution. Compare fresh tasks, failed attempts, independent review, human questions and full replay. |

Evidence: [UM16](../design/spec/02-um16.md), [public exchange](../design/spec/16-m1-exchange.md),
[native replay loop](https://github.com/Ryd-rb/Trame/blob/a3c171c8422f6d6b6ef110e41796e24ef015ab30/bootstrap/recovery/trame/finite_runtime.trame),
[ownership and coverage decisions](../design/decisions.md),
[external-input rules](../design/spec/10-external-inputs.md) and
[proof obligations](../design/spec/04-proof-and-evidence.md).
The public example must **pass verification and refuse publication**.
The host compiler/emitter, startup identity, OS and adapters remain common
trust dependencies even with separately written checking algorithms.

### Runtime measurements before and after cutover

**Post-cutover update:** [99 exploratory rows on Z2 Extreme](../benchmarks/collections/results/self-host-z2/README.md)
used the migrated Windows x64 compiler. Trame took longer by the paired
median in every row against Rust, C++ and handwritten assembly. These are
different workloads and timing boundaries, not a before/after speed ratio.

Do not carry these historical Trame/Rust elapsed-time ratios into the new
backend. They measured the **temporary checked-Rust lowering**, not the
Trame-only executable or compiler. Ratios above 1 favor Rust.

| Historical evidence | Median ratio on the 238 closest comparisons out of 512 | Interpretation |
|---|---|---|
| [Ryzen 9 7945HX](../benchmarks/collections/results/7945hx/checked.md) | 5.04× and 4.95× in two loop runs | Rust led all 238 in each run, despite a few wins on the wider set. |
| [Ryzen AI Z2 Extreme](../benchmarks/collections/results/z2/README.md) | 2.027× optimized release; 1.554× host CPU with training | The optimized release won 24 of 238; training and host configuration change the experiment. |

These are not a trend across identical machines. Neither table measures
compiler latency, joules or peak memory. A compiler rebuilding itself is
also not a matched comparison with building rustc. Reuse the workloads
and preserve the losses; replace the numbers only with new, paired evidence.

## Roadmap

These are proposed product milestones, **not changes to the frozen task
graph**. Prioritize programs an agent can deliver, not a Rust syntax clone.
Keep UM16 bytes, UM-S, compact wire identities and historical replay stable.
Add abstractions by checked lowering where possible. If semantics really
change, specify a reviewed successor with a new identity. No unchecked
escape, hidden allocator, unverified library, or exception for dead branches.

### 0. Establish the post-migration baseline — prerequisite, not a parity gain

The scorecard assumes this work succeeds. To certify the assumption, the
compiler lead freezes the full source and tool closures. The independent
checker owner starts from externally bound originals, not producer verdicts.
Reconstruct startup by both routes; run Controls and Recovery after Prepare,
then Programs, Install and original-bound replay. Compare C0 through C3 and
the installed rebuild, all eleven members, historical controls and an
identically wrong pair. Record loaded dependencies as well as static imports.
Reject missing pins, stale inputs and service substitution. Separate device
work and isolated measurements from the build. Do not equate historical
artifacts retained as inert evidence with live dependencies.

**Exit:** a fresh installation builds and independently replays the
qualifying products with no retired tool or JS adapter in their execution
paths. Record every nonqualifying product separately. This establishes
development reproducibility, not a protected release.

### 1. Make a useful library expressible — L4–L10, S1–S3, B1–B4

1. Define records, layout, fixed arrays, checked slices, tagged alternatives,
   exhaustive matches and typed failure propagation. Lower them to explicit
   operations, branch sites and original spans. Reject invalid tags,
   uninitialized fields, out-of-bounds subslices and missing cases.
2. Generate routine ownership and cleanup proofs over existing permissions.
   Test split/rejoin, alias conflicts, early return, failed allocation,
   partial construction and cleanup exactly once. Permit a different checked
   proof when inference fails. Keep caller-only storage usable without a heap.
3. Add bounded generics and contract-constrained interfaces with static
   specialization first. Expose which instantiations exist and why. Introduce
   iterators, closures, checked derives and dynamic dispatch only with explicit
   capture, code-size, lifetime, effect and dispatch rules.

**Exit:** replace two hand-specialized collection clients with one typed
implementation each for scalar and record elements. Run positive and
refusal cases through the original-source checker and native replay. Require
the same results, effects, capacity behavior and allocation bounds as the
specialized versions. Audit each instantiated branch; never mark an unused
generic arm covered merely because another instantiation ran it.

### 2. Deliver a real CLI and dependency workflow — B4–B8, D1–D7, T1

Split public APIs into storage-free core, explicit allocation services and
grant-scoped platform services. Start with UTF-8 views, formatting, iterators,
argument decoding, buffered streams, files, paths and typed OS errors.
Expose capabilities, not the private host profile. Add time, process and
network services only with declared observations, failure and cancellation.

Extend the pinned manifest with packages, visibility, interface versions,
a deterministic resolver, lock, vendoring and offline workspaces. Use
declarative generated inputs with checked provenance rather than copying
arbitrary [Cargo build scripts](https://doc.rust-lang.org/cargo/reference/build-scripts.html).
First support local dependencies; a registry can wait. Give the same project
graph to check, build, test, docs, formatting, diagnostics and an editor or
agent query interface. Keep development output distinct from release approval.

**Exit:** an independent consumer builds a file-indexing library, CLI and
second downstream client from a clean offline checkout. The CLI streams a
granted directory, reports sorted counts and typed errors, and handles
invalid UTF-8, partial reads, denied access and exhausted capacity. Verify
output, error order, peak storage, closure on every exit and no undeclared
access. Reject a changed transitive dependency under the old lock.

### 3. Beat the edit loop — start measurement after 0, alongside 1–2

This implements the compiler speed, memory and shared-build objective
recorded in draft commit `9846a0c`. Measure before changing runtime code.

- Freeze comparable Rust and Trame packages: an integer kernel, a collection
  library, a generated multi-module dependency graph and the CLI once ready.
  Separate check-only, debug executable, optimized executable and fully
  verified delivery. Report the extra verification work, never compare a
  Trame cache hit with a Rust clean build.
- Record cold, warm no-op, leaf edit, public-interface edit, changed target
  and proof-only invalidation. Use 1, 4 and 16 concurrent requests within
  fixed CPU/RAM limits; queue rather than oversubscribe. Compare both shared
  and isolated build directories with equal resource budgets. Measure queue
  time, end-to-end p50/p95, throughput, peak committed process-tree memory,
  shared cache residency, disk use, recomputed work and time to first error.
- Use traces and allocation profiles **outside timing runs** to select fixes.
  Start with immutable request snapshots, a dependency graph of interfaces,
  bodies, effects and proof goals, and single-writer reuse for identical
  work. Bind reuse to tool, profile, target, settings, complete relevant
  inputs and authority. Isolate outputs and private roles. Never cache a
  release decision as a reusable proof.
- Compare every request with a clean build for its own snapshot, including
  changed dependencies, failure, cancellation, same path with different
  contents and concurrent edits. Require identical products and checker
  outcomes and **zero** cross-request leakage or missed invalidations.
  Recheck exact final bytes independently on every delivery.

**Exit proposal:** preregister absolute memory ceilings per workload after
a separate pilot. Require lower p95 latency and peak memory than the pinned
Rust baseline on each claimed build cell, with uncertainty reported, no
throughput regression and all correctness controls passing. Publish misses
and full verification latency separately. A failure to meet a budget is
not permission to skip replay.

### 3a. Mathematical verification

**Goal, not a result:** compile faster than Rust while proving stronger
safety properties with **zero runtime overhead from verification**.
Require all three on the same program, contract, target and build. Start
with incremental edits; qualify clean builds and releases separately.

**Development path:** [Application proofs](../proofs/systems/README.md)
bind scalar intervals, [exact affine results across calls](../proofs/systems/README.md#exact-results-across-calls),
known-bit bounds, [guarded differences](../proofs/systems/difference/)
with exact distance and excess contracts, [countdown induction](../proofs/systems/loops/),
[rank and sorted-multiset contracts](../proofs/systems/ordering/) for
two to four input words, a single-buffer guarded store and a
[two-task channel handoff](../proofs/systems/handback/) to original
UM-S inputs and complete target packages. For [pinned module lists](../proofs/systems/README.md#pinned-module-lists),
the driver checks imports and both Windows packages, then binds the
arithmetic proof to the same linked program and executable. This costs a
second build and does not cover separate binary linking. The handoff checks exclusive
slice access and return through a join for all enabled interleavings
of one protocol. With a complete proof and obligations under an exact
dependency match, the driver can skip discovery and run the kernel
alongside the new build. It still reconstructs obligations and rechecks
the proof and product. After a [source edit](../proofs/systems/README.md#proof-search-after-a-source-edit)
it can rebind an unchanged derivation body or replace isolated literal
bounds in a small proof, including signed and unsigned 128-bit endpoints.
For a [changed scheduled job](../proofs/systems/README.md#proof-search-after-a-job-edit)
it can rebind the body only if the fresh goals match exactly. The new
obligations, proof and product still require full checks. It never reuses
a verdict. Opt-in [arithmetic check removal](../proofs/systems/README.md#checked-arithmetic-elision)
requires the original all-input proof and a separate transfer proof bound
to both Windows packages. These are not general ownership or
compiler-correctness proofs. Formal acceptance and the simultaneous
performance, safety and runtime criteria below remain open.

#### Build the verifier

1. **Prove 32- and 64-bit arithmetic without enumerating inputs.** Start
   with signed and unsigned UM-S operations and branches. Track ranges and
   known bits, then try linear arithmetic and symbolic path conditions.
   Use exact bit-vector reasoning where integer bounds are insufficient.
   Distinguish checked and wrapping operations; cover overflow, division,
   shifts, casts and every fault path. Keep exhaustive UM16 replay.
2. **Extend proofs to memory and loops.** For the [guarded store](../examples/put.trame),
   prove that every index below 2048 selects a live, writable byte under
   the buffer contract and that all other indices cause no write. Check
   the caller's obligations too. Add initialization, ownership transfers,
   loop invariants and induction, then functional postconditions and
   termination where required. Treat suggested invariants as untrusted.
3. **Reuse facts without trusting the optimizer.** Share a typed program
   graph between proof search and optimization. Remove a guard only after
   proving it redundant for the full admitted domain. Apply milestone 3's
   dependency tracking to parallel proof search and certificate reuse.
   Reprove changed bodies. Reuse caller proofs only if every dependency
   they relied on remains valid, including any inlined code.
4. **Check the delivered program independently.** Build on the existing
   [derivation kernel](../bootstrap/recovery/trame/proof_kernel.trame) and
   [partial proof library](../proofs/compiler/README.md). The checker
   must derive all obligations from the bound originals, validate each
   certificate and verify lowering and optimization against the exact
   final bytes. A checked counterexample refutes a claim. Reject invalid
   evidence; missing proofs, unsupported rules and exhausted budgets stay
   unresolved. Only complete proofs qualify for verified delivery.

#### Acceptance criteria

- **Faster compilation:** use milestone 3's matched workloads and budgets.
  Measure from edit to verified executable, including proof generation,
  checking, linking and final replay. Require lower p95 latency than the
  corresponding pinned Rust executable build. Report check-only results
  separately. Never skip obligations to meet a timing target.
- **Stronger safety:** identify the extra property proved beyond the
  ordinary safe Rust build for each workload, such as absence of bounds
  failures for all admitted inputs. Compare Rust with verification tools
  separately. Require refusal of a changed boundary, omitted fault path,
  stale certificate and incorrect lowering. Report unresolved cases.
- **Zero runtime overhead:** keep certificates outside the executable.
  Compare emitted code and loaded data with a matched build using the
  same optimizations but no proof instrumentation. Require no proof-only
  instructions, checks, data, allocations or runtime dependencies. Retain
  all semantically required guards and fallbacks. Measure execution
  separately under chapter 8; timing noise alone cannot establish zero
  overhead.

### 4. Reach native systems breadth — L2, S4–S8, B6–B8, T2–T3

First qualify Linux x86-64: ELF loading, ABI, relocation, stack and unwind
policy, filesystem, clocks, processes, debug information and independent
loaded-code checks. Run the same CLI on Windows and Linux. Distinguish
cross-emission, execution, native compiler hosting and continuous testing.
Then add AArch64 Linux, macOS and further hosts by measured demand. Continue
the required RV64I refinement track independently.

Define a narrow C-compatible interface with layout, callback lifetime,
ownership, aliasing, allowed effects and failure contracts. Separate an
assumed external service from verified code. Add CPU f32/f64 semantics,
rounding and exceptional cases before SIMD or relaxed transforms.
Lower tasks to native threads and synchronization with an explicit memory
model. Build cancellable I/O and an executor only after the primitives have
independently checked progress, fault and resource rules.

**Exit:** a bounded concurrent key/value service and a foreign-library
consumer run on both first hosts. Reproduce disconnect, short write, failed
allocation, timeout, cancellation, invalid foreign layout, contested
handoff and shutdown. Test concrete schedules **and** prove the required
schedule properties. Do not extrapolate bounded runs to an always-on server.

### 5. Sustain an ecosystem — D2–D10, T4–T8

Publish a support matrix by source profile, host, ABI, runtime, proof scope
and tested devices. Add compatibility policy, migration tools, toolchain
selection, diagnostic stability, advisory handling and rollback rehearsals.
Require maintained libraries for serialization, protocols, storage, testing
and application development. Measure independent adoption and upgrade success,
not the number of registered names. Distribution requires separate authority.

Expand Wasm beyond UM16, qualify a real board without implicit allocation,
and expand GPU and mobile targets with their own evidence. Keep nonvisual
contract checks separate from manual visual review. For strict no-JS browser
delivery, demonstrate a real supported host interface and preserve the old
W2 obligations; otherwise report that combination unsupported. Do not count
Wasm-only computation as browser-app parity.

**Exit:** two independently maintained downstream projects can upgrade across
two toolchain releases, rebuild offline, migrate a breaking change and roll
back. Qualify each additional target separately; a working emitter is not
a supported platform.

### Formal dependencies run alongside the product plan

[Event 197](events/00000197/event.json) blocks the protected M1 trial.
At the journal baseline, 14 of 46 work orders were accepted, one blocked and
31 waiting. These are **not Rust parity scores**, nor do old approvals
transfer to rewritten components. Reopen changed subjects and dependents.

- **M1:** only an authenticated unseen objective, isolated actors, independent
  truth, denial probes, one-shot scoring and both stop controls can close the
  [trial](../handbook/TRIAL.md) (A27/A28/A69/A73). Ambiguity asks the human;
  contradiction stops with evidence; exhausted proof search stays unresolved.
- **After trial:** M1+ capture → scope report → specialize → scope audit
  (A45–54), plus representations (A38). M2 ISA models → RV64I → refinement,
  then x86, Arm, optimizer with bench, and CPU trials. M3 systems IR →
  symbolic → regions → tasks → devices with ISA models → systems release
  with refinement and inventory. No native promotion on trace evidence alone.
- **Browser and later gates:** W1 Wasm and checker precede W2 events with
  regions, host, web checker and release (A55–68/A77). M4 audit joins GPU,
  physical, stochastic, CPU trials, representations, scope audit and web
  release. M5 self-host requires systems release and encode; bootstrap audit
  also needs symbolic and refinement (A79/A80). It need not wait for M4.
  Follow exact `needs` and `closeBy` entries; provisional work is not closure.

## How to decide when Trame has caught up

Use the same frozen objectives, input domains, environments, allowed
effects and failure policies. Independently implement idiomatic Rust
references with suitable crates. Compare each language's observable results
against the contract, **not** against the other implementation as the sole
oracle. Internal traces must meet each declared model; Rust need not imitate
Trame's instruction sequence. Report unsupported cases rather than deleting
them from the denominator.

| Claim | Minimum acceptance workload | What would disprove it |
|---|---|---|
| Specialized parity | Finite control, multi-module arithmetic, ordered map, checked GPU scan | Incorrect cold branch, boundary value, resource use or final product; driver-specific evidence generalized |
| Application parity | File indexer and reusable library, native service, foreign consumer, independent dependency upgrades | Needs a private compiler-only profile, unchecked host escape, hidden runtime, manual patching or retired tool, rather than admitted platform services |
| Platform parity | Native install, build, debug, run, replay and upgrade on each claimed host | Only cross-compiled a region, lacks libraries, or cannot reproduce a clean install |
| Broader Rust replacement | Repeat the matrix on fresh third-party projects; close applicable partial/gap rows or document explicit scope exclusions | Calling a bounded workload pass universal parity, or counting proposed packages as maintained ones |

### Where to go beyond Rust

1. **Assurance per change.** On fresh tasks compare ordinary Rust, Rust plus
   applicable verification tools, and Trame. Record functional successes,
   false acceptance and refusal, proof coverage, unresolved cases, first
   counterexample quality and total verification time. Include deliberately
   wrong translations, stale inputs and ordered-effect differences. A
   narrower supported domain must be disclosed.
2. **Agent productivity.** Freeze models, tools, objectives, retry and cost
   budgets. Use separate development and held-out tasks. Count complete
   traffic with a named tokenizer, wall time, peak memory, human interventions
   and independently accepted changes per budget. Report first-attempt
   and eventual success. Compare with Rust under the same evidence burden;
   preserve unsuccessful attempts and stop accuracy.
3. **Runtime efficiency.** Start with the [existing collection controls](0005-library-measurement.md),
   then the CLI, service and compute workloads. Keep idiomatic Rust, matched
   algorithms and independently tuned assembly as separate baselines. Follow
   [chapter 8](../design/spec/08-performance.md): freeze cells and one
   candidate, include guards and fallback, isolate timings, use the specified
   40 paired blocks (20 AB/20 BA), calibrated joules, elapsed time and peak
   committed memory. Require uncertainty-separated wins, median ratio below
   one and the corrected sign-test threshold for **each** metric. Report
   losses and ties; no weighted score or assembly claim from Rust comparisons.

**First three work packages after cutover:** (1) compiler lead and independent
measurement owner freeze the multi-agent build corpus and record the baseline;
(2) language and separate checker owners specify record/variant/slice lowering
and rejection cases; (3) library and platform owners use those contracts to
build the file indexer using only public grants. Pursue protected trial access
separately. Do not wait for a registry or another backend to test whether an
ordinary program can be written safely.
