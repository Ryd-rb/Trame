# rivo-verify

This Rust 2024 package checks one pure, forward-only register region. Its result has development scope. A private success cannot approve an objective, model, proof authority, physical machine, distribution or release. No candidate becomes executable memory.

## Private port

Run from the pinned repository root.

```sh
M=bootstrap/rivo/verify/Cargo.toml
export CARGO_TARGET_DIR="$PWD/.trame-build/rivo-verify"
cargo build --release --locked --offline --manifest-path "$M"
"$CARGO_TARGET_DIR/release/rivo-verify" check U OUT
```

Pass two separate directory arguments. The runner must hold both snapshots and every parent directory quiescent and inaccessible to hostile writers during checking. The port reads only regular, single-link files, checks ancestors, forbids parent traversal and unexpected names, refuses reparse points, requests no-follow opens and rereads the complete inputs on success. This detects static links and persistent changes. Replacing a directory between metadata and open operations is outside this trust boundary. Windows uses one scoped OS call for the handle link count. No files are created by the port. No environment variable or input record can select another checker.

Exactly one compact record, terminated by LF, carries code, detail and status. Exits are 0 ok, 4 reject, 5 unresolved and 6 io. An unsupported profile or exhausted resource budget remains unresolved. Unsupported instructions under a named restricted ISA are rejected. Each input file is bounded at 4 MiB, nesting at 128, decoded native instructions at 16,384, retained cut steps at 4,000,000. The size of submitted code and the u16 domain bound execution. All ordinary records use compact transport 1 with exact fields. All byte digests cover raw input, including legal alternate spacing.

| Directory | File | Meaning |
|---|---|---|
| U | source.trame | Original compact !u1, 1 through 64 instructions |
| U | source.um16 | Exact independently checked UM16 image of the original |
| U | post.trame | Selected post-optimization !u1, possibly identical |
| U | plan.trc | `!1 (base B format rivo.m2/1 pins P profile T)` |
| OUT | code.bin | Complete raw little-endian region |
| OUT | target.trc | `!1 (format rivo.target/1 profile T rows R)` |
| OUT | map.trc | `!1 (base B format rivo.map/1 plan H post H profile T source H spans S um16 H)` |

B is a 16-digit lowercase hex string, ordinarily `'0000000000010000'`. Each H is the lowercase SHA-256 string of its named file. P contains sorted disjoint pairs [offset hex] covering positive whole instructions. R contains [offset mnemonic hex] rows in byte order without gaps. Hex strings are nonempty lowercase memory-order bytes. Numeric-looking strings must be quoted. Use base names, including A64 subs, csinc, madd, orr, ubfm and b.cond, x86 jz, jnz, ja, sete, setb, setbe and movzx. S contains [postPc firstByte exclusiveEnd] ranges partitioning the region on instruction boundaries. Post PC 64 is a synthetic prologue or epilogue marker. Other labels require a joint execution witness. The report retains these claims and the list of unnamed post sites. A span is a provenance hint only. The checker cannot infer a unique per-instruction origin from optimized bytes. The separately reconstructed complete paths establish the relation.

## Checked semantics

| T | Model tag | Input | Ordered outputs | Other disposable state |
|---|---|---|---|---|
| rv64i/1 | rivo.rv64i-v20260120/1 | x10 | x10 x11 x12 | x5–7 x13–17 x28–31 |
| x86-64/1 | rivo.x64-sdm093/1 | RDI | RAX RDX RCX | RSI RDI R8–11 arithmetic flags |
| aarch64/1 | rivo.a64-base/1 | X0 | X0 X1 X2 | X3–15 NZCV |

Only the admitted forms in src/decode.rs and src/decode/ have semantics. RV uses the base integer register and immediate forms, signed LUI and ADDI, six-bit shifts, unsigned and equality branches and JAL x0. Optional multiply is excluded. x86 supports register and immediate arithmetic, two-operand IMUL, shifts, comparisons, Test, conditional bytes, zero extension and direct short/near transfers. One REX is permitted in supported forms. Legacy high bytes, repeated or legacy prefixes, REX.X and memory addressing are outside the profile. A64 supports W and X register arithmetic, wide moves, shifted logical operations, logical immediates, zero-addend MADD, unsigned extraction and bitfield insertion, comparisons, CSINC with both sources zero, CBZ/CBNZ and direct branches. Aliases do not introduce new semantics.

Execution assumes a fixed identity load with stable fetch, no services, asynchronous events, memory traffic, stack, extensions or wrapper. Entry is byte zero. Direct destinations advance to a boundary or the unique end. RV and A64 use the current PC and four-byte alignment. x86 uses the following PC and byte alignment. Base through exclusive end must fit one contiguous representable range. The fixed environments use flat u64 RV addresses, 48-bit canonical x86 and low or high 48-bit untagged A64 address regions. No page-table or silicon behavior is certified.

All writes are checked against the ABI even in dead code. Incoming known-bit masks are intersected across all incoming edges. All consumed bits must be defined. A self-XOR is independent of the old value. A byte write leaves the other bits unchanged. A 32-bit write defines the high zero half. Only the consumed unsigned/equality flag predicates are modeled. IMUL kills flag knowledge, and a zero shift preserves it. A64 borrow is normalized to unsigned ordering. Protected registers remain unchanged by the no-write invariant.

The private row decoder and independent image scan use separate byte boundaries and the same checker-owned instruction definitions. A full typed selection must agree with the decoded image before evaluation. Symbolic execution uses indexed typed expressions, widened arithmetic and deferred comparisons. The loaded stepper uses machine-width arithmetic, concrete condition bits, a distinct scratch seed and byte PCs. Neither relies on producer libraries, row operands, counts or results. The fixed source-core parser and independent rvmodel UM16 evaluator cross-check the original and the submitted image. Source and post code each have their own inventory. The report carries register operands, destinations, output locations, branch fixups, clobbers, original ticks, all triples, stage inventories, first witnesses and a lossless finite partition of the five execution paths.

The finite observation is the ordered triple at the original return tick. A branch-free target may need multiple original histories. A path error identifies the first differing zero-based event. A result error identifies the first differing input and return event, the terminal PC, mismatched output and its last native writer when present. Intermediate states have no unique cross-ISA alignment inside an entry-to-exit cut. No earlier causal instruction is inferred. Coverage is tested after complete equivalence. A missing label then gives a distinct coverage rejection. Circuit and fault stages have explicit exclusions. Physical cost has no effect on a pure logical decision.

## Rust interfaces

- `check` reads sealed directories. `check_bytes` takes two closed in-memory maps. `check_evidence` optionally checks every additional claimed interval and sorted, unique result assertion along with fresh replay. `Report::revalidate` recomputes the original private check. A returned report is data. Never take a serialized summary as proof.
- `check_bundle` reexports the separate pinned cuts-02 checker for its own ten-file RV bundle vocabulary. The new private seven-file interface uses no implicit bundle conversion.
- `formal::check_request` accepts chapter 15 request bytes and a closed map of immutable named artifacts. It resolves every reference using exact name, length and digest. See tests/chapter/mod.rs for a complete in-memory example with synthetic authority objects. The seven Stage, Request, Plan, Package, Maps, Proof, ABI, Limits and PinContract shapes use the checker-side records in cuts-02. Source and preopt are !u1 with identical instructions. The preopt bytes determine the internal image. Postopt is independently checked !u1. Binary names the package. Exclusions must match the two strings in src/replay.rs.
- The model, environment, features and observations each resolve to a compact scalar string. Use the model tag above, rivo.fixed-region/1, rivo.base-registers/1 and rivo.um16-history/1. The extension records use rivo.abi/1 with numeric registers and sorted actual scratch writes, rivo.limits/1 with max_ticks, rivo.enclosing-pin/1 binding the enclosing contract, and rivo.loader/1 with operation identity, effects [] and continuation exclusive-end-runner-boundary.
- The original typed target uses rivo.typed/1. See formal::Selection and the serialized Instruction, Op, Arg, Kind and Cond enums for the closed syntax. Bind the model, post, exact image, layout, sorted register writes including outputs, flag-write bit and ordered [branchPc destinationByte] fixups. Branch destinations are resolved byte labels. The verifier compares every typed field. The private projection alone is insufficient.
- Each of the four adjacent relations binds a rivo.finite/1 proof with method exhaustive-u16/1 and a compact array of [lo hi left right outputs]. Portable steps are [pc tag] per chapter 07. Native steps are [code location edge] with the target instruction index or binary byte offset. Use next, taken, fallthrough, jump or end. Portable outputs are the destination return's rN labels. Native labels follow the ABI table. Partitions are gap-free inclusive u16 ranges. The checker checks every intersection with reconstructed paths.
- `formal::decide` emits a trame.target-verdict/1 and report closure in memory. A technical pass still returns unresolved with seven reports. Model approval, objective history, origin, tool provenance and independent review remain external. Opaque authority data is byte-bound only. Unknown evidence extensions remain unresolved. `inspect_verdict` checks wire bindings, preserving reject, unresolved, stop and ask_human. Eligibility requires unavailable external authority. `replay_verdict` requires exact agreement with a fresh checker run. Nothing is published.

## Regressions and real peers

Use `cargo test --locked --offline --manifest-path "$M"` and repeat with `--release`. Tests use the pinned public lowering vectors, hand-written controls and separate LLVM-assembled byte strings. The hard-link negative test requires filesystem permission. Run it explicitly on a capable Windows host with `cargo test --locked --offline --manifest-path "$M" --test verify process::link_refusals -- --ignored --exact`.

Set RIVO_RV, RIVO_X64 and RIVO_ARM to externally verified absolute executable paths in a trusted harness. Run the following from the root with M and CARGO_TARGET_DIR set as above.

```sh
cargo test --release --locked --offline --manifest-path "$M" --test verify process::installed_peers -- --ignored --exact
```

This invokes each installed peer with separate emit, U and OUT arguments, checks U for changes and runs the standalone checker process. No peer is downloaded, discovered by data or linked into the checker.
