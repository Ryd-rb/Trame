# Independent xbytes control/memory slice

Public goal, premise and pending-gate contract: [CONTRACT.md](CONTRACT.md).
Unchanged subject-byte origin: `6080ea2d874b780df47a1633ca994de011b37029`.
This historical revision is not the current whole checkout or proof origin.
The current compiler-list/host/kernel metadata identities are the installed
37 rows of `pins.trc`. Subject, shape, six constants, normative rules and all
36 goal/context constructions are unchanged. Metadata rebinding creates a new
problem identity; old problem references or filenames supply no proof credit.
Only this folder is writable. The earlier opcode folder is reused read-only.
No proof bodies, installer, producer dependency, release decision or full
byte-content certificate is supplied.

## Standalone build/check

Use independently admitted `start.exe` and `recovery.exe`; verify their
external expected identities and preserve admission provenance. Choose new
private scratch under the owner's allowlist. Run these commands from the
original repository. The build mirror alone receives the standalone manifest;
never replace the real host manifest. EVERY build-manifest source path is
single-quoted, as required by the trusted driver's path grammar. Do not
canonicalize those paths to bare strings. This does not change canonical
ordinary generated proof records.

```powershell
$Repo = (Get-Location).Path
$Scratch = Join-Path $Repo '.trame-build/p23-xbytes-owner01'
$Start = (Get-Command start.exe -CommandType Application).Source
if (Test-Path -LiteralPath $Scratch) { throw 'scratch must be new' }
New-Item -ItemType Directory -Path $Scratch -ErrorAction Stop | Out-Null
$Manifest = Join-Path $Repo 'proofs/compiler/xbytes_obligations/tools.trc'
$Paths = [regex]::Matches([IO.File]::ReadAllText($Manifest), "'([^']+\.trame)'") |
  ForEach-Object { $_.Groups[1].Value }
foreach ($Path in $Paths) {
  $Destination = Join-Path $Scratch $Path
  New-Item -ItemType Directory -Path (Split-Path -Parent $Destination) -Force |
    Out-Null
  Copy-Item -LiteralPath (Join-Path $Repo $Path) -Destination $Destination
}
Copy-Item -LiteralPath $Manifest -Destination (Join-Path $Scratch 'bootstrap/host/tools.trc')
$Exe = Join-Path $Scratch 'xbytes-obligations.exe'
# Supply the independently verified CURRENT program-specific packet identity.
# Do not infer this authority pin from receipt text or use a compiler-list,
# dependency-table, manifest or executable digest in its place.
$InputPin = '<independently verified current xbytes_obligations input-packet SHA256>'
if ($InputPin -cnotmatch '^[0-9a-f]{64}$') { throw 'supply the admitted input-packet pin' }
Push-Location -LiteralPath $Scratch
try {
  $BuildReceipt = (& $Start build xbytes_obligations $Exe $InputPin) -join "`n"
  if ($LASTEXITCODE -ne 0) { throw 'build failed' }
  $CheckReceipt = (& $Start check xbytes_obligations $Exe $InputPin) -join "`n"
  if ($LASTEXITCODE -ne 0 -or $CheckReceipt -cne $BuildReceipt) {
    throw 'exact product reconstruction or receipt comparison failed'
  }
  $BuildReceipt
  $CheckReceipt
} finally { Pop-Location }
```

Freeze every source/dependency first. Retain the command, tool pins, packet
and product identities, start/end times, exit codes and complete logs in the
owner's isolated verification batch. Build/check with one compiler is not
an independently admitted bootstrap proof.

## Owner validation and separate derivation

The executable must run FROM THE ORIGINAL ROOT, not from the scratch mirror:
the original host manifest and all pinned source/specification identities
are inputs. Output arguments are new paths, not role names or input pins.

```powershell
Set-Location -LiteralPath $Repo
& $Exe controls
if ($LASTEXITCODE -ne 0) { throw 'public controls failed' }
$Goals = Join-Path $Scratch 'goals.trc'
$Problem = Join-Path $Scratch 'problem.trc'
$Scope = Join-Path $Scratch 'scope.trc'
& $Exe emit $Goals $Problem $Scope
if ($LASTEXITCODE -ne 0) { throw 'generation failed' }
& $Exe compare $Goals $Problem $Scope
if ($LASTEXITCODE -ne 0) { throw 'independent exact regeneration failed' }
& $Exe emit $Goals $Problem $Scope
if ($LASTEXITCODE -ne 6) { throw 'existing-path refusal failed' }
# After a separate author supplies the derivation against these frozen bytes:
$Recovery = (Get-Command recovery.exe -CommandType Application).Source
$Derivation = Join-Path $Scratch 'candidate-derivation.trc' # actual current proof; name is not provenance
& $Exe compare $Goals $Problem $Scope
if ($LASTEXITCODE -ne 0) { throw 'regeneration failed before kernel replay' }
& $Recovery derivation $Problem $Goals $Derivation
if ($LASTEXITCODE -ne 0) { throw 'kernel replay did not close every root' }
```

Even successful replay leaves `scope.status = conditional`: the captured
mask/cast safety and low-byte/shift content bridge are NOT proved by these
36 local roots. Eager addition and write-resource conditions are explicit
caller obligations. No n<=16 assumption is present; 17-byte control is a
required witness. There is no full-function or native/refinement claim.

## Controls and files

`controls` is read-only and mutates public inputs only in memory. It checks
determinism, exact 36-root order, canonical triple bytes, all source counts
and captured values; mutation of decrement/mask/unsafe shift changing goals;
source and shape identity refusal; checked-vs-wrapping add, operand order,
capacity equality, branch guard, initial pointer, cast, missing/extra/wrong
width stores, advanced-pointer edge, return and suffix refusal; invalid
Artifact role paths/uppercase/dots; correctly rehashed coverage deletion,
long-case omission, pending-gate relabeling and jointly forged claims.
Semantic mutants deliberately bypass only the internal source pin to test
derivation from actual syntax. No CLI exposes that alternate-input route.

Ten owned files: source/goals/binding/controls/main `.trame`; standalone
`tools.trc`, installed `shape.trc`, external `pins.trc`; CONTRACT.md and
README.md. External source roles and paths are ordered in pins.trc and
retained separately in generated scope. Artifact names are lowercase
hyphenated ROLE IDs, never paths; the final problem member is exactly goals.

Exit 0 means generation/comparison/controls only; 2 usage, 4 malformed,
changed or unsupported inputs or mismatched output, 5 inherited resource or
internal failure, 6 I/O/existing paths/readback/flush failure. All three
outputs must be new and are read back. A partial failed creation may leave
files; existence alone proves nothing. No overwrite, deletion, installation,
network, other-checkout changes, kernel changes or cleanup is performed.
Generated outputs stay in scratch, not this source folder. The owner retains
evidence before cleaning only named allowed scratch outputs.
