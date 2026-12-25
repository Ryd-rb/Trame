# Native equality obligations (P60)

[CONTRACT.md](CONTRACT.md) gives exact 19-root D/H/B, binder semantics,
dependencies and always-open bridges. P41/P44 helpers are read-only and
pinned. No builds/tests or ISA execution are part of authoring these files.
No protected implementation, kernel, host wiring or previous task is edited.

## Owner build/check

Run from the original root. Use independently admitted tools with expected
identities retained externally. Freeze sources/inputs/product before the
capacity-limited validation batch; keep commands, timings, statuses and logs.

```powershell
$Repo = (Get-Location).Path
$Scratch = Join-Path $Repo '.trame-build/p60-equality-owner01'
$Start = (Get-Command start.exe -CommandType Application).Source
if (Test-Path -LiteralPath $Scratch) { throw 'scratch must be new' }
New-Item -ItemType Directory -Path $Scratch -ErrorAction Stop | Out-Null
$Manifest = Join-Path $Repo 'proofs/compiler/native_equality_obligations/tools.trc'
$Paths = [regex]::Matches([IO.File]::ReadAllText($Manifest), "'([^']+\.trame)'") |
  ForEach-Object { $_.Groups[1].Value }
foreach ($Path in $Paths) {
  $Destination = Join-Path $Scratch $Path
  New-Item -ItemType Directory -Path (Split-Path -Parent $Destination) -Force | Out-Null
  Copy-Item -LiteralPath (Join-Path $Repo $Path) -Destination $Destination
}
Copy-Item -LiteralPath $Manifest -Destination (Join-Path $Scratch 'bootstrap/host/tools.trc')
$Exe = Join-Path $Scratch 'native_equality_obligations.exe'
Push-Location -LiteralPath $Scratch
try {
  $Build = (& $Start build native_equality_obligations $Exe) -join "`n"
  if ($LASTEXITCODE -ne 0) { throw 'build failed' }
  $Pin = [regex]::Match($Build, " inputs '([0-9a-f]{64})'").Groups[1].Value
  if ($Pin.Length -ne 64) { throw 'missing program-specific input pin' }
  $Check = (& $Start check native_equality_obligations $Exe $Pin) -join "`n"
  if ($LASTEXITCODE -ne 0 -or $Check -cne $Build) { throw 'exact product reconstruction failed' }
  $Build
  $Check
} finally { Pop-Location }
```

All host manifest paths are single-quoted; program/group names have no
hyphens. Never replace the original host manifest. The ordinary generated
proof format still uses canonical shortest quoting and no final LF.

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
# After separate derivations against these frozen bytes:
$Recovery = (Get-Command recovery.exe -CommandType Application).Source
& $Recovery derivation (Join-Path $Output 'problem.trc') (Join-Path $Output 'goals.trc') (Join-Path $Scratch 'from-independent-author.trc')
if ($LASTEXITCODE -ne 0) { throw 'kernel replay did not close every root' }
```

Controls mutate every core byte, both-limb/SETE/MOVZX/EDX-zero normalization,
truncation/suffix, exact frame word/slot/store/callout bytes, repeated local
alias, literal pair binding, and canonical 19-root shape. Synthetic bytes
are decoder controls only, not a fabricated typed product or actual execution.
Real-product negative controls must independently mutate words, original
origins/lengths, cold EQ sites, map boundaries, both operands/lanes, SETNE
instead of SETE, store addresses and fixed PE/service bytes in fresh private
product copies. Complete reconstruction must refuse every such change;
never refresh subject pins or weaken scope to make a mutant pass.

All source cases are inventoried; there is no success from a selected hit
list. Actual count is reported at runtime, never assumed to equal 4454.
EQ truth conditions remain conditional on the explicit XOR-zero/packing,
OR-zero, ISA/normalization and incoming representation bridges. DN partition
is not execution coverage. Full PE comparison is not whole-product denotation
or C0 provenance. Closing roots cannot erase these gates.

Eight owned files: four .trame modules, tools.trc, inputs.trc, CONTRACT.md,
README.md. Generated records and raw lengths stay in allowed scratch, never
Git. Usage exits 2; recovery refusal/resource/I/O codes are inherited; success
means conditional generation/comparison/controls only. Partial writes prove
nothing. No deletion, overwrite, install, network, staging, push or release.
