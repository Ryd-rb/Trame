# Provisional regions component

Task `regions`, owner `sol-regions`, reservation `ownership-01`. This is a standalone std-only Rust development library, not an accepted implementation or a release checker. The symbolic prerequisite is pending. No reference JavaScript oracle or producer implementation is imported. The frozen chapters 03, 04, 12 and 13 and the public systems/split examples supply normative semantics; public regression fixtures provide no live-trial authority.

## Ports and checked invariants

`Share` has private reduced numerator/exponent fields. `from_decimal` enforces exact ASCII decimal spelling; `new` rejects noncanonical fractions, including unreduced zero. Addition and subtraction scale to a common denominator using u128 and preserve [0,1] exactly. Exponents over 63 remain unsupported. They are never approximated or treated as zero.

`Ledger` encapsulates allocation identities, live/retired state, initialization, per-byte holdings, in-transit grants, actor histories and happens-before edges. Allocations have fresh nonreused logical identities even after a target address is reused. Copyable `Pointer` values confer no rights. Independent pointer formation permits one-past, while accesses require positive width, mathematical bounds and nonwrapping addresses. `store_typed`/`load_typed` derive alignment from integer width and check Boolean representations. Raw byte-span operations require an explicit alignment and are intended only for verified typed adapters. Loads need initialized bytes and a positive share; stores need exactly one share. Retaining an alias after publication cannot retain access rights.

`publish` moves the precise grant into a fresh in-flight instance immediately and creates a sender event. `receive` checks the instance and recipient, consumes it once, transfers the same grant, and adds a publication-to-receipt HB edge. Program-order edges are derived from actor histories. Conflicting accesses are checked against transitive HB, not schedule order or elapsed wall time. Every byte of a transfer is checked before any holding changes. `check_conservation` checks all holders, including transit, sum exactly to one per live byte. An empty range moves no rights.

`free` separately checks live heap base, exact pool, disposal owner, full shares over the entire allocation and ordering after every recorded user access. Recovering a subrange does not grant allocation disposal. A pending transfer still owns its share. Disposal rights cannot currently be transferred: this restriction leaves such programs unsupported rather than allowing a recipient to free without evidence.

`check_separation` checks a restricted independently supplied linear certificate. The exact goal contains subject bytes, logical allocation identity, affine endpoints and the inclusive k domain. Common membership supplies four nonnegative forms:

1. i - left.start
2. left.end - i - 1
3. i - right.start
4. right.end - i - 1

The checker applies nonnegative integer weights, requires cancellation of the i coefficient, and proves the remaining affine form strictly negative at both domain endpoints. Affinity establishes the bound for every k between them. Endpoint range layout and bounds are also checked. The public split proof weights [0,1,1,0] derive -1 >= 0. Supplying the same certificate through another producer gives the same answer; neither producer success nor sampled executions have an evidence port. Subject/domain/range/allocation changes invalidate the certificate. Invalid evidence does not establish a program violation; `overlap_witness` independently validates a supplied concrete overlap.

`assess_snapshot` keeps separation, lifetime and access separate. Missing state leaves lifetime/access open. The supplied snapshot must contain the exact goal allocation, live and 2048 bytes long. This report describes that snapshot only; it proves no future lifetime or transition invariant. `MemoryReport::complete` is a convenience for these three local obligations and grants no program verdict.

`dependency_closure` derives calls and required services from every syntactic branch arm, including error/recovery arms, and follows recursive call groups without looping. Missing callees are invalid even in unused linked helpers. Entry and startup roots must come from the independent linked-image decoder. Inlined operations must appear as `Service` operations; the checker must never rely solely on an imports list. Available service names establish availability only, not service contract correctness. Both remain required at integration.

`SplitProgram` is an explicitly restricted executable fixture IR, not a UM-S decoder or compiler backend. `verify_split_stages` independently checks all 65,536 original u16 inputs at every supplied fixture stage, requiring exact endpoint grants, InvalidSplit on original invalid inputs, zero store events on both paths, and concrete counts for both outcomes. A temporary store followed by restoration still fails. Five identical fixture objects are labeled development stages; they are not actual compiler stage artifacts. The initial counterexample for the narrowing mutant is 4096; the required 4097 case is also executed and incorrectly accepted by that mutant.

`execute_put` is a separate restricted guarded-write execution helper, checked through the ledger. It models the fixture decision/store/exit subsequence and exact logical ticks 2/5/6 or 2/3. It tests all 256 byte values at 0,7,2047 and wide invalid u64 values; this is regression evidence, not universal UM-S proof. The inclusive mutant fails the actual one-byte access at 2048.

## Symbolic and systems integration requirements

The integrating independent checker must decode exact immutable program, contract, target, environment and stage bytes; derive every obligation and root context itself; bind artifacts in normative ordered form; and regenerate final linked dependencies, including startup, inlined helpers and failure paths. Caller-supplied subject labels, fixture stages, availability sets and alignment arguments are not authoritative evidence.

Translate state ledger facts to the chapter-12 indexed transition model. Generate and check initialization, preservation and consequence roots for every instruction and permitted choice, including all faults/recovery and incoming branch edges. Preserve finite support and one full share per live ordinary byte, publication versus acquisition, initialized suffixes, quiescence and disposal. Each root must match the independent goal exactly. The restricted linear certificate is a local arithmetic check, not a substitute for the full symbolic kernel. Use checked `hyp` and `lin` derivations for the exact generated separation root; do not bridge with a trusted Boolean.

Keep concrete branch witnesses and path coverage at every actual stage separately from symbolic claims. Add independent exact-final-byte lowering checks. Unsupported device/window/atomic/frame protocols, arbitrary UM-S control flow, concurrent environment transitions and proofs over future lifetimes must remain unresolved until their semantics and obligations are integrated. The ordinary ledger does not model device visibility, interrupts, faults, target caches, atomic grants or stack escaping. It must not be used to approve those profiles.

The bounded concrete model supports allocations of at most 65,536 bytes, at most 1,024 allocation identities including retired ones, and dyadic exponents at most 63. Dependency AST nesting is bounded at 128. Affine endpoints have i64 coefficients and k is u16; the four u32-weighted linear forms fit i128 exactly. Address end calculations must fit u64. Limits are explicit unsupported outcomes and do not narrow the human objective.

## Reproduce from repository root

Set `CARGO_BUILD_JOBS=3`. The committed Cargo.lock contains only this package, with no external dependencies. Host tested: rustc 1.98.1, Cargo 1.98.1, Windows x86_64.

```
cargo fmt --manifest-path progress/provisional/regions/ownership-01/work/Cargo.toml --check
cargo test --locked --offline --manifest-path progress/provisional/regions/ownership-01/work/Cargo.toml --target-dir .trame-build/ownership-01
cargo test --release --locked --offline --manifest-path progress/provisional/regions/ownership-01/work/Cargo.toml --target-dir .trame-build/ownership-01
cargo clippy --locked --offline --all-targets --manifest-path progress/provisional/regions/ownership-01/work/Cargo.toml --target-dir .trame-build/ownership-01 -- -D warnings
cargo run --locked --offline --example memory_cases --manifest-path progress/provisional/regions/ownership-01/work/Cargo.toml --target-dir .trame-build/ownership-01
```

Integration review, task acceptance, blind trial and publication remain with their actual authorized owners. The lead retains evidence, checkpoints the reservation, and cleans only the owned compiler-output allowlist after final validation.
