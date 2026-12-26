# Strict P113 singleton registrations

Canonical admission, byte preservation, exact56 ordinals, new problem roles and
external gates: [CONTRACT.md](CONTRACT.md). No changed objective or statement.
Original aggregate remains OPEN as a single kernel judgment, even after local
singleton replay. P113 and all previous folders are read-only.

## Parent prerequisites

Owner independently admits/checks the actual P113 source/executable/startup pins,
controls, selected whole TCODE, full generation/compare and closed parent inventory.
Provide the real canonical ADMISSION record with exact sorted inventory and raw
receipt strings. Keep it OUTSIDE the closed parent directory. The adapter checks
its data against actual bytes; it does not authenticate caller receipt assertions.
Use quiescent private inputs. Parent/output ancestor or alias overlap is refused.
PARENT/generator-input.exe is DATA only and is never executed.

## Isolated owner build/check

Use independently admitted start.exe. Never replace the original host manifest.
All manifest paths are single-quoted; program/group names use underscores.

```powershell
$Repo = (Get-Location).Path
$Scratch = Join-Path $Repo '.trame-build/p132-singletons-owner01'
$Start = (Get-Command start.exe -CommandType Application).Source
if (Test-Path -LiteralPath $Scratch) { throw 'scratch must be new' }
New-Item -ItemType Directory -Path $Scratch -ErrorAction Stop | Out-Null
$Manifest = Join-Path $Repo 'proofs/compiler/concrete_run_singletons/tools.trc'
$Paths = [regex]::Matches([IO.File]::ReadAllText($Manifest), "'([^']+\.trame)'") |
  ForEach-Object { $_.Groups[1].Value }
foreach ($Path in $Paths) {
  $Destination = Join-Path $Scratch $Path
  New-Item -ItemType Directory -Path (Split-Path -Parent $Destination) -Force | Out-Null
  Copy-Item -LiteralPath (Join-Path $Repo $Path) -Destination $Destination
}
Copy-Item -LiteralPath $Manifest -Destination (Join-Path $Scratch 'bootstrap/host/tools.trc')
$Exe = Join-Path $Scratch 'concrete_run_singletons.exe'
Push-Location -LiteralPath $Scratch
try {
  $Build = (& $Start build concrete_run_singletons $Exe) -join "`n"
  if ($LASTEXITCODE -ne 0) { throw 'build failed' }
  $Pin = [regex]::Match($Build, " inputs '([0-9a-f]{64})'").Groups[1].Value
  if ($Pin.Length -ne 64) { throw 'missing program-specific input pin' }
  $Check = (& $Start check concrete_run_singletons $Exe $Pin) -join "`n"
  if ($LASTEXITCODE -ne 0 -or $Check -cne $Build) { throw 'exact product check failed' }
  $Build
  $Check
  & $Start pack concrete_run_singletons_library (Join-Path $Scratch 'singletons_library.bin')
  if ($LASTEXITCODE -ne 0) { throw 'library packet failed' }
} finally { Pop-Location }
```

Library packet has a distinct program/profile2 identity and is not an executable.
Run from ORIGINAL source root, never the scratch replacement manifest:

```powershell
Set-Location -LiteralPath $Repo
$Code = Join-Path $Repo '.trame-build/verified-c0/code.words'
$Parent = Join-Path $Repo '.trame-build/verified-p113/parent'
$Admission = Join-Path $Repo '.trame-build/verified-p113/admission.trc'
$Output = Join-Path $Scratch 'singletons'
& $Exe controls
if ($LASTEXITCODE -ne 0) { throw 'controls failed' }
& $Exe generate compiler.trc $Code $Parent $Admission $Output
if ($LASTEXITCODE -ne 0) { throw 'strict parent/registration failed' }
& $Exe compare compiler.trc $Code $Parent $Admission $Output
if ($LASTEXITCODE -ne 0) { throw 'exact complete comparison failed' }
# Only after independent certificates for THESE56 NEW singleton problems:
$Recovery = (Get-Command recovery.exe -CommandType Application).Source
for ($N = 0; $N -lt 56; $N++) {
  & $Recovery derivation (Join-Path $Output "problem-$N.trc") (Join-Path $Output "goals-$N.trc") (Join-Path $Scratch "singleton-proof-$N.trc")
  if ($LASTEXITCODE -ne 0) { throw "local replay failed at ordinal $N" }
}
```

Keep exact manifest/association/parent/admission identities and all local replay
receipts. A partial write or failed final revalidation is unusable, even if files
exist. Rebuild uses a new executable/output; the same admitted executable must
perform generate and compare because its bytes are bound. Record frozen inputs,
start/end/stage durations, exits, failures and tool identities. No actual proof
construction, parent binary execution or aggregate acceptance occurs here.

Owner mutation batch covers omitted/extra/repeated/case-aliased parent members,
changed indexes/receipts/ordinals, altered inner singleton rows, source+CODE changes,
unsafe paths and every output/manifest member. Inputs are never normalized; new
records are canonical/no final LF. Original bytes are retained. Output contains
one complete parent snapshot shared by all56 registrations, not56 parent copies.
All file/record/total/parser limits stay unchanged and excess fails closed.

Seven owned files: base.trame, package.trame, main.trame, tools.trc, inputs.trc,
CONTRACT.md and README.md. Generated packages/admission receipts stay in approved
scratch, never Git. No builds/tests run by author; no staging, commit, push,
cleanup, install or release authorization. Stop at frozen source handoff.
