#requires -Version 7.5
# Project coordination only. A recorded work order is not release approval.
[CmdletBinding()]
param(
    [Parameter(Position=0)][string] $Command = 'status',
    [Parameter(Position=1)][string] $Task,
    [Parameter(Position=2,ValueFromRemainingArguments)][string[]] $Fields = @()
)
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'History.ps1')
$eventsFolder = Join-Path $historyRoot 'progress/events'
$sharedIds = 'jobs','process','data','checker-data','profile'
function ConvertTo-JournalText([object] $Value) {
    ConvertTo-Json -InputObject $Value -Depth 100 -Compress
}
function Read-ProjectFile([string] $Name) {
    Assert-RecordedName $Name
    $path = Join-Path $historyRoot $Name
    Assert-PlainHistoryPath $path
    return ,([IO.File]::ReadAllBytes($path))
}
function Read-JournalObject([byte[]] $Bytes) {
    $value = $historyUtf8.GetString($Bytes) | ConvertFrom-Json -AsHashtable -DateKind String -NoEnumerate
    if ($value -isnot [Collections.IDictionary]) { throw 'Expected a JSON record' }
    $value
}
function Write-ProjectFile([string] $Name,[byte[]] $Bytes) {
    Assert-PlainHistoryPath ([IO.Path]::GetDirectoryName($Name))
    $stream = [IO.File]::Open($Name,'CreateNew','Write','None')
    try { $stream.Write($Bytes,0,$Bytes.Length); $stream.Flush($true) }
    finally { $stream.Dispose() }
}
function Get-JournalTimestamp { [DateTime]::UtcNow.ToString('yyyy-MM-ddTHH:mm:ss.fffZ') }
function Test-ProjectText([object] $Value) { $Value -is [string] -and ![string]::IsNullOrWhiteSpace($Value) }
function Assert-ProjectLabel([object] $Value) {
    if ($Value -isnot [string] -or $Value -cnotmatch '^[A-Za-z0-9][A-Za-z0-9-]{0,62}\z') { throw 'Invalid owner or reviewer' }
}
function Get-ProjectFiles([string] $Folder,[switch] $Historical) {
    $folder = $Folder.TrimEnd('/')
    Assert-RecordedName $folder
    $dir = Join-Path $historyRoot $folder
    $files = [hashtable]::new([StringComparer]::Ordinal)
    foreach ($path in Get-RecordedFiles $dir) {
        $leaf = [IO.Path]::GetRelativePath($dir,$path).Replace('\','/')
        if ($leaf.Contains('\')) { throw 'Nonportable file name' }
        $files.Add($leaf,[IO.File]::ReadAllBytes($path))
    }
    if ($Historical -and $retainedLayout) {
        # Only the historical approval subjects use this projection.
        # New submissions always bind just the live working tree.
        $stored = $session.legacy
        foreach ($name in $stored.Keys) {
            if (!$name.StartsWith("$folder/",[StringComparison]::Ordinal)) { continue }
            $leaf = $name.Substring($folder.Length+1)
            if ($leaf -cmatch '(\.(rs|js|mjs|cjs)$|(^|/)Cargo\.(lock|toml)$)') {
                if ($files.ContainsKey($leaf)) { throw "Retired file reintroduced at $name" }
                $files.Add($leaf,$stored[$name])
            }
        }
    }
    $files
}
function Get-ProjectDigest([Collections.IDictionary] $Files) {
    if (!$Files.Count -or ($Files.Count -eq 1 -and $Files.Contains('evidence.json'))) { throw 'Task has no deliverable' }
    # Ordinal depth-first order, with a directory preceding any longer
    # name that starts with exactly the same component.
    [string[]]$keys = @($Files.Keys | ForEach-Object { $_.Replace([char]47,[char]1) })
    [Array]::Sort($keys,[StringComparer]::Ordinal)
    $rows = [Collections.Generic.List[object]]::new()
    foreach ($key in $keys) {
        $leaf = $key.Replace([char]1,[char]47)
        $rows.Add(@($leaf,(Get-RecordedHash $Files[$leaf])))
    }
    Get-RecordedHash ($historyUtf8.GetBytes((ConvertTo-JournalText $rows.ToArray())))
}
function Get-TaskDescription([string] $Id) {
    if (!$session.jobs.Contains($Id)) { throw "Unknown task $Id" }
    $session.jobs[$Id]
}
function Get-OutstandingTasks([string] $Id) {
    foreach ($need in (Get-TaskDescription $Id).needs) {
        if ($session.states[$need].status -cne 'accepted') { $need }
    }
}
function Get-ImpactedTasks([string] $Id) {
    $seen = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
    [void]$seen.Add($Id)
    $Id
    foreach ($t in $session.jobs.Values) {
        foreach ($need in $t.needs) {
            if ($seen.Contains($need) -and $seen.Add($t.id)) { $t.id; break }
        }
    }
}
function Assert-CheckRecord([Collections.IDictionary] $Record) {
    if (!(Test-ProjectText $Record['summary']) -or $Record['limitations'] -isnot [array] -or
        $Record['checks'] -isnot [array] -or !$Record.checks.Count) { throw 'Summary, limitations and executed checks required' }
    foreach ($check in $Record.checks) {
        if (!(Test-ProjectText $check.command) -or !(Test-ProjectText $check.result)) { throw 'Incomplete check record' }
    }
}
function Get-TaskEvidence([string] $Id,[Collections.IDictionary] $Files) {
    $ev = Read-JournalObject $Files['evidence.json']
    if ($ev.task -cne $Id -or $ev.owner -cne $session.states[$Id].owner) { throw 'Evidence task or owner mismatch' }
    Assert-CheckRecord $ev
    foreach ($case in (Get-TaskDescription $Id).cases) {
        if (!(Test-ProjectText $ev.cases[$case])) { throw "Missing case $case" }
    }
    if ($ev.Contains('contributors')) {
        if ($ev.contributors -isnot [array]) { throw 'Invalid contributor list' }
        foreach ($name in $ev.contributors) { Assert-ProjectLabel $name }
    }
    $ev
}
function Assert-Reviewer([string] $Id,[string] $Person) {
    Assert-ProjectLabel $Person
    if ($session.actors[$Id].Contains($Person.ToLowerInvariant())) { throw "A contributor cannot review $Id" }
}
function Get-ReviewDigest([string] $Id,[string] $Person,[string] $Path) {
    if ($Path -cnotmatch '^progress/reviews/[a-zA-Z0-9][a-zA-Z0-9_-]{0,95}\.json\z') { throw 'Expected progress/reviews/REPORT.json' }
    $raw = Read-ProjectFile $Path
    $report = Read-JournalObject $raw
    $submitted = $session.states[$Id]
    if ($report.task -cne $Id -or $report.reviewer -cne $Person -or $report.tree -cne $submitted.tree -or
        $report.submission -ne $submitted.submission -or $report.decision -cne 'accept') {
        throw 'Review must accept this exact task, reviewer, tree and submission'
    }
    Assert-CheckRecord $report
    foreach ($limit in $report.limitations) { if (!(Test-ProjectText $limit)) { throw 'Invalid review limitation' } }
    Get-RecordedHash $raw
}
function Register-ProjectActor([string] $Id,[object] $Person) {
    Assert-ProjectLabel $Person
    $key = $Person.ToLowerInvariant()
    if (!$session.actors[$Id].Contains($key)) { $session.actors[$Id].Add($key) }
}
function Update-ProjectState([Collections.IDictionary] $EventRow) {
    $id = $EventRow.id
    $job = Get-TaskDescription $id
    $op = $EventRow.op
    $before = $session.states[$id]
    $data = $EventRow['args']
    if ($EventRow.seq -ne $session.events.Count+1 -or $EventRow.parent -cne $session.head -or $EventRow.kit -cne $session.kit) {
        throw 'Unexpected event sequence or project identity'
    }
    $counts = @{claim=1;checkpoint=2;block=2;unblock=1;submit=0;accept=2;reopen=1;transfer=2}
    if ($op -cnotin $counts.Keys -or $data -isnot [array] -or $data.Count -ne $counts[$op]) { throw "Wrong arguments for $op" }
    foreach ($arg in $data) { if (!(Test-ProjectText $arg)) { throw "Missing event data for $id" } }
    if ($op -cne 'reopen' -and @(Get-OutstandingTasks $id).Count) { throw "Pending prerequisites for $id" }
    $which = @{
        claim=@('pending');checkpoint=@('active');block=@('active');unblock=@('blocked')
        submit=@('active');accept=@('review');reopen=@('active','blocked','review','accepted');transfer=@('active','blocked')
    }
    if ($before.status -cnotin $which[$op]) { throw "Cannot $op $id while $($before.status)" }
    $next = [ordered]@{}
    foreach ($key in $before.Keys) { $next[$key] = $before[$key] }
    $next.sequence = $EventRow.seq
    switch -CaseSensitive ($op) {
        'claim' {
            Register-ProjectActor $id $data[0]
            $next.status = 'active'; $next.owner = $data[0]; $next.next = $job.scope
        }
        'checkpoint' { $next.status = 'active'; $next.note = $data[0]; $next.next = $data[1] }
        'block' { $next.status = 'blocked'; $next.note = $data[0]; $next.next = $data[1] }
        'unblock' { $next.status = 'active'; $next.next = $data[0] }
        'transfer' {
            Register-ProjectActor $id $data[0]
            $next.owner = $data[0]; $next.next = $data[1]
        }
        'submit' {
            if ($EventRow.tree -cnotmatch '^[a-f0-9]{64}\z' -or $EventRow.contributors -isnot [array]) { throw 'Invalid submission' }
            foreach ($person in $EventRow.contributors) { Register-ProjectActor $id $person }
            $next.status = 'review'; $next.tree = $EventRow.tree; $next.submission = $EventRow.seq
            $next.next = "Independent review of $($job.owns)evidence.json"
        }
        'accept' {
            Assert-Reviewer $id $data[0]
            if ($EventRow.report -cnotmatch '^[a-f0-9]{64}\z' -or !$session.reports.Add($data[1])) { throw 'Missing or repeated review identity' }
            $next.status = 'accepted'; $next.reviewer = $data[0]; $next.review = $data[1]
            $next.report = $EventRow.report; $next.next = $null
        }
        'reopen' {
            foreach ($item in Get-ImpactedTasks $id) {
                if ($session.states[$item].status -cne 'pending') {
                    $note = if ($item -ceq $id) { $data[0] } else { "Recheck after change to $id" }
                    $session.states[$item] = [ordered]@{status='pending'; note=$note; sequence=$EventRow.seq}
                }
            }
            return
        }
    }
    $session.states[$id] = $next
}
function Open-ProjectSession {
    $design = Get-ProjectFiles 'design'
    if ($retainedLayout) {
        $base = Get-ReferenceFiles
        foreach ($name in $base.Keys) {
            if ($name.StartsWith('design/') -and !$design.ContainsKey($name.Substring(7))) {
                $design.Add($name.Substring(7),$base[$name])
            }
        }
        $session.legacy = Get-RecordedTree $legacyRevision @('implementation')
    }
    $manifest = $design['SHA256SUMS']
    $session.design = Get-RecordedHash $manifest
    $pins = $historyUtf8.GetString((Read-ProjectFile 'KIT-SHA256')).TrimEnd() -split '\r?\n'
    $entry = @($pins | Where-Object { $_.EndsWith('  design/SHA256SUMS') })
    if ($entry.Count -ne 1 -or $entry[0] -cne "$($session.design)  design/SHA256SUMS") {
        throw 'Design manifest differs from the original kit'
    }
    $design.Remove('SHA256SUMS')
    foreach ($row in $historyUtf8.GetString($manifest).TrimEnd() -split '\r?\n') {
        if ($row -cnotmatch '^([a-f0-9]{64})  (.+)$') { throw 'Malformed design manifest' }
        $file = $Matches[2]
        $pin = $Matches[1]
        if (!$design.ContainsKey($file) -or (Get-RecordedHash $design[$file]) -cne $pin) { throw "Missing or changed design file $file" }
        $session.fixtures.Add($file,$pin)
        $design.Remove($file)
    }
    if ($design.Count) { throw 'Unexpected design file' }
    $tasks = Read-ProjectFile 'design/tasks.json'
    $session.kit = Get-RecordedHash ([byte[]]($manifest+$tasks))
    $session.head = $session.kit
    foreach ($job in (Read-JournalObject $tasks).tasks) {
        $session.jobs.Add($job.id,$job)
        $session.states[$job.id] = [ordered]@{status='pending'}
        $session.actors[$job.id] = [Collections.Generic.List[string]]::new()
    }
    $session.cases = (Read-JournalObject (Read-ProjectFile 'design/acceptance.json')).cases
    if (!(Test-Path -LiteralPath $eventsFolder)) { return }
    Assert-PlainHistoryPath $eventsFolder
    $dirs = [IO.Directory]::GetFileSystemEntries($eventsFolder)
    [Array]::Sort($dirs,[StringComparer]::Ordinal)
    foreach ($dir in $dirs) {
        $name = [IO.Path]::GetFileName($dir)
        if ($name.EndsWith('.pending')) { continue }
        if ($name -cne ('{0:d8}' -f ($session.events.Count+1))) { throw "Progress gap or extra file at $name" }
        $raw = Read-ProjectFile "progress/events/$name/event.json"
        $record = Read-JournalObject $raw
        $digest = $record.checksum
        $record.Remove('checksum')
        $body = ConvertTo-JournalText $record
        if ((Get-RecordedHash $historyUtf8.GetBytes($body)) -cne $digest) { throw "Corrupt event $name" }
        Update-ProjectState $record
        $session.head = $digest
        $record['checksum'] = $digest
        $session.events.Add($record)
    }
}
function Test-HistoricalSubmission([Collections.IDictionary] $State) {
    $retainedLayout -and $State.status -cin 'review','accepted' -and $State.submission -le 197
}
function Get-ChangedSubmissions {
    foreach ($job in $session.jobs.Values) {
        $s = $session.states[$job.id]
        if ($s.status -cnotin 'review','accepted') { continue }
        try {
            $files = Get-ProjectFiles $job.owns -Historical:(Test-HistoricalSubmission $s)
            Confirm-SharedBindings (Read-JournalObject $files['evidence.json'])
            if ((Get-ProjectDigest $files) -cne $s.tree -or ($s.status -ceq 'accepted' -and
                (Get-ReviewDigest $job.id $s.reviewer $s.review) -cne $s.report)) { $job.id }
        } catch { $job.id }
    }
}
function Save-ProjectEvent([string] $Op,[string] $Id,[string[]] $Data) {
    $job = Get-TaskDescription $Id
    $state = $session.states[$Id]
    if ($Op -cne 'reopen' -and $session.changed.Count) { throw "Changed submissions: $($session.changed -join ', ')" }
    $entry = [ordered]@{seq=($session.events.Count+1); kit=$session.kit; parent=$session.head;
        time=(Get-JournalTimestamp); op=$Op; id=$Id; args=$Data}
    if ($Op -ceq 'submit') {
        if ($state.status -cne 'active') { throw 'Submit only an active task' }
        $files = Get-ProjectFiles $job.owns
        $evidence = Get-TaskEvidence $Id $files
        Confirm-SharedBindings $evidence
        $entry.tree = Get-ProjectDigest $files
        $entry.contributors = @()
        if ($evidence.Contains('contributors')) { $entry.contributors = $evidence.contributors }
    }
    if ($Op -ceq 'accept') {
        if ($state.status -cne 'review' -or $Data.Count -ne 2) { throw 'Accept only a reviewed submission' }
        Assert-Reviewer $Id $Data[0]
        $entry.report = Get-ReviewDigest $Id $Data[0] $Data[1]
    }
    Update-ProjectState $entry
    $entry.checksum = Get-RecordedHash ($historyUtf8.GetBytes((ConvertTo-JournalText $entry)))
    $bytes = $historyUtf8.GetBytes((ConvertTo-JournalText $entry)+[char]10)
    [void][IO.Directory]::CreateDirectory($eventsFolder)
    Assert-PlainHistoryPath $eventsFolder
    $tmp = Join-Path $eventsFolder ([guid]::NewGuid().ToString()+'.pending')
    $final = Join-Path $eventsFolder ('{0:d8}' -f $entry.seq)
    [void](New-Item -Path $tmp -ItemType Directory)
    Write-ProjectFile (Join-Path $tmp 'event.json') $bytes
    [IO.Directory]::Move($tmp,$final)
    $impact = @($Id)
    if ($Op -ceq 'reopen') { $impact = @(Get-ImpactedTasks $Id) }
    [ordered]@{event=$entry.seq; op=$Op; id=$Id; affected=$impact; state=$session.states[$Id]}
}
function Get-ProjectSummary {
    $summary = [ordered]@{project='Trame'; events=$session.events.Count; accepted=@(); active=@(); review=@(); blocked=@(); ready=@(); waiting=0}
    if ($session.changed.Count) {
        $summary.changed = $session.changed
        $summary.recovery = 'Inspect each changed submission, restore the reviewed copy or reopen it before dispatch.'
    }
    if ($retainedLayout) { $summary.retainedRevision = $legacyRevision }
    foreach ($job in $session.jobs.Values) {
        $s = $session.states[$job.id]
        if ($s.status -ceq 'accepted') { $summary.accepted += $job.id }
        elseif ($s.status -ceq 'pending') {
            if (!$session.changed.Count -and !@(Get-OutstandingTasks $job.id).Count) { $summary.ready += $job.id }
            else { ++$summary.waiting }
        } else {
            $summary[$s.status] += [ordered]@{id=$job.id; phase=$job.phase} + $s
        }
    }
    $summary.next = if ($session.changed.Count) { $summary.recovery }
        elseif ($summary.active.Count) { "Continue $($summary.active[0].id) at its recorded next step." }
        elseif ($summary.ready.Count) { "Run pwsh -File tools/Session.ps1 brief $($summary.ready[0]). Claim it and begin implementation." }
        elseif ($summary.review.Count) { 'Arrange independent review.' }
        elseif ($summary.blocked.Count) { 'Resolve documented blockers.' }
        else { 'All work orders accepted. Check the milestone evidence separately.' }
    $summary
}
function Get-ProjectBrief([string] $Id) {
    $job = Get-TaskDescription $Id
    $out = [ordered]@{}
    foreach ($key in $job.Keys) { $out[$key] = $job[$key] }
    $out.read = @($job.read | ForEach-Object { "design/$_" })
    $out.state = $session.states[$Id]
    if (Test-HistoricalSubmission $out.state) { $out.retainedRevision = $legacyRevision }
    $out.contributors = $session.actors[$Id].ToArray()
    $out.needsOutstanding = @(Get-OutstandingTasks $Id)
    $out.consumers = @($session.jobs.Values | Where-Object { $Id -cin $_.needs } | ForEach-Object { $_.id })
    $out.cases = @($session.cases | Where-Object { $_.id -cin $job.cases })
    $out.changedSubmissions = $session.changed
    $out
}
function Get-SharedBinding([string] $Name) {
    if ($Name -cnotin $sharedIds) { throw "Undeclared shared component $Name" }
    $files = Get-ProjectFiles "implementation/$Name" -Historical
    # These five registered subjects belong to the comparison revision.
    # The lock and manifest are data for the original digest only.
    if (!$files.Contains('evidence.json') -or !$files.Contains('Cargo.lock') -or !$files.Contains('Cargo.toml')) { throw 'Incomplete shared subject' }
    Get-ProjectDigest $files
}
function Confirm-SharedBindings([Collections.IDictionary] $Evidence) {
    if ($Evidence['successor']) {
        $spec = 'progress/0001-compact.md'
        if ($Evidence.successor.spec -cne $spec -or
             (Get-RecordedHash (Read-ProjectFile $spec)) -cne $Evidence.successor.sha256) { throw 'Changed successor specification' }
    }
    if ($Evidence.Contains('shared')) {
        if ($Evidence.shared -isnot [Collections.IDictionary]) { throw 'Invalid shared bindings' }
        foreach ($name in $Evidence.shared.Keys) {
            if ($Evidence.shared[$name] -cne (Get-SharedBinding $name)) { throw "Changed shared library $name" }
        }
    }
}
function Copy-ReviewComponent([string] $Name,[string] $Folder,[string] $Digest,[bool] $Historical) {
    if (!$copied.Add($Name)) { return }
    $files = Get-ProjectFiles $Folder -Historical:$Historical
    if ((Get-ProjectDigest $files) -cne $Digest) { throw "Changed subject $Name" }
    $dir = Join-Path $dest $Folder
    [void][IO.Directory]::CreateDirectory($dir)
    Export-RecordedFiles ([IO.Path]::TrimEndingDirectorySeparator($dir)) $files
    if ($Name -cin $sharedIds) { return }
    $ev = Read-JournalObject $files['evidence.json']
    Confirm-SharedBindings $ev
    if ($ev.Contains('shared')) {
        foreach ($lib in $ev.shared.Keys) {
            Copy-ReviewComponent $lib "implementation/$lib" $ev.shared[$lib] $true
        }
    }
    foreach ($upstream in (Get-TaskDescription $Name).needs) {
        $state = $session.states[$upstream]
        if ($state.status -cne 'accepted') { throw "Unaccepted upstream $upstream" }
        Copy-ReviewComponent $upstream $session.jobs[$upstream].owns $state.tree (Test-HistoricalSubmission $state)
    }
}
function New-ReviewCopy([string] $Id,[string] $Person) {
    $job = Get-TaskDescription $Id
    $state = $session.states[$Id]
    if ($state.status -cne 'review' -or $session.changed.Count) { throw 'Unchanged submission required' }
    Assert-Reviewer $Id $Person
    $build = Join-Path $historyRoot '.trame-build'
    [void][IO.Directory]::CreateDirectory($build)
    Assert-PlainHistoryPath $build
    $dest = Join-Path $build "review-$Id-$($state.submission)-$Person"
    [void](New-Item -Path $dest -ItemType Directory)
    Assert-PlainHistoryPath $dest
    $copied = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
    Copy-ReviewComponent $Id $job.owns $state.tree (Test-HistoricalSubmission $state)
    $design = Get-ProjectFiles 'design'
    if ($retainedLayout) {
        $frozen = Get-ReferenceFiles
        foreach ($key in $frozen.Keys) {
            if ($key.StartsWith('design/')) { $design[$key.Substring(7)] = $frozen[$key] }
        }
    }
    $dir = Join-Path $dest 'design'
    [void][IO.Directory]::CreateDirectory($dir)
    Export-RecordedFiles $dir $design
    $again = & (Join-Path $historyRoot 'tools/Session.ps1') brief $Id | ConvertFrom-Json -AsHashtable
    if ($again.changedSubmissions.Count -or $again.state.tree -cne $state.tree -or $again.state.submission -ne $state.submission) {
        throw 'Review subject changed while copying'
    }
    [ordered]@{task=$Id;reviewer=$Person;path=[IO.Path]::GetRelativePath($historyRoot,$dest);
        tree=$state.tree;submission=$state.submission;components=@($copied)}
}
function Assert-AttemptName([string] $Name) {
    if ($Name -cnotmatch '^[a-z0-9][a-z0-9-]{0,62}\z') { throw "Invalid reservation name $Name" }
}
function Get-AttemptKeys {
    $keys = [Collections.Generic.SortedSet[string]]::new([StringComparer]::Ordinal)
    foreach ($historicalKey in $archive.Keys) { [void]$keys.Add($historicalKey) }
    if (Test-Path -LiteralPath $provisional) {
        Assert-PlainHistoryPath $provisional
        foreach ($group in [IO.Directory]::GetFileSystemEntries($provisional)) {
            Assert-PlainHistoryPath $group
            foreach ($folder in [IO.Directory]::GetFileSystemEntries($group)) {
                Assert-PlainHistoryPath $folder
                [void]$keys.Add([IO.Path]::GetRelativePath($provisional,$folder).Replace('\','/'))
            }
        }
    }
    foreach ($key in $keys) { $key }
}
function Get-Attempt([string] $Key) {
    $t,$a = $Key.Split('/')
    Assert-AttemptName $t
    Assert-AttemptName $a
    $folder = Join-Path $provisional $Key
    $old = $archive.Contains($Key)
    if ($old) {
        $docs = $archive[$Key]
        $names = @($docs.Keys | Where-Object { !$_.StartsWith('work/') -and $_ -cne 'claim.json' } | Sort-Object)
        $claim = Read-JournalObject $docs['claim.json']
    } else {
        Assert-PlainHistoryPath $folder
        $workFolder = Join-Path $folder 'work'
        Assert-PlainHistoryPath $workFolder
        if (![IO.Directory]::Exists($workFolder)) { throw "Missing reservation workspace $Key" }
        $names = @([IO.Directory]::GetFileSystemEntries($folder) | ForEach-Object { [IO.Path]::GetFileName($_) } |
            Where-Object { $_ -cnotin 'work','claim.json' } | Sort-Object)
        $claim = Read-JournalObject (Read-ProjectFile "progress/provisional/$Key/claim.json")
    }
    Assert-AttemptName $claim.owner
    if ($claim.task -cne $t -or $claim.attempt -cne $a -or $claim.design -cne $session.design) { throw "Wrong reservation $Key" }
    foreach ($name in $claim.fixtures.Keys) {
        if ($claim.fixtures[$name] -cne $session.fixtures[$name]) { throw "Changed fixture $name" }
    }
    $closed = $false
    $next = $claim.scope
    for ($i=1; $i -le $names.Count; ++$i) {
        $name = 'checkpoint-{0:d4}.json' -f $i
        if ($names[$i-1] -cne $name -or $closed) { throw "Checkpoint gap or entry after closure $Key" }
        if ($old) { $cp = Read-JournalObject $docs[$name] }
        else { $cp = Read-JournalObject (Read-ProjectFile "progress/provisional/$Key/$name") }
        if ($cp.owner -cne $claim.owner -or $cp.task -cne $t -or $cp.attempt -cne $a -or $cp.number -ne $i) {
            throw "Checkpoint mismatch $Key/$name"
        }
        $closed = $cp.closed
        $next = $cp.next
    }
    [ordered]@{task=$t;attempt=$a;owner=$claim.owner;scope=$claim.scope;checkpoints=$names.Count;
        accepted=($session.states[$t].status -ceq 'accepted');closed=$closed;historical=$old;next=$next}
}
function Save-AttemptRecord([string] $Path,[Collections.IDictionary] $Record) {
    $text = (ConvertTo-Json -InputObject $Record -Depth 100) -replace '\r\n',([char]10)
    Write-ProjectFile $Path ($historyUtf8.GetBytes($text+[char]10))
}
function Invoke-ProvisionalWork([string] $Verb,[string[]] $Data) {
    $provisional = Join-Path $historyRoot 'progress/provisional'
    $archive = Get-RetainedHistory
    Confirm-RetainedHistory $archive
    $keys = @(Get-AttemptKeys)
    if ($Verb -ceq 'list' -and !$Data.Count) {
        $rows = @(foreach ($key in $keys) { Get-Attempt $key })
        return ,$rows
    }
    if ($Data.Count -lt 4 -or $session.changed.Count) { throw 'Provide task, attempt, owner and fields on unchanged inputs' }
    $t,$a,$owner = $Data[0..2]
    foreach ($item in $Data) { if (!(Test-ProjectText $item)) { throw 'Expected nonempty fields' } }
    foreach ($part in $t,$a,$owner) { Assert-AttemptName $part }
    $job = Get-ProjectBrief $t
    $key = "$t/$a"
    if ($archive.Contains($key)) { throw 'Retained reservation is immutable' }
    $folder = Join-Path $provisional $key
    if ($Verb -ceq 'reserve') {
        if ($job.state.status -cne 'pending' -or !$job.needsOutstanding.Count -or $Data.Count -lt 5) { throw 'Only pending work with unmet prerequisites can be reserved' }
        foreach ($prior in $keys) {
            if ($prior.StartsWith("$t/") -and !(Get-Attempt $prior).closed) { throw "Unfinished reservation $prior" }
        }
        $fixtures = [Collections.Specialized.OrderedDictionary]::new([StringComparer]::Ordinal)
        foreach ($fixture in $Data[4..($Data.Count-1)]) {
            if (!$session.fixtures.ContainsKey($fixture)) { throw "Unknown design fixture $fixture" }
            $fixtures.Add($fixture,$session.fixtures[$fixture])
        }
        $rev = $historyUtf8.GetString((Read-RecordedGit @('rev-parse','--verify','HEAD'))).Trim()
        $claim = [ordered]@{task=$t;owner=$owner;attempt=$a;created=(Get-JournalTimestamp);blocked=$job.needsOutstanding;
            base=$rev;fixtures=$fixtures;design=$session.design;scope=$Data[3];
            authority='Development only. Transfer requires a normal claim, dependency revalidation and independent review.'}
        $group = Join-Path $provisional $t
        [void][IO.Directory]::CreateDirectory($group)
        Assert-PlainHistoryPath $group
        [void](New-Item -Path $folder -ItemType Directory)
        Save-AttemptRecord (Join-Path $folder 'claim.json') $claim
        [void][IO.Directory]::CreateDirectory((Join-Path $folder 'work'))
        return $claim
    }
    if ($Verb -cnotin 'checkpoint','close' -or $Data.Count -ne 9) { throw 'Supply the six checkpoint fields' }
    $record = Get-Attempt $key
    if ($record.closed -or $record.owner -cne $owner) { throw 'Reservation closed or owned by another contributor' }
    $number = $record.checkpoints+1
    $item = [ordered]@{task=$t;owner=$owner;attempt=$a;number=$number;created=(Get-JournalTimestamp);
        changes=$Data[3];checks=$Data[4];evidence=$Data[5];limitations=$Data[6];blockers=$Data[7];next=$Data[8];closed=($Verb -ceq 'close')}
    $path = Join-Path $folder ('checkpoint-{0:d4}.json' -f $number)
    Save-AttemptRecord $path $item
    $path
}
function Get-Dispatch([string] $Action,[string[]] $Given) {
    $jobs = (Read-JournalObject (Read-ProjectFile 'design/tasks.json')).tasks
    $known = [Collections.Specialized.OrderedDictionary]::new([StringComparer]::Ordinal)
    foreach ($job in $jobs) { $known.Add($job.id,$job) }
    foreach ($name in $Given) { if (!$known.Contains($name)) { throw "Unknown work order $name" } }
    if ($Action -ceq 'brief' -and $Given.Count -eq 1) {
        $job = $known[$Given[0]]
        $cases = (Read-JournalObject (Read-ProjectFile 'design/acceptance.json')).cases
        return [ordered]@{
            policy='Read the root AGENTS.md first. Verify actual prerequisites and isolation before starting.'
            job=$job; consumers=@($jobs | Where-Object { $job.id -cin $_.needs } | ForEach-Object { $_.id })
            cases=@($cases | Where-Object { $_.id -cin $job.cases })
        }
    }
    if ($Action -cne 'ready' -and ($Action -cne 'waves' -or $Given.Count)) { throw 'Expected ready [IDs], waves or brief ID' }
    $done = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
    foreach ($id in $Given) { [void]$done.Add($id) }
    foreach ($id in $done) {
        foreach ($need in $known[$id].needs) { if (!$done.Contains($need)) { throw "$id requires accepted $need" } }
    }
    $waves = [Collections.Generic.List[object]]::new()
    do {
        $ready = @(foreach ($job in $jobs) {
            if ($done.Contains($job.id)) { continue }
            $complete = $true
            foreach ($need in $job.needs) { if (!$done.Contains($need)) { $complete = $false } }
            if ($complete) { [ordered]@{id=$job.id;team=$job.team;phase=$job.phase;owns=$job.owns} }
        })
        if ($Action -ceq 'ready') { return ,$ready }
        if (!$ready.Count) { throw 'Unresolvable dependencies' }
        $waves.Add(@($ready | ForEach-Object { $_.id }))
        foreach ($item in $ready) { [void]$done.Add($item.id) }
    } while ($done.Count -lt $known.Count)
    return ,$waves.ToArray()
}
function New-ProjectSession {
    $session = @{
        jobs=[Collections.Specialized.OrderedDictionary]::new([StringComparer]::Ordinal)
        events=[Collections.Generic.List[object]]::new()
        states=[hashtable]::new([StringComparer]::Ordinal)
        actors=[hashtable]::new([StringComparer]::Ordinal)
        fixtures=[hashtable]::new([StringComparer]::Ordinal)
        reports=[Collections.Generic.HashSet[string]]::new([StringComparer]::OrdinalIgnoreCase)
    }
    Open-ProjectSession
    $session.changed = @(Get-ChangedSubmissions)
    $session
}
if ($MyInvocation.InvocationName -eq '.') { return }
if ($Command -eq 'help') {
    @"
pwsh -File tools/Session.ps1 status | start | brief ID | history [ID]
    claim ID OWNER | transfer ID OWNER NEXT | checkpoint ID NOTE NEXT
    block ID REASON NEXT | unblock ID NEXT | reopen ID REASON
    submit ID | review-copy ID REVIEWER | accept ID REVIEWER REPORT
    dispatch ready [IDs] | dispatch brief ID | dispatch waves
    shared ID... | provisional list
    provisional reserve ID ATTEMPT OWNER SCOPE FIXTURE...
    provisional checkpoint|close ID ATTEMPT OWNER CHANGES CHECKS EVIDENCE LIMITS BLOCKERS NEXT
"@
    return
}
if ($Command -ceq 'dispatch') {
    ConvertTo-JournalText (Get-Dispatch $Task $Fields)
    return
}
$session = New-ProjectSession
switch -CaseSensitive ($Command) {
    'start' {
        & (Join-Path $PSScriptRoot 'Project.ps1') kit | Out-Host
        ConvertTo-JournalText (Get-ProjectSummary)
    }
    'status' { ConvertTo-JournalText (Get-ProjectSummary) }
    'brief' { ConvertTo-JournalText (Get-ProjectBrief $Task) }
    'history' {
        if ($Task) { [void](Get-TaskDescription $Task) }
        foreach ($row in $session.events) {
            if (!$Task -or $row.id -ceq $Task -or ($row.op -ceq 'reopen' -and $Task -cin @(Get-ImpactedTasks $row.id))) {
                ConvertTo-JournalText $row
            }
        }
    }
    'shared' {
        $shared = [ordered]@{}
        foreach ($name in (@($Task) + $Fields)) { $shared.Add($name,(Get-SharedBinding $name)) }
        ConvertTo-JournalText @{shared=$shared}
    }
    'review-copy' {
        if ($Fields.Count -ne 1) { throw 'Expected a reviewer ID' }
        ConvertTo-JournalText (New-ReviewCopy $Task $Fields[0])
    }
    'provisional' { ConvertTo-JournalText (Invoke-ProvisionalWork $Task $Fields) }
    default { ConvertTo-JournalText (Save-ProjectEvent $Command $Task $Fields) }
}
