# Private W1 producer interface

Task `wasm`, provisional attempt `module-01`, owner `sol-wasm`. This is development work against public fixtures. The `trial` dependency remains blocked. No acceptance, publication, deployment or performance claim follows. There is no independent checker in this crate.

`trame_wasm::lower(source: &[u8]) -> Result<Candidate, Diagnostic>` validates a complete exact-byte UM16 Program through the existing producer wire dependency, then emits deterministic W1. It supports all sixteen UM16 instructions, arbitrary legal overlapping forward transfers, source register aliasing, repeated return registers, the full u16 domain and 1–64 source instructions. No reference JavaScript oracle or browser workshop implementation is imported.

`Candidate` owns private source, target, binary and lowering-map bytes. Read-only accessors expose slices. `references()` returns source/preopt/postopt/target/binary Artifact references. Preopt/postopt retain exact source bytes. `verify()` and `verify_parts()` regenerate the canonical producer result and refuse any changed stage or map. These checks are consistency checks, not independent checking or release gates.

The target attachment is `trame.w1-target/1`: one i32 input, sixteen additional i32 locals, four i32 results and a closed `Op` sequence. Parameter/local indices 0–15 are UM16 registers; local 16 is logical time. The nested empty block scheme uses depth `q-p-1`; every source instruction, including jumps and returns, increments time once. Modular arithmetic is explicitly masked. Only core version 1 type/function/export/code sections are emitted, in that order. The only export is `run`. No imports, start function, memory, globals, tables, loops or runtime helpers are emitted.

The `trame.w1-map/1` attachment binds all five stage identities. Each cut gives a source PC, half-open target-operation indices, half-open absolute final-module byte offsets, a unit tick delta and labeled source successors. Administrative block/end operations are enumerated separately. The map binds every register index and the counter index. A branch to its fallthrough still retains distinct zero/nonzero outcomes. The ordered map list contains four adjacent-stage `trame.w1-refinement/1` references. The producer's rule names identify obligations for the independent checker; they are not checked proofs.

`request::attachments(&Candidate)` creates source-derived immutable attachments: stages, map, ordered refinements, exact frozen chapter-11 model, ABI, loader and single-file W1 bundle. It creates no objective or release authority. `Attachment::new` verifies registered bytes. `resolve` requires exact Artifact identity and rejects duplicate registry entries. No path/URL fetching occurs.

`request::Request` is a closed, separate `trame.web-request/1` / `web-um16/1` record. `parse` uses the strict producer transport and requires exact object/field shapes. `bind(candidate, registry)` verifies complete referenced bytes, exact ordered stage subjects and exclusions, source equality, history, objective/contract linkage, aligned review and independent contract attachment, challenge shape, tools and environment/policy seams, ordered refinement identities, map and one-file bundle. It accepts development example records for private checking; they cannot authorize publication. Authentication, approved role identities, independent proofs, meaningful evidence content, full stage coverage, installed model authorization and admission belong to independent coordinator/checker/publisher paths. The synthetic review/tools in request tests explicitly establish no independence.

`host.mjs` exports `run(instance, k)`. It accepts only primitive integral JavaScript numbers in 0..65535 before invoking the raw export. A caller must first bind/check the actual instance/module bytes. Raw Wasm is specified only on the admitted input domain.

Run from the repository root:

```powershell
cargo fmt --manifest-path progress/provisional/wasm/module-01/work/Cargo.toml -- --check
cargo test --locked --offline --manifest-path progress/provisional/wasm/module-01/work/Cargo.toml --target-dir .trame-build/module-01
cargo test --locked --offline --release --manifest-path progress/provisional/wasm/module-01/work/Cargo.toml --target-dir .trame-build/module-01
cargo clippy --locked --offline --manifest-path progress/provisional/wasm/module-01/work/Cargo.toml --target-dir .trame-build/module-01 --all-targets -- -D warnings
```

The Rust tests invoke Node's built-in non-UI WebAssembly engine. The producer harness independently replays fresh source/preopt/postopt states, replays symbolic target state at cuts and checks the unmodified final engine outputs. Public split and five numeric programs each cover all 65,536 inputs; 53 alias/shift programs cover boundary samples. Binary engine execution has no trace instrumentation. Full independent final-binary decoding, trace reconstruction, stage inventories and proofs remain required under `wasm-check`.

`fixtures/split.json` retains source, target, final module and map bytes as JSON. `fixtures/negatives.json` retains explicit valid Wasm import/memory/start/extra-export adversaries, a single-input tick mutant, trailing bytes and dead/missing-witness descriptions. The engine confirms the four forbidden-feature modules preserve all numeric observations across the domain, while the tick mutant changes only logical time at k=2048 (6 to 7). The canonical producer seam refuses all six changed binaries. Only the independent checker can establish required rejection reasons and close A57/A58.

Regenerate these private development fixtures, then rerun the tests:

```powershell
cargo run --locked --offline --manifest-path progress/provisional/wasm/module-01/work/Cargo.toml --target-dir .trame-build/module-01 --example review-fixtures
node progress/provisional/wasm/module-01/work/tests/write-negatives.mjs
```

The owner prohibits automated image, pixel, color and visual encoding tests. No RGB565 program or expected color output is loaded, generated, run or checked. A56 and the RGB portion of the W1 work order remain open. No UI/browser automation is used. Physical latency, joules, engine internals and memory are unmeasured. This crate is not integrated into a compiler CLI or release pipeline. No runtime uncertainty required debugging or profiling during this work; compiler/tool feedback and source fixes only.

Rust/Cargo are pinned at 1.98.1; observed Node is v24.24.0 on Windows. All crates resolve offline under Cargo.lock. Direct third-party versions are serde 1.0.228 and serde_json 1.0.145; local producer dependencies are trame-wire/trame-vm 0.1.0. `checks/dependencies.txt` and Cargo.lock retain the complete transitive versions. There are no Node third-party dependencies. Relative crate/include paths currently bind the provisional location; a normal ownership transfer must adjust those paths and revalidate against actual dependencies.
