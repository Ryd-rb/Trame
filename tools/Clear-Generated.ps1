# Explicitly named component outputs only. Run after the final test and push.
[CmdletBinding(SupportsShouldProcess)]
param([Parameter(Mandatory)][string[]] $Task, [switch] $RejectedReview, [string[]] $Session = @())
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
function Assert-TrameStreams([string] $Path) {
    Assert-TrameDirectory $Path
    Assert-TrameChildren $Path @('source-stream','preopt-stream','postopt-stream','target-stream','binary-stream','stage-results.trc')
    if (Get-ChildItem -LiteralPath $Path -Directory -Force) { throw "Unexpected nested run data $Path" }
}
function Assert-TrameScratchSet([string] $Path, [string[]] $Names) {
    Assert-TrameDirectory $Path
    Assert-TrameChildren $Path $Names
    foreach ($n in $Names) {
        if (-not (Test-Path -LiteralPath (Join-Path $Path $n) -PathType Leaf)) { throw "Expected file $Path / $n" }
    }
}
function Get-TrameCacheEntries([string] $Folder) {
    Assert-TrameDirectory $Folder
    $pending = [Collections.Generic.Stack[string]]::new()
    $pending.Push($Folder)
    while ($pending.Count) {
        foreach ($child in Get-ChildItem -Force -LiteralPath ($pending.Pop())) {
            if ($child.Name -ieq '.git' -or ($child.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
                throw "Worktree or redirected cache member $($child.FullName)"
            }
            if ($child.PSIsContainer) { $pending.Push($child.FullName) }
            $child
        }
    }
}
function Add-TrameToolCache([string] $Id) {
    if ($Id -cnotmatch '^[a-zA-Z0-9][a-zA-Z0-9_-]{0,62}$') { throw 'Invalid build session' }
    . (Join-Path $PSScriptRoot 'Export-Trame.ps1')
    $parent = Join-Path $cache 'self-host-tools'
    $folder = Join-Path $parent $Id
    if (!(Test-Path -LiteralPath $parent)) { return }
    Assert-TrameDirectory $parent
    if (!(Test-Path -LiteralPath $folder)) { return }
    $entries = @(Get-TrameCacheEntries $folder)
    $logs = Join-Path $root "private/self-host-$Id"
    Assert-PlainPath "$logs/inputs.json"
    if (!$entries.Count) {
        $script:plan.Add([pscustomobject]@{Path=$folder; Files=0; LogicalBytes=0})
        return
    }
    $incomplete = !(Test-Path -LiteralPath "$logs/tools.json")
    if ($incomplete) {
        # An interrupted Prepare can have successful, individually bound
        # products but no aggregate receipt. Never synthesize a pass marker.
        $tools = @{}
        Assert-PlainPath "$logs/tools"
        foreach ($file in Get-ChildItem -LiteralPath "$logs/tools" -File -Force) {
            $tools[$file.Name] = Get-Pin $file.FullName
        }
    } else {
        Assert-PlainPath "$logs/tools.json"
        $tools = Get-Content -LiteralPath "$logs/tools.json" -Raw | ConvertFrom-Json -AsHashtable
    }
    $expected = foreach ($image in $tools.Keys) {
        if ($image -cnotmatch '^(Vault\.dll|trame-approval\.dll|(?:launch|protocol|recovery|recovery-verify|recovery(?:-[a-z]+)*-tests|trame-(?:pair|closure|inventory|adversary))\.exe)$') {
            throw "Unknown tool $image"
        }
        $name = if ($image -ceq 'Vault.dll') { 'private-storage' } else { [IO.Path]::GetFileNameWithoutExtension($image) }
        $keys = @($name)
        if ($name -cin 'launch','recovery','recovery-verify' -and (Test-Path -LiteralPath "$folder/repeat-$name")) {
            $keys += "repeat-$name"
        }
        foreach ($key in $keys) {
            $dir = Join-Path $folder $key
            $label = if ($key -ceq $name) { "build-$name" } else { $key }
            $receipt = "$logs/logs/$label"
            Assert-PlainPath "$receipt.end"
            if ((Get-Content -LiteralPath "$receipt.end" -Raw | ConvertFrom-Json).exit -ne 0 -or
                (Get-Pin "$dir/$image") -cne $tools[$image] -or (Get-Pin "$logs/tools/$image") -cne $tools[$image]) {
                throw "Unretained tool $image"
            }
            $members = @($image)
            if ($image -cne 'Vault.dll') {
                Assert-PlainPath "$receipt.inputs.json"
                $facts = Get-Content -LiteralPath "$receipt.inputs.json" -Raw | ConvertFrom-Json
                if ($facts.image -cne $tools[$image] -or (Get-Pin "$dir/$name.obj") -cne $facts.object -or
                    (Get-Pin "$dir/$name.map") -cne $facts.map -or (Get-Pin "$receipt.map") -cne $facts.map) {
                    throw "Changed tool intermediates $image"
                }
                $members += @("$name.obj","$name.map","$name.includes.json")
                if ($image -ceq 'trame-approval.dll') { $members += @("$name.lib","$name.exp") }
            }
            Assert-TrameChildren $dir $members
            $key
        }
    }
    if (!$expected -or @($entries | Where-Object { $_.PSIsContainer -and $_.Parent.FullName -cne $folder }).Count) {
        throw 'Unexpected nested tool output'
    }
    if ($incomplete) {
        foreach ($dir in $entries | Where-Object { $_.PSIsContainer -and $_.Name -cnotin $expected }) {
            $name = $dir.Name
            if ($name -cnotmatch '^recovery(?:-[a-z]+)*-tests$') { throw "Unknown partial build $name" }
            $receipt = "$logs/logs/build-$name"
            Assert-PlainPath "$receipt.start"
            Assert-PlainPath "$receipt.end"
            $start = Get-Content -LiteralPath "$receipt.start" -Raw | ConvertFrom-Json
            $status = Get-Content -LiteralPath "$receipt.end" -Raw | ConvertFrom-Json
            $leaf = "$name.includes.json"
            if ($status.exit -eq 0 -or $start.mode -cne 'Prepare' -or $start.session -cne $Id -or
                [IO.Path]::GetFullPath($start.directory) -cne $dir.FullName -or $leaf -cnotin $start.arguments) {
                throw "Missing failed build record $name"
            }
            Assert-TrameChildren $dir.FullName @($leaf)
            if ((Get-Pin "$($dir.FullName)/$leaf") -cne (Get-Pin "$receipt.includes.json")) {
                throw "Retain the failed tool diagnostic $name"
            }
            $expected = @($expected) + $name
        }
    }
    Assert-TrameChildren $folder $expected
    $files = @($entries | Where-Object { !$_.PSIsContainer })
    $script:plan.Add([pscustomobject]@{Path=$folder; Files=$files.Count; LogicalBytes=($files | Measure-Object Length -Sum).Sum})
}
Assert-TrameDirectory $root
Assert-TrameDirectory $cache
$origin = git rev-parse --verify origin/main
if ($LASTEXITCODE -ne 0) { throw 'Missing durable upstream' }
$remote = git ls-remote --exit-code origin refs/heads/main
if ($LASTEXITCODE -ne 0 -or ($remote -split '\s+')[0] -ne $origin) { throw 'Verify origin/main before cleanup' }
$plan = [Collections.Generic.List[object]]::new()
if ($Session.Count -or $Task -contains 'self-host-tools') {
    if ($Task.Count -ne 1 -or $Task[0] -cne 'self-host-tools' -or !$Session.Count -or $RejectedReview) {
        throw 'Give self-host-tools a separate explicit list of completed sessions'
    }
    foreach ($source in 'bootstrap/recovery','bootstrap/verify','bootstrap/host','tools/Verify-SelfHost.ps1','compiler.trc') {
        git cat-file -e "${origin}:$source"
        if ($LASTEXITCODE) { throw "Unretained source $source" }
        git diff --exit-code --quiet $origin -- $source
        if ($LASTEXITCODE) { throw "Changed tool source $source" }
    }
    foreach ($run in ($Session | Sort-Object -Unique)) { Add-TrameToolCache $run }
    $Task = @()
}
$standalone = @{
    'self-host' = @('bootstrap/portable', 'README.md')
    'cuts-02' = @('progress/provisional/refinement/cuts-02', 'checkpoint-0001.json')
    'select-02' = @('progress/provisional/rv64i/select-02', 'checkpoint-0001.json')
    'events-02' = @('progress/provisional/web-events/events-02', 'checkpoint-0001.json')
    'transfers-02' = @('progress/provisional/tasks/transfers-02', 'checkpoint-0001.json')
    'rvmodel-02' = @('progress/provisional/isa-models/rvmodel-02', 'checkpoint-0001.json')
    'stdlib-paths' = @('stdlib/paths', 'CHECKS.md')
    'stdlib-indexes' = @('stdlib/indexes', 'CHECKS.md')
    'collections-bench' = @('benchmarks/collections', 'results/initial/samples.trc')
    'collections-prof' = @('benchmarks/collections', 'results/initial/profile.md')
    'stdlib-graphs' = @('stdlib/graphs', 'CHECKS.md')
    'stdlib-trees' = @('stdlib/trees', 'CHECKS.md')
    'stdlib-numbers' = @('stdlib/numbers', 'CHECKS.md')
    'stdlib-hash' = @('stdlib/hash', 'CHECKS.md')
    'rivo-front' = @('bootstrap/rivo/front', 'INTERFACE.md')
    'rivo-rv' = @('bootstrap/rivo/rv', 'INTERFACE.md')
    'rivo-x64' = @('bootstrap/rivo/x64', 'INTERFACE.md')
    'rivo-arm' = @('bootstrap/rivo/arm', 'INTERFACE.md')
    'rivo-verify' = @('bootstrap/rivo/verify', 'INTERFACE.md')
    'rivo-opt' = @('bootstrap/rivo/opt', 'INTERFACE.md')
    'rivo-sys' = @('bootstrap/rivo/sys', 'INTERFACE.md')
    'rivo-scheck' = @('bootstrap/rivo/scheck', 'INTERFACE.md')
    'rivo-driver' = @('bootstrap/rivo/driver', 'INTERFACE.md')
    'rivo-audit' = @('bootstrap/rivo/audit', 'INTERFACE.md')
    'hardware-lab' = @('benchmarks/hardware', 'evidence/rv64.trc')
    'native-bootstrap' = @('bootstrap/native', 'README.md')
    'compiler-rebuild' = @('bootstrap/rebuild', 'evidence/batch.trc')
    'compiler-recheck' = @('bootstrap/rebuild', 'evidence/check.trc')
    'compiler-portable' = @('bootstrap/portable', 'evidence/rebuild.trc')
    'surface-kernel' = @('bootstrap/kernel', 'README.md')
    'surface-finite' = @('bootstrap/finite', 'README.md')
    'surface-gpu' = @('bootstrap/gpu', 'README.md')
    'device-player' = @('bootstrap/surface', 'README.md')
    'surface-player' = @('bootstrap/surface', 'README.md')
    'ports-01' = @('progress/provisional/devices/ports-01', 'checkpoint-0001.json')
    'stdlib-collections' = @('stdlib/collections', 'CHECKS.md')
    'compact-04-approval' = @('progress/provisional/release/compact-04', 'checkpoint-0001.json')
    'compact-04-package' = @('progress/provisional/release/compact-04', 'checkpoint-0001.json')
    'snapshot-02' = @('progress/provisional/capture/snapshot-02', 'checkpoint-0001.json')
    'typed-02' = @('progress/provisional/systems-ir/typed-02', 'checkpoint-0001.json')
    'sequent-02' = @('progress/provisional/symbolic/sequent-02', 'checkpoint-0001.json')
    'audit-01' = @('progress/provisional/bootstrap-audit/audit-01', 'checkpoint-0001.json')
    'encoder-01' = @('progress/provisional/self-host/encoder-01', 'checkpoint-0004.json')
    'lex-01' = @('progress/provisional/self-host/encoder-01', 'checkpoint-0003.json')
    'decode-lex' = @('progress/provisional/self-host/encoder-01', 'checkpoint-0004.json')
    'module-03' = @('progress/provisional/wasm/module-03', 'checkpoint-0001.json')
    'w1-verify-03' = @('progress/provisional/wasm-check/decode-02', 'checkpoint-0001.json')
    'module-02' = @('progress/provisional/wasm/module-02', 'checkpoint-0001.json')
    'decode-02' = @('progress/provisional/wasm-check/decode-02', 'checkpoint-0001.json')
    'profile' = @('implementation/profile', 'evidence.json')
    'checker-data' = @('implementation/checker-data', 'evidence.json')
    'data' = @('implementation/data', 'evidence.json')
    'transfers-01' = @('progress/provisional/tasks/transfers-01', 'checkpoint-0001.json')
    'events-01' = @('progress/provisional/web-events/events-01', 'checkpoint-0001.json')
    'select-01' = @('progress/provisional/rv64i/select-01', 'checkpoint-0001.json')
    'sequent-01' = @('progress/provisional/symbolic/sequent-01', 'checkpoint-0001.json')
    'ownership-01' = @('progress/provisional/regions/ownership-01', 'checkpoint-0001.json')
    'cuts-01' = @('progress/provisional/refinement/cuts-01', 'checkpoint-0001.json')
    'jobs' = @('implementation/jobs', 'evidence.json')
    'process' = @('implementation/process', 'evidence.json')
    'exchange' = @('implementation/exchange', 'evidence.json')
    'formalizer-demo' = @('implementation/formalizer-demo', 'evidence.json')
    'direct-01' = @('progress/provisional/synthesis/direct-01', 'checkpoint-0001.json')
    'corpus-01' = @('progress/provisional/adversary/corpus-01', 'checkpoint-0001.json')
    'module-01' = @('progress/provisional/wasm/module-01', 'checkpoint-0001.json')
    'decode-01' = @('progress/provisional/wasm-check/decode-01', 'checkpoint-0001.json')
    'snapshot-01' = @('progress/provisional/capture/snapshot-01', 'checkpoint-0001.json')
    'repair-02' = @('progress/provisional/synthesis/repair-02', 'checkpoint-0001.json')
    'typed-01' = @('progress/provisional/systems-ir/typed-01', 'checkpoint-0001.json')
    'rvmodel-01' = @('progress/provisional/isa-models/rvmodel-01', 'checkpoint-0001.json')
    'authority-02' = @('progress/provisional/release/authority-02', 'checkpoint-0001.json')
    'intent-01' = @('progress/provisional/alignment/intent-01', 'checkpoint-0001.json')
    'closure-01' = @('progress/provisional/release/closure-01', 'checkpoint-0003.json')
}
$collections = @('avl','robin_map','bplus','red_black','indexed_heap','patricia','rollback_dsu',
    'adjacency','rank_select','interval_tree','monotone_queue')
$collectionLabs = @($collections | ForEach-Object { "lab-$_" })
$collectionTargets = @($collections | ForEach-Object { "stdlib-$_"; "lab-$_" })
foreach ($collection in $collections) {
    $standalone["stdlib-$collection"] = @("stdlib/$collection", 'CHECKS.md')
    $standalone["lab-$collection"] = @("stdlib/$collection", 'lab/Cargo.lock')
}
# Cargo and the comparison drivers only built the retained predecessor.
# The build inputs must remain reachable through the verified default branch.
$buildRevision = '38d482a31bf9d7e7791bc1f37767c46226208dfe'
git merge-base --is-ancestor $buildRevision $origin
if ($LASTEXITCODE) { throw 'Comparison build revision unavailable upstream' }
git cat-file -e "${origin}:progress/retirement.json"
if ($LASTEXITCODE) { throw 'Unretained retirement binding' }
foreach ($id in ($Task | Sort-Object -Unique)) {
    # Underscores are allowed only for the explicitly registered packet targets.
    if ($id -cnotmatch '^[a-z0-9][a-z0-9-]{0,62}$' -and $id -cnotin $collectionTargets) { throw 'Invalid task name' }
    if ($standalone.ContainsKey($id)) {
        if ($RejectedReview) { throw 'Expected a submitted work order for a rejected review' }
        $sourceDir,$evidence = $standalone[$id]
        Assert-TrameDirectory (Join-Path $root $sourceDir)
        $requiredEvidence = @($evidence)
        if ($id -ceq 'self-host') {
            foreach ($binding in 'compiler.trc','bootstrap/verify','progress/provisional/self-host/compiler-01/checkpoint-0039.json') {
                git cat-file -e "${buildRevision}:$binding"
                if ($LASTEXITCODE) { throw "No retained compiler evidence $binding" }
            }
        }
        if ($id -ceq 'compiler-portable') {
            $requiredEvidence = @('Cargo.toml','Cargo.lock','seed/Cargo.toml','evidence/rebuild.trc','evidence/powers.trc','evidence/sites.trc','README.md')
            $emitter = 'progress/provisional/self-host/encoder-01/work/emitter.trame'
            git cat-file -e "$($buildRevision):$emitter"
            if ($LASTEXITCODE -ne 0) { throw 'Unretained Trame emitter' }
            $pass = 'progress/provisional/self-host/encoder-01/work/powers.trame'
            git cat-file -e "$($buildRevision):$pass"
            if ($LASTEXITCODE -ne 0) { throw 'Unretained Trame optimizer' }
            $locations = 'progress/provisional/self-host/encoder-01/work/sites.trame'
            git cat-file -e "$($buildRevision):$locations"
            if ($LASTEXITCODE -ne 0) { throw 'Unretained Trame location generator' }
            git diff --exit-code --quiet $origin -- $emitter $pass $locations bootstrap/rebuild tools/power-check.mjs
            if ($LASTEXITCODE -ne 0) { throw 'Unretained portable compiler inputs' }
        }
        if ($id -cin @('compiler-rebuild','compiler-recheck')) {
            $requiredEvidence = @(
                'Cargo.toml','Cargo.lock','check/Cargo.toml','check/Cargo.lock','inputs.tsv','README.md',
                'evidence/batch.trc','evidence/check.trc',
                'evidence/borrowed-words/batch.trc','evidence/borrowed-words/check.trc'
            )
        }
        if ($id -cin @('module-03','w1-verify-03')) {
            # Both builds contributed to the same public numeric replays.
            $cases = 'progress/provisional/wasm/module-03/work/results'
            foreach ($proof in @('binary.wasm','target.trc','maps.trc','rows.tsv','tools.tsv','split-replay.trc')) {
                git cat-file -e "$($buildRevision):$cases/$proof"
                if ($LASTEXITCODE -ne 0) { throw "Unretained numeric replay $proof" }
            }
            git diff --exit-code --quiet $origin -- $cases
            if ($LASTEXITCODE -ne 0) { throw 'Numeric replay differs from retained evidence' }
        }
        if ($id.StartsWith('rivo-', [StringComparison]::Ordinal)) {
            $requiredEvidence += @('Cargo.lock','Cargo.toml')
            $sources = @('bootstrap/rivo','tools/rivo.mjs','tools/rivo-check.mjs','tools/rivo-audit-check.mjs','tools/verify.mjs',
                'bootstrap/native','examples/split.trame','stdlib','implementation/wire','implementation/vm',
                'implementation/checker-core','implementation/data','progress/provisional/systems-ir/typed-02/work',
                'progress/provisional/bootstrap-audit/audit-01/work','progress/provisional/self-host/encoder-01/work',
                'progress/provisional/rv64i/select-02/work','progress/provisional/isa-models/rvmodel-02/work')
            foreach ($proof in ($sources + 'bootstrap/rivo/driver/evidence/driver.trc' + 'bootstrap/rivo/driver/evidence/audit.trc')) {
                git cat-file -e "${buildRevision}:$proof"
                if ($LASTEXITCODE -ne 0) { throw "Unretained RIVO dependency $proof" }
            }
            git diff --exit-code --quiet $origin -- @sources
            if ($LASTEXITCODE -ne 0) { throw 'Unretained RIVO source' }
            $unknown = git ls-files --others -- @sources
            if ($LASTEXITCODE -ne 0 -or $unknown) { throw 'Untracked RIVO source' }
        }
        if ($id -ceq 'hardware-lab') {
            $requiredEvidence += @('Cargo.lock','Cargo.toml','README.md')
            $sources = @('examples/split.trame','examples/split.contract.trc','tools/hardware-check.mjs',
                'tools/rv-proof.mjs','tools/verify.mjs','implementation/wire','implementation/vm',
                'progress/provisional/rv64i/select-02/work','progress/provisional/refinement/cuts-02/work')
            foreach ($proof in $sources) {
                git cat-file -e "${buildRevision}:$proof"
                if ($LASTEXITCODE -ne 0) { throw "Unretained hardware dependency $proof" }
            }
            git diff --exit-code --quiet $origin -- @sources
            if ($LASTEXITCODE -ne 0) { throw 'Unretained hardware proof input' }
            $other = git ls-files --others -- @sources
            if ($LASTEXITCODE -ne 0 -or $other) { throw 'Untracked hardware dependency' }
        }
        if ($id -cin @('surface-kernel','surface-finite','surface-gpu','surface-player','device-player')) {
            $requiredEvidence += @('Cargo.lock','Cargo.toml')
            foreach ($proof in @('bootstrap/surface/sample/main.trame','bootstrap/surface/sample/dial.trame',
                'bootstrap/surface/sample/clock.trame','bootstrap/surface/sample/README.trame',
                'bootstrap/gpu/Cargo.lock','bootstrap/kernel/Cargo.lock','bootstrap/finite/Cargo.lock',
                'bootstrap/surface/Cargo.lock','bootstrap/source/Cargo.toml','bootstrap/source/Cargo.lock',
                'bootstrap/source/README.md','tools/tramec-surface.mjs','tools/verify.mjs')) {
                git cat-file -e "${buildRevision}:$proof"
                if ($LASTEXITCODE -ne 0) { throw "Unretained surface dependency $proof" }
            }
            $sources = @('bootstrap/source','bootstrap/kernel','bootstrap/gpu','bootstrap/finite','bootstrap/surface',
                'bootstrap/native','implementation/wire','implementation/data','progress/provisional/systems-ir/typed-02/work',
                'tools/tramec-surface.mjs','tools/verify.mjs')
            git diff --exit-code --quiet $origin -- @sources
            if ($LASTEXITCODE -ne 0) { throw 'Unretained surface compiler or sample source' }
            $unknown = git ls-files --others -- @sources
            if ($LASTEXITCODE -ne 0 -or $unknown) { throw 'Untracked surface source' }
        }
        if ($id -cin $collectionTargets) {
            $requiredEvidence = @('CHECKS.md','checks/Cargo.toml','checks/Cargo.lock','lab/Cargo.toml','lab/Cargo.lock')
        }
        foreach ($proof in $requiredEvidence) {
            git cat-file -e "${buildRevision}:$sourceDir/$proof"
            if ($LASTEXITCODE -ne 0) { throw "Unretained evidence $sourceDir/$proof" }
        }
        git diff --exit-code --quiet $origin -- $sourceDir
        if ($LASTEXITCODE -ne 0) { throw "Unretained source $sourceDir" }
        $unknown = git ls-files --others -- $sourceDir
        if ($LASTEXITCODE -ne 0 -or $unknown) { throw "Untracked source in $sourceDir" }
        $review = $null
        $allow = @($id)
    } else {
        $brief = & (Join-Path $PSScriptRoot 'Session.ps1') brief $id | ConvertFrom-Json
        $required = if ($RejectedReview) { 'review' } else { 'accepted' }
        if (!$brief -or $brief.id -cne $id -or $brief.state.status -cne $required -or $brief.changedSubmissions.Count) {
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
        $allow = @($id,$review)
        if ($id -ceq 'wire') { $allow += 'wire-text' }
        if ($id -ceq 'inventory' -and -not $RejectedReview -and $record.submission -eq 131) {
            $allow += 'review-inventory-123-sol-inv-review2'
        }
        if ($id -ceq 'alignment') { $allow += 'alignment-pair' }
        if ($id -ceq 'adversary') { $allow += 'adversary-checker' }
    }
    foreach ($name in $allow) {
        $path = [IO.Path]::GetFullPath((Join-Path $cache $name))
        if ([IO.Path]::GetDirectoryName($path) -cne $cache) { throw "Outside scratch directory $path" }
        if (-not (Test-Path -LiteralPath $path)) { continue }
        Assert-TrameDirectory $path
        if ((Get-Item -LiteralPath $path).FullName -cne $path) { throw "Unexpected target $path" }
        $items = @(Get-TrameCacheEntries $path)
        $target = $path
        $priorReview = $name -ceq 'review-inventory-123-sol-inv-review2'
        if ($priorReview) {
            # Submission 123 was rejected and reopened before retirement.
            # Bind every superseded file to its exact, reachable Git blob.
            $priorCommit = 'a5b552fadbcd01d92cdaa59a9f6d13472d41f948'
            git merge-base --is-ancestor $priorCommit $origin
            if ($LASTEXITCODE -ne 0) { throw 'Superseded review is not retained' }
            $retainedReport = 'progress/reviews/inventory-123.json'
            $retainedEvent = 'progress/events/00000123/event.json'
            foreach ($retained in @($retainedReport,$retainedEvent)) {
                git cat-file -e "${origin}:$retained"
                if ($LASTEXITCODE -ne 0) { throw "Missing $retained" }
                git diff --exit-code --quiet $origin -- $retained
                if ($LASTEXITCODE -ne 0) { throw "Changed $retained" }
            }
            $event = Get-Content -LiteralPath $retainedEvent -Raw | ConvertFrom-Json
            $report = Get-Content -LiteralPath $retainedReport -Raw | ConvertFrom-Json
            if ($report.reviewer -cne 'sol-inv-review2' -or $report.task -cne 'inventory' -or
                $report.decision -cne 'reject' -or $report.submission -ne 123 -or $event.seq -ne 123 -or
                $event.tree -cne $report.tree) { throw 'Superseded report does not match' }
            $priorBlobs = [Collections.Generic.Dictionary[string,string]]::new([StringComparer]::Ordinal)
            $listing = git ls-tree -r $priorCommit -- design implementation
            if ($LASTEXITCODE -ne 0) { throw 'Cannot inspect retained source' }
            foreach ($entry in $listing) {
                if ($entry -cmatch '^100644 blob ([0-9a-f]{40})\t(.*)$') { $priorBlobs.Add($Matches[2],$Matches[1]) }
            }
        }
        if ($name -eq $review -or $priorReview) {
            $reviewExtras = @()
            $probes = @()
            $extraReviewFiles = @{
                'review-adversary-160-sol-ar160' = @('review-probes.rs','run-review-probes.ps1','verify-review-copy.mjs','review-checkpoint.txt')
                'review-synthesis-156-sol-sr156' = @('review-probes.rs')
                'review-alignment-152-sol-ca152' = @('review-probes.rs')
                'review-alignment-148-sol-ca148' = @('review-probes.rs')
                'review-critic-139-sol-ccr-review' = @('reviewer-probes.rs')
                'review-author-137-sol-ca-review' = @('independent-probes.cjs')
                'review-wire-110-sol-cw-review' = @('review-equivalence.mjs','review-equivalence.py','implementation/wire/tests/review_extra.rs')
                'review-intake-125-sol-int-review2' = @('implementation/intake/tests/independent_review.rs')
                'review-inventory-131-sol-inv-review3' = @('identity-results.json','probe-results.json')
                'review-checker-core-108-sol-cc-review' = @('review-harness/Cargo.lock','review-harness/Cargo.toml','review-harness/src/lib.rs','review-identity.mjs','review-vectors.mjs')
            }
            if ($extraReviewFiles.ContainsKey($name)) {
                $archive = "progress/reviews/$id-$($record.submission)-probes"
                $probes = $extraReviewFiles[$name]
                $reviewExtras = @($probes | ForEach-Object { $_.Split('/')[0] } | Where-Object { $_ -cne 'implementation' } | Sort-Object -Unique)
                foreach ($probe in $probes) {
                    $stored = "$archive/$probe"
                    git cat-file -e "${origin}:$stored"
                    if ($LASTEXITCODE -ne 0) { throw "No remote probe evidence $stored" }
                    git diff --exit-code --quiet $origin -- $stored
                    if ($LASTEXITCODE -ne 0) { throw "Probe archive not retained $stored" }
                    if ((Get-FileHash -LiteralPath (Join-Path $path $probe)).Hash -cne (Get-FileHash -LiteralPath $stored).Hash) {
                        throw "Unretained probe $probe"
                    }
                }
                foreach ($entry in $items) {
                    $rel = [IO.Path]::GetRelativePath($path,$entry.FullName).Replace('\','/')
                    if ($rel.Split('/')[0] -cnotin $reviewExtras) { continue }
                    if ($entry.PSIsContainer) {
                        if (-not ($probes | Where-Object { $_.StartsWith("$rel/", [StringComparison]::Ordinal) })) { throw "Unknown probe directory $rel" }
                    } elseif ($rel -cnotin $probes) { throw "Unknown probe file $rel" }
                }
            }
            Assert-TrameChildren $path ($reviewExtras + @('design','implementation','build'))
            $target = Join-Path $path 'build'
            foreach ($part in @('design','implementation')) {
                $partPath = Join-Path $path $part
                Assert-TrameDirectory $partPath
                foreach ($file in (Get-ChildItem -File -Force -LiteralPath $partPath -Recurse)) {
                    $rel = [IO.Path]::GetRelativePath($path,$file.FullName)
                    if ($rel.Replace('\','/') -cin $probes) { continue }
                    if ($priorReview) {
                        $relative = $rel.Replace('\','/')
                        if (-not $priorBlobs.ContainsKey($relative)) { throw "Unknown superseded source $relative" }
                        $blob = git hash-object --no-filters -- $file.FullName
                        if ($LASTEXITCODE -ne 0 -or $blob -cne $priorBlobs[$relative]) {
                            throw "Unretained superseded source $relative"
                        }
                        continue
                    }
                    $source = Join-Path $root $rel
                    if (-not (Test-Path -LiteralPath $source -PathType Leaf) -or
                        (Get-FileHash -LiteralPath $source).Hash -ne (Get-FileHash -LiteralPath $file.FullName).Hash) {
                        throw "Retain changed review file $rel"
                    }
                }
            }
        }
        $builds = @($target)
        $extraOutputs = @()
        if ($id -ceq 'audit-01') {
            # Only exact fixture bytes generated by the retained tests/cli.rs.
            $known = @{
                'valid.trame' = '67D731A526B03854D3C717F9190D23F2682D97DDC21C7576AED551AD3CFD1918'
                'invalid.trame' = 'E6A671C5E17F27E40D4977BD2BACDD9C4EDDC5DEAA2691F579774A4ED62AB8A4'
                'unsupported.trame' = '4F14842C21ABF6060548694C43CC24FE91AD0DA7BD79642DBFEAED8A87DBD734'
                'valid.um16' = 'CD359ACADD82DD38C1CD879F693CCF7E3826C2BDF315CF4BE57BE63F5FF8246A'
                'bad.um16' = '9068207AEAA6627EAD5F1A2742A238794EA1CCACB0D80A56437E89658A075376'
                'oversized.trame' = '2650F5452459081ABF6602C1620EF8C809A8A1887A2F4692369575BD10EA2B85'
            }
            foreach ($case in (Get-ChildItem -LiteralPath $target -Directory -Force -Filter 'cli-fixtures-*')) {
                if ($case.Name -cnotmatch '^cli-fixtures-[0-9]+$') { throw 'Unexpected audit fixture directory' }
                Assert-TrameDirectory $case.FullName
                $leaves = @(Get-ChildItem -LiteralPath $case.FullName -Force)
                foreach ($leaf in $leaves) {
                    if ($leaf.PSIsContainer -or $leaf.Name -cnotin $known.Keys -or
                        (Get-FileHash -LiteralPath $leaf.FullName).Hash -cne $known[$leaf.Name]) {
                        throw "Unrecognized audit fixture $($leaf.FullName)"
                    }
                }
                $extraOutputs += $case.Name
            }
        }
        if ($id -ceq 'decode-01') {
            $extraOutputs = @('evidence-inputs','evidence-streams','feature-controls')
            Assert-TrameScratchSet (Join-Path $target 'evidence-inputs') @('contract','map','module','source','target')
            Assert-TrameScratchSet (Join-Path $target 'feature-controls') @('clean.wasm','export.wasm','import.wasm','memory.wasm','start.wasm')
            $streams = @('source-stream','preopt-stream','postopt-stream','target-stream','binary-stream')
            Assert-TrameScratchSet (Join-Path $target 'evidence-streams') $streams
            $retainedReplay = (Get-Content -LiteralPath "$sourceDir/work/evidence.json" -Raw | ConvertFrom-Json).replay
            if ($retainedReplay.Count -ne 5) { throw 'Missing retained W1 replay' }
            foreach ($stage in $retainedReplay) {
                $leaf = "$($stage.stage)-stream"
                if ($leaf -cnotin $streams) { throw 'Unknown replay stage' }
                $stream = Join-Path (Join-Path $target 'evidence-streams') $leaf
                if ((Get-Item -LiteralPath $stream).Length -ne $stage.stream_bytes -or
                    (Get-FileHash -LiteralPath $stream).Hash -ne $stage.stream_sha256) { throw "Retain changed $stream" }
            }
            foreach ($case in (Get-ChildItem -LiteralPath $target -Directory -Force -Filter 'process-*')) {
                if ($case.Name -cnotmatch '^process-[0-9]{19}$') { throw 'Unknown checker exercise' }
                $extraOutputs += $case.Name
                $pathNames = @('contract','cuts','module','source')
                $subdirs = @('out')
                Assert-TrameScratchSet (Join-Path $case.FullName 'out') ($streams + 'replay.json')
                if (Test-Path -LiteralPath (Join-Path $case.FullName 'bound-out')) {
                    $subdirs += 'bound-out'
                    $pathNames += @('bound-map','bound-module','bound-source','bound-target')
                    Assert-TrameScratchSet (Join-Path $case.FullName 'bound-out') $streams
                }
                Assert-TrameChildren $case.FullName ($pathNames + $subdirs)
                foreach ($leafName in $pathNames) {
                    if (-not (Test-Path -LiteralPath (Join-Path $case.FullName $leafName) -PathType Leaf)) { throw 'Incomplete W1 exercise' }
                }
            }
        }
        if ($id -ceq 'direct-01') {
            $fixtures = Join-Path $target 'adapter-tests'
            Assert-TrameDirectory $fixtures
            foreach ($fixture in (Get-ChildItem -LiteralPath $fixtures -Force)) {
                if ($fixture.Name -cnotmatch '^[0-9]+-[0-9]+$') { throw "Unknown synthetic database $($fixture.Name)" }
                Assert-TrameDirectory $fixture.FullName
                Assert-TrameChildren $fixture.FullName @('test.db')
                if (-not (Test-Path -LiteralPath (Join-Path $fixture.FullName 'test.db') -PathType Leaf)) {
                    throw "Missing test database $($fixture.FullName)"
                }
            }
        }
        if ($id -ceq 'decode-02') {
            $streams = @('source-stream','preopt-stream','postopt-stream','target-stream','binary-stream')
            $extraOutputs = @('feature-controls','current-numeric-replay.trc')
            Assert-TrameScratchSet (Join-Path $target 'feature-controls') @('clean.wasm','export.wasm','import.wasm','memory.wasm','start.wasm')
            $replay = 'current-numeric-replay.trc'
            $retained = "$sourceDir/work/$replay"
            git cat-file -e "${origin}:$retained"
            if ($LASTEXITCODE -ne 0 -or (Get-FileHash -LiteralPath $retained).Hash -cne
                (Get-FileHash -LiteralPath (Join-Path $target $replay)).Hash) { throw 'Retain independent replay report' }
            foreach ($case in (Get-ChildItem -LiteralPath $target -Directory -Force -Filter 'process-*')) {
                if ($case.Name -cnotmatch '^process-[0-9]{19}$') { throw 'Unknown checker exercise' }
                $extraOutputs += $case.Name
                $pathNames = @('contract','cuts','module','source','bound-map','bound-module','bound-source','bound-target')
                $subdirs = @('bound-out')
                Assert-TrameScratchSet (Join-Path $case.FullName 'bound-out') $streams
                if (Test-Path -LiteralPath (Join-Path $case.FullName 'out')) {
                    $subdirs += 'out'
                    Assert-TrameScratchSet (Join-Path $case.FullName 'out') ($streams + 'replay.trc')
                }
                Assert-TrameChildren $case.FullName ($pathNames + $subdirs)
                foreach ($leafName in $pathNames) {
                    if (-not (Test-Path -LiteralPath (Join-Path $case.FullName $leafName) -PathType Leaf)) { throw 'Incomplete W1 exercise' }
                }
            }
        }
        if ($id -ceq 'events-02') {
            $extraOutputs = @('replay.trc')
            $replay = Join-Path $target 'replay.trc'
            if ((Test-Path -LiteralPath $replay) -and
                (Get-FileHash -LiteralPath "$sourceDir/work/replay.trc").Hash -ne
                (Get-FileHash -LiteralPath $replay).Hash) { throw 'Retain the event replay first' }
        }
        if ($id -ceq 'select-02') {
            $artifacts = @('binary-cuts.trc','bundle.trc','code.bin','cuts.trc','loader.trc','package.trc',
                'producer-replay.trc','selection.trc','source.trame','target-cuts.trc')
            $retained = "$sourceDir/work/candidates/split"
            Assert-TrameScratchSet $retained $artifacts
            foreach ($case in (Get-ChildItem -LiteralPath $target -Directory -Force -Filter 'cli-*')) {
                if ($case.Name -cnotmatch '^cli-[0-9]+-[0-9]{19}$') { throw 'Unexpected selector exercise' }
                Assert-TrameScratchSet $case.FullName $artifacts
                foreach ($leaf in $artifacts) {
                    if ((Get-FileHash -LiteralPath (Join-Path $retained $leaf)).Hash -cne
                        (Get-FileHash -LiteralPath (Join-Path $case.FullName $leaf)).Hash) { throw 'Retain unmatched selection' }
                }
                $extraOutputs += $case.Name
            }
        }
        $nested = @()
        if ($id -ceq 'collections-prof') { $nested += 'x86_64-pc-windows-msvc' }
        if ($id -ceq 'release') { $nested += @('inventory-target','package-target','approval-target') }
        if ($id -cin @('adversary','release') -and $name -cne 'adversary-checker') {
            $nested += 'adversary-target'
        }
        if ($id -cin @('alignment','synthesis','adversary','release') -and $name -cne 'alignment-pair') {
            $nested += 'pair-target'
        }
        foreach ($childName in $nested) {
            $childPath = Join-Path $target $childName
            if (Test-Path -LiteralPath $childPath) { $builds += $childPath }
        }
        if ($id -ceq 'exchange') {
            $runs = Join-Path $target 'runs'
            Assert-TrameDirectory $runs
            foreach ($run in (Get-ChildItem -LiteralPath $runs -Force)) {
                if ($run.Name -cnotmatch '^[0-9]+-[0-9]+-[0-9]+$') { throw "Unknown exchange run $($run.Name)" }
                Assert-TrameStreams $run.FullName
            }
            $builds += Join-Path $target 'checker'
        }
        foreach ($build in $builds) {
            Assert-TrameDirectory $build
            $expected = @('debug','release','tmp','.rustc_info.json','CACHEDIR.TAG')
            if ($build -eq $target) { $expected += $nested; $expected += $extraOutputs }
            if ($name -cin @('review-alignment-80-sol-alignment-review','review-alignment-84-sol-alignment-recheck') -and $build -eq $target) {
                $probe = Join-Path $build 'review-probe.rs'
                $archive = 'progress/reviews/alignment-080-probe.rs'
                git cat-file -e "${origin}:$archive"
                if ($LASTEXITCODE -ne 0) { throw 'No remote probe archive' }
                git diff --exit-code --quiet $origin -- $archive
                if ($LASTEXITCODE -ne 0) { throw 'Probe archive not retained' }
                if ((Get-FileHash -LiteralPath $probe).Hash -cne (Get-FileHash -LiteralPath $archive).Hash) {
                    throw "Retain unarchived review probe $probe"
                }
                $expected += 'review-probe.rs'
            }
            if ($id -ceq 'direct-01') { $expected += 'adapter-tests' }
            if ($build -eq $target -and $id -ceq 'exchange') { $expected += @('checker','runs') }
            if ($name -ceq 'review-adversary-160-sol-ar160' -and $build -eq $target) {
                # Regenerated by the authenticated run-review-probes.ps1 in this review.
                $expected += @('review-probes.exe','review-probes.pdb')
            }
            if ($name -ceq 'review-critic-139-sol-ccr-review' -and $build -eq $target) {
                # Regenerable standalone probe from the retained and byte-checked source.
                $outputs = @{
                    'reviewer-probes.exe' = '80FDFE10A3C57AA4C14DB1DA5F3683D6FD45AE8E400C71E0F68D304DA822390D'
                    'reviewer-probes.pdb' = '61E5C6E8BF4BC7906E2B516F4F8BEAD46D7022EF4467725C7EB0F1FAC2C20187'
                }
                foreach ($leaf in $outputs.Keys) {
                    if ((Get-FileHash -LiteralPath (Join-Path $build $leaf)).Hash -cne $outputs[$leaf]) { throw "Unknown probe output $leaf" }
                    $expected += $leaf
                }
            }
            Assert-TrameChildren $build $expected
            $marker = Get-Content -LiteralPath (Join-Path $build 'CACHEDIR.TAG') -TotalCount 1
            if ($marker -cne 'Signature: 8a477f597d28d172789f06886806bc55') { throw "Missing Cargo tag $build" }
            foreach ($profile in @('debug','release')) {
                $folder = Join-Path $build $profile
                if (Test-Path -LiteralPath $folder) {
                    Assert-TrameDirectory $folder
                    $profileExtra = @()
                    if ($id.StartsWith('rivo-', [StringComparison]::Ordinal)) {
                        $programs = @($id)
                        if ($id -ceq 'rivo-sys') { $programs += 'rivo-observe' }
                        if ($id -ceq 'rivo-scheck') { $programs += 'rivo-scheck-audit' }
                        if ($id -ceq 'rivo-driver') { $programs += 'tramec-native' }
                        foreach ($program in $programs) {
                            $stem = $program.Replace('-','_')
                            $profileExtra += @("$program.exe","$program.d","$stem.pdb")
                        }
                        $library = $id.Replace('-','_')
                        if ($id -cne 'rivo-audit') { $profileExtra += @("lib$library.d","lib$library.rlib") }
                    }
                    if ($id -ceq 'hardware-lab') {
                        $profileExtra += @('libtrame_hardware_lab.d','libtrame_hardware_lab.rlib',
                            'trame-hardware-lab.exe','trame-hardware-lab.d','trame_hardware_lab.pdb')
                    }
                    if ($id -cin 'compiler-portable','self-host') {
                        $profileExtra += @('libtrame_portable.d','libtrame_portable.rlib','trame-portable.exe','trame-portable.d','trame_portable.pdb')
                    }
                    if ($id -ceq 'compiler-rebuild') {
                        $profileExtra += @('libtrame_rebuild.d','libtrame_rebuild.rlib','trame-rebuild.exe','trame-rebuild.d','trame_rebuild.pdb')
                    }
                    if ($id -ceq 'compiler-recheck') {
                        $profileExtra += @('trame-rebuild-check.exe','trame-rebuild-check.d','trame_rebuild_check.pdb')
                    }
                    if ($id -ceq 'native-bootstrap') { $profileExtra += @('libtrame_native_bootstrap.d','libtrame_native_bootstrap.rlib') }
                    if ($id -ceq 'surface-kernel') {
                        $profileExtra += @('tramec-kernel.exe','tramec-kernel.d','tramec_kernel.pdb',
                            'libtrame_kernel.d','libtrame_kernel.rlib',
                            'trame-migrate.exe','trame-migrate.d','trame_migrate.pdb','libtrame_source.rlib','libtrame_source.d')
                    }
                    if ($id -ceq 'surface-gpu') {
                        $profileExtra += @('tramec-gpu.exe','tramec-gpu.d','tramec_gpu.pdb','libtrame_gpu.d','libtrame_gpu.rlib')
                    }
                    if ($id -cin 'surface-player','device-player') {
                        $profileExtra += @('trame-player.exe','trame-player.d','trame_player.pdb','libtrame_native.d','libtrame_native.rlib')
                    }
                    if ($id -cin $collectionLabs) {
                        $profileExtra += @('libtrame_native_bootstrap.d','libtrame_native_bootstrap.rlib',
                            'trame-collection-lab.exe','trame-collection-lab.d','trame_collection_lab.pdb')
                    }
                    if ($id -cin $collectionTargets -and $id.StartsWith('stdlib-')) {
                        $library = 'libtrame_' + $id.Substring(7) + '_checks'
                        $profileExtra += @("$library.d", "$library.rlib")
                    }
                    if ($id -ceq 'release') { $profileExtra += @('libtrame_release.d','libtrame_release.rlib') }
                    if ($id -cin @('encoder-01','lex-01','decode-lex')) { $profileExtra += @('trame-bootstrap.exe','trame-bootstrap.d','trame_bootstrap.pdb') }
                    if ($id -ceq 'audit-01') { $profileExtra += @('trame-bootstrap-audit.exe','trame-bootstrap-audit.d','trame_bootstrap_audit.pdb') }
                    if ($id -cin @('collections-prof','collections-bench')) {
                        $profileExtra += @('trame-collections-bench.exe','trame-collections-bench.d','trame_collections_bench.pdb')
                    }
                    if ($id -cin @('adversary','release')) { $profileExtra += @('libtrame_adversary.d','libtrame_adversary.rlib') }
                    if ($id -cin @('select-01','select-02')) {
                        $profileExtra += @('libtrame_rv64i.d','libtrame_rv64i.rlib','trame-rv64i.exe','trame-rv64i.d','trame_rv64i.pdb')
                    }
                    if ($id -cin @('cuts-01','cuts-02')) {
                        $profileExtra += @('libtrame_refinement.d','libtrame_refinement.rlib','trame-refinement.exe','trame-refinement.d','trame_refinement.pdb')
                    }
                    Assert-TrameChildren $folder ($profileExtra + @('.fingerprint','build','deps','examples','incremental',
                        '.cargo-artifact-lock','.cargo-build-lock','.cargo-lock','trame-inventory.exe',
                        'trame-inventory.d','trame_inventory.pdb','tramec.exe','tramec.pdb','tramec.d',
                        'libtrame_inventory.d','libtrame_inventory.rlib','libtrame_exchange.d','libtrame_exchange.rlib',
                        'libtrame_alignment.d','libtrame_alignment.rlib',
                        'trame-exchange.d','trame-exchange.exe','trame_exchange.pdb',
                        'process-test-child.d','process-test-child.exe','process_test_child.pdb',
                        'trame-pair.exe','trame-pair.d','trame_pair.pdb',
                        'trame-adversary.exe','trame-adversary.d','trame_adversary.pdb',
                        'trame-wasm-check.exe','trame-wasm-check.d','trame_wasm_check.pdb',
                        'trame-formalizer-demo.d','trame-formalizer-demo.exe','trame_formalizer_demo.pdb'))
                }
            }
            $tmp = Join-Path $build 'tmp'
            if (Test-Path -LiteralPath $tmp) {
                foreach ($entry in (Get-ChildItem -LiteralPath $tmp -Force)) {
                    if ($id -ne 'inventory' -or $entry.Name -cnotmatch '^(files|stdin|compact-negative)-[0-9]+-[0-9]+$') {
                        throw "Unknown temporary output $($entry.FullName)"
                    }
                    Assert-TrameDirectory $entry.FullName
                    if ($entry.Name.StartsWith('compact-negative-')) {
                        Assert-TrameChildren $entry.FullName @()
                    } else {
                        $permitted = @('checked')
                        if ($entry.Name.StartsWith('files-')) {
                            $permitted += 'bindings.trc'
                            $permitted += 0..6 | ForEach-Object { "subject-$_" }
                        }
                        Assert-TrameChildren $entry.FullName $permitted
                        Assert-TrameStreams (Join-Path $entry.FullName 'checked')
                    }
                }
            }
        }
        $files = @($items | Where-Object { -not $_.PSIsContainer })
        $plan.Add([pscustomobject]@{Path=$path; Files=$files.Count; LogicalBytes=($files | Measure-Object Length -Sum).Sum})
    }
}
$trees = @(git worktree list --porcelain)
if ($LASTEXITCODE) { throw 'Cannot identify registered worktrees' }
foreach ($item in $plan) {
    $path = $item.Path
    foreach ($tree in $trees) {
        if (!$tree.StartsWith('worktree ')) { continue }
        $worktree = [IO.Path]::GetFullPath($tree.Substring(9))
        if ($worktree -eq $path -or $worktree.StartsWith(($path+'\'),[StringComparison]::OrdinalIgnoreCase)) {
            throw "Protected worktree $worktree"
        }
    }
    foreach ($job in Get-CimInstance Win32_Process -Filter "Name='pwsh.exe' OR Name='powershell.exe' OR Name='node.exe'") {
        if ($job.ProcessId -ne $PID -and $job.CommandLine -match 'Verify-SelfHost\.ps1|verify(-parallel)?\.mjs') {
            throw 'Verification may still be active'
        }
    }
    $fragment = [IO.Path]::GetRelativePath($root,$path).Replace('/','\')
    foreach ($writer in (Get-CimInstance Win32_Process -Filter "Name='cargo.exe' OR Name='rustc.exe' OR Name='clippy-driver.exe' OR Name='rustdoc.exe' OR Name='trame-inventory.exe' OR Name='tramec.exe' OR Name='trame-exchange.exe' OR ExecutablePath LIKE '%.trame-build%'")) {
        if (-not $writer.CommandLine -or $writer.CommandLine.Replace('/','\').Contains($fragment,[StringComparison]::OrdinalIgnoreCase)) {
            throw "Build or test writer may own $path"
        }
    }
    if ($PSCmdlet.ShouldProcess($path, "Retire $($item.Files) regenerable files ($($item.LogicalBytes) logical bytes)")) {
        Assert-TrameDirectory $path
        $parent = if ($Session.Count) { Join-Path $cache 'self-host-tools' } else { $cache }
        Assert-TrameDirectory $parent
        if ([IO.Path]::GetDirectoryName((Resolve-Path -LiteralPath $path).Path) -cne $parent) {
            throw "Unexpected resolved target $path"
        }
        $current = @(Get-TrameCacheEntries $path | Where-Object { !$_.PSIsContainer })
        if ($current.Count -ne $item.Files -or ($current.Count -and ($current | Measure-Object Length -Sum).Sum -ne $item.LogicalBytes) -or
            (!$item.Files -and (Get-ChildItem -LiteralPath $path -Force))) {
            throw "Output changed after inventory $path"
        }
        Remove-Item -LiteralPath $path -Recurse -ErrorAction Stop
        if (Test-Path -LiteralPath $path) { throw "Incomplete cleanup $path" }
        $item
    }
}
