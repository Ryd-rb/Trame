# Independent opcode obligation generator

Public contract: [CONTRACT.md](CONTRACT.md). Unchanged opcode subject-byte origin:
`6080ea2d874b780df47a1633ca994de011b37029`, not the current whole checkout or
proof origin. The exact current compiler-list/host/kernel metadata identities
are the installed 37 rows of `pins.trc`. Subject, interfaces, normative semantics
and all 36 goal/context constructions are unchanged. Metadata rebinding creates a
new problem identity; old problem references or filenames supply no proof credit.

This folder owns only a standalone development command and its contract and
controls. Nothing installs it, changes the host manifest, supplies a proof,
or authorizes release. Retain the source freeze, tool pins,
commands, times, exit statuses and complete logs in the owner's evidence.

## Files

- `source.trame`: independent source-reader adapter, exact typed slice
  validation, source-order symbolic substitution, full dependency accounting.
- `goals.trame`: independent normative-table extraction and 36 ordered goals.
- `binding.trame`: installed dependency pins, snapshots, exact problem,
  source-list cross-binding and regeneration.
- `controls.trame`: public in-memory positive/negative controls, no proof
  bodies and no filesystem mutations.
- `main.trame`: emit/compare/controls CLI; creation is new-path-only.
- `tools.trc`: standalone development host manifest, not an installation.
- `pins.trc`: 37 immutable external dependency identities.
- `CONTRACT.md`, this README: retained public semantics and reproduction.

The 16 known-case keys and expected opcodes are not checked-in topic goals.
Both expressions and every sequent are derived at runtime. Generated files
belong in fresh scratch, not this source folder. The normal generator has
no input-path override, supplied pin, alternate specification or goal option.

## Owner build/check staging

Use the separately admitted `start` and `recovery` tools. Freeze and verify
their expected identities outside their installation first. `$Scratch` must
be a new private ordinary directory under the owner's allowed scratch root;
its parent must already exist. These PowerShell commands copy only the standalone
manifest's selected sources. They do not execute here automatically.
Keep the original repository as every command's starting location.

```powershell
$Repo = (Get-Location).Path
$Scratch = Join-Path $Repo '.trame-build/p02-obligations-owner01' # fresh private path
$Start = (Get-Command start.exe -CommandType Application).Source # admitted tool
Set-Location -LiteralPath $Repo
if (Test-Path -LiteralPath $Scratch) { throw 'scratch must be new' }
New-Item -ItemType Directory -Path $Scratch -ErrorAction Stop | Out-Null
$Manifest = Join-Path $Repo 'proofs/compiler/obligations/tools.trc'
$ManifestText = [IO.File]::ReadAllText($Manifest)
$Paths = [regex]::Matches($ManifestText, "'([^']+\.trame)'") |
  ForEach-Object { $_.Groups[1].Value }
foreach ($Path in $Paths) {
  $Destination = Join-Path $Scratch $Path
  New-Item -ItemType Directory -Path (Split-Path -Parent $Destination) -Force |
    Out-Null
  Copy-Item -LiteralPath (Join-Path $Repo $Path) -Destination $Destination
}
Copy-Item -LiteralPath $Manifest -Destination (Join-Path $Scratch 'bootstrap/host/tools.trc')
$Exe = Join-Path $Scratch 'obligations.exe'
# Supply the independently verified CURRENT program-specific packet identity.
# Do not infer this authority pin from receipt text or use the
# compiler-list, dependency-table, manifest or executable digest in its place.
$InputPin = '<independently verified current obligations input-packet SHA256>'
if ($InputPin -cnotmatch '^[0-9a-f]{64}$') { throw 'supply the admitted input-packet pin' }
Push-Location -LiteralPath $Scratch
try {
  $BuildReceipt = (& $Start build obligations $Exe $InputPin) -join "`n"
  if ($LASTEXITCODE -ne 0) { throw 'build failed' }
  $CheckReceipt = (& $Start check obligations $Exe $InputPin) -join "`n"
  if ($LASTEXITCODE -ne 0) { throw 'product reconstruction failed' }
  if ($CheckReceipt -cne $BuildReceipt) { throw 'build/check receipts differ' }
  $BuildReceipt
  $CheckReceipt
} finally { Pop-Location }
```

Record the startup receipt's manifest, packet and executable identities and
independently admit the build route/product as required by the owner. Merely
reconstructing with the same compiler does not provide an independent
bootstrap proof. Never replace the real `bootstrap/host/tools.trc`.

## Owner frozen validation batch

Complete all source changes first; freeze the nine owned files and the
37 pinned external files. Run the independent controls/replay jobs in the
owner's isolated capacity-limited verification batch, not concurrently
with any source writer. Run the tool FROM THE ORIGINAL REPOSITORY, not the
scratch build mirror: the actual installed kernel-manifest identity is intentional.

```powershell
Set-Location -LiteralPath $Repo
& $Exe controls
if ($LASTEXITCODE -ne 0) { throw 'controls failed' }
$Goals = Join-Path $Scratch 'goals.trc'
$Problem = Join-Path $Scratch 'problem.trc'
& $Exe emit $Goals $Problem
if ($LASTEXITCODE -ne 0) { throw 'generation failed' }
& $Exe compare $Goals $Problem
if ($LASTEXITCODE -ne 0) { throw 'exact regeneration failed' }
# Also require this refusal: the same new-path-only emit cannot overwrite.
& $Exe emit $Goals $Problem
if ($LASTEXITCODE -ne 6) { throw 'existing-path refusal failed' }
```

The 36 goals are open obligations, not a verdict. After a separate author
has supplied the derivation against this frozen contract, the owner runs:

```powershell
& $Exe compare $Goals $Problem
if ($LASTEXITCODE -ne 0) { throw 'regeneration failed before replay' }
$Recovery = (Get-Command recovery.exe -CommandType Application).Source # admitted tool
$Derivation = Join-Path $Scratch 'candidate-derivation.trc' # actual current proof; name is not provenance
& $Recovery derivation $Problem $Goals $Derivation
if ($LASTEXITCODE -ne 0) { throw 'independent kernel replay did not close all roots' }
```

No proof-author file or expected verdict is included here. Do not forward
compiler producer implementations to that author. Keep the final exact
problem and goals frozen while proofs are authored/replayed. Any changed
dependency requires regeneration and fresh binding, not a substituted pin.

## Controls and refusal evidence

`controls` first uses the same frozen snapshots as normal generation. It
then calls INTERNAL extraction functions with in-memory public mutants.
Those unpinned test calls are not command-line modes or alternate accepted
inputs. This separation ensures tests exercise parsing/accounting instead
of merely stopping at the first changed digest.

Included controls cover deterministic regeneration, 36 distinct IDs and
required ordinals; the real digit-containing `br0` key and table row,
digit-byte endpoints, and refusal of empty/overlong keys, uppercase,
punctuation, whitespace, NUL and non-ASCII bytes at the exact failing offset;
independently distinct source/model term order; source
key, opcode and unknown-default mutations changing the derived term;
independent normative changes changing the model; immutable-pin failures
for either side and both sides changed together; a self-consistent jointly
changed goal/problem pair refused by regeneration; unsupported operation
and call, result types, operand arity, out-of-range and noncanonical
literals, forward reference, duplicate SSA/site names, duplicate/unmatched
source keys, a selection using the wrong comparison, wrong/missing return,
dead or missing instructions, extra return value, duplicate root field,
trailing input and source version; missing/duplicate/malformed normative
rows and unsupported mnemonic width; omitted coverage, unknown case and
unknown witness even after recomputing the correct goals reference; and
problem byte-identity changes.

For an external refusal, copy the exact frozen READ inputs (not an alternate
manifest or candidate implementation) to a fresh owner-controlled mirror,
change a source instruction or normative opcode there, and run the admitted
command from that mirror: exit 4 before output creation is required. Repeat
with both changed, or changed pins.trc: the installed pin must still refuse.
Do not edit the admitted executable to make those cases pass. The internal
controls already construct jointly changed claims and correctly rehashed
coverage-deletion attacks without relying on an external mutator language.

## Outcomes and limits

- Exit 0: exact generation, exact comparison, or public controls completed;
  these are distinct from inference checking and never mean release.
- Exit 2: command usage. Exit 4: malformed/changed/unsupported slice or
  supplied pair. Exit 5: inherited resource/internal checking failure.
  Exit 6: I/O, existing output path, readback or flush failure.
- Successful `emit` reads both new files back and compares exact bytes.
  A second-file creation failure may leave the first file; no pair is valid
  unless the entire command succeeds. No overwrite, deletion or cleanup is
  attempted by this command.
- Both emitted `.trc` files use the independent canonical encoder: minimal
  legal string quoting, single-space list separators, byte-sorted map keys,
  no trailing LF. Received/source/dependency bytes are never normalized.
- No image work, installations, network, proof search, kernel changes,
  production wiring, staging, commits, pushes or release decisions occur.

After evidence retention the owner handles only the named scratch products
under the repository's normal allowlisted cleanup rules. This folder has
no generated runtime/build outputs to clean.
