# Luna application trial: six fresh agents, 32,000-token window

Two rounds of three independent `gpt-6-luna` sessions, medium effort,
2027-01-02. The user message contained only the Trame repository URL
and an application task. The SDK was not published. Read tools served a
frozen local selection of application-facing repository files, including
the GitHub landing page, not a live clone. No inherited conversation,
source hints, test answers or intervention during the run. The tasks
were synthetic Windows x64 applications with reusable functions and
no-input executable self-tests, not deployed services or interactive UIs.

## Measured results

| Application | Peak before / after | Builds before / after | Calls before / after | Final self-tests before / after |
|---|---:|---:|---:|---:|
| Parking: midnight splits, daily caps, membership rounding | 6,175 / 4,222 | 1 / 1 | 14 / 10 | 18 / 19 |
| Irrigation: generated weather, weekends, pump lockout | 7,735 / 8,803 | 3 / 3 | 20 / 17 | 14 / 16 |
| Dispatch: bounded carton optimization, fees, tie breaks | 10,780 / 10,664 | 4 / 6 | 26 / 29 | 15 / 15 |

Each agent initiated its own source writes, checked builds, repairs and
runs through typed tools. All six final executables exited zero. Builds
include diagnostic probes and references. Zero exit does **not** establish
coverage. For example, the first dispatch suite used adjacent order sizes
that required the same number of cartons. The second explicitly tested
the change in group fee. The second pump suite compared a full year
against a second implementation but omitted the explicit start threshold
pair. Test independence was not established by agent claims.

A separate worker derived 32 vectors per application before seeing any
candidate, using two calculations. The lead retained each final function
and appended a separate entry for those checks in a fresh source copy.
All 192 comparisons passed in six separately checked builds. These were
not the original executable bytes. No minimum-cost ties occurred in the
dispatch reference search; outputs alone cannot verify tie resolution.
This is engineering evidence, not an isolated trial or release approval.

## Budget and setup

Codex CLI 0.180.0-alpha.5.1 app-server, ephemeral isolated dynamic tools,
`model_context_window=32000`. The client reported 30,400 usable tokens
at every sample. Peaks are the largest per-request totals including output,
not a model's estimate. The harness rejected a larger window, over-budget
usage or compaction and interrupted above 27,000 as a reserve. No trial
hit the reserve or compacted. Total traffic across repeated requests
(including cached inputs, completions, tools and retries) was 301,754
before and 287,592 after. This is not the active context size or cost.

The shell preflight could not launch in the Windows sandbox. Both rounds
therefore used the same narrow operations: browse/search local files,
query the SDK, save source, build with the separately verified development
kit (report `9c82ad09`), run a successful immutable product by ID. No
general shell, model-written commands, network or embedded solutions.
One lookup page was 3,200 characters, not tokens. Each session allowed
12 builds and 420 seconds. Use fresh sessions and new tasks for future
testing. One run per cell does not establish a general improvement.

## Changes informed by failures

- Before: SDK 1.0. Agents looked at legacy guidance, confused console
  applications with graphics, tried a nonexistent card and wrote a signed
  literal as `-1`. The first rejection exposed mostly launcher noise.
- After: SDK 1.1 development snapshot. Shorter discovery path for Windows
  programs, self-test card, explicit `neg 1` and first diagnostic hints.
  On rejection the adapter also supplied SDK output for the compiler's
  compact diagnostic. Dispatch still needed more builds, not fewer.
- Follow-up: an agent skipped unread cards with `--seen`, omitted the
  empty constants field and another used `else`. Updated usage, syntax and
  guidance for codes 162/163. Replayed real failures rather than attributing
  these final changes to the earlier agent scores.
