# Process bindings for the trusted host. Start-Stage authenticates the
# installation and each executable before launch. The caller supplies
# only the fixed, private working directory and verified role snapshots.
. (Join-Path $PSScriptRoot 'package.ps1')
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
    Assert-ServiceValue $agreement @{
        format='trame.pair/1';status='agreement';checked=65536;code='alignment.equal';input=$null
        author=(Get-ServiceHash $Snapshot['contract']);critic=(Get-ServiceHash $Snapshot['independent'])
    } 'pair agreement'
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
