# Finite result-bank obligations

Public root/order, data schema, library API and open gates: [CONTRACT.md](CONTRACT.md).
This is a finite successful-payload companion, not P72 closure or a callee proof.
P27/P57 helpers are linked read-only. No derivations or release authority.

## Isolated owner build/check

Use separately admitted tools. Freeze the original source, all dependencies and
selected complete CODE bytes. Keep exact tool/input identities, times, exit codes
and logs. Preserve the ORIGINAL bootstrap/host/tools.trc; copy this manifest only
to a fresh scratch build. Every host manifest source path is single-quoted.

```powershell
$Repo = (Get-Location).Path
$Scratch = Join-Path $Repo '.trame-build/p96-result-bank-owner01'
$Start = (Get-Command start.exe -CommandType Application).Source
if (Test-Path -LiteralPath $Scratch) { throw 'scratch must be new' }
New-Item -ItemType Directory -Path $Scratch -ErrorAction Stop | Out-Null
$Manifest = Join-Path $Repo 'proofs/compiler/result_bank_obligations/tools.trc'
$Paths = [regex]::Matches([IO.File]::ReadAllText($Manifest), "'([^']+\.trame)'") |
  ForEach-Object { $_.Groups[1].Value }
foreach ($Path in $Paths) {
  $Destination = Join-Path $Scratch $Path
  New-Item -ItemType Directory -Path (Split-Path -Parent $Destination) -Force | Out-Null
  Copy-Item -LiteralPath (Join-Path $Repo $Path) -Destination $Destination
}
Copy-Item -LiteralPath $Manifest -Destination (Join-Path $Scratch 'bootstrap/host/tools.trc')
$Exe = Join-Path $Scratch 'result_bank_obligations.exe'
Push-Location -LiteralPath $Scratch
try {
  $Build = (& $Start build result_bank_obligations $Exe) -join "`n"
  if ($LASTEXITCODE -ne 0) { throw 'build failed' }
  $Pin = [regex]::Match($Build, " inputs '([0-9a-f]{64})'").Groups[1].Value
  if ($Pin.Length -ne 64) { throw 'missing program-specific input pin' }
  $Check = (& $Start check result_bank_obligations $Exe $Pin) -join "`n"
  if ($LASTEXITCODE -ne 0 -or $Check -cne $Build) { throw 'exact product check failed' }
  $Build
  $Check
  # Optional standalone library source packet: separate program/profile2 pin.
  & $Start pack result_bank_library (Join-Path $Scratch 'result_bank_library.bin')
  if ($LASTEXITCODE -ne 0) { throw 'library packet failed' }
} finally { Pop-Location }
```

Run from the ORIGINAL frozen source root, not scratch's replacement manifest:

```powershell
Set-Location -LiteralPath $Repo
$Code = Join-Path $Repo '.trame-build/verified-c0/code.words' # external owner gate
$Output = Join-Path $Scratch 'obligations'
& $Exe controls
if ($LASTEXITCODE -ne 0) { throw 'controls failed' }
& $Exe emit compiler.trc $Code $Output
if ($LASTEXITCODE -ne 0) { throw 'complete binding failed' }
& $Exe check compiler.trc $Code $Output
if ($LASTEXITCODE -ne 0) { throw 'exact regeneration failed' }
# Only after independent derivations against EVERY exact indexed problem:
# check above has already regenerated/validated this entire canonical catalog.
$Index = [IO.File]::ReadAllText((Join-Path $Output 'shards.trc'))
$CountMatch = [regex]::Match($Index, ' shard-count ([0-9]+) ')
if (-not $CountMatch.Success) { throw 'missing verified shard count' }
$ShardCount = [int]$CountMatch.Groups[1].Value
if ($ShardCount -lt 1 -or $ShardCount -gt 4096) { throw 'invalid shard count' }
$Recovery = (Get-Command recovery.exe -CommandType Application).Source
for ($N = 0; $N -lt $ShardCount; $N++) {
  & $Recovery derivation (Join-Path $Output "problem-$N.trc") (Join-Path $Output "goals-$N.trc") (Join-Path $Scratch "from-independent-author-$N.trc")
  if ($LASTEXITCODE -ne 0) { throw "kernel replay failed at mandatory shard $N" }
}
# Retain the checked shards.trc identity and ALL exact per-shard replay receipts.
```

The library packet is not an executable and has a distinct input identity;
never reuse the command program's pin. A changed selected generator executable
also changes captured inputs, so use the same admitted executable for emit/check.

## Required controls and evidence

The authored controls use a small independent typed fixture with a literal,
repeated return operand, reordered return and an uncalled zero-result function.
They exercise:
- complete ordered site matching; dynamic arities and observed aliases;
- exact ascending puts, zero count and constructor-sensitive Z/N distinction;
- malformed arity/alias markers, out-of-capacity and empty scope refusal;
- changed header, truncation, suffix and complete-target byte mismatch;
- wrong callee/destination/literal, reordered return operands, omitted cold row;
- original manifest pin and changed goal-byte refusal;
- mandatory four-root partition, gap/count/omission/reorder/duplicate failures,
  exact aggregate join and each shard problem's final goals role/size/digest.
These are development controls, not proofs or validation of a compiler run.
No ISA bytes are executed. Positive goal type-checking is not kernel replay.

Owner regressions must also mutate selected CODE on a cold CALL/RETURN, reorder
result types/payload operands, remove a function/site, alter an original source
and its manifest/code together, and alter package goals/coverage/roles/raw inputs.
The source pin or complete comparison must reject; check must reject any changed
named output. Changes to both proposed claims cannot bypass pinned originals.
Never alter the original checkout for controls: use separately frozen copies.
A partial write or favorable sample never authorizes omission or success.

Expected output includes all bound raw inputs, deterministic sharded functions/
blocks/sites, coverage.trc, dependencies.trc, code-index.trc, roles.trc, bare
goals.trc and bare problem.trc, ALL goals-N.trc/problem-N.trc pairs and shards.trc.
Read the actual coverage arities/counts and shard catalog; no
production totals are promised. The catalog records exact additional goal/problem
byte costs. Each nonfinal shard has4 consecutive roots; all are mandatory.
No kernel/storage cap is raised, no source/CODE closure is weakened and no
subset certificate establishes aggregate completion. Aggregate goal bytes/order
are unchanged; source/executable references refresh for the changed generator.
New ordinary records have no trailing LF.

Eight owned files: four .trame modules, tools.trc, inputs.trc, CONTRACT.md,
README.md. Keep generated output in allowed scratch, never Git. Emission requires
a new directory; no overwrite, cleanup, installation, staging, push or release.
