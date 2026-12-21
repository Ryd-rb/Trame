# Start or resume Trame

The persistent Astra 6.3 Codex session owns implementation and coordination. The user chose the name **Trame**, compiler **tramec**, suffix **.trame** and **TrameVM** family. The design is settled sufficiently to begin. The immediate deliverable is working code and evidence.

## 1. Establish the working tree

Use the directory containing this file and `session.mjs`. Inspect the tree, applicable instructions and existing changes. Resume an existing project of this revision in place. If upgrading from 1.2 or 1.3, preserve the old tree and follow [the revision procedure](handbook/SESSION.md). Never extract a clean kit over existing work. Keep the whole project between sessions, including its progress folder.

**First use on an unchanged extraction**

```sh
node tools/check-kit.mjs --pristine --release --restart
node session.mjs status
node session.mjs brief platform
```

The first command verifies the delivered files, local links, design fixtures, temporary restart tests and four Rust packages in debug and release mode. It uses no third-party package downloads. Expect 11 Rust unit tests per build mode, 16 valid instruction fixtures, 33 malformed encodings rejected, 65,536 inputs across five identity stages, six deliberate program defects detected, and 31 external-input scenarios. The synthetic performance tests measure no real hardware.

The [language guide](design/GUIDE.md) maps each profile to its source, expected behavior, tests and verification boundary. The baseline checks the complete public exchange, candidate generation, proof examples, systems store, browser event trace, bounded CPU regions and publication decision model. Read [the review template](handbook/review.example.json) before the first independent acceptance.

The same baseline also runs the [browser fixtures](browser/README.md) in Node. These include exhaustive UM16 to WebAssembly comparisons, DOM adapter controls and a byte-for-byte regeneration of the interactive app. Run the separate visual checks in an actual browser when qualifying a host. The fixtures have no certification authority.

**Returning session**

```sh
node session.mjs status
node session.mjs history
```

Use `node session.mjs brief ID` for an active task. Inspect its actual code, evidence, latest tests and unfinished change before continuing. For a long history, narrow the output with `node session.mjs history ID`. Run `node session.mjs start` to repeat the design baseline and show current status without checking edited starter files against their original contents.

If the host lacks a prerequisite, identify the unavailable check and proceed with independent work. Node.js 24 provides the design tools. Rust, Cargo and a host linker provide the starter builds. Local alternatives and the manual recovery path are in the [session handbook](handbook/SESSION.md).

## 2. Start the first four tasks

Read [the first slice](handbook/FIRST_SLICE.md), [decision record](design/decisions.md) and [implementation plan](design/implementation.md). The machine-readable task graph is authoritative for integration dependencies. On first extraction, four tasks are ready, 42 are waiting for prerequisites and none is accepted.

| Ready task | Change to implement first | Test before moving on |
|---|---|---|
| `platform` | Persist role-bound immutable artifacts and separate human intake, builder and release capabilities. | Competing writers cannot replace the winning artifact. A builder cannot grant itself publication rights. |
| `wire` | Parse and validate the six records from UTF-8 bytes with exact numbers and duplicate-key rejection. | Reject a repeated key written with a JSON escape and a register outside 0..15. |
| `checker-core` | Independently decode all UM16 instructions and check successors after validating the existing frame. | Detect malformed bytes even in unreachable instructions. |
| `holdout` | Extend the isolated scorer using synthetic public controls and redacted references. | A substituted answer at one input fails. The public example cannot authorize the blind trial. |

Claim ready work before editing it. For blocked dependencies, use the separate provisional claim and checkpoint procedure in the [session handbook](handbook/SESSION.md). For example, when taking the platform task as coordinator, run `node session.mjs claim platform astra-lead`. Delegate the other ready tasks in separate work areas if available. A worker needs its task brief, chapter files and ownership constraints. The coordinator owns the ledger. Do not copy secret evaluation cases into those work areas.

The first integration test converts [the public Trame program](design/examples/split/split.trame) to the exact 40-byte image and independently verifies its behavior. Reproduce both paths, the 16-bit boundary values and the stage replay digests. Refuse publication of the example even after a successful check. Reconstruct the entire [public exchange](design/spec/16-m1-exchange.md) independently.

## 3. Continue to the actual milestone

Advance the implementation through intake, independent formalizations, alignment, synthesis, adversarial testing, coverage and publication. Run the [blind trial](handbook/TRIAL.md) only after the release pipeline works. An unseen, authenticated human objective is deliberately absent. It must remain unknown to the implementing team until the scored run. Its absence is no obstacle to building the harness.

M1 succeeds only with a fresh autonomous success, accurate stop controls and an independently reproducible release. Continue through external-data specialization, systems programming, CPU and GPU targets and the performance experiments using the task graph. Record unsupported models and unmeasured claims explicitly. A blocked live trial does not forbid independent prototypes and public regressions.

## 4. Implement the browser track

Read [chapter 11](design/spec/11-browser.md) and [the app language and binary interface](design/spec/14-web-format.md). Start W1 after the trial. Use `node session.mjs brief wasm` and `node session.mjs brief wasm-check`. Advance the W2 app, host, checker and release work when their prerequisites are satisfied. Independent experiments and the public workshop can run earlier. Keep the browser examples frozen and build production components in the task directories. Test a new app and an independent checker before claiming browser certification.

## 5. Check every claim

Each acceptance case names a `closeBy` task. Earlier workers test the part they own and label pending integration. The designated worker runs the complete case. Reviewers verify the evidence of the full case at closure. Record the support matrix at M4. The later M5 track starts after its systems prerequisites. It tests a compiler written in Trame and an independent bootstrap audit. The [package protocol](design/spec/18-packages.md) separates reproducibility from compiler correctness.

## 6. Leave a useful checkpoint

Record each material change, test outcome, precise next action and any blocker on disk. Use the [coordination commands](handbook/SESSION.md). Before an interruption, inspect `node session.mjs status` and verify that the next implementer can continue without reconstructing the conversation. Work in progress is valuable. Do not mark it accepted just to clear the queue.
