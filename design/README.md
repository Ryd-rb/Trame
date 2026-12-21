# Trame · Language design and implementation kit

**Revision 1.4**  |  **First objective**  From natural language to an independently checked executable

A human states the required behavior in ordinary language. Independent agents formalize and challenge its meaning. Once the objective is clear, the system generates a portable program, searches for an implementation, and supplies evidence for each mandatory property. The release checker inspects the final bytes. Any unresolved obligation blocks publication.

This package specifies the system and supplies executable test oracles. The production compiler, autonomous agents and native backends are implementation work. The compiler is `tramec`. The target family is TrameVM. The `.trame` file format for the initial UM16 profile is the typed JSON Program record. The first transport is provisional pending the representation experiment.

Read [the language guide](GUIDE.md) for the source formats, profile boundaries, worker interfaces and acceptance rules. The production design is independent of the demonstration code. Start the coordinator from the outer Trame folder.

## Naming and compatibility

Use [split.trame](examples/split/split.trame) as the first source file. It is byte-for-byte identical to the Program data used by the public oracle. This package preserves the UM16 instruction encoding and magic, the UM-S systems profile, the `um.*` protocol identifiers and versioned schema URNs for replay compatibility. They are internal identifiers. A user invokes the planned compiler as `tramec`. Always run the existing `node tools/...` examples in this design directory. Task outputs live one directory up under `implementation/`.

## Browser applications

[Browser targets](spec/11-browser.md) extend Trame in two steps. W1 executes finite Trame programs as WebAssembly. W2 adds state, browser input, accessible DOM controls and Canvas 2D rendering through a generated adapter. Start with the public Colorfield demonstration in the outer browser directory. It exercises the finite computation and has a demonstration host. The full application checker is implementation work.

## External input analysis

[Try the SQLite and command-line examples](examples/external/README.md). The sample data never reaches the error handler, yet the analyzer finds the exact value that needs it. Compare the original with a smaller, private batch worker and a guarded implementation for arbitrary future values. The proof of reachability and the size report cover separate questions.

```sh
node tools/specialize.mjs --sqlite examples/external/offsets.sqlite
node tools/specialize.mjs --mode batch --arg 1024
node tools/specialize.mjs --mode guarded --arg 1024 --probe 2049
```

## Start here

| Reader | First action |
|---|---|
| Project lead | Read [the decision record](decisions.md) and [the milestone gates](implementation.md). |
| Agent coordinator | Read [the agent instructions](WORKERS.md). Dispatch the four initial tasks using [the task graph](tasks.json). |
| Compiler and proof teams | Compare [the exact ISA](spec/02-um16.md), [wire schema](interfaces/um1.schema.json) and [public example](examples/split/README.md). |
| Independent reviewers | Reserve unseen objectives before generation. Review [the acceptance cases](acceptance.json) and [release policy](spec/05-coverage.md). |
| Performance team | Freeze the benchmark cells in [the assembly comparison protocol](spec/08-performance.md) before tuning on separate workloads. |

## Run the design checks

Use Node.js 24 with its built-in SQLite module on the pristine design directory. No third-party packages or network access are required. Run the following in the directory containing this file.

```sh
node tools/check.mjs
node tools/dispatch.mjs ready
node tools/dispatch.mjs brief checker-core
node tools/dispatch.mjs waves
```

The first command checks the package manifest, local links, task dependencies, requirement IDs and example schemas. It runs the instruction vectors, exhaustively checks the split function, tests six deliberate defects, regenerates five stage summaries, runs the statistical calculator on synthetic controls and checks the external-input prototype. It also executes the proof, systems, web, native, exchange, generation and publication regressions in chapters 12 through 18. The other commands print ready work, an individual agent brief, and possible parallel waves. To plan after two approved tasks, run `node tools/dispatch.mjs ready platform wire`. These commands do not start agents, grant access or issue certificates.

Keep new files outside the design directory. Its integrity manifest covers all design files except the manifest itself. It detects accidental changes and supplies no independent assertion of authorship.

## Design map

| Chapter | Implementation decision |
|---|---|
| [01 · Intent and AI](spec/01-intent-and-ai.md) | Preserve the objective, isolate independent interpretations, stop on ambiguity and select AI representation experimentally. |
| [02 · Reference machine](spec/02-um16.md) | Define the first complete, finite language profile with 16 opcodes and a byte-exact executable format. |
| [03 · Systems](spec/03-systems.md) | Add typed blocks, low-level arithmetic, physical addressing, explicit effects, permissions, concurrency and devices. |
| [04 · Proof and evidence](spec/04-proof-and-evidence.md) | Check complete finite derivations, then extend to symbolic proofs, resource transfer and infinite behavior. |
| [05 · Coverage](spec/05-coverage.md) | Require executed outcomes, exhaustive path evidence and explicit accounting for unreachable branches at each applicable stage. |
| [06 · Targets](spec/06-targets.md) | Preserve logical traces across RISC-V, x86-64, ARM64, GPU and circuit refinements. Scope physical claims to validated models. |
| [07 · Interfaces](spec/07-protocol.md) | Connect records, deterministic replay, diagnostics and atomic publication. |
| [08 · Comparison with assembly](spec/08-performance.md) | Test one implementation for simultaneous gains in time, joules and peak memory. Include ties and failures. |
| [09 · Optimization](spec/09-optimization.md) | Explore algorithms, instructions and layouts under equivalence constraints. Recheck every finalist. |
| [10 · External inputs](spec/10-external-inputs.md) | Distinguish sampled data, enforced domains and universally dead code. Generate checked variants and actionable removal reports. |
| [11 · Browser applications](spec/11-browser.md) | Lower UM16 to WebAssembly, then verify reactive apps, the generated browser adapter and the exact bundle. |
| [12 · Proof kernel](spec/12-proof-kernel.md) | Check typed derivations, roots, permissions, induction and fair progress. |
| [13 · Systems format](spec/13-systems-format.md) | Read and validate UM-S types, effects, resources and block code. |
| [14 · Web format](spec/14-web-format.md) | Decode browser app sources, event transitions, mailbox records, packages and verdicts. |
| [15 · Machine refinement](spec/15-lowering.md) | Bind real machine bytes to exact models, entry and exit conditions, maps and tests. |
| [16 · M1 exchange](spec/16-m1-exchange.md) | Reconstruct the public end-to-end wire example, including a deliberate refusal. |
| [17 · Agent jobs and synthesis](spec/17-generation.md) | Connect proposal generators and implement direct translation with bounded repair. |
| [18 · Publication](spec/18-packages.md) | Check complete packages, external data variants, private scoring, installation and bootstrap. |

[Memory examples](memory-proposal.md) cover automatic guards, access transfer, optional memory services and fault-sensitive ownership. The [workstream map](workstreams.json) identifies the eleven teams responsible for integration. The 46 work orders assign all 80 acceptance cases. A case describes a required test. Its presence does not imply that the future system has passed it.

## What counts as a first success

1. A previously unseen, unambiguous human objective within the finite profile reaches an independently checked release without a person writing or editing its contract, implementation, proofs or tests.
2. The checker establishes each required observation for all 65,536 inputs and all five applicable execution stages. The exact final bytes and evidence can be replayed offline. Separate ambiguous and contradictory objectives stop as required.
3. An independent evaluator checks the result against a withheld answer key. Neither the public example nor a cached solution can satisfy this milestone.

The trusted boundary includes the formal semantics, proof checker, subject and obligation decoding, evidence replay and publication control. Intent alignment remains a separate judgment. Native verification, physical benchmarking and empirical selection of the best AI representation each require their own later evidence.

## How to interpret a performance result

The goal is to outperform expert handwritten assembly on the same useful work. The baseline author can reproduce the compiler's instruction stream, so there is no universal strict speed, energy or memory guarantee. A three-way win applies only to named implementations, workloads, hardware and measured conditions. A failed performance target stays visible even when the program is correct.
