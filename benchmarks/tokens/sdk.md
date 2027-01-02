# Trame AI SDK 1: first cold-start pilot

These are historical SDK 1.0 measurements. For the configured 32k window,
agent builds and application checks see the [Luna application trial](luna-apps.md).

Six fresh GPT-6 Luna agents (`gpt-6-luna`, default effort), one per task
per condition. No inherited conversation. Each got the public repository
URL, a task, read-only scope, an instruction to aim below 32k and to
report the context counter at start and finish, discovery path and
blockers. No direct hint to look for an SDK. Before: Git objects at
`cb94f8b7` (a local baseline, not part of public main). After: the local working tree with the [router](../../sdk/SKILL.md)
and entry links. No upload or live GitHub test. The after tree also had
other pending documentation edits; this is not a controlled attribution
to any one change.

| Task | Before: context delta | With SDK: context delta | Follow-up by lead |
|---|---:|---:|---|
| Write a Windows loop with two divisibility conditions | 33,113 | 3,127 | Both candidate programs built and exited 108. |
| Repair eager division by zero without hiding checked faults | 17,071 | 7,097 | Both repairs built and exited 42. |
| Write a UM16 interval splitter and account for all ticks | 5,704 | 6,097 | Baseline supplied obsolete JSON; SDK returned current source. |

The CPU agents initially could not identify a usable Windows build
route; one cited a missing Cargo manifest. The finite agent followed
the frozen archive. All three new agents reported finding the router
after startup and used the relevant cards. They found the current
development or trace route without being given a tool path. On UM16,
**more** context produced usable source. All three SDK answers fit the
requested *observed* budget.

The agents did not have to run binaries. The lead used a checked Windows
development installation (external report `9c82ad09`) to run the four
CPU candidates, including the first baseline's intermediate source.
For UM16, the lead compared the SDK source table against the objective
at all 65,536 inputs: 6 ticks below 100, 9 in 100..500, 8 above 500.
This does not check compiled UM16 bytes or prove that models can
independently complete a verification run.

## Historical SDK 1.0 input sizes

These are measurements of the cards at the time of the pilot. Running
the commands below on a later SDK measures that version instead.

With the [isolated tools](../../sdk/README.md), run
`trame-ai --tokens 8192 VOCAB load CARD ...`. Counts are ordinary
`o200k_base` tokens over the exact stdout pack (including separators).
Use `ai-cases.exe VOCAB` for individual cards. This uses the
[pinned ASCII vocabulary](README.md), not an estimate from bytes.

| Cards | Tokens |
|---|---:|
| cpu loops build | 1,457 |
| cpu arrays debug | 1,447 |
| systems library effects | 1,855 |
| um16 contracts trace | 1,699 |
| app graphics compute | 1,772 |
| cpu loops arithmetic build debug verify | 2,766 |

These are separate measurements. The first table uses reported changes
in available context, not a tokenizer, hard 32k cap, full traffic count
or cost measurement. The last sample precedes the final answer. The
second table excludes the router, task, tools, answers and retries.
A larger window was available. No assumption about model pretraining,
statistical reliability or release readiness follows. Future trials
should use new task families and genuinely bounded, isolated sessions.
