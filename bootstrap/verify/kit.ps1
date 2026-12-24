# Exercise the unchanged public kit against the installed language tools.
# The separate translation checker covers the complete W1 execution domain.
. (Join-Path $PSScriptRoot 'scope.ps1')

function Read-KitData([string] $File) {
    $relative = "design/$File.json"
    $bytes = [IO.File]::ReadAllBytes("$repo/$relative")
    if ((Get-ServiceHash $bytes) -cne $original[$relative]) { throw "Changed kit file $File" }
    $utf8.GetString($bytes) | ConvertFrom-Json -AsHashtable -DateKind String -Depth 100
}

function Assert-KitResult([byte[]] $Stream,[int] $InputValue,[array] $Expected,[int] $Ticks) {
    $row = Get-VerifiedObservation $Stream $InputValue
    if ($row.ticks -ne $Ticks -or ($row.result -join ',') -cne ($Expected -join ',')) {
        throw "Different observation for $InputValue"
    }
}

function Test-InstructionFixture($Vector,[string] $Id) {
    $path = "inputs/$Id.um16"
    Write-Fresh "$scope/$path" ([Convert]::FromHexString($Vector.hex))
    if ($Vector.Contains('invalid')) {
        Start-Stage $Id 'C3/program.exe' @('observe',$path,'--binary') @(4)
        return
    }
    Start-Stage $Id 'C3/program.exe' @('observe',$path,'--binary')
    Assert-KitResult ([IO.File]::ReadAllBytes("$scope/logs/$Id.out")) $Vector.k $Vector.expected $Vector.ticks
    $decoded = Invoke-ScopeExample $Id ($utf8.GetBytes("!1 [$($Vector.k)]")) observe $path -Binary -Advisory
    $source = "inputs/$Id.trame"
    Write-Record "$scope/$source" $decoded.source
    Start-Stage "$Id-encode" 'C3/program.exe' @('encode-um16',$source)
    if ((Get-Pin "$scope/logs/$Id-encode.out") -cne (Get-Pin "$scope/$path")) { throw 'ISA round trip' }
    Test-Program "$Id-wasm" 'web-um16/1' $source
}

function Test-Instructions {
    $isa = Read-KitData 'fixtures/isa'
    $ids = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
    $opcodes = [Collections.Generic.HashSet[byte]]::new()
    $positive = 0
    foreach ($v in $isa.vectors) {
        if (!$ids.Add($v.id) -or $v.id -cnotmatch '^[a-z0-9-]+$' -or $v.hex -cnotmatch '^(?:[0-9a-f]{2})+$') {
            throw 'Invalid instruction fixture'
        }
        if (!$v.Contains('invalid')) {
            ++$positive
            $image = [Convert]::FromHexString($v.hex)
            for ($offset=8; $offset -lt $image.Length; $offset+=4) { [void]$opcodes.Add($image[$offset]) }
        }
        $id = "isa-$($v.id)"
        Invoke-Group $id { Test-InstructionFixture $v $id }
    }
    if ($positive -ne 16 -or $opcodes.Count -ne 16) { throw 'Instruction coverage changed' }
}

function Test-SplitKit {
    $expected = Read-KitData 'examples/split/expected'
    $example = Read-KitData 'fixtures/split'
    $contract = Read-KitData 'examples/split/contract'
    Start-Stage 'kit-encode' 'C3/program.exe' @('encode-um16','examples/split.trame')
    $bytes = [IO.File]::ReadAllBytes("$scope/logs/kit-encode.out")
    if ([Convert]::ToHexString($bytes).ToLowerInvariant() -cne $expected.binaryHex -or
        $expected.inputs -ne 65536 -or $expected.paths.Count -ne $example.exhaustive_oracle.inputs.Count) {
        throw 'Public split subject changed'
    }
    Start-Stage 'kit-split' 'C3/program.exe' @('observe','logs/kit-encode.out','--binary')
    $data = [IO.File]::ReadAllBytes("$scope/logs/kit-split.out")
    $offset = $k = $pathIndex = 0
    foreach ($path in $expected.paths) {
        $segment = $example.exhaustive_oracle.inputs[$pathIndex++]
        if ($k -ne $path.first -or $path.first -ne $segment.first -or $path.last -ne $segment.last -or
            $path.inputs -ne $segment.count -or $path.last-$path.first+1 -ne $path.inputs -or
            $path.ticks -gt $contract.maxTicks -or $path.ticks -ne $path.pcs.Count) { throw 'Split path bounds' }
        while ($k -le $path.last) {
            $bad = [int]($k -gt 2048)
            $mask = [int64]$bad - 1
            if ([BitConverter]::ToUInt16($data,$offset) -ne $k -or
                [BitConverter]::ToUInt16($data,$offset+2) -ne $bad -or
                [BitConverter]::ToUInt16($data,$offset+4) -ne ($k -band $mask) -or
                [BitConverter]::ToUInt16($data,$offset+6) -ne ((2048-$k) -band $mask) -or
                $data[$offset+8] -ne $path.ticks) { throw "Split observation at $k" }
            $offset += 9
            foreach ($pc in $path.pcs) {
                if ($data[$offset] -ne $pc) { throw "Split path at $k" }
                $offset += 2
            }
            ++$k
        }
    }
    if ($k -ne $expected.inputs -or $offset -ne $data.Length) { throw 'Truncated or extended split stream' }
    foreach ($row in $example.expectations) {
        $seen = Get-VerifiedObservation $data $row.k
        $status,$left,$right = $seen.result
        if ($row.stores_to_buffer -ne 0) { throw 'Unexpected write obligation' }
        if ($status) {
            if ($row.result -cne 'InvalidSplit' -or $row.ranges.Count) { throw 'Invalid split range' }
        } elseif ($row.result -cne 'ok' -or $row.ranges.Count -ne 2 -or
            ($row.ranges[0] -join ',') -cne "0,$left" -or ($row.ranges[1] -join ',') -cne "$left,$($left+$right)") {
            throw 'Valid split range'
        }
    }
}

function Test-WasmBranches {
    $cross = 'inputs/cross.trame'
    $dense = 'inputs/dense.trame'
    Write-Record "$scope/$cross" ("!u1`nbr0 0 4`nconst 1 1`neq 2 0 1`nbr0 2 6`n" +
        "const 3 6`njmp 7`nconst 3 10`nret 0 2 3`n")
    Write-Record "$scope/$dense" ("!u1`n" + ((1..63 | ForEach-Object { "br0 0 $_`n" }) -join '') + "ret 0 0 0`n")
    foreach ($case in 'cross','dense') {
        $path = "inputs/$case.trame"
        Test-Program "w1-$case" 'web-um16/1' $path
        Start-Stage "w1-observe-$case" 'C3/program.exe' @('observe',$path)
        $stream = [IO.File]::ReadAllBytes("$scope/logs/w1-observe-$case.out")
        if ($case -eq 'cross') {
            Assert-KitResult $stream 0 @(0,0,6) 4
            Assert-KitResult $stream 1 @(1,1,6) 7
            Assert-KitResult $stream 2 @(2,0,10) 6
        } else {
            if ([IO.FileInfo]::new("$scope/products/w1-dense/program.wasm").Length -ge 2048) {
                throw 'Dense W1 forward control expansion'
            }
            Assert-KitResult $stream 0 @(0,0,0) 64
            Assert-KitResult $stream 65535 @(65535,65535,65535) 64
        }
    }
}

function Test-WasmInvalid {
    $ret = "ret 0 0 0`n"
    $invalid = @("br0 1 1`n$ret","jmp 2`n$ret$ret",'',($ret*65),"${ret}ret 16 0 0`n","ret 0 0`n",
        "mov 1 0 0`n$ret","jmp 0`n$ret","br0 0 2`n$ret","const 0 65536`n$ret","shl 0 0 16`n$ret",
        "const 0 1`n","unknown 0 1`n$ret","ret 0 0 -0`n","ret 0 0 0.5`n","ret 0 0 0e0`n",
        "ret 0 0 [0]`n","${ret}{}","null`n","{}`n","!u1`n$ret","!s1`n$ret")
    $i = 0
    foreach ($body in $invalid) {
        $id = "w1-invalid-$i"
        $path = "inputs/$id.trame"
        Write-Record "$scope/$path" "!u1`n$body"
        Invoke-Group $id { Deny-Program $id 'web-um16/1' $path }
        ++$i
    }
    foreach ($prefix in @([byte[]]@(239,187,191),[byte[]]@(255))) {
        $id = "w1-invalid-$i"
        $path = "inputs/$id.trame"
        Write-Fresh "$scope/$path" ($prefix + $utf8.GetBytes("!u1`n$ret"))
        Invoke-Group $id { Deny-Program $id 'web-um16/1' $path }
        ++$i
    }
}

function Test-KitPrograms {
    . (Join-Path $PSScriptRoot '../host/commands.ps1')
    Invoke-Group 'kit-put' { Test-PutMutations }
    Invoke-Group 'isa' { Test-Instructions }
    Invoke-Group 'split' { Test-SplitKit }
    Invoke-Group 'forward-branches' { Test-WasmBranches }
    Invoke-Group 'invalid-programs' { Test-WasmInvalid }
}

function Test-KitDerivations {
    $fixture = Read-KitData 'fixtures/proof'
    $source = [IO.File]::ReadAllBytes("$repo/design/fixtures/proof.json")
    $goals = ConvertTo-ServiceRecord $fixture.goals
    $problem = ConvertTo-ServiceRecord @((Get-RolePin 'fixture' $source),(Get-RolePin 'goals' $goals))
    $certificate = @{format='trame.derivation/1';problem=(Get-RolePin 'problem' $problem);body=$fixture.body}
    $parameters = @('derivation','inputs/problem.trc','inputs/goals.trc')
    Write-Fresh "$scope/inputs/goals.trc" $goals
    Write-Fresh "$scope/inputs/problem.trc" $problem
    Write-Fresh "$scope/inputs/derivation.trc" (ConvertTo-ServiceRecord $certificate)
    Start-Stage 'public-induction' $checker ($parameters + 'inputs/derivation.trc')
    $actual = [IO.File]::ReadAllText("$scope/logs/public-induction.out",$utf8)
    if ($actual -cne "!1 (format trame.derivation-result/1 released ~ status checked)`n") {
        throw 'Proof fixture was not checked'
    }
    $index = 0
    foreach ($mutation in $fixture.invalid) {
        $id = "induction-mutant-$index"
        Invoke-Group $id {
            $fresh = Read-KitData 'fixtures/proof'
            $target = $fresh.body
            $path = $mutation[1]
            for ($n=0; $n -lt $path.Length-1; ++$n) { $target = $target[$path[$n]] }
            $target[$path[-1]] = $mutation[2]
            $certificate.body = $fresh.body
            Write-Fresh "$scope/inputs/$id.trc" (ConvertTo-ServiceRecord $certificate)
            $exit = if ($mutation[3] -ceq 'unsupported') { 5 } else { 4 }
            Start-Stage $id $checker ($parameters + "inputs/$id.trc") @($exit)
            $record = Read-ServiceRecord ([IO.File]::ReadAllBytes("$scope/logs/$id.out"))
            $required = if ($exit -eq 5) { 'unresolved' } else { 'reject' }
            if ($record.status -cne $required -or $null -ne $record.released) { throw "Unexpected proof result $id" }
        }
        ++$index
    }
    $substitution = $fixture.goals
    $substitution[0][0] = 'replacement'
    Write-Fresh "$scope/inputs/unbound.trc" (ConvertTo-ServiceRecord $substitution)
    Start-Stage 'unbound-goals' $checker @('derivation','inputs/problem.trc','inputs/unbound.trc','inputs/derivation.trc') @(4)
}

function Test-PutMutations {
    $source = 'examples/put.trame'
    $changes = [ordered]@{
        numeral = @("[u64 '2048']",'[u64 2048]')
        over = @("[u64 '2048']","[u64 '18446744073709551616']")
        signature = @('[yes [p i x]]','[yes [x i p]]')
        missing = @('[no []]','[lost []]')
        undefined = @('[off] [p d]','[off] [p d_later]')
        site = @('[locate [[q','[check [[q')
        local = @('[locate [[q','[locate [[p')
        output = @("[invalid ret [[u16 '1']","[invalid ret [[u8 '1']")
        store = @('[store u8] [q x]','[store u8] [q i]')
    }
    foreach ($name in $changes.Keys) {
        $path = "inputs/put-$name.trame"
        $from,$to = $changes[$name]
        New-Mutation $source $path $from $to
        foreach ($target in 'systems/1','rivo.sys-x64/1') {
            $id = "put-$name-$($target.Split('/')[0].Replace('.','-'))"
            Invoke-Group $id { Deny-Program $id $target $path }
        }
    }
}

function Test-HistoricalSubjects {
    $directory = 'kit'
    New-PrivateDirectory "$scope/$directory"
    $files = @('design/fixtures/lowering.json','design/fixtures/proof.json',
        'design/examples/systems/put.trame','design/examples/systems/contract.json','design/examples/systems/traces.json',
        'design/examples/split/split.trame','design/examples/split/contract.json',
        'examples/put.trame','examples/split.trame','examples/split.contract.trc')
    foreach ($file in $files) { Copy-Bound "$repo/$file" "$scope/$directory/$file" $original[$file] }
    $vectors = @{
        contract=(Read-KitData 'examples/systems/contract')
        lowering=(Read-KitData 'fixtures/lowering')
        products=(Read-KitData 'fixtures/proof').products
        traces=(Read-KitData 'examples/systems/traces')
    }
    Write-Fresh "$scope/historical.trc" (ConvertTo-ServiceRecord $vectors)
    Start-Stage 'historical-controls' 'bin/recovery-historical-tests.exe' @($directory,'historical.trc')
    Start-Stage 'historical' $interpreter @('historical',$directory,'historical.trc')
    foreach ($file in $files) {
        if ((Get-Pin "$scope/$directory/$file") -cne $original[$file]) { throw "Historical subject changed $file" }
    }
}
