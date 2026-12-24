# Process bindings for the trusted host. Start-Stage authenticates the
# installation and each executable before launch. The caller supplies
# only the fixed, private working directory and verified role snapshots.
. (Join-Path $PSScriptRoot 'search.ps1')
function New-SubjectFrame([string] $Magic,[byte[][]] $Records) {
    $data = [IO.MemoryStream]::new()
    $writer = [IO.BinaryWriter]::new($data)
    try {
        $writer.Write([Text.Encoding]::ASCII.GetBytes($Magic.PadRight(8,[char]0)))
        foreach ($record in $Records) {
            if ($record.Length -gt 4194304) { throw 'Service record limit' }
            $writer.Write([uint32]$record.Length)
            $writer.Write($record)
        }
        $writer.Flush()
        return ,$data.ToArray()
    } finally { $writer.Dispose(); $data.Dispose() }
}
function Invoke-SubjectFrame([string] $Name,[string] $Service,[byte[][]] $Inputs,[int] $Expected) {
    $magic = switch -CaseSensitive ($Service) {
        'adversary' { 'TRADV1' }
        'inventory' { 'TRINV1' }
        'pair' { 'TRPAIR1' }
        default { throw 'Unexpected service' }
    }
    $base = "$Name-$Service"
    $file = "frame-$base"
    Write-PrivateBytes "$scope/$file" (New-SubjectFrame $magic $Inputs)
    $arguments = @('--stdin')
    if ($Service -ceq 'inventory') { $arguments += $base }
    Start-Stage $base "bin/trame-$Service.exe" $arguments @($Expected) -Policy input -InputFile $file -Timeout 90000
    $answer = [IO.File]::ReadAllBytes("$scope/logs/$base.out")
    if ((Get-Item -LiteralPath "$scope/logs/$base.err").Length -or $answer.Length -gt 4194304) {
        throw 'Unexpected service output'
    }
    $record = Read-ServiceRecord $answer
    $canonical = ConvertTo-ServiceRecord $record
    if ($Service -ceq 'adversary') { $canonical = [byte[]]($canonical + 10) }
    if (![Linq.Enumerable]::SequenceEqual[byte]($answer,$canonical)) { throw 'Noncanonical service framing' }
    return ,$answer
}
function Invoke-TechnicalObservation([string] $Name,[string] $Compiler,[string] $Run,[Collections.IDictionary] $Snapshot) {
    Assert-ServiceId $Run
    if ($Name -cnotmatch '^[a-z][a-z0-9-]{0,58}$') { throw 'Invalid staging identity' }
    $paths = New-ObjectTable
    foreach ($role in 'source','contract','independent','tests','regressions') {
        $paths[$role] = "inputs/$Name-$role"
        Write-PrivateBytes "$scope/$($paths[$role])" $Snapshot[$role]
    }
    $pair = Invoke-SubjectFrame $Name 'pair' @($Snapshot['contract'],$Snapshot['independent']) 0
    $agreement = Read-ServiceRecord $pair -Canonical
    Assert-PairAgreement $agreement $Snapshot['contract'] $Snapshot['independent']
    $prefix = @('preflight',$paths.contract,'--source',$paths.source,'--tests')
    Start-Stage "$Name-tests" $Compiler ($prefix + $paths.tests)
    Start-Stage "$Name-regressions" $Compiler ($prefix + $paths.regressions)
    Start-Stage "$Name-encode" $Compiler @('encode-um16',$paths.source)
    Start-Stage "$Name-final" $Compiler @('observe',"logs/$Name-encode.out",'--binary')
    $stream = [IO.File]::ReadAllBytes("$scope/logs/$Name-tests.out")
    foreach ($check in 'regressions','final') {
        if (![Linq.Enumerable]::SequenceEqual[byte]($stream,[IO.File]::ReadAllBytes("$scope/logs/$Name-$check.out"))) {
            throw 'Divergent compiler observation'
        }
    }
    $contract = $Snapshot['contract']
    $source = $Snapshot['source']
    $binary = [IO.File]::ReadAllBytes("$scope/logs/$Name-encode.out")
    $answer = Invoke-SubjectFrame $Name 'adversary' @($contract,$source,$binary) 0
    $probes = New-ObjectTable
    foreach ($case in Get-MachineProbes $binary) {
        $records = [byte[][]]@($contract,$source,$case.bytes)
        $probes.Add($case.id,(Invoke-SubjectFrame "$Name-$($case.id)" 'adversary' $records 4))
    }
    $inputMap = New-InventoryInput $Run $contract $Snapshot['independent'] $source $binary
    $records = [byte[][]]@((ConvertTo-ServiceRecord $inputMap),$contract,$Snapshot['independent'],$source,$source,$source,$source,$binary)
    $inventory = Invoke-SubjectFrame $Name 'inventory' $records 0
    $path = "$scope/$Name-inventory"
    Assert-PlainParent $path
    $files = @(Get-ChildItem -LiteralPath $path -Force)
    $streams = New-ObjectTable
    if ($files.Count -ne 6) { throw 'Unexpected inventory' }
    foreach ($item in $files) {
        if ($item.PSIsContainer -or ($item.Attributes -band [IO.FileAttributes]::ReparsePoint) -or $item.Length -gt 8978432) {
            throw 'Unexpected output object'
        }
        $bytes = [IO.File]::ReadAllBytes($item.FullName)
        if ($item.Name -ceq 'stage-results.trc') {
            if (![Linq.Enumerable]::SequenceEqual[byte]($inventory,$bytes)) { throw 'Changed stage report' }
        } elseif ($item.Name -cmatch '^(source|preopt|postopt|target|binary)-stream$') {
            $streams.Add($item.Name,$bytes)
        } else { throw 'Unexpected stage' }
    }
    @{binary=$binary;stream=$stream;challenger=$answer;inventory=$inventory;streams=$streams;probes=$probes;pair=$pair}
}
function Invoke-TechnicalInspection([string] $Name,[hashtable] $Bundle,[string] $Directory) {
    $pinFile = "bindings/$Name-inspection.trc"
    Write-PrivateBytes "$scope/$pinFile" $Bundle.pins
    Start-Stage $Name 'bin/trame-closure.exe' @('check',$Directory,$pinFile) -Timeout 90000
    $observed = Read-ServiceRecord ([IO.File]::ReadAllBytes("$scope/logs/$Name.out")) -Canonical
    Assert-ServiceValue $observed @{
        format='trame.inspection-result/1';manifest=$Bundle.subject.manifest;run=$Bundle.subject.head.run
        released=$null;status='checked'
    } 'technical inspection'
    if ((Get-Item -LiteralPath "$scope/logs/$Name.err").Length) { throw 'Unexpected inspection diagnostic' }
}


function Invoke-HostCompiler([string] $Label,[string] $Compiler,[string] $Method,[byte[]] $Contract,
                              [byte[]] $Source = $null,[byte[]] $Tests = $null) {
    if ($Label -cnotmatch '^[a-z][a-z0-9-]{0,58}$') { throw 'Invalid compiler invocation name' }
    $base = "inputs/$Label"
    Write-PrivateBytes "$scope/$base-contract" $Contract
    if ($Method -cin 'direct','partition') {
        $params = @('propose',"$base-contract")
        if ($Method -ceq 'partition') { $params += '--partition' }
    } elseif ($Method -ceq 'audit') {
        $params = @('audit-contract',"$base-contract")
    } elseif ($Method -ceq 'preflight') {
        Write-PrivateBytes "$scope/$base-source" $Source
        $params = @('preflight',"$base-contract",'--source',"$base-source")
    } else { throw 'Unexpected compiler operation' }
    if ($null -ne $Tests) {
        Write-PrivateBytes "$scope/$base-tests" $Tests
        $params += @('--tests',"$base-tests")
    }
    Start-Stage $Label $Compiler $params @(0,4,5)
    $exit = (Get-Content -LiteralPath "$scope/logs/$Label-launch.end" -Raw | ConvertFrom-Json).exit
    $raw = [IO.File]::ReadAllBytes("$scope/logs/$Label.out")
    if ((Get-Item -LiteralPath "$scope/logs/$Label.err").Length) { throw 'Unexpected compiler diagnostics' }
    if (!$exit) {
        if (!$raw.Length) { throw 'No compiler result' }
        return @{state='proposed';source=$raw}
    }
    $reason = Read-ServiceRecord $raw
    Assert-RecordFields $reason @('code','exit','format','part','value')
    if ($reason.format -cne 'trame.local/1' -or $reason.exit -ne $exit -or !$reason.code) { throw 'Missing compiler diagnostic' }
    @{state='unsupported';code="synthesis.$($reason.code)";detail=$recordUtf8.GetString($raw);diagnostic=$reason}
}
function Invoke-HostAssessment([string] $Label,[string] $Compiler,[byte[]] $Contract,$Outputs,[object[]] $Regressions) {
    $record = @{outcome='retry';input=$null;pc=$null;expected=$null;observed=$null;diagnostics=@()}
    try {
        Assert-ServiceValue (Read-ServiceRecord $Outputs.derivations) @() 'derivation scheme'
        $extra = Read-ServiceRecord $Outputs.tests
        if ($extra -isnot [array]) { throw 'Tests must be a sequence' }
        $cases = ConvertTo-ServiceRecord ($Regressions+$extra)
    } catch {
        $record.diagnostics = @(@{code='proposal.structure';detail='Malformed evidence';input=$null;witness=$null})
        return $record
    }
    $reply = Invoke-HostCompiler $Label $Compiler 'preflight' $Contract $Outputs.source $cases
    if ($reply.state -ceq 'proposed') {
        $encoded = "$Label-encode"
        Start-Stage $encoded $Compiler @('encode-um16',"inputs/$Label-source")
        $binary = [IO.File]::ReadAllBytes("$scope/logs/$encoded.out")
        $check = Read-ServiceRecord (Invoke-SubjectFrame $Label 'adversary' @($Contract,$Outputs.source,$binary) 0)
        Assert-ServiceValue $check.inputs @((Get-RolePin 'contract' $Contract),(Get-RolePin 'source' $Outputs.source),
            (Get-RolePin 'binary' $binary)) 'pre-selection challenge'
        if ($check.status -cne 'checked' -or $check.format -cne 'trame.adversary-result/1' -or
            $check.value.format -cne 'trame.challenge-result/1' -or $check.diagnostics.Count) { throw 'Unresolved candidate challenge' }
        $record.outcome = 'ready'
        return $record
    }
    if ($reply.diagnostic.code -cin 241,242) {
        $record.input = $reply.diagnostic.value
        $record.pc = $reply.diagnostic.part
    }
    $record.diagnostics = @(@{code=$reply.code;detail=$reply.detail;input=$record.input;witness=$null})
    $record
}
