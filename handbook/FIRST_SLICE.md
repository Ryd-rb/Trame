# First implementation slice · TrameVM on UM16

The first integration target is a Rust regression test that reads a public Trame program, produces 40 bytes, independently checks every input and refuses publication. The objective is marked `example`. A successful regression establishes interoperability. M1 additionally requires a fresh authenticated objective, autonomous generation, independent evaluation and a releasable package.

Work from the extraction root. Follow [task dependencies](../design/tasks.json) and use only the assigned `implementation/<task>/` directory. Resolve task reading paths under `design/`. The following function names are suggested internal seams. The [wire protocol](../design/spec/07-protocol.md) and [machine semantics](../design/spec/02-um16.md) govern observable behavior.

## 1. Start four independent jobs

| Task | First callable unit | First failing test to write |
|---|---|---|
| `platform` | `put_once(actor, role, bytes) -> Artifact` and `read_verified(actor, artifact) -> bytes` | Two different payloads race for one frozen role in the same attempt. Neither can overwrite the winner. Verify a builder cannot publish or write human intake. |
| `wire` | `parse_record(kind, bytes) -> Record` and `validate_program(record) -> Program` | Duplicate a key using a JSON escape. Reject it before object construction loses the duplicate. Reject register 16 and backward jump targets. |
| `checker-core` | `decode(image: &[u8]) -> CheckedCode`, `evaluate(contract, k: u16) -> [u16; 3]` and `trace(code, k) -> Trace` | Reject a malformed word after an earlier return. Test wrapped program arithmetic against exact signed contract intermediates. |
| `holdout` | `score(private_case, approved_output) -> Findings` | A public sample or leaked task must not count as a fresh trial. Check the scorer detects a changed result at one input. |

Use Rust `Result<T, Diagnostic>` around fallible calls. The checker has a separate decoder, parser, state transition implementation and arithmetic evaluator. Share only pinned data and specifications. The holdout directory contains the scoring harness and redacted references. Keep private objectives and answers outside the builders' accessible storage and context. If independent isolation is unavailable, continue fixture development and record the affected trial as blocked.

## 2. Join the deterministic path

1. **Wire to VM and encoder.** Use the [split directory](../design/examples/split/README.md). A `.trame` file carries the Program JSON record. Preserve the source bytes. Implement `step(state, instruction) -> Transition` and `run(program, k) -> Trace`. Each transition records the original PC and outcome tag. Read both operands before a write. Use wrapping word operations explicitly in debug and release builds.
2. **Encoder to checker.** Implement `emit(program) -> Vec<u8>`. Bind four separate Program stage references and the final binary. Require identity of decoded instructions and two justified exclusions. Compare with [expected bytes](../design/examples/split/expected.json). Send the checker only the records and byte references through a read-only store view.
3. **Checker to inventory.** Accept each checker-produced trace into `record(stage, k, result, steps)`. Use a separate 8,192-byte completion bitmap per stage. Reject duplicate k before marking a bit. Use a counter wider than u16 for totals. Track both labels of each conditional even when they share a destination. Finalize only after every bit, site, edge, exit, tick and result is checked. The checker can expose its own dead-edge finding before the inventory job integrates. Repeat the test at that boundary.
4. **Compare outputs.** Generate each binary stream in ascending input order. Reproduce the [five expected stage summaries](../design/examples/split/replay.json), including 1,249,282 bytes per uncompressed stream. The fixture utilities supply independent expected data. Calling them as the production verifier would invalidate the test.

At the decision boundary the two complete replay records, in hexadecimal, should be

```text
00 08  00 00 00 08 00 00  06  00 00 01 00 02 02 03 00 04 00 05 04
01 08  01 00 00 00 00 00  05  00 00 01 00 02 01 06 00 07 04
```

These are k = 2048 and k = 2049. They exercise opposite labels at PC 2. The return instruction consumes the last tick.

The [exchange walkthrough](../design/spec/16-m1-exchange.md) fixes all record roles, binary and replay bytes, and the negative publication verdict. The [agent interface](../design/spec/17-generation.md) defines job framing, counterexample handling and a direct candidate algorithm. Use [chapter 18](../design/spec/18-packages.md) for admission, restart and atomic publication.

## 3. Rust acceptance tests

Use these as test names in the owning crates. Once the manifests and lockfiles exist, run the relevant suite from the extraction root, for example `cargo test --locked --offline --manifest-path implementation/checker-core/Cargo.toml --target-dir .trame-build/checker-core`. Repeat with `--release` and record both outcomes.

| Test | Pass condition |
|---|---|
| `isa_corpus` | All [16 execution vectors and 33 structural rejections](../design/fixtures/isa.json) match. Invalid inputs return diagnostics without panics. |
| `split_replay` | Each stage covers 65,536 inputs and two paths. The six-tick path has 2,049 inputs and the five-tick path has 63,487. |
| `mutants` | The [five incorrect functions](../design/fixtures/mutations.json) fail at their first listed counterexamples. The sixth preserves all results and ticks but fails on PC 4's unreachable nonzero label. |
| `evidence_tamper` | Duplicate an input, truncate a stream, substitute an exclusion or change one byte after checking. Each attempt withholds output. |
| `example_authority` | Even a successful replay of public data cannot authorize release. Editing the origin field cannot impersonate authenticated intake. |

## 4. Complete the autonomous trial

Connect intake to isolated author and critic jobs. Freeze both readings before alignment. Compare every output and non-result constraint. On ambiguity return `ask_human`. On contradiction return `stop` with a witness. Missing evidence is `unresolved`. Invalid code or evidence is `reject`. Preserve the exact diagnostic and smallest known failing input, or null if unavailable.

For aligned contracts connect the bounded generator, independent challenge worker, verifier and atomic publisher. Implement `tramec build`, `replay`, `run` and `explain` per chapters 07 and 18. Add `analyze` with the external-input track. Only authenticated eligibility permits publication. Run a fresh withheld objective through the complete pipeline and compare its output with the isolated scorer. Exercise separate ambiguity and contradiction controls. Archive replay evidence, failures and measured costs. Apply the [M1 gates](../design/implementation.md) before recording success.
