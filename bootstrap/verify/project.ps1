# Fresh processes and a disposable journal. Even a failed negative case
# cannot append an event to the caller's repository.
function Test-Coordinator {
    $fixture = Join-Path $batch 'coordination'
    New-PrivateDirectory $fixture
    $sequence = [ref]0
    $shell = Join-Path $PSHOME 'pwsh.exe'
    foreach ($path in 'tools/History.ps1','tools/Session.ps1','progress/0001-compact.md','design/tasks.json','design/acceptance.json','progress/closed-01.tar.br') {
        Copy-Bound "$repo/$path" "$fixture/$path" $original[$path]
    }
    function Set-Fixture([string] $File,[string] $Text) {
        [IO.File]::WriteAllText("$fixture/$File",$Text,$utf8)
    }
    function Invoke-Restart([string[]] $Tokens,[string] $ErrorPattern) {
        $sequence.Value++
        $base = "$batch/logs/session-$($sequence.Value)"
        $expected = if ($ErrorPattern) { 1 } else { 0 }
        Invoke-Logged $shell (@('-NoProfile','-NonInteractive','-File',"$fixture/tools/Session.ps1")+$Tokens) $fixture $base @($expected)
        if ($ErrorPattern) {
            if ([IO.File]::ReadAllText("$base.stderr") -notmatch $ErrorPattern) { throw "Unexpected rejection for $Tokens at $base" }
        } else {
            [IO.File]::ReadAllText("$base.stdout",$utf8) | ConvertFrom-Json -AsHashtable -DateKind String -NoEnumerate
        }
    }
    function Submit-Fixture([string] $Name,[string] $Owner,[string[]] $Helpers = @()) {
        $info = Invoke-Restart @('brief',$Name)
        $folder = $info.owns.TrimEnd('/')
        if ($folder -cne "implementation/$Name") { throw 'Unexpected task root in disposable fixture' }
        [void][IO.Directory]::CreateDirectory("$fixture/$folder")
        $coverage = [ordered]@{}
        foreach ($case in $info.cases) { $coverage[$case.id] = 'synthetic control' }
        $evidence = @{task=$Name;owner=$Owner;contributors=$Helpers;summary='synthetic';
            checks=@(@{command='synthetic';result='passed'});cases=$coverage;limitations=@('test only')}
        Set-Fixture "$folder/probe.txt" 'synthetic test payload'
        if ($Name -ceq 'wire') {
            $spec = 'progress/0001-compact.md'
            $evidence.successor = @{spec=$spec;sha256=(Get-Pin "$fixture/$spec")}
            $evidence.shared = @{unregistered=('0'*64)}
            Set-Fixture "$folder/evidence.json" ($evidence | ConvertTo-Json -Depth 6 -Compress)
            Invoke-Restart @('submit',$Name) 'Undeclared shared component'
            $evidence.Remove('shared')
        }
        Set-Fixture "$folder/evidence.json" ($evidence | ConvertTo-Json -Depth 6 -Compress)
        (Invoke-Restart @('submit',$Name)).state
    }
    function Get-FixtureReport([string] $Name,$State,[hashtable] $Change = @{}) {
        $report = [ordered]@{task=$Name;submission=$State.submission;tree=$State.tree;reviewer='reviewer';
            decision='accept';summary='synthetic';checks=@(@{command='synthetic';result='passed'});limitations=@('test only')}
        foreach ($key in $Change.Keys) { $report[$key] = $Change[$key] }
        $report | ConvertTo-Json -Depth 6 -Compress
    }
    $manifest = "$(Get-Pin "$fixture/design/tasks.json")  tasks.json" + [char]10 +
                "$(Get-Pin "$fixture/design/acceptance.json")  acceptance.json" + [char]10
    Set-Fixture 'design/SHA256SUMS' $manifest
    Set-Fixture 'KIT-SHA256' ("$(Get-Pin "$fixture/design/SHA256SUMS")  design/SHA256SUMS" + [char]10)
    if (((Invoke-Restart @('status')).ready -join ',') -cne 'platform,wire,holdout,checker-core') { throw 'Readiness changed' }
    Set-Fixture 'design/extra' 'unlisted'
    Invoke-Restart @('status') 'Unexpected design file'
    [IO.File]::Delete("$fixture/design/extra")
    Set-Fixture 'design/SHA256SUMS' ($manifest + [char]10)
    Invoke-Restart @('status') 'Design manifest'
    Set-Fixture 'design/SHA256SUMS' $manifest
    $acceptance = [IO.File]::ReadAllBytes("$fixture/design/acceptance.json")
    Set-Fixture 'design/acceptance.json' '{}'
    Invoke-Restart @('claim','platform','maker') 'changed design file'
    [IO.File]::WriteAllBytes("$fixture/design/acceptance.json",$acceptance)
    Invoke-Restart @('claim','intake','maker') '.'
    $null = Invoke-Restart @('claim','platform','maker')
    Invoke-Restart @('claim','platform','duplicate') '.'
    $null = Invoke-Restart @('checkpoint','platform','synthetic change','resume competing writers test')
    if ((Invoke-Restart @('status')).active[0].next -cne 'resume competing writers test') { throw 'Checkpoint lost' }
    $null = Invoke-Restart @('block','platform','missing test rig','restore fake fixture')
    $null = Invoke-Restart @('transfer','platform','maker-two','retest')
    if ((Invoke-Restart @('status')).blocked[0].owner -cne 'maker-two') { throw 'Transfer lost' }
    $null = Invoke-Restart @('unblock','platform','retest')
    Invoke-Restart @('submit','platform') '.'
    New-PrivateDirectory "$fixture/progress/reviews"
    $p = Submit-Fixture 'platform' 'maker-two' @('helper')
    $rp = 'progress/reviews/platform-1.json'
    $rw = 'progress/reviews/wire-1.json'
    foreach ($actor in 'maker-two','Maker','Helper') {
        Invoke-Restart @('accept','platform',$actor,$rp) 'contributor cannot review'
    }
    Invoke-Restart @('accept','platform','reviewer',$rp) '.'
    foreach ($change in @{tree=('0'*64)},@{submission=0},@{decision='reject'},@{task='wire'},@{reviewer='other'},@{checks=@()}) {
        Set-Fixture $rp (Get-FixtureReport 'platform' $p $change)
        Invoke-Restart @('accept','platform','reviewer',$rp) '.'
    }
    $good = Get-FixtureReport 'platform' $p
    Set-Fixture $rp $good
    $null = Invoke-Restart @('accept','platform','reviewer',$rp)
    Set-Fixture $rp ($good + [char]10)
    if (((Invoke-Restart @('status')).changed -join ',') -cne 'platform') { throw 'Changed report accepted' }
    Invoke-Restart @('claim','wire','author') 'Changed submissions'
    Set-Fixture $rp $good
    $null = Invoke-Restart @('claim','wire','author')
    New-PrivateDirectory "$fixture/implementation/wire"
    Set-Fixture 'implementation/wire/target' 'included'
    $w = Submit-Fixture 'wire' 'author'
    $spec = "$fixture/progress/0001-compact.md"
    $originalBytes = [IO.File]::ReadAllBytes($spec)
    try {
        [IO.File]::AppendAllText($spec,' changed',$utf8)
        if (((Invoke-Restart @('status')).changed -join ',') -cne 'wire') { throw 'Changed successor accepted' }
        Invoke-Restart @('accept','wire','reviewer',$rw) 'Changed submissions'
    } finally { [IO.File]::WriteAllBytes($spec,$originalBytes) }
    Set-Fixture $rw (Get-FixtureReport 'wire' $w)
    $null = Invoke-Restart @('accept','wire','reviewer',$rw)
    if ('intake' -cnotin (Invoke-Restart @('status')).ready) { throw 'Readiness does not follow acceptance' }
    $null = Invoke-Restart @('claim','intake','worker')
    Set-Fixture 'implementation/wire/target' 'changed'
    if (((Invoke-Restart @('status')).changed -join ',') -cne 'wire') { throw 'File named target excluded' }
    Invoke-Restart @('claim','vm','maker') 'Changed submissions'
    if ('intake' -cnotin (Invoke-Restart @('reopen','wire','changed payload')).affected) { throw 'Dependency not reopened' }
    $current = Invoke-Restart @('status')
    if ($current.active.Count -or 'wire' -cnotin $current.ready -or 'intake' -cin $current.ready -or
        ($current.accepted -join ',') -cne 'platform') { throw 'Incorrect invalidation' }
    $null = Invoke-Restart @('claim','wire','author-two')
    $second = Submit-Fixture 'wire' 'author-two'
    Invoke-Restart @('accept','wire','Author',$rw) 'contributor cannot review'
    Invoke-Restart @('accept','wire','reviewer',$rw) 'Review must accept'
    Set-Fixture 'progress/reviews/wire-2.json' (Get-FixtureReport 'wire' $second)
    $null = Invoke-Restart @('accept','wire','reviewer','progress/reviews/wire-2.json')
    $ready = Invoke-Restart @('status')
    if ('intake' -cnotin $ready.ready) { throw 'Accepted dependency unavailable' }
    Set-Fixture 'progress/events/interrupted.pending' 'interrupted'
    if (($ready | ConvertTo-Json -Depth 6) -cne ((Invoke-Restart @('status')) | ConvertTo-Json -Depth 6)) { throw 'Pending event visible' }
    $first = 'progress/events/00000001/event.json'
    Set-Fixture $first ([IO.File]::ReadAllText("$fixture/$first").Replace('"maker"','"forged"'))
    Invoke-Restart @('status') 'Corrupt event'
}

function Test-SourceRefresh {
    $fixture = Join-Path $batch 'source-pins'
    New-PrivateDirectory $fixture
    $shell = Join-Path $PSHOME 'pwsh.exe'
    foreach ($path in 'tools/History.ps1','tools/Session.ps1','tools/Project.ps1',"$work/client_build.trame","$work/surface_link.trame") {
        Copy-Bound "$repo/$path" "$fixture/$path" $original[$path]
    }
    $program = @('-NoProfile','-NonInteractive','-File',"$fixture/tools/Project.ps1",'sources')
    $zero = '0'*64
    $nl = [char]10
    $names = 0..16 | ForEach-Object {
        Write-Record "$fixture/p$_.trame" "private fixture $_"
        " [p$_.trame '$zero']"
    }
    Write-Record "$fixture/$work/player.trame" 'private player fixture'
    $parts = @('client_build','surface_link','player') | ForEach-Object { " [$work/$_.trame '$zero']" }
    $client = "!1 (format trame.client/1 service ~ modules [$nl$($names -join $nl)$nl])$nl"
    $compiler = "!1 (format trame.sources/1 modules [$nl$(($names+$parts) -join $nl)$nl])$nl"
    Write-Record "$fixture/client.trc" $client
    Write-Record "$fixture/compiler.trc" $compiler
    function Invoke-Pins([string] $Step,[int] $Status,[switch] $Write) {
        $tokens = @($program)
        if ($Write) { $tokens += '-Refresh' }
        Invoke-Logged $shell $tokens $fixture "$batch/logs/pins-$Step" @($Status)
    }
    Invoke-Pins stale 1
    if ([IO.File]::ReadAllText("$fixture/compiler.trc",$utf8) -cne $compiler) { throw 'Read-only source command wrote a manifest' }
    Invoke-Pins refresh 0 -Write
    Invoke-Pins current 0
    $before = Get-Pin "$fixture/$work/client_build.trame"
    $other = Get-Pin "$fixture/$work/surface_link.trame"
    $initial = Get-Pin "$fixture/compiler.trc"
    [IO.File]::AppendAllText("$fixture/p16.trame",' updated',$utf8)
    Invoke-Pins changed 1
    Invoke-Pins renew 0 -Write
    Invoke-Pins checked 0
    if ($before -ceq (Get-Pin "$fixture/$work/client_build.trame") -or
        $other -cne (Get-Pin "$fixture/$work/surface_link.trame") -or
        $initial -ceq (Get-Pin "$fixture/compiler.trc")) { throw 'Client pin propagation' }
    $new = Get-Pin "$fixture/compiler.trc"
    [IO.File]::AppendAllText("$fixture/$work/player.trame",' changed',$utf8)
    Invoke-Pins player 0 -Write
    Invoke-Pins repeat 0
    if ($other -ceq (Get-Pin "$fixture/$work/surface_link.trame") -or $new -ceq (Get-Pin "$fixture/compiler.trc")) {
        throw 'Player pin propagation'
    }
    [IO.File]::WriteAllText("$fixture/client.trc",$client.Replace('p1.trame','p0.trame'),$utf8)
    Invoke-Pins duplicate 1 -Write
    [IO.File]::WriteAllText("$fixture/client.trc",$client.Replace('p1.trame','../p1.trame'),$utf8)
    Invoke-Pins escape 1 -Write
    [IO.File]::WriteAllText("$fixture/client.trc",($client+'+'),$utf8)
    Invoke-Pins suffix 1 -Write
}
