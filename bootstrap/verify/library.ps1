# Standalone clients use fresh caller storage and the same closed file ABI as the driver.
function Invoke-CollectionRequest([string] $Id,[string] $Case,[byte[]] $Bytes,[int] $Expected,
                                  [uint64] $Operations = 0,[uint64] $Sum = 0) {
    $sub = "$scope/inputs/$Id-$Case"
    $exe = "products/$Id/program.exe"
    $identity = $pins[$exe]
    New-PrivateDirectory $sub
    Initialize-Boundary $sub
    Copy-Bound "$scope/$exe" "$sub/bin/client.exe" $identity
    if ($null -ne $Bytes) { Write-Fresh "$sub/request.bin" $Bytes }
    & {
        $scope = $sub
        $pins = @{'bin/client.exe'=$identity}
        Start-Stage 'run' 'bin/client.exe' @() @($Expected)
    }
    if ((Get-Pin "$sub/bin/client.exe") -cne $identity) { throw "Changed $Id client" }
    $reply = [IO.File]::ReadAllBytes("$sub/logs/run.out")
    if ($Expected -ne 0) {
        if ($reply.Length) { throw "Partial response from $Id on $Case" }
        return
    }
    if ($reply.Length -ne 32 -or [BitConverter]::ToUInt64($reply,0) -ne 0 -or
        [BitConverter]::ToUInt64($reply,8) -ne $Operations -or [BitConverter]::ToUInt64($reply,16) -ne $Sum -or
        [BitConverter]::ToUInt64($reply,24) -le $Operations) { throw "Unexpected $Id workload result on $Case" }
}

function Test-NativeCollections {
    $areas = [ordered]@{avl='avl';hash_map='hash';deque='collections';heap='collections'}
    $costs = @{avl=7;hash_map=5;deque=2;heap=3}
    foreach ($name in $areas.Keys) {
        $id = "collection-$name"
        Invoke-Group $id {
            $parts = @("stdlib/$($areas[$name])/$name.trame","$work/cases/library/$name.trame",
                       "$work/cases/library/runner.trame")
            New-Descriptor "$id.trc" $parts
            Test-Program $id windows-x64 "$id.trc" -Parts $parts -Descriptor "$id.trc"
            foreach ($n in 1,2,7,32,63,64,65,123,512) {
                $rounds = if ($n -eq 1) { 128 } else { 2 }
                $inputBytes = [byte[]]([BitConverter]::GetBytes([uint16]$n) + [BitConverter]::GetBytes([uint16]$rounds))
                $operations = $rounds * ($costs[$name] * $n + [int]($name -eq 'hash_map'))
                $sum = $rounds * $n * ($n + 1) / 2
                Invoke-CollectionRequest $id "n$n" $inputBytes 0 $operations $sum
            }
            Invoke-CollectionRequest $id 'absent' $null 6
            Invoke-CollectionRequest $id 'short' @(1,0,1) 4
            Invoke-CollectionRequest $id 'long' @(1,0,1,0,0) 5
            Invoke-CollectionRequest $id 'zero' @(0,0,1,0) 4
            Invoke-CollectionRequest $id 'capacity' @(1,2,1,0) 4
            Invoke-CollectionRequest $id 'rounds' @(1,0,0,0) 4
            Invoke-CollectionRequest $id 'budget' @(1,0,129,0) 4
        }
    }
}
