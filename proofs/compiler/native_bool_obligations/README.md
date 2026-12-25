# Whole-slot Boolean invariant

Exact public 31-root contract and attachment: [CONTRACT.md](CONTRACT.md).
P41/P44/P60/P62 helpers are read-only. This component supplies no derivations,
ISA execution, physical-state validation or release decision.

## Owner build/check

Use independently admitted tools and an externally check-bound immutable C0.
Freeze every source/product dependency before the isolated validation batch.
Keep actual command/tool/packet/product identities, times, exit codes and logs.

```powershell
$Repo = (Get-Location).Path
$Scratch = Join-Path $Repo '.trame-build/p81-bool-owner01'
$Start = (Get-Command start.exe -CommandType Application).Source
if (Test-Path -LiteralPath $Scratch) { throw 'scratch must be new' }
New-Item -ItemType Directory -Path $Scratch -ErrorAction Stop | Out-Null
$Manifest = Join-Path $Repo 'proofs/compiler/native_bool_obligations/tools.trc'
$Paths = [regex]::Matches([IO.File]::ReadAllText($Manifest), "'([^']+\.trame)'") |
  ForEach-Object { $_.Groups[1].Value }
foreach ($Path in $Paths) {
  $Destination = Join-Path $Scratch $Path
  New-Item -ItemType Directory -Path (Split-Path -Parent $Destination) -Force | Out-Null
  Copy-Item -LiteralPath (Join-Path $Repo $Path) -Destination $Destination
}
Copy-Item -LiteralPath $Manifest -Destination (Join-Path $Scratch 'bootstrap/host/tools.trc')
$Exe = Join-Path $Scratch 'native_bool_obligations.exe'
Push-Location -LiteralPath $Scratch
try {
  $Build = (& $Start build native_bool_obligations $Exe) -join "`n"
  if ($LASTEXITCODE -ne 0) { throw 'build failed' }
  $Pin = [regex]::Match($Build, " inputs '([0-9a-f]{64})'").Groups[1].Value
  if ($Pin.Length -ne 64) { throw 'missing program-specific input pin' }
  $Check = (& $Start check native_bool_obligations $Exe $Pin) -join "`n"
  if ($LASTEXITCODE -ne 0 -or $Check -cne $Build) { throw 'exact product check failed' }
  $Build
  $Check
} finally { Pop-Location }
```

All host manifest paths are single-quoted; group/program names use underscores.
Never replace the ORIGINAL host manifest. Run the new tool from ORIGINAL root:

```powershell
Set-Location -LiteralPath $Repo
$Product = Join-Path $Repo '.trame-build/verified-c0' # separately verified owner input
$Output = Join-Path $Scratch 'obligations'
& $Exe controls
if ($LASTEXITCODE -ne 0) { throw 'controls failed' }
& $Exe emit compiler.trc $Product $Output
if ($LASTEXITCODE -ne 0) { throw 'complete binding failed' }
& $Exe check compiler.trc $Product $Output
if ($LASTEXITCODE -ne 0) { throw 'exact regeneration failed' }
# After separate derivations for these frozen bytes:
$Recovery = (Get-Command recovery.exe -CommandType Application).Source
& $Recovery derivation (Join-Path $Output 'problem.trc') (Join-Path $Output 'goals.trc') (Join-Path $Scratch 'from-independent-author.trc')
if ($LASTEXITCODE -ne 0) { throw 'kernel replay did not close every root' }
```

Controls include canonical true/false, low-byte=0 but whole-low=256, same low
but nonzero high, each constructor byte mutation/truncation/suffix, and exact
canonical 31-root shape. Closed positive/counterexample goals are kernel
obligations, not favorable control verdicts. Full product mutation regressions
must include cold IF/SELECT/Bool-EQ loads, TEST polarity/width, both XOR lanes,
Boolean INV mask/high clearing, source/map boundaries and Bool-result stores.
No code bytes are executed. Actual counts come from the complete typed graph;
all other producers/callers remain explicit open carriers, not missing rows.

The six files are goals.trc, problem.trc, mapping.trc, lengths.bin,
eq-table.trc and if-table.bin. The last is exact opaque P62 row-stream data,
not an ordinary compact record. Ordinary generated records are canonical,
no final LF. IF table cap is 64 MiB; ordinary outputs 4 MiB; product limits
are unchanged. Success remains conditional and provenance unverified, even
after replay. Regeneration is mandatory on every changed dependency.

Seven owned files: three .trame modules, tools.trc, inputs.trc, CONTRACT.md,
README.md. Generated artifacts stay in allowed scratch, never Git. Partial
writes prove nothing. No overwrite, delete, install, staging, push or release.
