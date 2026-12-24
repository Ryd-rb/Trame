# Public chapter 10 inputs only. No installation or release call is made.
. (Join-Path $PSScriptRoot '../host/records.ps1')
function Invoke-ScopeExample([string] $Label,[byte[]] $Values,[string] $Kind,[string] $Program = 'examples/split.trame',
                             [int] $Probe = -1,[switch] $Binary,[string] $Contract = 'examples/split.contract.trc',
                             [int] $Expected = 0,[switch] $Advisory) {
    $id = "scope-$Label"
    $file = "inputs/$id-values.trc"
    Write-Fresh "$scope/$file" $Values
    $argsIn = @('specialize',$Program,'--values',$file)
    if ($Kind) { $argsIn += @('--mode',$Kind) }
    else { $Kind='observe' }
    if ($Probe -ge 0) { $argsIn += @('--probe',"$Probe") }
    if ($Binary) { $argsIn += '--binary' }
    Start-Stage $id 'C3/program.exe' $argsIn @($Expected)
    if ($Expected) { return }
    $result = Read-ServiceRecord ([IO.File]::ReadAllBytes("$scope/logs/$id.out")) -Canonical
    Assert-RecordFields $result @('captured','distinct','fallback','folded','format','globalDeadEdges','globalDeadPcs',
        'input','map','mode','omitted','primaryBytes','probe','released','selected','source','status','values','worker')
    if ($result.format -cne 'trame.scope-proposal/1' -or $result.input -cne (Get-Pin "$scope/$Program") -or
        $result.mode -cne $Kind -or $result.values -cne (Get-ServiceHash $Values) -or $null -ne $result.released) {
        throw 'Changed scope subject'
    }
    if ($Advisory) { return $result }
    $original = $Program
    if ($Binary) {
        $original = "inputs/$id-decoded.trame"
        Write-Record "$scope/$original" $result.source
        Start-Stage "$id-reencode" 'C3/program.exe' @('encode-um16',$original)
        if ((Get-Pin "$scope/$Program") -cne (Get-Pin "$scope/logs/$id-reencode.out")) { throw 'Input reconstruction' }
    }
    $replayMode = if ($null -eq $result.worker) { 'observe' } else { $Kind }
    $call = @('scope',$replayMode,$Contract,$original,$file)
    if ($null -ne $result.worker) {
        $worker = "inputs/$id-worker.trame"
        $map = "inputs/$id-map.trc"
        Write-Record "$scope/$worker" $result.worker
        Write-Fresh "$scope/$map" (ConvertTo-ServiceRecord $result.map)
        $call += @($worker,$map)
    }
    Start-Stage "$id-verify" $checker $call
    $approved = Read-ServiceRecord ([IO.File]::ReadAllBytes("$scope/logs/$id-verify.out"))
    if ($approved.status -cne 'checked' -or $approved.format -cne 'trame.scope-result/1' -or
        $null -ne $approved.released -or $approved.mode -cne $replayMode) { throw 'Independent scoped result' }
    $result
}
function Test-ScopeProjection {
    # Use the same host SQLite library against an independent disposable
    # fixture. No program or worker receives a database handle.
    $path = "$scope/projection.db"
    $key = [Security.Cryptography.RandomNumberGenerator]::GetBytes(32)
    # The writer must close before either the byte pin or read-only projection.
    function Write-ProjectionFixture([string[]] $Statements,[switch] $Create) {
        $db = if ($Create) { [Trame.Storage.Vault]::Create($path,$key) }
              else { [Trame.Storage.Vault]::Open($path,$key) }
        try {
            $sql = $db.GetType().Assembly.GetType('Trame.Storage.Sql').GetMethod('Query',[Reflection.BindingFlags]'NonPublic,Static')
            $connection = $db.GetType().GetField('db',[Reflection.BindingFlags]'NonPublic,Instance').GetValue($db)
            foreach ($line in $Statements) { [void]$sql.Invoke($null,@($connection,$line,[object[]]::new(0))) }
        } finally { $db.Dispose() }
    }
    try {
        $ddl = @('CREATE TABLE build_inputs(k)','INSERT INTO build_inputs VALUES (0),(1024),(1024),(2048)',
            'CREATE TABLE alternate(offset_value)','INSERT INTO alternate VALUES (65535)',
            'CREATE TABLE empty_set(k)','CREATE VIEW indirect AS SELECT * FROM build_inputs')
        $fixtures = [ordered]@{with_null='(0),(NULL)';negative='(-1)';fractional='(2.5)';too_large='(65536)';as_text="('12')"}
        foreach ($name in $fixtures.Keys) { $ddl += @("CREATE TABLE $name(k)","INSERT INTO $name VALUES $($fixtures[$name])") }
        Write-ProjectionFixture $ddl -Create
        $old = Get-Pin $path
        $sequence = [Trame.Storage.ScopeInputs]::Project($path,'build_inputs','k')
        if ($recordUtf8.GetString($sequence) -cne '!1 [0 1024 1024 2048]') { throw 'Row order or duplicates lost' }
        $other = [Trame.Storage.ScopeInputs]::Project($path,'alternate','offset_value')
        if ($recordUtf8.GetString($other) -cne '!1 [65535]') { throw 'Column selection' }
        foreach ($name in @('empty_set','indirect','bad name','sqlite_schema','absent')+@($fixtures.Keys)) {
            Assert-Denied "invalid projection $name" { [Trame.Storage.ScopeInputs]::Project($path,$name,'k') }
        }
        Assert-Denied 'absent database' { [Trame.Storage.ScopeInputs]::Project("$scope/absent.db",'x','k') }
        Assert-Denied 'absent column' { [Trame.Storage.ScopeInputs]::Project($path,'build_inputs','offset_value') }
        if ((Get-Pin $path) -cne $old -or (Test-Path -LiteralPath "$scope/absent.db")) { throw 'Projection mutated its input' }
        Write-ProjectionFixture 'INSERT INTO build_inputs VALUES (2049)'
        $updated = Get-Pin $path
        $fresh = [Trame.Storage.ScopeInputs]::Project($path,'build_inputs','k')
        if ($updated -ceq $old -or (Get-Pin $path) -cne $updated -or
            $recordUtf8.GetString($fresh) -cne '!1 [0 1024 1024 2048 2049]') { throw 'Incorrect fresh snapshot' }
        $after = Invoke-ScopeExample 'fresh' $fresh 'batch'
        if ($after.captured -ne 5 -or $after.distinct -ne 4 -or $after.omitted.Count -or $null -ne $after.worker) {
            throw 'Old projection reused'
        }
    } finally { [Array]::Clear($key) }
}
function Test-Specialization {
    $low = $recordUtf8.GetBytes('!1 [0 2048 2048]')
    $high = $recordUtf8.GetBytes('!1 [2049 65535]')
    Invoke-Group 'scope-observe' {
        $r = Invoke-ScopeExample 'low' $low ''
        if ($r.primaryBytes -ne 40 -or $r.distinct -ne 2 -or $r.captured -ne 3 -or $r.worker) { throw 'Observation changed primary' }
        Assert-ServiceValue $r.omitted @(@(6,2049),@(7,2049)) 'first outside witnesses'
        Assert-ServiceValue $r.folded[0] @(2,'zero',2049) 'removed zero edge'
    }
    Invoke-Group 'scope-batch' {
        $r = Invoke-ScopeExample 'high' $high 'batch'
        if ($r.primaryBytes -ne 28 -or $r.folded.Length -ne 1 -or $r.selected -ne 2) { throw 'Batch size' }
        Assert-ServiceValue $r.omitted @(@(3,0),@(4,0),@(5,0)) 'batch omissions'
        Write-Record "$scope/inputs/scope-wrong-map.trc" '!1 [[0 0] [1 1] [2 2] [3 5] [4 7]]'
        $call = @('scope','batch','examples/split.contract.trc','examples/split.trame','inputs/scope-high-values.trc',
            'inputs/scope-high-worker.trame','inputs/scope-wrong-map.trc')
        Start-Stage 'scope-wrong-map' $checker $call @(4)
        $call[4] = 'inputs/scope-new-values.trc'
        $call[6] = 'inputs/scope-high-map.trc'
        Write-Fresh "$scope/inputs/scope-new-values.trc" $low
        Start-Stage 'scope-stale-map' $checker $call @(4)
    }
    foreach ($k in 2048,2049) {
        Invoke-Group "scope-dispatch-$k" {
            $r = Invoke-ScopeExample "guard-$k" $low 'guarded' -Probe $k
            if ($r.primaryBytes -ne 32 -or $r.selected -ne 2 -or $r.fallback -ne 65534) { throw 'Dispatch domain' }
            $expected = if ($k -eq 2048) { @{route='specialized';input=$k;result=@(0,2048,0);ticks=6} }
                else { @{route='fallback';input=$k;result=@(1,0,0);ticks=5} }
            Assert-ServiceValue $r.probe $expected 'guarded observations'
        }
    }
    Invoke-Group 'scope-mixed' {
        $r = Invoke-ScopeExample 'mixed' $recordUtf8.GetBytes('!1 [0 2049]') 'guarded' -Probe 42
        Assert-ServiceValue $r.probe @{route='generic';input=42;result=@(0,42,2006);ticks=6} 'generic observation'
        if ($r.worker -or $r.selected -or $r.fallback) { throw 'Redundant guard' }
    }
    Invoke-Group 'scope-source-repair' {
        $body = [IO.File]::ReadAllText("$scope/examples/split.trame").Replace('mov 4 0','br0 6 5').Replace('ret 6 4 3','ret 6 0 3')
        Write-Record "$scope/inputs/scope-dead.trame" $body
        Start-Stage 'scope-dead-image' 'C3/program.exe' @('encode-um16','inputs/scope-dead.trame')
        $bin = 'logs/scope-dead-image.out'
        $bad = Invoke-ScopeExample 'dead' $low 'observe' $bin -Binary -Advisory
        if ($bad.status -cne 'source-repair-required' -or $bad.worker) { throw 'Global dead edge allowed' }
        Assert-ServiceValue $bad.globalDeadEdges[0] @(4,'nonzero') 'dead edge'
        Invoke-ScopeExample 'dead-block' $low 'batch' $bin -Binary -Expected 4
    }
    Invoke-Group 'scope-coincident-edges' {
        $sample = 'inputs/scope-edge.trame'
        Write-Record "$scope/$sample" ("!u1"+[char]10+"br0 0 1"+[char]10+"ret 0 0 0"+[char]10)
        $a = Invoke-ScopeExample 'same' $recordUtf8.GetBytes('!1 [0 1]') 'observe' $sample -Advisory
        $b = Invoke-ScopeExample 'one' $recordUtf8.GetBytes('!1 [1]') 'observe' $sample -Advisory
        if ($a.folded.Count -or $b.folded.Count -ne 1) { throw 'Coincident branch labels' }
        Assert-ServiceValue $b.folded[0] @(0,'zero',0) 'unseen outcome'
    }
    Invoke-Group 'scope-format' {
        $i = 0
        foreach ($body in '[]','[01]','[65536]','[-1]','[1.25]','[1junk]',"[1 '2']",'[1] []','[[1]]','[+]') {
            Invoke-ScopeExample "invalid-$i" $recordUtf8.GetBytes("!1 $body") 'batch' -Expected 4
            ++$i
        }
        Write-Fresh "$scope/inputs/scope-option.trc" $low
        $params = @('specialize','examples/split.trame','--values','inputs/scope-option.trc')
        foreach ($bad in @(@('--mode','batch','--probe','0'),@('--mode','guarded','--probe','01'),
                           @('--mode','batch','--mode','batch'),@('--unknown','1'))) {
            Start-Stage "scope-option-$i" 'C3/program.exe' ($params+$bad) @(2)
            ++$i
        }
    }
    Invoke-Group 'scope-projection' { Test-ScopeProjection }
    Invoke-Group 'scope-archive' {
        $file = "$repo/design/examples/external/offsets.sqlite"
        $pin = $original['design/examples/external/offsets.sqlite']
        if ((Get-Pin $file) -cne $pin) { throw 'Stale archived projection' }
        Copy-Bound $file "$scope/offsets.sqlite" $pin
        $captured = [Trame.Storage.ScopeInputs]::Project("$scope/offsets.sqlite",'build_inputs','k')
        foreach ($kind in 'observe','batch','guarded') {
            $probe = if ($kind -eq 'guarded') { 2049 } else { -1 }
            $r = Invoke-ScopeExample "archived-$kind" $captured $kind -Probe $probe
            $expected = Get-Content -Raw -LiteralPath "$repo/design/examples/external/$kind.json" | ConvertFrom-Json
            if ($expected.rows -ne $r.captured -or $expected.distinct -ne $r.distinct -or $expected.primaryBytes -ne $r.primaryBytes -or
                ($expected.omitted -join ',') -cne (($r.omitted | ForEach-Object { $_[0] }) -join ',') -or
                $expected.folded.Length -ne $r.folded.Count -or $r.globalDeadEdges.Count -or $r.globalDeadPcs) { throw 'Historical scope mismatch' }
            if ($kind -ne 'observe' -and ($expected.primaryMap -join ',') -cne (($r.map | ForEach-Object { $_[1] }) -join ',')) {
                throw 'Historical map mismatch'
            }
            if ($kind -eq 'guarded' -and ($expected.routes.specialized -ne $r.selected -or $expected.routes.fallback -ne $r.fallback -or
                $expected.probe.route -cne $r.probe.route -or $expected.probe.ticks -ne $r.probe.ticks -or
                ($expected.probe.result -join ',') -cne ($r.probe.result -join ','))) { throw 'Guarded result mismatch' }
            if ($kind -eq 'batch' -and $r.selected -ne $expected.batchExecutions) { throw 'Missing repeated row' }
            foreach ($note in $expected.suggestions) {
                if ($note.kind -eq 'instruction') { $records = $r.omitted; $index = 1 }
                else { $records = $r.folded; $index = 2 }
                $found = $false
                foreach ($entry in $records) {
                    if ($entry[0] -eq $note.pc -and $entry[$index] -eq $note.firstOutsideWitness -and
                        ($index -eq 1 -or $entry[1] -ceq $note.label)) { $found = $true }
                }
                if (!$found) { throw 'Missing scoped witness' }
            }
        }
        if ((Get-Pin "$scope/offsets.sqlite") -cne $pin) { throw 'Historical SQLite file changed' }
    }
}
