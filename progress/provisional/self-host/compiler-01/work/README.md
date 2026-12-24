# tramec development draft

This branch holds provisional work for [Decision 0009](../../../../0009-self-hosting.md).
At [d1b591df](https://github.com/Ryd-rb/Trame/commit/d1b591df81354a4a41ee9f6017d854152cb6c901)
the Windows x64 compiler built itself from all 250 original modules.
The separate source interpreter and the temporary Rust bridge each
produced a starting compiler. On each route the native compiler rebuilt
itself three times and replayed the result. All eleven files matched in
every directory. The independent development verifier checked each
translation against the original inputs and compared every completed
instruction during self-build. See [checkpoint 36](../checkpoint-0036.json)
for the first self-build and [checkpoint 41](../checkpoint-0041.json)
for both complete chains, native application packages and the installed
compiler rebuilding itself.

**Keep this draft out of production.** C0 and C2 built the same freight
and GPU scan packages. All six shaders passed validation and all eight
positive probes ran on a physical GPU. The six negative cases produced
the expected fault numbers on the wrong stream and in the wrong format.
The diagnostic changes still need a full rerun. Matching compiler bytes
alone cannot establish correctness or satisfy the release gates.

## Source guide

The [command and dependency inventory](COMMANDS.md) links the old entry
points to their implementations and controls. Start with the
[reconstruction campaign](../../../../../bootstrap/verify/README.md) for
the independent source bootstrap and the [installed guide](../../../../../bootstrap/verify/INSTALLED.md)
for standalone application export.

* [driver.trame](driver.trame) is the pure compiler entry. It links original
  modules and lowers the portable words. [shell.trame](shell.trame) handles
  file operations, dispatch and replay. [TARGET.md](TARGET.md) specifies
  the development interfaces, byte layouts and evidence.
* [The portable encoder](../../encoder-01/work/INTERFACE.md) supplies the
  existing reader, linker, emitter and source locations. [origins.trame](origins.trame)
  records the corresponding original spans.
* [native.trame](native.trame), [lower.trame](lower.trame) and
  [pe.trame](pe.trame) implement the Windows x64 path.
  [finite.trame](finite.trame) drives UM16 and its target selection.
* [graph.trame](graph.trame) binds systems source. [systems.trame](systems.trame)
  builds the monitored target. [scheduled.trame](scheduled.trame) contains
  the primitives for scheduled execution.
* [source.trame](source.trame), [kernel.trame](kernel.trame),
  [graphics.trame](graphics.trame) and [application.trame](application.trame)
  cover revision 2, CPU kernels, shaders and applications.
  [player.trame](player.trame) supplies the application runtime.
* [Stage zero](../../../../../bootstrap/portable/examples/stage0.rs)
  is the temporary Rust bridge. [Recovery](../../../../../bootstrap/recovery/)
  is a separately authored development interpreter and verifier.

[Checkpoints](../) record implementation boundaries and outstanding work.
The independent checks, pinned inputs, generation comparison and clean
environment reconstruction must all be completed before acceptance.


## Browser sources

Use [web_build.trame](web_build.trame) for the finite rule and pinned
module paths. The browser compiler emits the Wasm module and its sealed
page and adapter. The [toggle](cases/web/toggle.trame) case uses two
simultaneous state writes. The [clicks](cases/web/clicks-app.trame) case
binds [five hooks](cases/web/clicks.trame) with a static bit, helper call,
copy loop and accessible text output. The second build needs
`--module PATH` after the output directory. Both use `--target web-app/1`.
Replay consumes the exact source snapshot and its positive partition.

## Compiler and protected command

The [compiler manifest](../../../../../compiler.trc) orders the original
source modules. The last module supplies the pure entry. The separate
[client manifest](../../../../../client.trc) selects the protected command
and initially grants no service. They share the original reader,
[compact tree](compact_tree.trame), [digest](sha.trame) and byte writers.

The development compiler accepts `build compiler.trc --target windows-x64
--out NEW` and `build client.trc --target client/1 --out NEW`. Both write
an eleven-member package. The protected command has its own entry
[cl_main](client_main.trame), [argument decoder](client_argv.trame),
[invocation rules](client_args.trame), [installation checks](client_identity.trame),
[bounded process transport](client_process.trame) and
[reply validation](client_shape.trame). Its only installed service is the
one fixed in an externally approved descriptor. A development client cannot
stand in for the protected service. No live service was selected here.

The manifests on the draft branch track implementation edits. Refresh
source and partition identities when changing a client dependency and the
player identity when changing the runtime. An accepted generation requires
a separate freeze, independent checks and exact replay.

## Earlier compiler experiments

[stage_build.trame](stage_build.trame) retains the monitored fragment and
scalar compiler experiments. Each successor consumes the preceding code
bytes in the checked monitor. The raw `code.bin` contains service traps.
Never launch it directly. The [seed campaign](../../../../../bootstrap/verify/seed.ps1)
uses the retained original sources, fixed layout and evidence, with the
actual last compiler output passed back through `--image`. This remains
separate from building and running a standalone Windows program.

For RV64I selection, [rv_build.trame](rv_build.trame) uses the original
Trame selector and powers pass. [Public request controls](../../../../../bootstrap/verify/rv64.ps1)
bind the subjects for separate full-domain checks.

## Workload-guided surface builds

The player can collect exact counts for CPU branches without a timer,
a compiler plugin or a separate profile merger. Choose 1 to 16 runs.
The [feedback contract](TARGET.md#device-root-and-surface-feedback)
specifies the numeric fields and limits. Use `--train RUNS.trc` after
the usual surface output arguments to build a counter-instrumented
program. Have that product independently checked against its original
directory and installed player before executing its sole command
`--train`. Save stdout as a binary file. A second surface build with
`--tune FEEDBACK.trc` consumes those exact bytes. Independently check
the new product too, run its `--train` command to compare every sum
and require the normal application replays before export.

[feedback.trame](feedback.trame) binds the source and length table.
[feedback_layout.trame](feedback_layout.trame) assigns the original
logical branches to their counters. [transfer.trame](transfer.trame)
places the more frequent arm first. The resulting program uses the
same baseline x64 instruction set. No latency gain is assumed.
Device builds also accept `--unit NAME` for a file other than main.trame.
