# Concrete lex_scalar invocation obligations

Exact source/state/transition/codec, D/H/B, 56-root order and gates:
[CONTRACT.md](CONTRACT.md). P27/P57/P96 helpers are reused read-only. This component
supplies obligations and controls, not proofs or a compiler/physical-state verdict.
The principal run-complete and six fuel-complete roots have NO defined-trace
hypotheses; existential witnesses must satisfy actual initialization/steps/results.

## Isolated owner build/check

Use independently admitted tools. Freeze original subjects, selected complete
CODE, dependencies and source/executable packet. Record exact identities, start/
end/stage times, exits and failures. Never change the original host manifest.

```powershell
$Repo = (Get-Location).Path
$Scratch = Join-Path $Repo '.trame-build/p113-concrete-owner01'
$Start = (Get-Command start.exe -CommandType Application).Source
if (Test-Path -LiteralPath $Scratch) { throw 'scratch must be new' }
New-Item -ItemType Directory -Path $Scratch -ErrorAction Stop | Out-Null
$Manifest = Join-Path $Repo 'proofs/compiler/concrete_run_obligations/tools.trc'
$Paths = [regex]::Matches([IO.File]::ReadAllText($Manifest), "'([^']+\.trame)'") |
  ForEach-Object { $_.Groups[1].Value }
foreach ($Path in $Paths) {
  $Destination = Join-Path $Scratch $Path
  New-Item -ItemType Directory -Path (Split-Path -Parent $Destination) -Force | Out-Null
  Copy-Item -LiteralPath (Join-Path $Repo $Path) -Destination $Destination
}
Copy-Item -LiteralPath $Manifest -Destination (Join-Path $Scratch 'bootstrap/host/tools.trc')
$Exe = Join-Path $Scratch 'concrete_run_obligations.exe'
Push-Location -LiteralPath $Scratch
try {
  $Build = (& $Start build concrete_run_obligations $Exe) -join "`n"
  if ($LASTEXITCODE -ne 0) { throw 'build failed' }
  $Pin = [regex]::Match($Build, " inputs '([0-9a-f]{64})'").Groups[1].Value
  if ($Pin.Length -ne 64) { throw 'missing program-specific input pin' }
  $Check = (& $Start check concrete_run_obligations $Exe $Pin) -join "`n"
  if ($LASTEXITCODE -ne 0 -or $Check -cne $Build) { throw 'exact product check failed' }
  $Build
  $Check
  # Optional standalone library source packet: distinct program/profile2 pin.
  & $Start pack concrete_run_library (Join-Path $Scratch 'concrete_run_library.bin')
  if ($LASTEXITCODE -ne 0) { throw 'library packet failed' }
} finally { Pop-Location }
```

Every host manifest path is single-quoted, all group/program names use underscores.
Run from ORIGINAL source root, never scratch's replacement manifest:

```powershell
Set-Location -LiteralPath $Repo
$Code = Join-Path $Repo '.trame-build/verified-c0/code.words' # separately admitted
$Output = Join-Path $Scratch 'obligations'
& $Exe controls
if ($LASTEXITCODE -ne 0) { throw 'controls failed' }
& $Exe emit compiler.trc $Code $Output
if ($LASTEXITCODE -ne 0) { throw 'full original/CODE binding failed' }
& $Exe check compiler.trc $Code $Output
if ($LASTEXITCODE -ne 0) { throw 'exact regeneration failed' }
# Only after independent certificates for ALL fourteen exact shard problems:
$Recovery = (Get-Command recovery.exe -CommandType Application).Source
for ($N = 0; $N -lt 14; $N++) {
  & $Recovery derivation (Join-Path $Output "problem-$N.trc") (Join-Path $Output "goals-$N.trc") (Join-Path $Scratch "from-independent-author-$N.trc")
  if ($LASTEXITCODE -ne 0) { throw "kernel replay failed at mandatory shard $N" }
}
```

Retain the checked shards.trc and every exact replay receipt. Same generator
executable for emit/check: its actual bytes are bound. The library packet is
not an executable, has a distinct input identity and cannot use the command pin.
No source/CODE equivalence, favorable sample or subset of roots establishes
whole-machine/compiler correctness, physical performance or release authority.

## Validation and controls

Public controls contain a six-site synthetic typed pilot only, not a substitute
for real compiler inputs. They construct/shape-check all mandatory roots and
shards, inspect actual bank-read/tag expressions, check closed boundary predicates,
and refuse changed opcode/operand dependency, missing site, changed/truncated
complete CODE, partition mutation and missing constructive existence shape.
No instruction bytes are executed. Controls do not produce proof derivations.

The real pilot must remain exactly the separately bound original six sites.
All other code is completely decoded/compared but receives no execution credit.
Owner regressions must alter target PCs, literals, types/destinations, RETURN,
Boolean event codec/order, activation tags, fuel cutoff and source+CODE together;
changed source manifest fails its original pin. Altered goals, catalog or any
bound named input/output must fail check. Reuse no prior generated output when
code, docs, input, tool or model changes.

Package includes unchanged raw subjects, dependencies and complete target,
pilot.trc, dependencies.trc, code-index.trc, roles.trc, aggregate bare goals/problem,
ALL fourteen bare goals-N/problem-N pairs and shards.trc. Catalog costs and count
must match. New compact files have no final LF. Original bytes are never normalized.
Limits are unchanged and excess refuses rather than omitting a site or goal.

Eight owned files: terms.trame, pilot.trame, package.trame, main.trame, tools.trc,
inputs.trc, CONTRACT.md and README.md. Generated output stays in allowed scratch,
not Git. Fresh emission only; no overwrite, cleanup, install, staging, push or
release. All builds, controls, production generation and replay are owner-run.
