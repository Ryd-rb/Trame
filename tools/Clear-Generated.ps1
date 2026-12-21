# Explicitly named component outputs only. Run after the final test and push.
[CmdletBinding(SupportsShouldProcess)]
param([Parameter(Mandatory)][string[]] $Task, [switch] $RejectedReview)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$root = (Get-Item -LiteralPath (Join-Path $PSScriptRoot '..')).FullName
if ((Get-Location).Path -ne $root) { throw 'Invoke in the canonical project root' }
$cache = Join-Path $root '.trame-build'
if (-not (Test-Path -LiteralPath $cache)) { return }
function Assert-TrameDirectory([string] $Path) {
    $entry = Get-Item -LiteralPath $Path -Force
    if (-not $entry.PSIsContainer -or ($entry.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
        throw "Expected a regular directory $Path"
    }
    if ((Resolve-Path -LiteralPath $Path).Path -cne $entry.FullName) { throw "Ambiguous directory $Path" }
}
function Assert-TrameChildren([string] $Path, [string[]] $Allowed) {
    foreach ($item in (Get-ChildItem -LiteralPath $Path -Force)) {
        if ($item.Name -cnotin $Allowed) { throw "Unrecognized entry $($item.FullName)" }
    }
}
Assert-TrameDirectory $root
Assert-TrameDirectory $cache
$origin = git rev-parse --verify origin/main
if ($LASTEXITCODE -ne 0) { throw 'Missing durable upstream' }
$remote = git ls-remote --exit-code origin refs/heads/main
if ($LASTEXITCODE -ne 0 -or ($remote -split '\s+')[0] -ne $origin) { throw 'Verify origin/main before cleanup' }
$plan = [Collections.Generic.List[object]]::new()
foreach ($id in ($Task | Sort-Object -Unique)) {
    if ($id -cnotmatch '^[a-z0-9][a-z0-9-]{0,62}$') { throw 'Invalid task name' }
    $brief = node session.mjs brief $id | ConvertFrom-Json
    $required = if ($RejectedReview) { 'review' } else { 'accepted' }
    if ($LASTEXITCODE -ne 0 -or $brief.state.status -ne $required -or $brief.changedSubmissions.Count) {
        throw "Unexpected state or stale component $id"
    }
    $record = $brief.state
    if ($RejectedReview) {
        $ref = 'progress/reviews/{0}-{1:D3}.json' -f $id, $record.submission
        $report = Get-Content -LiteralPath $ref -Raw | ConvertFrom-Json
        if ($report.task -cne $id -or $report.tree -cne $record.tree -or $report.submission -ne $record.submission -or
            $report.decision -cne 'reject' -or $report.reviewer -in $brief.contributors) {
            throw "Rejected review does not match $id"
        }
        $record | Add-Member -NotePropertyName review -NotePropertyValue $ref
        $record | Add-Member -NotePropertyName reviewer -NotePropertyValue $report.reviewer
    }
    $eventPath = 'progress/events/{0:D8}/event.json' -f $record.sequence
    foreach ($retained in @($eventPath, $record.review, "$($brief.owns)evidence.json")) {
        git cat-file -e "${origin}:$retained"
        if ($LASTEXITCODE -ne 0) { throw "No remote retention proof for $retained" }
    }
    git diff --exit-code --quiet $origin -- $eventPath $record.review $brief.owns
    if ($LASTEXITCODE -ne 0) { throw "Local retention differs from upstream for $id" }
    $review = "review-$id-$($record.submission)-$($record.reviewer)"
    if ($review -cnotmatch '^[a-z0-9-]+$') { throw 'Unexpected reviewer name' }
    foreach ($name in @($id,$review)) {
        $path = [IO.Path]::GetFullPath((Join-Path $cache $name))
        if ([IO.Path]::GetDirectoryName($path) -cne $cache) { throw "Outside scratch directory $path" }
        if (-not (Test-Path -LiteralPath $path)) { continue }
        Assert-TrameDirectory $path
        if ((Get-Item -LiteralPath $path).FullName -cne $path) { throw "Unexpected target $path" }
        $items = @(Get-ChildItem -Force -LiteralPath $path -Recurse)
        foreach ($child in $items) {
            if ($child.Attributes -band [IO.FileAttributes]::ReparsePoint) { throw "Link $($child.FullName)" }
        }
        $target = $path
        if ($name -eq $review) {
            Assert-TrameChildren $path @('design','implementation','build')
            $target = Join-Path $path 'build'
            foreach ($part in @('design','implementation')) {
                $partPath = Join-Path $path $part
                Assert-TrameDirectory $partPath
                foreach ($file in (Get-ChildItem -File -Force -LiteralPath $partPath -Recurse)) {
                    $rel = [IO.Path]::GetRelativePath($path,$file.FullName)
                    $source = Join-Path $root $rel
                    if (-not (Test-Path -LiteralPath $source -PathType Leaf) -or
                        (Get-FileHash -LiteralPath $source).Hash -ne (Get-FileHash -LiteralPath $file.FullName).Hash) {
                        throw "Retain changed review file $rel"
                    }
                }
            }
        }
        Assert-TrameDirectory $target
        Assert-TrameChildren $target @('debug','release','tmp','.rustc_info.json','CACHEDIR.TAG')
        $marker = Get-Content -LiteralPath (Join-Path $target 'CACHEDIR.TAG') -TotalCount 1
        if ($marker -cne 'Signature: 8a477f597d28d172789f06886806bc55') { throw "Missing Cargo tag $target" }
        foreach ($profile in @('debug','release')) {
            $folder = Join-Path $target $profile
            if (Test-Path -LiteralPath $folder) {
                Assert-TrameDirectory $folder
                Assert-TrameChildren $folder @('.fingerprint','build','deps','examples','incremental',
                    '.cargo-artifact-lock','.cargo-build-lock','.cargo-lock','trame-inventory.exe',
                    'trame-inventory.d','trame_inventory.pdb','tramec.exe','tramec.pdb','tramec.d')
            }
        }
        $tmp = Join-Path $target 'tmp'
        if (Test-Path -LiteralPath $tmp) {
            foreach ($entry in (Get-ChildItem -LiteralPath $tmp -Force)) {
                if ($id -ne 'inventory' -or $entry.Name -cnotmatch '^(files|stdin)-[0-9]+-[0-9]+$') {
                    throw "Unknown temporary output $($entry.FullName)"
                }
            }
        }
        $files = @($items | Where-Object { -not $_.PSIsContainer })
        $plan.Add([pscustomobject]@{Path=$path; Files=$files.Count; LogicalBytes=($files | Measure-Object Length -Sum).Sum})
    }
}
foreach ($item in $plan) {
    $path = $item.Path
    $fragment = [IO.Path]::GetRelativePath($root,$path).Replace('/','\')
    foreach ($writer in (Get-CimInstance Win32_Process -Filter "Name='cargo.exe' OR Name='rustc.exe' OR Name='clippy-driver.exe' OR Name='rustdoc.exe' OR Name='trame-inventory.exe' OR Name='tramec.exe'")) {
        if (-not $writer.CommandLine -or $writer.CommandLine.Replace('/','\').Contains($fragment,[StringComparison]::OrdinalIgnoreCase)) {
            throw "Build or test writer may own $path"
        }
    }
    if ($PSCmdlet.ShouldProcess($path, "Retire $($item.Files) regenerable files ($($item.LogicalBytes) logical bytes)")) {
        Assert-TrameDirectory $path
        if ([IO.Path]::GetDirectoryName((Resolve-Path -LiteralPath $path).Path) -cne $cache) {
            throw "Unexpected resolved target $path"
        }
        Remove-Item -LiteralPath $path -Recurse -ErrorAction Stop
        if (Test-Path -LiteralPath $path) { throw "Incomplete cleanup $path" }
        $item
    }
}
