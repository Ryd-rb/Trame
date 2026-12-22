# TrameVM UM16 reference execution

Task `vm`, compact-only successor by astra-lead at event 116. Retains the earlier work by sol-vm. The accepted dependency is trame-wire 0.1.0, submission 110. Independent review is pending with a noncontributor assigned by the lead. Production checker code, encoder code and the JavaScript oracle were neither read nor imported. Shared inputs are normative chapters, immutable fixtures and the accepted producer wire interface.

`Program::new(&trame_wire::Program)` validates the entire program once and owns a clone. `Program::from_source(&[u8])` uses the accepted !u1 instruction-line reader. `Program::from_image(&[u8])` locally decodes raw UM16 executable bytes, checks header/count/length/opcodes/reserved operands, then validates every tuple and successor through the producer wire validator. This decoder is separate from the independent checker. The wrapper exposes only a read-only instruction slice; mutation of the original wire value cannot invalidate its guarantees.

`State::new(k)` establishes the specified initial registers, PC and tick count. State fields are private with read-only accessors. `Program::step(&mut State) -> Result<Transition, Diagnostic>` reads incoming operands before any destination write, preserves other registers, and counts every instruction including return. `Transition` carries the original PC/outcome, optional successor, cumulative ticks and optional ordered result. On return the state's PC remains the return site and `next_pc` is null. A halted state, a PC outside this program or an exhausted tick budget returns a diagnostic without mutation. State can be stepped across programs for debugging; it is not an authenticated run identity.

`Program::run(k) -> Trace` executes a validated program from its initial state and returns result, ticks and ordered `(PC,outcome)` steps. It needs no repeated validation in exhaustive loops. Its internal invariant assertions are justified by the validated decreasing `N-PC` rank. Free `step(program,state)` and `run(program,k)` functions expose the same operations. Outcomes preserve the chapter 07 numeric tags: next=0, zero=1, nonzero=2, jump=3, ret=4. Equal branch destinations retain separate labels.

`Trace::write_row(k, writer)` serializes a row; it is a serializer of its supplied fields, not a validator of caller-constructed traces. `Program::write_replay(writer)` generates all 65,536 ascending rows, propagating I/O errors. `Program::verify_replay(bytes)` reconstructs each expected execution and requires exact input index, result, tick count, original PCs, labels and stream end. Diagnostics carry the failing input and `/code/PC`; result/tick differences name the return PC, since the wire trace contains no intermediate register values. A truncated row header or incorrect input index names PC 0. Trailing bytes have no input or PC. This is producer-side replay, not an independently authorized release check.

`first_difference(expected,observed)` reports the first mismatching logical PC/label or trace length. If the paths agree but the result/ticks differ, it names the return site; it cannot infer the originating arithmetic instruction from a trace without register snapshots. Physical cycles and energy are outside these types and cannot alter the preserved logical ticks.

Scope is healthy UM16 version 1 only. Contract equivalence, stricter contract tick bounds, whole-program coverage decisions, authenticated provenance, independent release checking and publication remain downstream responsibilities. The tests observe the coverage-only mutant's absent PC 4 nonzero label; this crate does not issue certification or eligibility decisions. No native hardware, UM-S, browser, physical timing, energy, isolated-trial or performance superiority claim is made. A05 closes at `refinement`; this task supplies logical traces only.

Reproduce from the repository root:

```powershell
cargo fmt --check --manifest-path implementation/vm/Cargo.toml
cargo test --locked --offline --manifest-path implementation/vm/Cargo.toml --target-dir .trame-build/vm
cargo test --release --locked --offline --manifest-path implementation/vm/Cargo.toml --target-dir .trame-build/vm
cargo clippy --locked --offline --manifest-path implementation/vm/Cargo.toml --target-dir .trame-build/vm --all-targets -- -D warnings
```

Rust/Cargo 1.98.1 on `x86_64-pc-windows-msvc`. The path dependency is exactly versioned; tests use wire's compact reader and sha2 0.10.9. The lockfile was generated offline from cached packages. All build outputs are under `.trame-build/vm`, retained for the lead's bounded cleanup.

## Compact revision

Only the !u1 program form is accepted. An ordinary compact attachment or a historical JSON program cannot substitute for source. The program and test records under implementation/wire/vectors preserve the public machine semantics. See progress/0001-compact.md.

## Bounded replay storage

A transition reads every operand before writing its destination, including when a source aliases that destination. A public run owns a fresh path. The ascending-domain writer and verifier each reserve a single private path of at most 64 steps, clear its length and create a fresh register file and logical clock for each input. A writer error still aborts at the first failing row. No storage crosses calls or escapes to another trace.

The alternating-path regression compares every row with an independently owned run, including reset of a register written only on long paths. It also checks the exact failing input and PC after corrupting the last tag of a 64-step row and the following four-step row. On a local optimized build, native debugger breakpoints around verification of the full public split stream observed 65,536 Rust allocation calls before the change and one after it. This count excludes program setup and caller-owned output. See the [evidence record](evidence.json) for the scope of the comparison.
