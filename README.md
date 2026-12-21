# Trame

**Language design and implementation kit**

**Implementation handoff 1.4 · Astra 6.3 Codex · Persistent project**

Trame is a low-level language designed for AI-driven development. Its first compiler prototype already translates a finite register language to WebAssembly. In the production design a person supplies an objective, independent agents formalize it and challenge the result, and a checker verifies the exact executable against the contract. Any genuine ambiguity goes back to the human.

**To start, extract the entire Trame folder, open it as the project root and give the implementing session [the launch prompt](ASTRA_PROMPT.txt).** The session can start by reading [START_HERE.md](START_HERE.md). All design decisions, task definitions, working examples, offline tests and restart instructions are in this folder. No previous chat or earlier ZIP is needed.

| Component | Chosen name or responsibility |
|---|---|
| Language and source | Trame, [split.trame](design/examples/split/split.trame) |
| Compiler and tools to build | `tramec build`, `tramec analyze`, `tramec replay`, `tramec run` and `tramec explain` |
| Machine family | TrameVM. Begin with the UM16 finite profile and extend to UM-S systems semantics. |
| First result that counts | A previously unseen, clear human objective becomes a verified executable through autonomous generation and independent replay. |
| Longer-term research | Improve execution time, energy and memory simultaneously against tuned handwritten assembly on measured workloads. |

## What the archive demonstrates

| Available now | What still requires implementation or evidence |
|---|---|
| A [finite Trame program](design/examples/split/split.trame), encoder, virtual machine and [WebAssembly compiler](browser/compiler.mjs) | The production `tramec` toolchain, independent release checker and autonomous blind trial |
| [A guarded store](design/examples/systems/put.trame), [proof examples](design/fixtures/proof.json) and negative tests | General UM-S execution, symbolic verification and concurrency proofs |
| [A browser app source](design/examples/web/palette.trame) with an event model, plus a separate working Colorfield demo | Universal app generation, host verification and cross-engine release evidence |
| [Native code examples](design/fixtures/lowering.json) checked in narrow instruction models | General CPU backends, hardware qualification, calibrated performance results and self-hosting |

For an end-to-end example follow the [public exchange](design/spec/16-m1-exchange.md) from human-readable text to five stage reports and a deliberate refusal to publish a public fixture. For the design decisions and integration interfaces start at the [language guide](design/GUIDE.md).

## Try a browser app

Open [Colorfield.html](browser/Colorfield.html) directly in a browser with JavaScript and WebAssembly enabled. Change a slider, toggle one of the 16 bits or enter `F800` to see red. [rgb565.trame](browser/rgb565.trame) computes the display color in WebAssembly. A demonstration JavaScript adapter handles input, the DOM and Canvas 2D. No local server is needed.

Use the [browser workshop](browser/README.md) to turn any supported UM16 program into its own standalone interactive HTML file. The [web specification](design/spec/11-browser.md) defines the independent checker and the full application language work still to implement. If upgrading a project with existing progress, keep it intact and follow [the revision procedure](handbook/SESSION.md).

## Project map

| Location | Role |
|---|---|
| [AGENTS.md](AGENTS.md) | Standing instructions and boundaries for the persistent coordinator and workers |
| [First slice](handbook/FIRST_SLICE.md) | Concrete Rust entry points, trace bytes and first integration tests |
| [Session handbook](handbook/SESSION.md) | Task claims, evidence, checkpointing and recovery |
| [Trial protocol](handbook/TRIAL.md) | Independent scoring, hidden objectives and success criteria |
| [Design index](design/README.md) | Eighteen specification chapters, decision record, portable machine, proofs, hardware, browser rendering and external-data optimization |
| [Implementation plan](design/implementation.md) | Milestone gates and target order |
| [Work orders](design/tasks.json) and [acceptance suite](design/acceptance.json) | 46 tasks across 11 teams, with 80 specified acceptance cases |
| [Rust starters](implementation/README.md) | Four independent initial libraries with offline tests |
| [Progress](progress/README.md) | Durable checkpoint location. The shipped queue has zero accepted tasks. |

## What is ready

This package includes a scheduling and restart utility, fixture evaluators, a SQLite and command-line specialization prototype, statistical controls and the first four Rust libraries. The production compiler, release authority, model integration, full proof system, native backends and physical measurements are implementation work. The sample source carries example authority only.

Use a host with Node.js 24 including `node:sqlite`. The Rust starters need Rust with edition 2024 support, Cargo and a working host linker. They have no third-party dependencies. No credentials, hosted model, hardware access or network connection are needed for baseline tests. No runtime, AI model or secret evaluation data is bundled.

From the extracted root, verify a fresh package with `node tools/check-kit.mjs --pristine --release --restart`. For ongoing implementation use `node session.mjs status`. Checkpoint progress stays outside the frozen design, so work can resume from the directory itself.
