# Native SELECT obligations

See [CONTRACT.md](CONTRACT.md) for exact positive D/H/B, binder semantics,
artifact order, limits and mandatory external gates. This is source-only
development work, not a product provenance or whole-program certificate.

## Build in a fresh private mirror

Use the separately admitted start.exe and recovery.exe. Freeze this folder,
inputs.trc's external dependencies, the original compiler and verified C0
product before the owner's isolated validation batch. Keep external expected
tool identities and full command/timing/exit/receipt evidence.

```powershell
$Repo = (Get-Location).Path
$Scratch = Join-Path $Repo '.trame-build/p41-native-select-owner01'
$Start = (Get-Command start.exe -CommandType Application).Source
if (Test-Path -LiteralPath $Scratch) { throw 'scratch must be new' }
New-Item -ItemType Directory -Path $Scratch -ErrorAction Stop | Out-Null
$Manifest = Join-Path $Repo 'proofs/compiler/native_select_obligations/tools.trc'
$Paths = [regex]::Matches([IO.File]::ReadAllText($Manifest), "'([^']+\.trame)'") |
  ForEach-Object { $_.Groups[1].Value }
foreach ($Path in $Paths) {
  $Destination = Join-Path $Scratch $Path
  New-Item -ItemType Directory -Path (Split-Path -Parent $Destination) -Force | Out-Null
  Copy-Item -LiteralPath (Join-Path $Repo $Path) -Destination $Destination
}
Copy-Item -LiteralPath $Manifest -Destination (Join-Path $Scratch 'bootstrap/host/tools.trc')
$Exe = Join-Path $Scratch 'native_select_obligations.exe'
Push-Location -LiteralPath $Scratch
try {
  $Build = (& $Start build native_select_obligations $Exe) -join "`n"
  if ($LASTEXITCODE -ne 0) { throw 'build failed' }
  $Pin = [regex]::Match($Build, " inputs '([0-9a-f]{64})'").Groups[1].Value
  if ($Pin.Length -ne 64) { throw 'missing program-specific input pin' }
  $Check = (& $Start check native_select_obligations $Exe $Pin) -join "`n"
  if ($LASTEXITCODE -ne 0 -or $Check -cne $Build) { throw 'exact rebuild failed' }
  $Build
  $Check
} finally { Pop-Location }
```

Every manifest source path must stay single-quoted, as required by the
trusted host grammar. All group/program names use valid underscores.
This exception is unrelated to canonical generated proof records. Never
replace the original host manifest; run the result from the ORIGINAL root.

```powershell
Set-Location -LiteralPath $Repo
$Product = Join-Path $Repo '.trame-build/verified-c0' # separately verified owner input
$Output = Join-Path $Scratch 'obligations'
& $Exe controls
if ($LASTEXITCODE -ne 0) { throw 'fragment controls failed' }
& $Exe emit compiler.trc $Product $Output
if ($LASTEXITCODE -ne 0) { throw 'complete source/product binding failed' }
& $Exe check compiler.trc $Product $Output
if ($LASTEXITCODE -ne 0) { throw 'exact regeneration failed' }
# After a separate author supplies derivations for these frozen bytes:
$Recovery = (Get-Command recovery.exe -CommandType Application).Source
$Derivation = Join-Path $Scratch 'from-independent-author.trc'
& $Recovery derivation (Join-Path $Output 'problem.trc') (Join-Path $Output 'goals.trc') $Derivation
if ($LASTEXITCODE -ne 0) { throw 'kernel replay did not close every root' }
```

Even passing replay does NOT establish any external provenance, representation,
grant, guard, ISA-model or excluded-scope gate. Regenerate all outputs before
replay on every changed input. No derivation bodies are provided here.

Controls independently supply central and full framed machine-byte fixtures,
unaligned bytewise LE layout/read checks with neighboring-byte preservation,
owned boundary/canonical-output lifetime checks after dropping inputs,
all three local and literal paired-load fixtures, word/guard/local displacement
and callout mutations, row truncation,
wrong TEST register, both CMOVE polarity/lane mutations, output-move damage,
truncation/suffix failures, and canonical seven-goal shape. They do not execute
assembly or fabricate a C0 product. The real-product emit/check pair exercises
complete word/body/map equality, site coverage and boundaries. Owner negative
controls must additionally mutate code.words, map row count/origin/bounds,
cold SELECTs, literal/slot loads and the PE body in private product copies;
all must refuse before any successful complete inventory. Do not repair
subjects/pins to make these controls pass. Keep failed attempts and evidence.

Exit 0 means conditional generation/check or fragment controls, never release.
Usage is 2; inherited refusal/divergence/resource/I/O codes come from the
unchanged recovery context. Partial output is not usable. No overwrite,
deletion, network, assembly execution, install, staging or push occurs.
Generated outputs belong only in allowed scratch, not Git. Retain evidence
before the owner cleans only named scratch artifacts under normal rules.
