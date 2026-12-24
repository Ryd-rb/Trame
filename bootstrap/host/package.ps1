# Private UM16 assembly and transport. Callers hold the policy lease and
# pass snapshots, never paths selected by agents. A technical closure has
# no publication capability.
. (Join-Path $PSScriptRoot 'records.ps1')
$verificationRoles = @('model','compiler','generator','runner','checker','environment','policy','job.adversary')
$machineSteps = @('source','preopt','postopt','target','binary')
$machineExclusions = [ordered]@{
    circuit='UM16 virtual instruction semantics only'
    faults='Healthy UM16 model without fault inputs'
}
function Get-MachinePlan {
    $rows = [Collections.Generic.List[object]]::new()
    foreach ($step in $machineSteps) { $rows.Add(@($step,$null)) }
    foreach ($step in $machineExclusions.Keys) { $rows.Add(@($step,$machineExclusions[$step])) }
    ConvertTo-ServiceRecord @{format='trame.test-plan/1';model='UM16/1';domain=@(0,65535,1);stages=$rows}
}
function New-ObjectTable {
    [hashtable]::new([StringComparer]::Ordinal)
}
function Add-PackageObject([hashtable] $Objects,[string] $Slot,[byte[]] $Bytes) {
    Assert-ServiceId $Slot
    if ($null -eq $Bytes -or $Slot -ceq 'manifest') { throw "Unavailable or recursive object $Slot" }
    $copy = $Bytes.Clone()
    $Objects.Add($Slot,$copy)
    Get-RolePin $Slot $copy
}
function Add-PackageRecord([hashtable] $Objects,[string] $Slot,[object] $Record) {
    Add-PackageObject $Objects $Slot (ConvertTo-ServiceRecord $Record)
}
function New-InventoryInput([string] $Run,[byte[]] $Contract,[byte[]] $Independent,[byte[]] $Source,[byte[]] $Binary) {
    Assert-ServiceId $Run
    $steps = @(foreach ($name in $machineSteps) {
        $raw = $Source
        if ($name -ceq 'binary') { $raw = $Binary }
        @{name=$name;artifact=(Get-RolePin $name $raw);exclusion=$null}
    })
    foreach ($name in $machineExclusions.Keys) {
        $steps += @{name=$name;artifact=$null;exclusion=$machineExclusions[$name]}
    }
    @{format='trame.inventory-inputs/1';model='UM16/1';run=$Run;contract=(Get-RolePin 'contract' $Contract);
        independent=(Get-RolePin 'independent' $Independent);stages=$steps}
}
function New-TechnicalProposal([Collections.IDictionary] $Context,[Collections.IDictionary] $Snapshot,
                               [Collections.IDictionary] $Log,[Collections.IDictionary] $Installed,
                               [Collections.IDictionary] $Observed) {
    $run = $Context.run
    Assert-ServiceId $run
    Assert-ServiceId $Context.destination
    if ($Context.mode -cnotin 'ordinary','trial' -or ($Context.fixed -and $Context.mode -cne 'ordinary') -or
        $Context.fixed -isnot [bool]) { throw 'Invalid proposal mode' }
    foreach ($number in $Context.revision,$Context.epoch,$Context.selected) {
        if (($number -isnot [int] -and $number -isnot [uint64]) -or $number -lt 1 -or $number -gt 2147483647) {
            throw 'Invalid proposal revision, epoch or attempt'
        }
    }
    $objects = New-ObjectTable
    $roles = New-ObjectTable
    $required = @('objective','history','intake-log','alignment','contract','independent','review','challenge-log','test-plan','source')
    foreach ($name in $required + $verificationRoles) {
        $roles.Add($name,(Add-PackageObject $objects $name $Snapshot[$name]))
    }
    foreach ($name in $verificationRoles) { Assert-RolePin $Installed[$name] $name $objects[$name] }
    $terms = Read-ServiceRecord $objects['objective'] -Objective
    if ($terms.origin -cne 'human') { throw 'Examples have no release authority' }
    $history = Read-ServiceRecord $objects['history'] -Canonical
    if ($history -isnot [array] -or $history.Length -ne $Context.revision) { throw 'Incomplete intake' }
    for ($i=0; $i -lt $history.Length; ++$i) {
        $name = 'objective'
        if ($i+1 -lt $history.Length) {
            $name = "objective.$i"
            $roles.Add($name,(Add-PackageObject $objects $name $Snapshot[$name]))
        }
        Assert-RolePin $history[$i] $name $objects[$name]
    }
    Assert-RolePin $roles['test-plan'] 'test-plan' (Get-MachinePlan)
    $toolset = New-ObjectTable
    foreach ($name in 'compiler','generator','runner','checker','environment','policy') { $toolset.Add($name,$roles[$name]) }
    $tools = Add-PackageRecord $objects 'tools' $toolset
    $rows = [Collections.Generic.List[object]]::new()
    foreach ($slot in $Log.psbase.Keys) {
        Assert-ServiceId $slot
        $doc = Add-PackageObject $objects "job.audit.$($rows.Count+1)" $Log[$slot]
        $rows.Add(@{slot=$slot;document=$doc})
    }
    if (!$rows.Count) { throw 'Missing generation evidence' }
    $generation = Add-PackageRecord $objects 'generation-log' @{
        format='trame.generation/1';run=$run;actor_log=$rows;selected=$Context.selected
        policy=$roles['policy'];source=$roles['source'];fixed=$Context.fixed
    }
    $source = $objects['source']
    foreach ($name in 'preopt','postopt','target') { $roles.Add($name,(Add-PackageObject $objects $name $source)) }
    $binary = Add-PackageObject $objects 'binary' $Observed.binary
    $binding = New-InventoryInput $run $objects['contract'] $objects['independent'] $source $objects['binary']
    $report = Read-ServiceRecord $Observed.inventory -Canonical
    Assert-RecordFields $report @('bindings','evidence','format','run','stages','status')
    Assert-ServiceValue $report.bindings $binding 'inventory inputs'
    if ($report.format -cne 'trame.inventory-result/1' -or $report.run -cne $run -or
        $report.status -cne 'checked' -or $report.stages.Count -ne 5 -or $report.evidence.Count -ne 5) { throw 'Incomplete inventory' }
    $streams = @(for ($i=0; $i -lt 5; ++$i) {
        $name = $machineSteps[$i]
        $result = $report.stages[$i]
        if ($result.stage -cne $name -or $result.inputs -ne 65536) { throw 'Partial observation' }
        $role = "$name-stream"
        Assert-RolePin $result.replay $role $Observed.stream
        Assert-RolePin $result.replay $role $Observed.streams[$role]
        Add-PackageObject $objects $role $Observed.streams[$role]
    })
    $proof = Add-PackageObject $objects 'evidence' $Observed.inventory
    $receipt = Add-PackageObject $objects 'challenger-reply' $Observed.challenger
    $challenge = Read-ServiceRecord $Observed.challenger
    $inputRoles = @($roles['contract'],$roles['source'],$binary)
    Assert-ServiceValue $challenge.inputs $inputRoles 'challenger inputs'
    if ($challenge.status -cne 'checked' -or $challenge.format -cne 'trame.adversary-result/1' -or
        $challenge.value.format -cne 'trame.challenge-result/1' -or $challenge.diagnostics.Count) { throw 'Inconclusive challenge' }
    Assert-ServiceValue $challenge.value.stages @($report.stages[0],$report.stages[4]) 'independent challenge'
    $probes = @(foreach ($case in Get-MachineProbes $objects['binary']) {
        $changed = Add-PackageObject $objects "job.mutation.$($case.index)" $case.bytes
        $role = "job.rejection.$($case.index)"
        $failed = Add-PackageObject $objects $role $Observed.probes[$case.id]
        $answer = Read-ServiceRecord $objects[$role]
        Assert-ServiceValue $answer.inputs @($roles['contract'],$roles['source'],(Get-RolePin 'binary' $case.bytes)) 'probe inputs'
        if ($answer.format -cne 'trame.adversary-result/1' -or $answer.status -cne 'reject' -or
            !$answer.diagnostics.Count -or $null -ne $answer.value) { throw 'Mutation without a rejection' }
        @{id=$case.id;offset=$case.offset;mask=$case.mask;altered=$changed;rejected=$failed}
    })
    $challengeLog = Add-PackageRecord $objects 'challenge-results' @{
        format='trame.challenges/1';model='UM16/1';checker=$roles['job.adversary'];receipt=$receipt;probes=$probes
    }
    $request = Add-PackageRecord $objects 'request' @{
        format='um.request/1';run=$run;objective=$roles['objective'];history=$roles['history'];contract=$roles['contract']
        review=$roles['review'];model=$roles['model'];tools=$tools;stages=$binding.stages
        evidence=@($generation,$challengeLog,$roles['test-plan'])
    }
    $verdict = Add-PackageRecord $objects 'verdict' @{
        format='um.verdict/1';request=$request;checker=$roles['checker'];status='eligible'
        diagnostics=@();stages=$report.stages;released=$binary
    }
    $replay = Add-PackageRecord $objects 'replay' @{
        format='trame.replay/1';run=$run;request=$request;verdict=$verdict;proof=$proof;streams=$streams
    }
    $provenance = Add-PackageRecord $objects 'provenance' @{
        format='trame.provenance/1';run=$run;revision=$Context.revision;objective=$roles['objective']
        history=$roles['history'];review=$roles['review'];generation=$generation;challenge=$challengeLog
        intake=$roles['intake-log'];alignment=$roles['alignment']
    }
    $admission = [ordered]@{format='trame.admission/1';run=$run;profile='um16';request=$request;verdict=$verdict
        subject=$binary;policy=$roles['policy'];provenance=$provenance;replay=$replay;mode=$Context.mode;trial=$null}
    $head = @{run=$run;destination=$Context.destination;epoch=$Context.epoch;mode=$Context.mode;revision=$Context.revision
        objective=$roles['objective'];history=$roles['history'];contract=$roles['contract'];policy=$roles['policy']
        model=$roles['model'];tools=$tools;checker=$roles['checker'];environment=$roles['environment']}
    @{objects=$objects;admission=$admission;head=$head}
}
function Get-MachineProbes([byte[]] $Binary) {
    if ($Binary.Length -lt 12) { throw 'Truncated machine image' }
    foreach ($probe in @{id='reserved';offset=5;mask=1;index=1},@{id='opcode';offset=8;mask=128;index=2}) {
        $copy = $Binary.Clone()
        $copy[$probe.offset] = $copy[$probe.offset] -bxor $probe.mask
        $probe.bytes = $copy
        $probe
    }
}
function Close-TechnicalProposal([hashtable] $Draft,[Collections.IDictionary] $Installed,[byte[]] $Trial) {
    $objects = $Draft.objects.Clone()
    $a = Read-ServiceRecord (ConvertTo-ServiceRecord $Draft.admission) -Canonical
    if ($a.mode -ceq 'trial') {
        if (!$Trial) { throw 'Trial receipt required' }
        $a.trial = Add-PackageObject $objects 'trial' $Trial
    } elseif ($null -ne $Trial) { throw 'Unrequested score receipt' }
    $admission = Add-PackageRecord $objects 'admission' $a
    $store = New-ObjectTable
    [long]$total = 0
    foreach ($raw in $objects.Values) {
        $pin = Get-ServiceHash $raw
        if (!$store.Contains($pin)) {
            $total += $raw.Length
            if ($total -gt 536870912) { throw 'Object budget' }
            $store.Add($pin,$raw)
        } elseif (![Linq.Enumerable]::SequenceEqual[byte]($store[$pin],$raw)) { throw 'Object key conflict' }
    }
    [string[]]$keys = @($store.Keys)
    [Array]::Sort($keys,[StringComparer]::Ordinal)
    $index = [Collections.Generic.List[object]]::new()
    foreach ($pin in $keys) { $index.Add(@($pin,$store[$pin].Length)) }
    $manifest = ConvertTo-ServiceRecord @{
        format='trame.package/1';run=$a.run;profile=$a.profile;request=$a.request;verdict=$a.verdict
        subject=$a.subject;policy=$a.policy;admission=$admission;objects=$index
    }
    $anchor = Get-RolePin 'manifest' $manifest
    $subject = @{head=$Draft.head;request=$a.request;verdict=$a.verdict;subject=$a.subject;provenance=$a.provenance
        replay=$a.replay;trial=$a.trial;admission=$admission;manifest=$anchor}
    $tools = @(foreach ($name in $verificationRoles) {
        Assert-RolePin $Installed[$name] $name $objects[$name]
        $Installed[$name]
    })
    $pins = ConvertTo-ServiceRecord @{format='trame.inspection/1';run=$a.run;manifest=$anchor;tools=$tools}
    @{manifest=$manifest;subject=$subject;objects=$store;pins=$pins;roles=$objects}
}
function Write-PrivateBytes([string] $Path,[byte[]] $Bytes) {
    $output = [IO.File]::Open($Path,'CreateNew','Write','None')
    try { $output.Write($Bytes,0,$Bytes.Length); $output.Flush($true) }
    finally { $output.Dispose() }
}
function Assert-PlainParent([string] $Folder) {
    $cursor = [IO.Path]::GetFullPath($Folder)
    while ($cursor) {
        $attributes = [IO.File]::GetAttributes($cursor)
        if (($attributes -band [IO.FileAttributes]::ReparsePoint) -or !($attributes -band [IO.FileAttributes]::Directory)) {
            throw 'Expected a private directory without redirection'
        }
        $cursor = [IO.Path]::GetDirectoryName($cursor)
    }
}
function Export-TechnicalPackage([hashtable] $Bundle,[string] $Directory) {
    $dest = [IO.Path]::GetFullPath($Directory)
    Assert-PlainParent ([IO.Path]::GetDirectoryName($dest))
    if (Test-Path -LiteralPath $dest) { throw 'Fresh directory required' }
    $stage = $dest+'.'+[guid]::NewGuid().ToString('N')+'.pending'
    [void](New-Item -ItemType Directory -Path $stage)
    [void](New-Item -ItemType Directory -Path "$stage/objects")
    foreach ($digest in $Bundle.objects.Keys) {
        $raw = $Bundle.objects[$digest]
        if ($digest -cne (Get-ServiceHash $raw)) { throw 'Changed package object' }
        Write-PrivateBytes "$stage/objects/$digest" $raw
    }
    Assert-RolePin $Bundle.subject.manifest 'manifest' $Bundle.manifest
    Write-PrivateBytes "$stage/manifest.trc" $Bundle.manifest
    [IO.Directory]::Move($stage,$dest)
}
