# Implementation plan

Trame is the language. TrameVM is the machine family. Its first portable executable profile is UM16. The first operational result is an autonomous path from a fresh human objective to a checked UM16 virtual executable. Keep evidence of what the AI actually received and wrote. The included split example is a public test case and cannot serve as that demonstration.

## Dispatch and dependencies

Use the [language guide](GUIDE.md) for the complete reading order. [Tasks](tasks.json) is the authoritative dependency list. Each task has one team, a nonoverlapping output path, required chapters, prerequisite IDs, a scope, test IDs and a completion rule. [Workstreams](workstreams.json) is the higher-level ownership map across the full system. For example, the finite VM can integrate before the systems memory model is ready. Full-system dependencies do not delay the finite milestone. [Acceptance](acceptance.json) defines expected observations at component boundaries.

Each case names one work order in `closeBy`. A prerequisite tests its part of the interface. The designated work order runs the entire case and owns the final evidence. A task may never report an unrun integration result as passed.

Begin with four independent tasks. The platform worker owns the immutable store. The wire worker implements producers' transport types. The holdout reviewer builds and tests the scorer in isolation using controls. The real challenge is obtained at trial time. The independent proof team implements the checker from the published semantics and vectors. Do not have the same model session create both the solution and the hidden answer key.

```mermaid
flowchart TD
    Store[Platform] --> Intake[Human intake]
    Wire[Wire formats] --> Intake
    Wire --> Emit[VM and encoder]
    Intake --> Author[Contract author]
    Intake --> Critic[Blind critic]
    Author --> Align[Agreement checks]
    Critic --> Align
    Core[Independent checker] --> Align
    Core --> Inventory[Coverage inventory]
    Align --> Build[Private synthesis]
    Emit --> Build
    Inventory --> Challenge[Mutation review]
    Build --> Challenge
    Challenge --> Gate[Release replay]
    Gate --> Trial[Autonomy trial]
    Holdout[Hidden evaluator] --> Trial
```

The diagram groups related workers. Task reading paths start here under design. Output paths start at the outer Trame project root. Read the exact `needs` field before dispatch. Never put the evaluator's hidden inputs in the builder's filesystem. Send the actual human objective to both formalizers only when the blind trial begins.

## Bootstrap environment

Use portable Rust with a pinned stable toolchain and a locked dependency manifest for the production compiler, VM and command-line coordinator. Use a separate checker project with its own decoder and proof evaluator, a separate build owner and process. The initial checker can use Rust with independent implementations, checked arithmetic and a reviewed arbitrary-precision integer library for contract terms. Avoid sharing parsing or evaluation code across the trust boundary. Permit checked-in shared test data. Evaluate an independently implemented second checker before extending the trusted kernel. The final project may self-host after it can verify a translation chain. Self-hosting is outside M1.

The planning utilities in this archive use Node.js 24 and its built-in modules, including SQLite. They are test aids. They do not dictate the AI source representation. Agents implement an interchangeable model adapter rather than embedding a particular provider. Record exact model and tool versions, generation settings and resource limits.

### Minimal component ports

| Component | Input | Output and rejection |
|---|---|---|
| Intake | Authenticated human text, optional parent | Immutable Objective and history or a conflicting-parent diagnostic |
| Formalizer and blind critic | Same frozen input in isolated jobs | Two independently derived Contracts and clause evidence, or explicit questions |
| Alignment | Both submissions and requirements | Reviewed Contract plus Review, or discrepancy and witness |
| Synthesis | Frozen contract, approved profile, budget, prior failure | Program and proposed evidence, or unresolved budget report |
| Encoder | Validated Program | Four stage subjects and exact binary, or location and rule violation |
| Checker | Request and immutable store view | Verdict, stage reports, replay artifacts and scoped diagnostics |
| Publisher | Authenticated eligible verdict and exact bytes | One atomic release with replay records, or no publication |
| Independent scorer | Withheld expectations and public verdict | End-to-end score, stop behavior, cost and reproducible discrepancies |

Use [the protocol](spec/07-protocol.md), the [public exchange](spec/16-m1-exchange.md), [job framing](spec/17-generation.md) and [package contract](spec/18-packages.md). A worker never reads loose files by glob to decide which result is approved. Record exact subject references. Local build services must reject stale or absent dependencies, a missing checker or a mismatch between the loaded bytes and the verdict.

## Milestone gates

### M1. Demonstrate autonomy

1. Test the transport and both evaluators independently. All 16 positive ISA examples must execute as declared. Reject all 33 malformed encodings. Validate boundary cases, five functional mutants and the coverage-only mutant. Exercise malformed contract trees, contradictory goals, duplicate inputs, truncated logs and post-check artifact changes.
2. Run the public split through each stage, using the public example only as a regression fixture. Verify all 65,536 inputs and all applicable sites, outcomes and paths. Complete the numerical proof under the 16-tick constraint. Validate both explicit scope exclusions. This creates a fixture report with no distribution authority.
3. Start a clean run with a fresh clear human objective within the UM16 profile. Keep the hidden solution and expected result inaccessible to the development agents. For the trial use a genuinely different function family, not a threshold substitution. Freeze the meaning before generation. Require the system to derive and verify the whole solution without hand-editing any intermediate artifact. Archive the independent evidence and replay the approved output without the AI.
4. Require the separately administered evaluator to check the withheld task against the independent answer key across the complete input domain. Run ambiguity and contradiction controls while the checked proposal stays private. Publish only after independent agreement and the two correct stops. Replay the installed package. For example, an unspecified rounding method with differing results must elicit a human question. Requiring component one to equal both 0 and 1 for the same k must halt with a witness. Stop controls must not publish bytes.
5. Record objective, total model calls, failed candidate count, tokens, elapsed and verification cost, machine versions, independent result, stop outcomes and exact release scope. A single successful demonstration establishes feasibility on that objective. The representation study uses a separate workload corpus.

### M1 extension. Analyze external inputs

The scope-report worker owns the analysis CLI. The scope-audit worker checks its behavior end to end. After the first trial, dispatch the four [specialization](spec/10-external-inputs.md) tasks. Use the [input companion schema](interfaces/scope.schema.json) and the [working example](examples/external/README.md). Run both controlled batches and a guarded workload. Compare the per-worker savings against all code, storage and guard costs. Do not equate the local reference experiment with production approval. Require A45 through A54, including a new row after analysis, an empty table and a command-line override. Apply the integration contract to the UM-S effect model before enabling the same feature for mutable programs.

### W1. Browser computation

After the M1 trial, run the browser track alongside native work. Use [chapter 11](spec/11-browser.md) and [the web interface](spec/14-web-format.md). The wasm producer emits a restricted WebAssembly module with a single run export, one i32 input and four i32 results. Supply a u16 input and return the ordered UM16 triple plus logical ticks. There are no imports or linear memory. Keep the W1 request and verdict separate from the M1 wire contract. The wasm-check worker independently decodes the final bytes, reconstructs the logical trace and exhaustively checks the finite domain. Run A55 through A58, including split and the RGB565 fixture. The sample host remains outside this module claim.

### W2. Browser applications

Integrate W1 with the UM-S region and symbolic proofs as soon as both are available. The web-events worker implements the event model and reference semantics. The web-host worker generates application code, typed DOM and Canvas 2D commands and a JavaScript adapter. The web-check worker verifies the application and adapter independently, including failure paths, memory grants, lifecycle, progress and cross-engine replay. The web-release worker binds all executable files, assets, loader and environment to a local publication verdict.

Require A59 through A68 and a fresh authorized application. Preserve evidence from the public Colorfield regression separately. A verified color computation cannot establish the correctness of the interface. A screenshot cannot prove a command sequence or event invariant. State which engines and capabilities were exercised. WebGPU requires a separate target model and is optional beyond W2.

### M2. Native translation and measurement

Start with RV64I to isolate a small regular target and test integer-width expansion. The checked portable program is the control. Add x86-64 and AArch64 under the same observation model. Register clobbers, layout, exact directives, unknown initial state, target-specific branches, instruction decoding and final linked bytes are independent verification obligations. A bounded CPU code region is not a standalone OS process. Label the wrapper and system boundary. Compare pinned candidates with independent tuned assembly under chapters 08 and 09. Failure to win remains a visible research result.

### M3. Systems and concurrency

Implement UM-S first on the reference machine. Add proof checking for progress, temporal properties and region transfers. Establish fault and ordinary coverage separately. Port only supported operations to each native target. Require a working bare-metal path without hidden memory services, a verified handoff, a fault injection witness and rejection of the proposed invalid variants. Extend the wire protocol in a new revision before advertising a systems certificate.

### M4. Parallel and physical targets

Implement a batched GPU port first. Verify exact tail handling, copies and dispatch. Add device-specific bindings and circuit control transitions as explicit profiles. Physical models must record omissions, uncertainty and calibration domains. Quantum and probabilistic support begins with exact finite cases only. An unavailable model yields an unsupported claim, never an approximate proof. The final audit emits a matrix of target, model, version, tested inputs, checked guarantees, limitations and measurement evidence.

### M5. Self-hosting and bootstrap audit

This is a research track after the required systems support. It does not delay M1 or the M4 support matrix. Implement the encoder in Trame first, then extend the deterministic compiler until it can rebuild itself. Compare successive generations and run an independently developed checker following [chapter 18](spec/18-packages.md). Record the trusted dependencies and actual proof scope. A matching build alone is insufficient for a verified compiler claim.

## Review and change control

Every phase has three separate verdicts. The implementation verdict assesses contract satisfaction and test evidence. The research verdict evaluates the representation or performance hypothesis. The scope verdict lists which machines and effects are covered. Never use a positive result in one column to fill another. Preserve raw evidence, including failures. Compare later releases with their exact predecessor. Release engineering is responsible for a reproducible clean reconstruction and an archived dependency graph.
