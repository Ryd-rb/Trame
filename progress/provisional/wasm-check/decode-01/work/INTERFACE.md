# Independent W1 checking (provisional)

Task wasm-check, worker sol-decode, reservation decode-01. This crate was written from frozen chapters 02, 04–07, 11, 12, 14 and 18, the web schema, and checker-core/inventory interfaces. No production generator, emitter, generator tests, browser implementation or JavaScript oracle was read or linked. Only the two expressly authorized shared byte-vector files from commit `3522fdd` were subsequently read, verified against that commit, and retained under fixtures/. All checks are development evidence. No admission, release, authenticated human alignment, independent review or live trial is asserted.

## Actual stage interface

`decode(raw)` independently parses the entire W1 Wasm byte subject. `Module` owns its immutable bytes and validated instructions; `instructions()` exposes immutable absolute module byte offsets and `Op` values. It requires the standard version-one header, exactly type/function/export/code sections in that order, one `(i32)->(i32,i32,i32,i32)` function exported only as run, and sixteen zeroed i32 locals in addition to the parameter. Canonical unsigned and signed LEBs, section/body lengths, every opcode/immediate/local, empty block stack typing, forward lexical branch destinations and immediate shifts 0..15 are checked, including unused instructions and trailing bytes. All imports (including network imports), memories, globals, tables, starts, extra exports/functions and unsupported instructions are rejected before execution. Custom sections are outside W1 too.

`execute(&Module,k:u16)` starts fresh locals and stack and returns `Execution {result:[u32;4], control, locals:[u32;17]}`. Each control entry contains the actual instruction offset and outcome: zero for ordinary/internal/return operations, one for a taken branch, two for an untaken conditional branch. Structural instructions are included in replay records; empty-block/end markers are excluded from executable-site coverage. A forward branch truncates the operand stack to its target label's height. Local indices 0..15 are the UM16 registers, 16 is logical time. No Wasm step automatically increments logical time.

`parse_target(raw)` separately parses the strict `trame.w1-target/1` operation subject into `Target`; it validates target structure and stack typing without creating or decoding generated Wasm. Its `module()` exposes the independently parsed operation model with target operation indices as offsets. Target and binary models share checker-owned scalar semantics and the normative type validator, never generator code.

`parse_binding_map(raw)` accepts the strict `trame.w1-map/1` object used in the shared fixture. `BoundInput {stages:[source,preopt,postopt], contract, target, binary, map}` holds three independently parsed checker-core UM16 subjects plus the actual target and binary subjects. `generate_bound_witnesses(input,sink)` reconstructs all five separate evidence streams. `check_bound(input,Witnesses {streams:[Option<&[u8]>;5]})` requires every one and compares every byte against fresh independent replay. Missing binary evidence cannot inherit source or target hits.

Before replay, map checks recompute all five exact subject byte lengths and SHA-256 identities, require the baseline register/tick locals, and recover the binary's complete operation list independently. Target operations must equal that decoded list. Every source instruction needs its own ordered cut, exact half-open target-operation and absolute binary-byte intervals, unit tick delta and exact labeled source successors; zero/nonzero remain distinct even at an identical destination. Every nonstructural operation belongs to exactly one cut. The administrative list must equal exactly the recovered structural operations.

At every visited cut the evaluator checks the complete sixteen-register state, independent source PC, empty operand stack and independently reconstructed logical time, then executes the source instruction independently of the fourth Wasm output. The next cut must be the actual source successor. Terminal results, final registers and counter must match the independent source trace. This establishes finite bounded internal progress: the validated instruction graph contains only forward block exits, so an operation executes at most once per input. The first three stages additionally match complete preceding-stage UM16 traces; nonidentity source optimizations require another proved mapping and are unsupported here.

All 65,536 inputs are replayed with fresh state at each actual stage. Each has separate input counts, path partitions, sites, outcomes, counts and smallest concrete witnesses. Every executable target/binary instruction must execute and both outcomes of every conditional branch must occur; an impossible retained arm rejects. Contract outputs and tick bounds are independently checked using checker-core's exact-integer contract evaluator. The returned `trame.w1-bound-replay/1` evidence includes exact subject and replay identities, counts and inventories; it conveys no publication authority.

## Witness bytes

The first three stage streams use the existing independent checker-core trace record: little-endian u16 input, three u16 results, u8 logical ticks, then that many `(u8 source_pc,u8 outcome)` pairs. Target and binary records are separate: little-endian u16 input, four u32 return values, u32 executed operation count, followed by that many `(u32 actual_offset,u8 outcome)` records. Target offsets are operation indices; binary offsets are absolute module byte offsets. Records are concatenated in increasing input order with no gaps, duplicates or trailing data. Streams are deterministically regenerated and compared in full; their claimed hashes cannot replace replay. The target/binary stream identities differ even when the corresponding operation lists agree.

## Private process interface

```
trame-wasm-check bound-witnesses CONTRACT SOURCE PREOPT POSTOPT TARGET MODULE MAP NEW_PRIVATE_OUTDIR
trame-wasm-check bound-replay CONTRACT SOURCE PREOPT POSTOPT TARGET MODULE MAP SOURCE_WIT PREOPT_WIT POSTOPT_WIT TARGET_WIT BINARY_WIT
trame-wasm-check decode MODULE
trame-wasm-check run MODULE K
```

Arguments are explicit trusted paths. No path, URL, network grant or instruction contained in input JSON is followed. Inputs are copied from bounded regular nonlink files; protected callers must secure parent directories. The process supports 4 MiB per program/contract/target/map/module and 128 MiB per witness. The decoder additionally supports 65,536 operations and 1,023 nested empty blocks; resource bounds are unsupported/unresolved, never a proof of impossibility. Raw map/target JSON rejects duplicate fields, unknown fields, positional struct arrays, omitted fields and nonintegral/range-invalid numbers. Byte identities use original inputs, never reserialization.

`bound-witnesses` performs semantic/coverage preflight and creates only a new caller-selected private directory, with no replacement. It streams source-stream, preopt-stream, postopt-stream, target-stream and binary-stream to newly created files and flushes them. Storage failure can leave unusable partial private output; require successful exit and complete replay. No runnable package is published. `bound-replay` creates no files. The process emits one `trame.w1-check-result/1` JSON record, with `value` and diagnostics; successful development execution uses status replayed, never eligible/released. Exit codes: 0 successful scoped operation; 4 reject; 5 unsupported resource bound; 6 file/storage error. `run` accepts only a complete canonical unsigned decimal token 0..65535, without whitespace, signs, exponent, fraction or leading zero. The library takes a typed u16. Foreign request/profile guards exist separately as `guard_profile`; the legacy M1 checker still rejects Wasm bytes.

The older `generate_witnesses`/`check` and CLI `witnesses`/`replay` ports use `trame.w1-cuts/1` with `{source_pc,wasm_pc}` cuts and four UM16 development models. They retain the original independent test controls and are **not** the actual target-stage binding interface. Use the bound ports above for actual five-stage evidence.

## Validation and open boundaries

Run all commands from the repository root with `$env:CARGO_BUILD_JOBS='4'`; retain the locked toolchain and exact dependency pins.

```
cargo fmt --check --manifest-path progress/provisional/wasm-check/decode-01/work/Cargo.toml
cargo test --locked --offline --manifest-path progress/provisional/wasm-check/decode-01/work/Cargo.toml --target-dir .trame-build/decode-01
cargo test --release --locked --offline --manifest-path progress/provisional/wasm-check/decode-01/work/Cargo.toml --target-dir .trame-build/decode-01
cargo clippy --locked --offline --manifest-path progress/provisional/wasm-check/decode-01/work/Cargo.toml --target-dir .trame-build/decode-01 --all-targets -- -D warnings
```

Tests cover exhaustive split replay, both threshold inputs and paths, all admitted scalar operators, stack discard at branch labels, unused forbidden instructions, canonical LEBs, invalid locals/shifts, four structurally valid but W1-forbidden feature modules, foreign profile/M1 substitution, missing/substituted/tampered binary witnesses, tick-only mutation first differing at 2048, impossible binary arm, exact map/target tampering (including an equivalent first Add-to-Or rewrite), and actual child-process witness generation/replay/no-replace/input failures. A separate local Node engine validated the feature controls structurally and ran the shared split for all 65,536 inputs against a separately written arithmetic control. Engine checks are supplementary, not the independent subset proof.

A56 and all image/color/RGB/visual encoding or metadata tests are deliberately open under owner instructions; none were created or run. Full web request/schema/store/policy/package admission and authenticated intent alignment remain integration work. W2, symbolic source optimizations, alternative register mappings, circuit/fault extensions, actual browser UI, independent review and the isolated live trial are not covered. No performance, physical timing, energy, memory superiority or certification claim is made. No toolchain change, worker delegation, browser/computer automation, ledger write, external messaging, git write or cleanup occurred. Lead owns bounded cleanup of `.trame-build/decode-01` after retaining evidence.
