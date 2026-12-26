# Local untrusted byte certificate generator

Current bindings are listed in the [integration reseal note](../README.md#current-integration-bindings).
Historical source pins/results below are preserved; the resealed artifacts require fresh replay.

`byte_certificates.trame` is an ordinary Trame host `!s2` library. Its
construction targets the existing [bytes package](../bytes/README.md): five
ordered goals and a 1,036-node candidate body. The first four roots use
256 ascending `eval` instances and one `enum` each (roots 256, 513, 770,
1027); eight composition nodes give the fifth root at 1035. It uses data
factories and canonical serialization, **not** an evaluator, inference
engine or proof-checking oracle. These counts describe the construction,
not independent acceptance of its output.

```text
r_cg_byte_package(c) -> owned refs[goalsRaw, bodyRaw]
r_cg_package_drop(package)
```

The caller owns both returned byte buffers and the refs object; no buffer
borrows the temporary proof arena. Separate calls must not share writable
storage. `r_cg_package_drop(nil)` is permitted; dropping a nonnil package
consumes it and both buffers, not the caller's context. Do not drop or use
those handles again. The wrapper cleans captured construction state on
failure, but the unchanged context/buffer/canonical constructors do not
offer a proven strong out-of-memory exception guarantee. The CLI exits on
failure; do not claim recoverable-OOM allocation safety or continue after
resource failure. Fatal host writes can exit without running this cleanup.

## CLI and isolated build

The [CLI](../generator_cli/byte_generator_main.trame) accepts:

```text
proof-gen bytes NEW_DIRECTORY
```

It creates only a fresh directory with `goals.trc` and `body.trc`, refuses
existing outputs, delegates complete file write/flush/close checks to the
unchanged host helpers, and checks stdout flush. The stdout record is
`trame.proof-generation/1`, `status candidate`, `released ~`; it is never a
checked or released verdict. Require exit 0 as well as the complete record:
a flush failure can occur **after** candidate text has been written. Failed
operations may leave partial files in the newly created output directory;
none has acceptance authority. Use a private, non-concurrently-mutated
parent directory: this CLI does not add protection against a hostile path
replacement race beyond the existing host's path checks.

The [standalone manifest](../generator_cli/manifest.trc) is **not** installed
into the protected `bootstrap/host/tools.trc`. In a fresh private scratch
tree, copy the exact relative source paths selected by all its groups,
including the host entry and both program entry points. Copy this manifest
to the scratch tree's `bootstrap/host/tools.trc` only. Freeze the manifest,
ordered source bytes, startup identity and command settings before checks.
From that scratch root use an absolute path to the separately trusted
startup (not PowerShell's `start` alias):

```powershell
& $Start build proof_gen $Generator
& $Start check proof_gen $Generator $InputPin
& $Start build proof_gen_tests $Tests
& $Start check proof_gen_tests $Tests $TestInputPin
& $Tests
& $Generator bytes $Out
```

`$Generator`, `$Tests` and `$Out` are absolute fresh paths in private scratch;
`$Out` must not exist, but its parent must. Check each exit code immediately.
Obtain the two program-specific input pins from the build receipts and
independently bind them to the frozen manifest/source closure; a product
hash or this branch's HEAD is not an input pin. Keep startup/product pins
and receipts outside any installation. The existing host adapters, startup,
compiler and OS remain explicit trust inputs. No protected checker,
compiler, host wiring or release profile changes here.

## Exact-byte binding and separate replay

Do not treat the generator's chosen goals as an independent obligation set.
The independently selected baseline is `proofs/compiler/bytes/goals.trc`,
pinned with its source roles by `proofs/compiler/bytes/problem.trc` to source
revision `6080ea2d874b780df47a1633ca994de011b37029`. Preserve that entire
baseline package. The current integration reseal changes only its metadata bindings;
the `6080ea2` origin and mathematical body remain historical and unchanged.
A checker verdict binds exact supplied artifacts; it does
not itself establish source-to-goal correspondence or validate every source
file named by the problem. Independently validate the baseline's role pins.

After generation, the following PowerShell procedure copies that baseline
problem to a fresh local problem, requires exact baseline goal bytes, and
wraps **only** the generated body's payload without parsing or reserializing
it. It also requires byte-for-byte identity with the original derivation;
this is a regression comparison, not a second proof checker. `$Repo` is the
absolute frozen worktree root, `$Out` the generated directory, and `$Checker`
an absolute separately trusted read-only `recovery-verify` executable. Do
not select or rebuild a checker from the generator's manifest.

```powershell
$ErrorActionPreference = 'Stop'
function Require-SameBytes([byte[]] $a, [byte[]] $b, [string] $label) {
    if ($a.Length -ne $b.Length) { throw "$label length differs" }
    for ($i = 0; $i -lt $a.Length; $i++) {
        if ($a[$i] -ne $b[$i]) { throw "$label differs at byte $i" }
    }
}
function Write-NewBytes([string] $path, [byte[]] $bytes) {
    $file = [IO.File]::Open($path, [IO.FileMode]::CreateNew,
                           [IO.FileAccess]::Write, [IO.FileShare]::None)
    try { $file.Write($bytes, 0, $bytes.Length); $file.Flush($true) }
    finally { $file.Dispose() }
}
$baseline = Join-Path $Repo 'proofs/compiler/bytes'
$goals = [IO.File]::ReadAllBytes((Join-Path $baseline 'goals.trc'))
Require-SameBytes $goals ([IO.File]::ReadAllBytes((Join-Path $Out 'goals.trc'))) 'goals'
$selectedPath = Join-Path $Out 'selected-goals.trc'
$problemPath = Join-Path $Out 'problem.trc'
$derivationPath = Join-Path $Out 'derivation.trc'
Write-NewBytes $selectedPath $goals
$problem = [IO.File]::ReadAllBytes((Join-Path $baseline 'problem.trc'))
Write-NewBytes $problemPath $problem
$sha = (Get-FileHash -LiteralPath $problemPath -Algorithm SHA256).Hash.ToLowerInvariant()
$body = [IO.File]::ReadAllBytes((Join-Path $Out 'body.trc'))
if ($body.Length -lt 6 -or $body[0] -ne 33 -or $body[1] -ne 49 -or
    $body[2] -ne 32 -or $body[3] -ne 40 -or
    $body[$body.Length - 2] -ne 41 -or $body[$body.Length - 1] -ne 10) {
    throw 'Expected !1 body record with one LF terminator, without BOM'
}
$utf8 = [Text.UTF8Encoding]::new($false)
$prefix = $utf8.GetBytes('!1 (body ')
$shaToken = if ($sha -cmatch '^[0-9]') { "'$sha'" } else { $sha }
$suffix = $utf8.GetBytes(" format trame.derivation/1 problem (bytes $($problem.Length) name problem sha256 $shaToken))`n")
$stream = [IO.MemoryStream]::new()
try {
    $stream.Write($prefix, 0, $prefix.Length)
    $stream.Write($body, 3, $body.Length - 4)
    $stream.Write($suffix, 0, $suffix.Length)
    $derivation = $stream.ToArray()
} finally { $stream.Dispose() }
Require-SameBytes ([IO.File]::ReadAllBytes((Join-Path $baseline 'derivation.trc'))) $derivation 'derivation'
Write-NewBytes $derivationPath $derivation
Get-FileHash -LiteralPath $selectedPath, $problemPath, $derivationPath, (Join-Path $Out 'body.trc') -Algorithm SHA256
& $Checker derivation $problemPath $selectedPath $derivationPath
if ($LASTEXITCODE -ne 0) { throw "Derivation checker failed: $LASTEXITCODE" }
```

Require the exact compact result
`!1 (format trame.derivation-result/1 released ~ status checked)` **and exit
0**, preserving stdout/stderr and the checker identity. Preserve original
bytes and hashes throughout; do not use text pipelines, `Out-File` or newline
normalization on artifacts. The body document has a transport `!1 ` prefix
and LF; only its intervening record is the derivation's `body` value. The
problem reference binds the exact new problem file, including its LF, not
the body file or an empty placeholder. Record source/input/product/tool
identities, commands, settings, start/end and failures for each attempt.

## Validation batch (owner-run after freeze)

`proof_gen_tests` creates and drops nine packages in one process. It compares
both buffers before mutation, checks distinct owned handles, mutates each
new package to detect shared backing storage, drops it, and continues using
the retained original. Require exit 0 and the complete
`trame.proof-generation-test/1` record with `calls 9`, `status passed`,
`released ~`. This is a repeatability/ownership/lifecycle regression, not an
allocation measurement, checker, CLI failure harness or OOM recovery test.

Run the following CLI controls separately, retaining evidence and using
fresh destinations per case. Never infer success just from stdout text.

| Control | Required observation |
|---|---|
| Missing/extra arguments; unknown generator | Nonzero exit (2 for ordinary invalid input), no output directory created |
| Existing directory or ordinary file destination, with retained sentinel bytes | Nonzero exit (2 for ordinary I/O failure); existing contents unchanged |
| Missing parent, unsafe/reparse destination or denied directory creation | Nonzero exit; no accepted candidate |
| Two fresh successful destinations | Exit 0, complete candidate receipts, both files identical across runs; exact baseline comparison and separate replay above succeed |
| File creation/zero/error/invalid-count/flush/close failure | Nonzero exit, no accepted candidate; inspect any leftovers only inside the private output directory |
| Stdout zero/error/invalid-count write; stdout flush failure | Nonzero exit even if files are complete or candidate text was emitted |
| Extra argument to `proof_gen_tests` | Nonzero exit, no passed receipt |

File/stdout fault injection requires an isolated validation harness; if it
is unavailable, report that coverage as pending. Short positive writes must
be completed, while zero/error/invalid counts and failed flush/close must
fail. Exercise final stdout flush itself, not only a broken write. Do not
modify the protected host to induce failures. The ordinary test executable
does not inject these faults. Repeat
the bytes slice's negative controls against newly wrapped candidates:
missing enum case, swapped first two cases and wrong substitution premise
must all be refused by the separate checker. Unchanged artifacts cannot
stand in for checking the final generated bytes.

A compiler proof still needs the source correspondence and complete
independent obligation generator listed in the [proof index](../README.md).
No release authority is claimed.
