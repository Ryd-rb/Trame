# Compact W1 independent checker successor

Task wasm-check, owner sol-decode2, provisional reservation decode-02. This work reuses checker-owned decoder/replay source from decode-01 while regenerating all current fixtures, tests, reports and documentation for compact transport 1. Production emitter code, generator tests and reference JavaScript evaluators were neither inspected nor linked. The accepted checker-core independently parses UM16 source and evaluates its contract; checker-data supplies ordinary service record transport with typed diagnostics. Serde is pinned to 1.0.228. There is no JSON dependency or live JSON decoder.

## Independent stage checks

`decode(raw)` independently validates the complete actual Wasm module: standard version-one header, exactly type/function/export/code sections, one run export with `(i32)->(i32,i32,i32,i32)`, sixteen zeroed i32 locals plus parameter, canonical signed/unsigned LEBs, section/body lengths, admitted scalar operations, local indices, shifts, stack typing and forward lexical branch destinations. It checks unused bytes too. Imports, memories, globals, tables, starts, custom sections, extra functions/exports and unsupported instructions reject before execution. Supported bounds are 4 MiB, 65,536 operations and 1,023 nested empty blocks; exhaustion is unresolved.

`parse_target(raw)` consumes a closed compact `trame.w1-target/1` operation record and independently type-checks it. `Const` holds an unsigned u32 bit pattern per decision 0003; the binary independently decodes canonical signed LEB128. `parse_binding_map(raw)` accepts a closed compact `trame.w1-map/1` record. Both readers preserve unresolved size/depth diagnostics and reject duplicate decoded keys, missing or extra fields, positional records, unsupported headers, invalid numbers and trailing records. All supplied byte identities remain exact, including legal alternate spelling.

`BoundInput {stages:[source,preopt,postopt], contract, target, binary, map}` binds three independently parsed UM16 subjects, actual target operations and decoded binary. Before evaluation, map validation checks all five subject lengths/digests, local assignments, complete target/binary operation equality, half-open cut intervals, unit tick deltas, exact labeled source successors and complete administrative operation inventory. Every nonstructural operation belongs to one cut. At each visited cut, replay checks all sixteen source registers, source PC, empty stack and reconstructed logical time. Final outputs, registers and ticks must match independently replayed source instructions. Nonidentity source optimizations require another independently checked mapping and remain unsupported.

`generate_bound_witnesses(input,sink)` replays all 65,536 inputs separately at every stage, checking exact contract outputs, time bounds, sites, outcomes and paths. Every executable site and both conditional outcomes need concrete executions. An impossible retained outcome rejects. `check_bound(input,Witnesses {streams:[Option<&[u8]>;5]})` independently regenerates and compares every required stream byte. Binary evidence cannot inherit source/target hits. Each stage report binds subject identity, stream identity, input count, sites, outcomes, counts and first witnesses. Successful development evidence is never an eligibility verdict.

## Process and witness interface

```
trame-wasm-check bound-witnesses CONTRACT SOURCE PREOPT POSTOPT TARGET MODULE MAP NEW_PRIVATE_OUTDIR
trame-wasm-check bound-replay CONTRACT SOURCE PREOPT POSTOPT TARGET MODULE MAP SOURCE_WIT PREOPT_WIT POSTOPT_WIT TARGET_WIT BINARY_WIT
trame-wasm-check decode MODULE
trame-wasm-check run MODULE K
```

Inputs are explicit caller-selected bounded regular nonlink paths. Callers must protect parent directories. No path, URL or authority contained in input records is followed. Text inputs accept compact only; source requires `!u1` and ordinary records require `!1 `. One compact `trame.w1-check-result/1` record plus framing LF is emitted on stdout. Exit 0 means successful scoped operation, 4 rejection, 5 unresolved resource limit and 6 file/storage failure. `run` accepts only canonical complete decimal u16 tokens.

Witness generation performs semantic/coverage preflight, creates only a new private output directory and writes source-stream, preopt-stream, postopt-stream, target-stream and binary-stream without replacement. Failed storage may leave partial private output; require successful exit and replay. Replay writes no files. The CLI exposes only the actual target/binary binding ports. Library-only `Map`/cuts helpers remain for isolated manually assembled adversarial controls; they carry no actual target-stage claim.

UM16 stream rows remain little-endian u16 input, three u16 results, u8 logical ticks, then that many `(u8 pc,u8 outcome)` pairs. Target/binary rows are u16 input, four u32 results, u32 operation count, followed by `(u32 actual_offset,u8 outcome)` pairs, all little-endian. Target offsets are operation indices; binary offsets are absolute module offsets. Rows are in increasing input order with no gaps, duplicates or suffix data. Outcome 1 means taken, 2 untaken, 0 ordinary. Actual logical time is reconstructed from source steps, never inferred from host instruction count.

## Reproduction and limits

Run from the root with `CARGO_BUILD_JOBS=3`; use `--manifest-path progress/provisional/wasm-check/decode-02/work/Cargo.toml` and `--target-dir .trame-build/decode-02` for Cargo test/Clippy. Final debug and release runs each passed 19 tests; fmt --check and strict Clippy --all-targets -- -D warnings passed. Evidence records the exact commands. Tests cover exhaustive public numerical split replay, immutable current data cross-checks, separate/tampered/missing witnesses, tick mutation at 2048, impossible branch, closed compact boundaries/resources, unsigned constant patterns, exact map/operation tampering, malformed modules and actual private CLI generation/replay/input/no-replace failures. No automated image/color/RGB/visual encoding or metadata tests were created or run; A56 remains open by owner instruction.

Eight files under fixtures/current are exact immutable data copies from commit f822ba62a9f5600332cfea15cd58210398a31214, fixture tree a836b3e23b5f3e84431f09cb615cf54d220b3769. Every copied byte string was compared against git show at that commit. fixture-identities.trc binds lengths/digests. current-numeric-replay.trc is freshly generated independent five-stage evidence. Other fixtures are regenerated compact public numerical controls from decode-01 data; historical evidence is unchanged.

Full request/store/policy/package admission, authenticated human alignment, independent review, live trial, W2, symbolic source optimizations, alternative local assignments, circuit/fault extensions and engine qualification remain open. No browser UI, physical measurements, release, performance superiority, ledger changes, Git writes, cleanup or subagents occurred. Lead owns evidence retention and bounded cleanup of .trame-build/decode-02, including feature-controls, process-* witness directories and current-numeric-replay.trc.
