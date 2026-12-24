#requires -Version 7.5
[CmdletBinding()]
param([ValidateSet('kit','inventory','all','legacy','sources')][string] $Check = 'all',[switch] $Refresh)
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'Session.ps1')
function Test-ReferenceSchema([Collections.IDictionary] $Rule,[object] $Item) {
    if ($Rule.Contains('$ref')) {
        $key = $Rule['$ref'].Split('/')[-1]
        return Test-ReferenceSchema $schema['$defs'][$key] $Item
    }
    if ($Rule.Contains('oneOf')) {
        $count = 0
        foreach ($choice in $Rule.oneOf) { if (Test-ReferenceSchema $choice $Item) { ++$count } }
        return $count -eq 1
    }
    if ($Rule.Contains('const')) { return (ConvertTo-JournalText $Item) -ceq (ConvertTo-JournalText $Rule.const) }
    if ($Rule.Contains('enum')) {
        foreach ($value in $Rule.enum) { if ((ConvertTo-JournalText $Item) -ceq (ConvertTo-JournalText $value)) { return $true } }
        return $false
    }
    switch ($Rule.type) {
        'array' {
            if ($Item -isnot [array] -or $Item.Length -lt $Rule.minItems -or $Item.Length -gt $Rule.maxItems) { return $false }
            for ($i=0; $i -lt $Item.Length; ++$i) {
                $part = $Rule['items']
                if ($Rule.Contains('prefixItems') -and $i -lt $Rule.prefixItems.Length) { $part = $Rule.prefixItems[$i] }
                if (!(Test-ReferenceSchema $part $Item[$i])) { return $false }
            }
        }
        'object' {
            if ($Item -isnot [Collections.IDictionary]) { return $false }
            foreach ($key in $Rule.required) { if (!$Item.Contains($key)) { return $false } }
            foreach ($key in $Item.Keys) {
                if (!$Rule.properties.Contains($key) -or !(Test-ReferenceSchema $Rule.properties[$key] $Item[$key])) { return $false }
            }
        }
        'integer' {
            if (($Item -isnot [int] -and $Item -isnot [long]) -or $Item -lt $Rule.minimum -or $Item -gt $Rule.maximum) { return $false }
        }
        'string' {
            if ($Item -isnot [string] -or $Item.Length -lt [int]$Rule['minLength'] -or
                ($Rule.Contains('pattern') -and $Item -cnotmatch $Rule.pattern)) { return $false }
        }
        default { throw 'Unsupported reference-schema fragment' }
    }
    $true
}
function Confirm-ReferenceGraph([Collections.IDictionary] $Files) {
    $json = [hashtable]::new([StringComparer]::Ordinal)
    foreach ($path in $Files.Keys) {
        if (!$path.StartsWith('design/',[StringComparison]::Ordinal)) { continue }
        if ([IO.Path]::GetExtension($path) -cnotin '.json','.md') { continue }
        $name = $path.Substring(7)
        $text = $historyUtf8.GetString($Files[$path])
        if ($path.EndsWith('.json')) {
            $json[$name] = $text | ConvertFrom-Json -AsHashtable -DateKind String -NoEnumerate -Depth 100
        } elseif ($path.EndsWith('.md')) {
            if ($text.Contains([char]0xfffd) -or ([regex]::Matches($text,'(?m)^\x60{3}').Count % 2)) { throw "Invalid text $path" }
            foreach ($link in [regex]::Matches($text,'\]\(([^)#]+)(?:#[^)]*)?\)')) {
                $target = $link.Groups[1].Value
                if ($target.StartsWith('https://',[StringComparison]::Ordinal)) { continue }
                $parent = [IO.Path]::GetDirectoryName((Join-Path $historyRoot $path))
                $file = [IO.Path]::GetRelativePath($historyRoot,[IO.Path]::GetFullPath($target,$parent)).Replace('\','/')
                if (!$file.StartsWith('design/',[StringComparison]::Ordinal) -or !$Files.Contains($file)) { throw "Unresolved design link $file" }
            }
        }
    }
    $schema = $json['interfaces/um1.schema.json']
    foreach ($ref in [regex]::Matches((ConvertTo-JournalText $schema),'"#/\$defs/([^"]+)"')) {
        if (!$schema['$defs'].Contains($ref.Groups[1].Value)) { throw 'Unresolved schema reference' }
    }
    foreach ($name in 'objective','contract','program') {
        if (!(Test-ReferenceSchema $schema $json["examples/split/$name.json"])) { throw "Invalid split $name" }
    }
    foreach ($stage in $json['examples/split/replay.json'].stages) {
        if (!(Test-ReferenceSchema $schema['$defs'].StageResult $stage)) { throw 'Malformed example replay stage' }
    }
    $program = $json['examples/split/program.json'].Clone()
    $contract = $json['examples/split/contract.json'].Clone()
    $program.code = ,@('ret',0,1,16)
    $contract.outputs = @(-1,2,3)
    if ((Test-ReferenceSchema $schema $program) -or (Test-ReferenceSchema $schema $contract) -or
        $contract.objective -cne $json['examples/split/objective.json'].id -or
        (Get-RecordedHash $Files['design/examples/split/program.json']) -cne
        (Get-RecordedHash $Files['design/examples/split/split.trame'])) { throw 'Split schema controls' }
    $decisions = $historyUtf8.GetString($Files['design/decisions.md'])
    $reqs = @([regex]::Matches($decisions,'(?m)^\| ([A-Z]+-\d\d) \|') | ForEach-Object { $_.Groups[1].Value })
    $cases = $json['acceptance.json'].cases
    $work = $json['workstreams.json'].workstreams
    $tasks = $json['tasks.json'].tasks
    function Assert-Distinct([string[]] $Names) {
        $known = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
        foreach ($name in $Names) { if (!$known.Add($name)) { throw "Duplicate reference $name" } }
    }
    Assert-Distinct $reqs
    Assert-Distinct $cases.id
    Assert-Distinct $work.id
    foreach ($row in $cases + $work) {
        foreach ($id in $row.requirements) { if ($id -cnotin $reqs) { throw "Unrecognized decision $id" } }
    }
    $acceptance = @($cases | ForEach-Object { $_.requirements })
    $coverage = @($work | ForEach-Object { $_.requirements })
    foreach ($id in $reqs) {
        if ($id -cnotin $acceptance -or $id -cnotin $coverage) { throw "Uncovered decision $id" }
    }
    foreach ($id in $json['fixtures/split.json'].cases) { if ($id -cnotin $cases.id) { throw "Missing case $id" } }
    $completed = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
    do {
        $before = $completed.Count
        foreach ($row in $work) {
            if (!@($row.depends_on | Where-Object { !$completed.Contains($_) }).Count) { [void]$completed.Add($row.id) }
        }
        if ($before -eq $completed.Count) { throw 'Unknown or cyclic workstream dependency' }
    } while ($completed.Count -ne $work.Count)
    $completed.Clear()
    foreach ($task in $tasks) {
        if ($task.team -cnotin $work.id -or $task.owns -cne "implementation/$($task.id)/") { throw "Invalid owner $($task.id)" }
        foreach ($key in 'read','needs','cases') { Assert-Distinct $task[$key] }
        foreach ($name in $task.read) { if (!$Files.Contains("design/$name")) { throw "Missing brief input $name" } }
        foreach ($id in $task.needs) { if (!$completed.Contains($id)) { throw "Missing or late dependency $id" } }
        foreach ($id in $task.cases) { if ($id -cnotin $cases.id) { throw "Unknown case $id" } }
        if (!$completed.Add($task.id)) { throw "Duplicate order $($task.id)" }
    }
    foreach ($case in $cases) {
        if (!@($tasks | Where-Object { $_.id -ceq $case.closeBy -and $case.id -cin $_.cases }).Count) { throw "Unassigned $($case.id)" }
    }
    $chapters = @($Files.Keys | Where-Object { $_ -cmatch '^design/spec/\d\d-.*\.md$' })
    if ($chapters.Count -ne 18) { throw 'Expected eighteen original chapters' }
    $read = @($tasks | ForEach-Object { $_.read })
    foreach ($name in $chapters) { if ($name.Substring(7) -cnotin $read) { throw "Missing chapter $name" } }
    $ready = Get-Dispatch 'ready' @()
    $waves = Get-Dispatch 'waves' @()
    $first = @($tasks | Where-Object { !$_.needs.Count } | ForEach-Object { $_.id })
    $n = 0
    foreach ($wave in $waves) { $n += $wave.Count }
    if (($ready.id -join ',') -cne ($first -join ',') -or $n -ne $tasks.Count -or
        (Get-Dispatch 'brief' @('checker-core')).job.team -cne 'proof') { throw 'Invalid work order scheduling' }
}
function Confirm-HandoffKit {
    $kit = Get-RecordedTree $kitRevision
    $manifest = Read-ProjectFile 'KIT-SHA256'
    if ((Get-RecordedHash $manifest) -cne (Get-RecordedHash $kit['KIT-SHA256'])) { throw 'Changed kit identity' }
    $pins = [hashtable]::new([StringComparer]::Ordinal)
    foreach ($row in $historyUtf8.GetString($manifest).TrimEnd() -split '\r?\n') {
        if ($row -cnotmatch '^([0-9a-f]{64})  ([a-zA-Z0-9_./-]+)$') { throw 'Invalid handoff list' }
        $file = $Matches[2]
        $pin = $Matches[1]
        Assert-RecordedName $file
        $pins.Add($file,$pin)
        if (!$kit.Contains($file) -or (Get-RecordedHash $kit[$file]) -cne $pin) { throw "Original kit bytes missing for $file" }
        if ($file.StartsWith('implementation/',[StringComparison]::Ordinal)) { continue }
        if ($retainedLayout -and $file -cmatch '\.[cm]?js$') { continue }
        if ((Get-RecordedHash (Read-ProjectFile $file)) -cne $pin) { throw "Altered handoff file $file" }
    }
    foreach ($name in 'session.mjs','START_HERE.md','AGENTS.md','design/SHA256SUMS','design/examples/split/split.trame','tools/test-session.mjs') {
        if (!$pins.ContainsKey($name)) { throw "Missing $name in handoff" }
    }
    foreach ($name in $pins.Keys) {
        if (!$name.EndsWith('.md') -or $name.StartsWith('design/',[StringComparison]::Ordinal)) { continue }
        $doc = $historyUtf8.GetString($kit[$name])
        if ($doc.Contains([char]0xfffd) -or ([regex]::Matches($doc,'(?m)^\x60{3}').Count % 2)) {
            throw "Invalid handoff document $name"
        }
        foreach ($link in [regex]::Matches($doc,'\]\(([^)#]+)(?:#[^)]*)?\)')) {
            $to = $link.Groups[1].Value
            if ($to.StartsWith('https://',[StringComparison]::Ordinal)) { continue }
            $folder = [IO.Path]::GetDirectoryName((Join-Path $historyRoot $name))
            $leaf = [IO.Path]::GetRelativePath($historyRoot,[IO.Path]::GetFullPath($to,$folder)).Replace('\','/')
            if (!$pins.ContainsKey($leaf)) { throw "Unresolved handoff link $name to $to" }
        }
    }
    $refs = Get-ReferenceFiles
    Confirm-ReferenceGraph $refs
    [pscustomobject]@{kit=$kitRevision;originalFiles=$pins.Count;referenceFiles=$refs.Count}
}
function Assert-CompactProduct([string] $Path,[byte[]] $Bytes) {
    if ($Path -match '\.(json[l5]?|ndjson)$') {
        if ($Path -cnotmatch '^implementation/[a-z0-9-]+/(checker/)?(contributor-)?evidence\.json$') {
            throw "Legacy product payload $Path"
        }
    } elseif ($Path -cmatch '/Cargo\.(lock|toml)$') {
        if ($historyUtf8.GetString($Bytes) -match 'json') { throw "Legacy dependency $Path" }
    } elseif ($Path -match '\.[cm]?js$') {
        if ($historyUtf8.GetString($Bytes) -match '\bJSON\s*\.\s*(parse|stringify)\b|\.json[l5]?\b|application/json\b') {
            throw "Legacy JavaScript transport $Path"
        }
    } elseif ($Path.EndsWith('.rs')) {
        $text = $historyUtf8.GetString($Bytes)
        if ($text -match 'serde_json|json5?::|simd_json|application/(?:[a-z0-9.+-]+\+)?json\b') { throw "Legacy codec $Path" }
        if ($Path -cmatch '^implementation/(author|critic|alignment|synthesis|adversary)/(examples|src|tests/support)/' -and
            $text -cmatch 'include_(bytes|str)!\(\s*"[^"]*02-um16\.md"') { throw "Unscoped semantics $Path" }
        if ($Path -cnotmatch '/tests/|/tests\.rs$') {
            if ($Path -ceq 'implementation/holdout/src/lib.rs') {
                $text = $text -creplace 'registry\.deny_public\(include_bytes!\(\s*"\.\./\.\./\.\./design/examples/split/objective\.json"\s*\)\);',''
            }
            if ($text -match '\.json[l5]?\b') { throw "Legacy runtime filename $Path" }
        }
    } elseif ($Path.EndsWith('.trc')) {
        if (!$historyUtf8.GetString($Bytes).StartsWith('!1 ',[StringComparison]::Ordinal)) { throw "Missing compact record header $Path" }
    } elseif ($Path.EndsWith('.trame')) {
        $text = $historyUtf8.GetString($Bytes)
        if ($Path -cmatch '^bootstrap/(kernel|gpu|surface)/' -and $text -cmatch '^![kga]2 ') { return }
        if ($Path.StartsWith('bootstrap/surface/compute/',[StringComparison]::Ordinal) -and $text -cmatch '^![cd]2 ') { return }
        if ($Path -ceq 'bootstrap/surface/sample/README.trame' -and $text.StartsWith('!b2 ',[StringComparison]::Ordinal)) { return }
        if ($text -cnotmatch '^!(u1\r?\n|[sw]1 )') { throw "Missing compact source header $Path" }
    }
}
function Test-CompactInventory {
    $refusals = @(
        @('Cargo.lock','name = "serde_json"'),@('Cargo.toml','alias = { package="simd-json", optional=true }'),
        @('transfer.mjs','JSON.parse(bytes)'),@('sender.js','JSON . stringify (message)'),
        @('legacy.cjs','writeFileSync("result.json",b)'),@('src/port.rs','read("manifest.json")'),
        @('src/port.rs','serde_json::from_slice(data)'),@('src/port.rs','"application/json"'),
        @('reply.json','!1 ()'),@('fixtures/legacy.jsonl','{}'),@('payload.trc','{}'),
        @('payload.trc',([string][char]0xfeff+'!1 ()')),@('source.trame','!1 (format um.program/1)'),
        @('source.trame','!k2 (name demo)'),@('source.trame','!g1 (name demo)'),@('source.trame','!a1 (name demo)'),
        @('source.trame','!u1 ret 0 0 0'),@('payload.trc',([string][char]0+'!1 ()')),
        @('source.trame',([string][char]0xfeff+'!s1 (name demo)'))
    )
    foreach ($case in $refusals) {
        try { Assert-CompactProduct "implementation/probe/$($case[0])" ($historyUtf8.GetBytes($case[1])) }
        catch { continue }
        throw "Accepted malformed product $($case[0])"
    }
    $failed = $false
    try { Assert-CompactProduct 'implementation/probe/data.trc' ([byte[]](33,49,32,255)) } catch { $failed = $true }
    if (!$failed) { throw 'Non-UTF8 record' }
    foreach ($prefix in 'c2','d2','c1','d1','b2','k1') {
        $bytes = $historyUtf8.GetBytes("!$prefix (name demo)")
        if ($prefix -cin 'c2','d2') { Assert-CompactProduct 'bootstrap/surface/compute/main.trame' $bytes }
        if ($prefix -ceq 'b2') { Assert-CompactProduct 'bootstrap/surface/sample/README.trame' $bytes }
        $path = if ($prefix -cin 'c1','d1') { 'compute' } else { 'sample' }
        try { Assert-CompactProduct "bootstrap/surface/$path/test.trame" $bytes } catch { continue }
        throw "Accepted wrong profile $prefix"
    }
    foreach ($prefix in 'k2','g2','a2') {
        Assert-CompactProduct 'bootstrap/surface/sample/test.trame' ($historyUtf8.GetBytes("!$prefix (name demo)"))
    }
    foreach ($source in ('!u1'+[char]10+'ret 0 0 0'),'!s1 (name store)','!w1 (name palette)') {
        Assert-CompactProduct 'implementation/probe/source.trame' ($historyUtf8.GetBytes($source))
    }
    Assert-CompactProduct 'implementation/probe/evidence.json' ($historyUtf8.GetBytes('{}'))
    Assert-CompactProduct 'implementation/probe/record.trc' ($historyUtf8.GetBytes('!1 ()'))
}
function Test-RetiredDependency([string] $File) {
    $File -match '(\.(rs|[cm]?js|jsx|rlib|rmeta|node)$|(^|/)Cargo\.(lock|toml)$|(^|/)rust-toolchain(\.toml)?$|(^|/)node_modules/)'
}
function Confirm-ProjectInventory {
    $session = New-ProjectSession
    if ($session.changed.Count) { throw "Changed submissions $($session.changed -join ', ')" }
    $summary = Get-ProjectSummary
    $products = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
    $accepted = $summary.accepted
    $components = [Collections.Generic.List[string]]::new()
    foreach ($id in $accepted) { $components.Add($id) }
    if (!@('inventory','vm','encode' | Where-Object { $_ -cnotin $accepted }).Count) { $components.Add('exchange') }
    if (!@('author','critic' | Where-Object { $_ -cnotin $accepted }).Count) { $components.Add('formalizer-demo') }
    foreach ($id in $components) {
        $ev = Read-JournalObject (Read-ProjectFile "implementation/$id/evidence.json")
        if ($id -ne 'platform' -and !$ev['successor']) { throw "Missing compact review for $id" }
        Confirm-SharedBindings $ev
        if ($ev.Contains('shared')) { foreach ($lib in $ev.shared.Keys) { [void]$products.Add($lib) } }
        [void]$products.Add($id)
    }
    $count = 0
    $areas = @('examples','stdlib','bootstrap','benchmarks') + @($products | ForEach-Object { "implementation/$_" })
    foreach ($area in $areas) {
        foreach ($file in Get-RecordedFiles (Join-Path $historyRoot $area)) {
            $path = [IO.Path]::GetRelativePath($historyRoot,$file).Replace('\','/')
            Assert-CompactProduct $path ([IO.File]::ReadAllBytes($file))
            ++$count
        }
    }
    if ($retainedLayout) {
        foreach ($bad in 'calc.rs','a/b.CJS','front.jsx','deep/tool.js','helper.mjs','rust-toolchain',
                'proj/rust-toolchain.toml','Cargo.toml','aux/Cargo.lock','lib.rlib','code.rmeta','addon.node','node_modules/pkg/run') {
            if (!(Test-RetiredDependency $bad)) { throw "Missed dependency $bad" }
        }
        foreach ($good in 'source.trame','Cargo.toml.txt','project/data.json','site.wasm','node.trc','lib.rs.md') {
            if (Test-RetiredDependency $good) { throw "Refused valid member $good" }
        }
        if (!(Test-HistoricalSubmission @{status='accepted';submission=197}) -or
             (Test-HistoricalSubmission @{status='review';submission=198}) -or
             (Test-HistoricalSubmission @{status='claimed';submission=197})) { throw 'Historical submission boundary' }
        $paths = $historyUtf8.GetString((Read-RecordedGit @('ls-files','-z')))
        foreach ($path in $paths.Split([char]0)) {
            if (Test-RetiredDependency $path) { throw "Remaining dependency file $path" }
        }
    }
    Test-CompactInventory
    [pscustomobject]@{events=$summary.events;accepted=$accepted;checkedComponents=@($products);files=$count}
}
# Editing is a separate, explicit operation. No build invokes -Refresh.
function Get-SourcePins([string] $File,[string] $Header,[Collections.IDictionary] $Pending) {
    $old = $historyUtf8.GetString((Read-ProjectFile $File))
    $lines = $old.Split([char]10)
    if ($lines.Count -lt 20 -or $lines.Count -gt 259 -or
        $lines[0] -cne "!1 (format $Header modules [" -or $lines[-2] -cne '])' -or
        $lines[-1].Length) { throw "Unexpected source list envelope in $File" }
    $seen = [Collections.Generic.HashSet[string]]::new([StringComparer]::OrdinalIgnoreCase)
    $source = [Security.Cryptography.IncrementalHash]::CreateHash('SHA256')
    $lengths = [Security.Cryptography.IncrementalHash]::CreateHash('SHA256')
    $total = 0
    try {
        for ($i=1; $i -lt $lines.Count-2; ++$i) {
            if ($lines[$i] -cnotmatch "^ \[([A-Za-z0-9._/-]+\.trame) '[a-f0-9]{64}'\]$") {
                throw "Invalid source row $i in $File"
            }
            $name = $Matches[1]
            Assert-RecordedName $name
            if (!$seen.Add($name)) { throw "Duplicate source $name" }
            $bytes = if ($Pending.Contains($name)) { ,$Pending[$name] } else { ,(Read-ProjectFile $name) }
            $total += $bytes.Length
            if (!$bytes.Length -or $total -gt 4194304) { throw "Source partition outside bounds in $File" }
            $source.AppendData($bytes)
            $lengths.AppendData([BitConverter]::GetBytes([uint64]$bytes.Length))
            $lines[$i] = " [$name '$(Get-RecordedHash $bytes)']"
        }
        $Pending[$File] = $historyUtf8.GetBytes(($lines -join [char]10))
        [pscustomobject]@{file=$File;modules=$seen.Count;bytes=$total
            source=[Convert]::ToHexString($source.GetHashAndReset()).ToLowerInvariant()
            lengths=[Convert]::ToHexString($lengths.GetHashAndReset()).ToLowerInvariant()}
    } finally { $source.Dispose(); $lengths.Dispose() }
}
function Update-SourcePins([switch] $Write) {
    $pending = [Collections.Specialized.OrderedDictionary]::new([StringComparer]::Ordinal)
    $client = Get-SourcePins 'client.trc' 'trame.client/1 service ~' $pending
    $work = 'progress/provisional/self-host/compiler-01/work'
    $player = Get-RecordedHash (Read-ProjectFile "$work/player.trame")
    foreach ($leaf in 'client_build','surface_link') {
        $path = "$work/$leaf.trame"
        $text = $historyUtf8.GetString((Read-ProjectFile $path))
        for ($i=0; $i -lt 8; ++$i) {
            if ($leaf -ceq 'client_build') {
                $site = "[[v$i u64]] [select] [sizes "
                $numbers = @($client.lengths,$client.source)
            } else {
                $site = "[[v$i bool]] [eq] [$('abcdefgh'[$i]) "
                $numbers = @($player)
            }
            $pattern = [regex]::Escape($site) + (("\[u64 '[0-9]+'\] " * $numbers.Count).TrimEnd()) + '(?=\]\])'
            $matchesHere = [regex]::Matches($text,$pattern)
            if ($matchesHere.Count -ne 1) { throw "Unexpected digest layout in $path at word $i" }
            $fields = foreach ($hash in $numbers) {
                "[u64 '$([Convert]::ToUInt32($hash.Substring($i*8,8),16))']"
            }
            $text = $text.Replace($matchesHere[0].Value,($site+($fields -join ' ')))
        }
        $pending.Add($path,$historyUtf8.GetBytes($text))
    }
    $compiler = Get-SourcePins 'compiler.trc' 'trame.sources/1' $pending
    $changed = @(foreach ($path in $pending.Keys) {
        if (![Linq.Enumerable]::SequenceEqual[byte]((Read-ProjectFile $path),$pending[$path])) { $path }
    })
    if ($changed.Count -and !$Write) { throw "Stale source bindings in $($changed -join ', ')" }
    foreach ($path in $changed) {
        $file = Join-Path $historyRoot $path
        $temp = $file + '.pending'
        Write-ProjectFile $temp $pending[$path]
        [IO.File]::Move($temp,$file,$true)
    }
    $client
    $compiler
}
if ($MyInvocation.InvocationName -eq '.') { return }
if ($Refresh -and $Check -ne 'sources') { throw 'Refresh applies only to the source lists' }
if ($Check -in 'sources','all') { Update-SourcePins -Write:$Refresh }
if ($Check -in 'kit','all') { Confirm-HandoffKit }
if ($Check -in 'inventory','all') { Confirm-ProjectInventory }
if ($Check -eq 'legacy') {
    $tree = Get-RecordedTree $legacyRevision
    $count = 0
    foreach ($name in $tree.Keys) {
        if ($name -cmatch '^(bootstrap|implementation|stdlib|benchmarks|examples)/') {
            Assert-CompactProduct $name $tree[$name]
            ++$count
        }
    }
    [pscustomobject]@{source=$legacyRevision;files=$count}
}
