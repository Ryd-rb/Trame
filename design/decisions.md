# Decision record

IDs identify obligations across the design. Round numbers refer to the design conversation. **Selected** records direct human choices. **Delegated** records an engineering choice made in an area the human explicitly delegated. Round 9 grants engineering discretion unless requirements genuinely conflict. Future revisions preserve these distinctions.

## Project identity

The chosen language is **Trame**, its compiler is **tramec**, the source suffix is **.trame** and the virtual machine family is **TrameVM**. Preserve the existing UM16 and UM-S technical profile IDs. The implementation team can settle engineering details consistent with these decisions. Record changes and their evidence without rewriting a frozen run.

## Selected

| ID | Round | Requirement |
|---|---|---|
| INT-01 | 6–7 | The human supplies an objective in natural language. Development is autonomous once its meaning is clear. Any ambiguity requires a human answer. The agent may document interpretations as questions but cannot silently select one. |
| INT-02 | 6–7 | A weaker guarantee always requires a new specification version and a new human objective. Assigning a fresh version number alone grants no permission. |
| INT-03 | 7 | Stop on a contradictory or impossible objective. Give a mathematical explanation where possible. Failed proof search establishes neither contradiction nor impossibility. |
| INT-04 | 6 | Use independent adversarial AI review. Choose additional challenge methods according to effectiveness and cost. No review can waive a mandatory check. |
| AI-01 | 1–2 | AI is the exclusive programmer. Human readability is optional for the native representation. Choose the representation empirically for AI reliability. The project still needs understandable questions and explanations for the human. |
| MACH-01 | 1–2 | Use one universal machine semantics with optional target-specific refinements. Support mathematical state transformations, explicit registers and instructions, exact encodings, scheduling and execution units, microcode where exposed, and digital circuits and clocks. |
| MACH-02 | 1–3 | Preserve the same portable source. Support automatic target-specific optimization and prove logical equivalence. Compare results, memory contents and layout where supported, access patterns, ordered I/O, errors, exceptions, termination and logical clock behavior. |
| MACH-03 | 2–3 | Use a universal logical clock. Report physical timing and energy differences, including missed physical bounds. These differences alone do not reject a logically equivalent implementation. A changed observable result still needs to satisfy MACH-02. |
| MACH-04 | 3 | Model registers, instructions, memory hierarchy, caches, addressing, pipelines, prediction, switching, delays, power, energy, thermal effects, faults, bit flips, devices, probabilistic and quantum hardware. Require explicit scope, validation and uncertainty for each hardware revision under chapters 06 and 15. |
| SAFE-01 | Initial, refined in 8A | Integrate formal verification and proof checking into the language. Implement borrow checking as automated proof generation under SAFE-02. |
| SAFE-02 | 8A | General formal verification decides memory safety. Automated borrowing analysis is an optimization for proving routine obligations. Its failure to find evidence cannot veto a checked proof of the same obligations. Its success cannot waive proof checking. |
| COV-01 | 4–5 | Require concrete tests for every feasible branch. Require exhaustive feasible-path coverage through any combination of verified methods. Proof coverage of paths must be distinguishable from measured execution. |
| COV-02 | 4–5 | Apply coverage to the universal program, before and after optimization, target refinements, final machine code, circuit control transitions, errors, recovery and simulated faults. Every applicable stage must be accounted for. |
| COV-03 | 4 | Reject a provably unreachable branch until removed. No exclusion flag or vacuous proof may turn that branch into an executed one. |
| LIVE-01 | 5 | For unbounded execution, establish safety of every reachable state, exclusion of reachable deadlocks, eventual completion of required operations under declared assumptions, and the temporal specification on every infinite trace. Retain concrete branch tests. |
| AIM-01 | 9 | The first milestone must demonstrate autonomous translation of natural-language objectives to certified executables. |
| AIM-02 | 9 | Prioritize a purpose-built reference machine, RISC-V, x86-64, ARM64 and GPUs. Choose their sequence to maximize diagnostic value. |
| PERF-01 | 9 | Seek faster execution, lower energy consumption and smaller memory footprints than hand-written assembly. Report each comparison honestly, including trade-offs and losses. |
| DATA-01 | 10 | Analyze supplied database and command-line data to identify unreachable code, suggest removals and optimize eligible binary variants. |
| WEB-01 | 11 | Support building interactive applications that render in a web browser. |

## Delegated engineering choices

| ID | Round | Decision |
|---|---|---|
| MEM-01 | 8B | The compiler may generate runtime checks when it proves the resulting program implements the specified behavior on every outcome. The check must protect the actual use. Honor all applicable coverage and cost rules. Never invent an error policy. |
| MEM-02 | 8B | Access to a region may transfer as soon as the verifier establishes the necessary ordering, the end of conflicting access, and valid rights for the recipient. Thread termination is unnecessary. Freeing the allocation needs a separate proof covering the entire allocation. |
| MEM-03 | 8B | The core requires no memory-management runtime. Bare-metal programs must be able to run using caller-provided or static storage alone. Any additional memory services are explicit, optional dependencies subject to verification. |
| FAULT-01 | 5 | Record normal and fault evidence separately. A fault-only branch needs a declared, applicable fault model, checked reachability under that model and a replayable injection test. Determine global unreachability over the permitted executions. A forced jump into an alarm does not demonstrate a modeled hardware fault. |
| COST-01 | 5 | Aim to reduce overhead with dependency-aware proof reuse, compositional verification, symbolic methods, generated test cases and parallel checking. Remove verification-only work after establishing observable behavior is preserved. No cost reduction relaxes coverage. |
| BOOT-01 | 9 | UM16 is the finite first milestone. Use a fresh held-out objective, two stop controls and independent replay alongside public examples. Never ship a candidate before certification. |
| SYS-01 | 9 | Use UM-S typed blocks, dyadic permission shares, explicit device grants and a sequentially consistent source model for atomics. Adopt one tick per completed logical instruction or external transition. |
| TRUST-01 | 9 | Bind an independent checker to exact inputs and stage subjects. Require exhaustive M1 finite replay. Symbolic profiles use checked derivations and mandatory concrete branch witnesses. |
| PERF-02 | 9 | Apply the preregistered paired three-metric comparison in chapter 08. Performance failures are reported separately from functional certification. |
| DATA-02 | 10 | Observations guide analysis only. A restricted body must consume the exact captured input or run under a checked guard with complete fallback. Preserve full source obligations, logical traces, per-domain evidence, coverage and invalidation. |
| DATA-03 | 10 | Source deletion requires a global proof. Include scope, counterexamples and separate worker and total size accounting. Never silently narrow the general objective. |
| WEB-02 | 11 | W1 compiles the original UM16 source into a restricted WebAssembly module. Independently validate the bytes, results, control traces and time on the entire input domain. Preserve the old M1 protocol. |
| WEB-03 | 11 | W2 models interactive applications using UM-S event transitions, explicit browser capabilities and generated DOM and Canvas 2D bindings. Verify the complete bundle against its browser model. Distinguish logical effects, engine tests and native evidence. |

## Design resolutions

| Earlier question | Resolution | Verification owner |
|---|---|---|
| Q-MEM | [Memory rules](memory-proposal.md) and [UM-S](spec/03-systems.md) govern guards, ownership, allocation and device access. | memory |
| Q-SEM | [UM16](spec/02-um16.md) defines ticks. UM-S fixes event traces and schedules. [Target models](spec/06-targets.md) handle physical, probabilistic and quantum observations. | machine |
| Q-PROOF | [Kernel rules and trusted components](spec/04-proof-and-evidence.md) distinguish contradiction, failure and unknown. | proof |
| Q-GATE | [Private candidate testing](spec/05-coverage.md) and the [binding protocol](spec/07-protocol.md) withhold export until verification succeeds. | delivery |
| Q-REP | [The experiment](spec/01-intent-and-ai.md) chooses the AI representation. JSON tuples are the provisional reproducible transport. | experiments |
| Q-BOOT | [Implementation plan](implementation.md) gives target order, tooling, milestones and gates. | review |
| Q-WEB | [Browser profiles](spec/11-browser.md) separate finite computation, reactive application behavior and physical rendering claims. | browser, proof and delivery |

The [external input chapter](spec/10-external-inputs.md) defines the three execution policies. These additions preserve the original general-domain certification rules.

## Revision 1.4

The [language guide](GUIDE.md) binds the implementation choices in chapters 12 through 18 to the earlier requirements. They are delegated engineering decisions. These additions supply concrete formats and tests for the existing requirements. No example has authority to replace an objective or narrow a guarantee. A language design version and a human program contract revision have independent histories.

## Empirical questions

Representation reliability, performance against independent assembly baselines, calibration of physical models and the scaling of symbolic proofs require actual experiments. Treat these as measurements to collect. A design document supplies none of those results. Lack of a model or proof blocks that scope, without weakening the objective or implying impossibility.
