# Trame 1.4 language guide

**Start with the exact portable behavior.** One reviewed objective can have several implementation targets. A frozen program fixes its logical steps. A target may use different physical instructions only with evidence for all required observations. The same Trame source, environment choices and inputs drive the comparison. The compiler must never reduce the user's input domain in order to succeed.

## Choose a source profile

The suffix is `.trame`. The top-level format tag selects the reader. Reject unknown versions and profile mismatches before interpreting any program. Initial sources are UTF-8 JSON with typed arrays. An AI can propose a different internal representation under the controlled [representation study](spec/01-intent-and-ai.md). Preserve source identity and all observable semantics through each conversion.

| Root record | Expresses | Runnable example or reference |
|---|---|---|
| `um.program/1` with UM16 | An acyclic function over one u16, 16 registers and 1–64 instructions. Returns three u16 words. | [split.trame](examples/split/split.trame) uses the [machine](spec/02-um16.md). The bundled VM and Wasm emitter implement this profile as prototypes. |
| `trame.systems/1` with UM-S | Typed blocks, loops, mutable storage, effect contracts, task and device rights. | [put.trame](examples/systems/put.trame) illustrates [systems semantics](spec/03-systems.md) in the [exact interchange form](spec/13-systems-format.md). The included test interprets the guarded-write subset. |
| `trame.web-app/1` with web-app/1 | Reactive rules or linked UM-S functions, events, accessible nodes, effects, drawing, memory grants and progress. | [palette.trame](examples/web/palette.trame) exercises [browser semantics](spec/11-browser.md) and [the web interface](spec/14-web-format.md). The validator replays its events. Full W2 code generation is future work. |

W1, RV64I, x86-64 and AArch64 reuse a frozen portable source. They are target profiles. A native instruction encoding pin constrains the implementation for its named processor only. It never becomes an implicit opcode on another machine. Reject a pin that contradicts the required behavior and explain the first conflict. Report an unsupported combination when a required model is missing.

### Follow one decision end to end

For the public split program, 2048 is a valid split and 2049 is an error. At 2048 the expected triple is (0,2048,0) in six ticks. At 2049 it is (1,0,0) in five. The only possible return paths account for 2,049 and 63,487 input values. The [full exchange](spec/16-m1-exchange.md) binds the public objective, two translations, challenge log, contract, code, five replays, request and rejected publication verdict. The [native fixture](fixtures/lowering.json) tests both a physical branch and a masked computation. Logical time still differs by one tick even if physical instruction counts do not.

The independent systems example intentionally uses a different boundary. Writing one byte at offset 2048 into a 2048-byte allocation is out of bounds. A developer who generalizes the split predicate to stores will fail the [guard regression](examples/systems/traces.json).

## Normative interfaces

| Question | Authority |
|---|---|
| Who can decide meaning? | [Decisions](decisions.md) and [intent alignment](spec/01-intent-and-ai.md). The original human owns ambiguities and any weakening. |
| How do agents exchange work? | [Jobs and generation](spec/17-generation.md), [M1 records](spec/07-protocol.md) and the [schema](interfaces/um1.schema.json). |
| Why is a memory operation legal? | [UM-S](spec/03-systems.md), [permission cases](memory-proposal.md), [evidence rules](spec/04-proof-and-evidence.md) and [kernel](spec/12-proof-kernel.md). Borrowing analysis is one source of checked proof terms. |
| Can this branch ship? | [Coverage](spec/05-coverage.md). Each feasible branch needs concrete execution, each path needs exhaustive evidence, and a globally dead outcome requires repair. An unknown remains open. |
| Can data justify code removal? | [External scope](spec/10-external-inputs.md) and [publication](spec/18-packages.md). Observations alone cannot justify general deletion. |
| What does a target claim establish? | [Target models](spec/06-targets.md), [lowering and exact assets](spec/15-lowering.md), [browser records](interfaces/web.schema.json) and the [package contract](spec/18-packages.md). |
| How is efficiency established? | [Benchmark protocol](spec/08-performance.md) and [search](spec/09-optimization.md). Compare one sealed implementation on elapsed time, joules and peak memory against each named tuned baseline. A tie cannot count as a three-way win. |

Chapters 01–11 establish requirements and semantics. Chapters 12–18 fix narrower byte, proof, agent and publication interfaces. A binding can decline an unsupported feature. It cannot change a guarantee. A contradictory objective stops that run. If two normative rules conflict, record the smallest conflicting example, leave the affected claim unresolved and request a ruling only where a genuine human decision is needed. A fixture or implementation cannot overrule the semantics. Later editions preserve prior approved contract versions and replay identities.

## Trust boundaries

The compiler and search agents propose. The checker independently reconstructs semantics, obligations, coverage and proofs from the exact artifacts. A separate publisher verifies current authorization. Authenticated intake and an admissible environment are external premises. A proof of the formal behavior cannot prove that the formalization captured every human intention. Model execution alone cannot validate unobserved board behavior. Report these limitations with their precise scope.

```mermaid
flowchart TD
    Input[Authenticated objective] --> A[Author]
    Input --> B[Blind critic]
    A --> Align{Agreement and clarity}
    B --> Align
    Align -->|Ambiguity| Human[Human clarification]
    Human --> Input
    Align -->|Conflict| Stop[Stop with witness]
    Align -->|Aligned| P[Private synthesis]
    P --> V[Independent replay]
    P --> C[Independent challenge]
    V --> D{All obligations closed}
    C --> D
    D -->|Repairable within budget| P
    D -->|Open| Hold[Withhold output]
    D -->|Yes| R{Trial required}
    R -->|Yes| T[Private scoring and controls]
    T -->|Fail| Hold
    T -->|Pass| Admit[Check admission]
    R -->|No| Admit
    Admit -->|Authorized| Release[Atomic local publication]
    Admit -->|Denied| Hold
```

## Implementation sequence

Start with [the plan](implementation.md). Read individual [tasks](tasks.json) in integration dependency order. [Team responsibilities](workstreams.json) guide delegation. [Acceptance](acceptance.json) defines the expected outcome and `closeBy` owner for each case. Components can exercise one part of a case early. The owner must close the entire observation before accepting that task. A synthetic replay does not count as a real isolated blind trial.

- **M1** goes from authenticated human intent to the independently checked UM16 virtual executable.
- **M1+**, **M2** and **W1** use that baseline for external specialization, CPU refinements and browser computation.
- **M3** adds systems semantics, services, borrowing proofs, devices and concurrency. The **W2** browser application track can integrate once its declared proof and state dependencies are ready.
- **M4** covers GPU and physical extensions and the support audit. **M5** pursues a compiler written in Trame and an independent bootstrap audit once its own prerequisites are met.
- Independent experiments may use fixtures before those gates. The outer session handbook gives the provisional procedure. The shipped progress ledger contains no accepted implementation work.

Run `node tools/check.mjs` here in the design directory. It exercises design examples, negative controls and graph consistency offline. Run the outer kit check to include the WebAssembly emitter, browser demo, Rust starters and restart tests. These exercises do not execute the 80 production acceptance cases or install a release.
