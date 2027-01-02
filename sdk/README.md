# Trame AI SDK / 1.2

**[Open the task router](SKILL.md)**. The portable SDK consists of that file,
the adjacent `cards/` directory and this guide. Start with one card. No service,
model, compiler or whole-repository index is required to read it. Keep links to
the matching checkout for the sources cited in the cards. An agent can
also use this folder as a skill. Don't load this manual for an ordinary
programming task.

## Install the skill

The portable skill lives here in **`sdk/`**, not in the repository's
`.agents/skills/trame` shortcut. From a reviewed checkout, copy the five
items below to a **new** skill folder named `trame-sdk`. Markdown and the
examples work offline on any platform. The source checkout does not ship a
Windows executable. No account, PATH edits or MCP server are required.

**Codex, PowerShell 7** (run from the repository root):

```powershell
$ErrorActionPreference = 'Stop'
$to = Join-Path $HOME '.agents/skills/trame-sdk'
if (Test-Path -LiteralPath $to) { throw 'Skill already installed; review before updating' }
New-Item -ItemType Directory -Path $to | Out-Null
Copy-Item -LiteralPath sdk/SKILL.md,sdk/README.md,sdk/TESTING.md,sdk/cards,sdk/examples -Destination $to -Recurse
```

**Codex, POSIX shell** (same starting directory):

```sh
to="$HOME/.agents/skills/trame-sdk"
mkdir -p "$HOME/.agents/skills" && mkdir "$to" &&
  cp -R sdk/SKILL.md sdk/README.md sdk/TESTING.md sdk/cards sdk/examples "$to/"
```

Start a new session and invoke `$trame-sdk`. Try: "Write tests for the
sum example. What is the first overflowing bound?" Expect 65537. For a
project-local install, use that project's `.agents/skills/trame-sdk` instead.
Other Agent Skills clients can use their own skills directory. Without a
skill loader, give the agent the installed `SKILL.md` path. Do not copy
that file alone: its relative links need the cards.

To share a portable zip from a commit containing this SDK, choose a fresh
path outside the checkout and run (disable automatic line-ending
conversion for this command so the SDK subtree keeps its exact bytes):

```sh
git -c core.autocrlf=false archive --format=zip --prefix=trame-sdk/ --output=../trame-sdk.zip HEAD:sdk SKILL.md README.md TESTING.md cards examples
```

For the optional Windows tools, use the [build procedure](#build-from-a-reviewed-checkout-windows-x64)
and keep the matching reviewed `trame-ai.exe` and `api.trc` beside the
installed skill. Use the same revision for the cards and tools.

## Run the example tests

With the Windows x64 SDK, run `.\trame-ai.exe test examples --coverage`
inside the runtime folder. From the checkout with the CLI on PATH use
`trame-ai test sdk/examples --coverage`. Expect four passing groups and
two of two branch directions. Copy [sum.trame](examples/sum.trame) and
[its tests](examples/sum.test.trame) into your project to start. See the
[short testing card](cards/testing.md) and [runner reference](TESTING.md).

Codex sessions opened in this repository get the SDK pointer from
`AGENTS.override.md`. The project skill is `$trame`. Without skill support,
open [SKILL.md](SKILL.md) directly. No global installation is needed.

## Optional local CLI

Use a reviewed `trame-ai.exe` with matching `cards/` and `api.trc` beside it.
Only `test` writes failure records. No telemetry, automatic installation,
compiler invocation or release path. MCP remains read-only.

```text
trame-ai list
trame-ai load cpu selftest
trame-ai load testing
trame-ai test sdk/examples --coverage
trame-ai plan "Windows loop"
trame-ai ask "Windows loop"
trame-ai --seen "cpu loops" --bytes 3000 ask "Windows loop"
trame-ai load loops
trame-ai --tokens 2048 VOCAB load cpu arrays debug
trame-ai trace examples/split.trame 2049
trame-ai api ceil_div
trame-ai explain main.trame checks/logs/candidate-build.out
```

- `plan` returns the ordered card IDs without reading card bodies. `ask`
  loads that selection. English keywords, not a model: exact names outrank
  aliases; each distinct match adds weight. A matched detail brings its
  profile first. A named profile or source tag like `!s1` filters out other
  profiles. Use a short task, not the entire prompt (256 bytes, 32 terms).
  Use `load` to select exact names without prerequisites or guessing.
- Byte cap 12,288 by default; `--bytes N` up to 32,768. Alternatively
  `--tokens N VOCAB` uses the project's pinned ASCII o200k_base counter
  (checkout: `benchmarks/tokens/README.md`) with an existing
  vocabulary file. Maximum 8,192 ordinary output tokens. Count on stderr;
  excludes prompt, tool framing, responses and retries. Put options before
  ask/load, `--seen` first. Only skip cards already read at the same
  revision. Missing/invalid selections or exceeded limits fail without a
  partial pack. Never count stdout from a failed call.
- `api SYMBOL [SKIP]` searches the bundled standard-library headers (case
  sensitive, exact first, substring only if no exact match). Each page is
  at most 1,024 bytes. Follow `next:` for more. These are navigation hints:
  the catalog includes internal helpers. Check the source, contract and
  availability in your revision before use. The generated index includes
  source digests, not bodies. Rebuild it on changes.
- `explain SOURCE DIAGNOSTIC` is CLI-only. Supply the original single
  `!k2` file and its matching compact `trame.local/1` rejection. For code
  161 or 163 the tool uses the reported value as a possible byte offset
  and shows a bounded excerpt. For 162 it checks for missing module
  fields. These are hints, not proof of cause.
  Other codes have no inferred location. No source is sent to MCP.
- `trace` and `table` are separate **source** debugging commands, not
  context queries. Use [the trace recipe](cards/trace.md) to compare a
  table outside the conversation. They do not prove the compiler or run
  native code. For actual Windows builds use [build](cards/build.md).
  The public release client's restrictions are unchanged.

### MCP

Launch the absolute executable with exactly one argument, `mcp`, via
stdio. Use [MCP 2025-11-25](https://modelcontextprotocol.io/specification/2025-11-25/basic/lifecycle).
After initialize and notifications/initialized, tools/list exposes only
`trame_context`; tools/call takes one string field `query` (same as ask).
Pass `cpu loops`, `load loops` for just that detail, or `api ceil_div` for
library lookup. The adapter cannot select arbitrary files,
execute programs or query private graphs. Limit: 8,192 bytes per UTF-8
line before LF. Reconnect before 256 lines or 512 KiB total input.
Keep the executable and card directory immutable. External JSON-RPC is
transport only, not a Trame program or an approval.

## Build from a reviewed checkout (Windows x64)

The optional tools use the existing private host toolchain (checkout:
`bootstrap/host/PROFILE.md`).
Use an externally verified absolute `$start` path. Run from the checkout
root with an **absolute** fresh private `$stage` path outside the sources. The
SDK manifest is isolated so it cannot change the compiler's input list.
Never overwrite the checkout's host manifest. Use PowerShell 7:

```powershell
$ErrorActionPreference = 'Stop'
if (![IO.Path]::IsPathFullyQualified($stage)) { throw 'Need absolute stage path' }
if (Test-Path -LiteralPath $stage) { throw 'Need fresh directory' }
New-Item -ItemType Directory -Path $stage | Out-Null
$manifest = Get-Content -Raw sdk/tools.trc
foreach ($match in [regex]::Matches($manifest, "'([a-z0-9_./-]+[.]trame)'")) {
  $src = $match.Groups[1].Value
  $dest = Join-Path $stage $src
  [IO.Directory]::CreateDirectory((Split-Path $dest)) | Out-Null
  Copy-Item -LiteralPath $src -Destination $dest
}
Copy-Item sdk/tools.trc (Join-Path $stage bootstrap/host/tools.trc)
Copy-Item sdk/cards (Join-Path $stage cards) -Recurse
Copy-Item sdk/examples (Join-Path $stage examples) -Recurse
Copy-Item examples/split.trame (Join-Path $stage examples)
Copy-Item sdk/README.md,sdk/TESTING.md,sdk/SKILL.md $stage
Push-Location $stage
try {
  foreach ($target in 'trame_ai','ai_cases') {
    $out = $target.Replace('_','-') + '.exe'
    & $start build $target $out
    if ($LASTEXITCODE) { throw 'build failed' }
    & $start check $target $out
    if ($LASTEXITCODE) { throw 'check failed' }
  }
} finally { Pop-Location }
$paths = Join-Path $stage modules.txt
$modules = git ls-files -- 'stdlib/*.trame'
if ($LASTEXITCODE -or !$modules) { throw 'No tracked library' }
$modules | Set-Content -Encoding ascii -LiteralPath $paths
& (Join-Path $stage ai-cases.exe) index $paths (Join-Path $stage api.trc)
if ($LASTEXITCODE) { throw 'Library indexing failed' }
& (Join-Path $stage ai-cases.exe)
if ($LASTEXITCODE) { throw 'SDK cases failed' }
& (Join-Path $stage trame-ai.exe) test (Join-Path $stage examples) --coverage
if ($LASTEXITCODE) { throw 'SDK example tests failed' }
```

For discovery, history and mixed-profile controls, run
`ai-cases.exe runner NEW_PRIVATE_DIR` from the checkout root. It creates
synthetic fixtures, reports two deliberate mismatches and must finish
with `PASS runner controls`, exit 0. Keep those fixtures out of the SDK.
Run `ai-cases.exe VOCAB` from the checkout root to measure the router and every card and
check token boundaries instead of bytes. For a runtime folder keep only
`trame-ai.exe`, `api.trc`, `cards/`, `SKILL.md`, this guide, `TESTING.md` and `examples/`. No
compiler, vocabulary or private source snapshot is bundled. Only the SDK
maintainer checks (`ai-cases.exe`) require the checkout, not `trame-ai test`.

## Cold-start evaluation

Use fresh agents with no inherited conversation and the same model,
reasoning effort, task and limits. Give the repository URL and task, not
a hint to find this SDK. Compare a checkout without these changes to one
with them. Keep writes isolated. Withhold solution families, measure
discovery path, context delta, valid source, first diagnostic, corrections
and actual observations independently. Include failures and retries.
Treat context-counter deltas as observations, not billed tokens or a hard
context limit. Keep private evaluation inputs out of the SDK.
