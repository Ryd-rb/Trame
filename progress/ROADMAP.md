# Trame · Progress and roadmap

[Public README](../.github/README.md) · [Examples](../examples/README.md) · [Library roadmap](STDLIB.md) · [Development guide](../DEVELOPMENT.md)

**Development preview · January 2027.** Trame can rebuild its compiler and produce checked local programs on Windows x64. The current engineering priority is native runtime performance. The separate trial for an independently approved executable from a fresh human objective is still blocked.

## What works today

| Area | Evidence | Limit |
| --- | --- | --- |
| Finite programs | [Split](../examples/split.trame) has a [40-byte UM16 image](../implementation/wire/vectors/expected.trc) and a [130-byte WebAssembly module](provisional/wasm/module-03/work/results/binary.wasm). Its [replay](provisional/wasm/module-03/work/results/split-replay.trc) covers both paths over 65,536 inputs. | Public test case, not an unseen objective or a general WebAssembly release. |
| Self-hosting | The [compiler](provisional/self-host/compiler-01/work/README.md) is written in Trame. The [paired reconstruction](provisional/self-host/compiler-01/checkpoint-0043.json) checked successive builds and compared two chains. | Evidence for that revision. Matching builds do not prove the compiler correct. [Rebuilding](../bootstrap/verify/README.md) requires externally verified startup tools. |
| Local applications | The [development kit](../bootstrap/verify/DEVELOPMENT-KIT.md) builds Windows x64 programs, kernels and surface applications. See the [clock](../bootstrap/surface/sample/main.trame) and [device scan](../bootstrap/surface/compute/main.trame). | Both graphical examples require [Vulkan 1.3](../bootstrap/gpu/COMPUTE.md). Development output has no release approval. |
| Standard library | [Collections, codecs, text and arithmetic](../stdlib/README.md) operate on caller-provided data and storage. | Parsing a path or a network frame does not grant filesystem or network access. [Coverage and gaps](STDLIB.md). |

## Engineering priorities

1. **Measure and improve Windows x64 runtime.** In the [last published collections comparison](../benchmarks/collections/results/immediate-z2/README.md), Rust was faster on all 99 rows. The median Trame/Rust elapsed-time ratio was 48.9× (49.4× on repeat). The separate `perf/win64-parity` development branch describes a 110-workload matrix in cold and resident modes. Its Rust and LLVM controls are not timings. The goal is for the same verified candidate to match or beat both controls in every registered comparison.
2. **After parity, shorten the edit loop.** Extend [incremental builds](../bootstrap/verify/RECONSTRUCTION.md#incremental-project-builds) to select affected tests from a 100,000-test project. Check selections against full runs and broaden them when dependencies are uncertain. Final verification still runs in full.
3. **Then expand language and tooling support.** The [SDK](../sdk/TESTING.md) supports source tests now. Planned work includes broader property testing, effect checks, borrowed views, scoped concurrency and native/browser UI work. The [capability audit](RUST-PARITY.md#roadmap) and [library plan](STDLIB.md#implementation-order-and-gates) describe proposed milestones, not supported features.

**Paused:** [Linux x86-64 and AArch64 cross-compilation](CROSS-COMPILATION.md). The [last checkpoint](provisional/self-host/compiler-01/checkpoint-0091.json) distinguishes producer-side work from target qualification.

## What blocks a release?

The [implementation journal](events/) records **14 accepted work orders out of 46** through [event 197](events/00000197/event.json). Acceptance of a tool, even the [release component](events/00000194/event.json), does not authorize a program.

The first live milestone needs an authenticated objective, isolated author and critic, independently held answers and a one-shot scorer. The [trial](../handbook/TRIAL.md) must also stop correctly on ambiguous and contradictory objectives. The [protected client](../bootstrap/verify/INSTALLED.md) has no configured service and exits 5. A local development build cannot replace it.

The [formal milestone order](../design/implementation.md) and [task dependencies](../design/tasks.json) remain separate from the performance experiments. For current ownership and review state, use the [coordinator](../DEVELOPMENT.md#resume). The original handoff in this folder's `README.md` describes the initial kit, not today's status.
