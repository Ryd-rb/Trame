# Finite proposal and preflight controls. The pair and challenge ports
# receive exact original bytes through the independent process boundary.
. (Join-Path $repo 'bootstrap/host/evidence.ps1')
function Invoke-SubjectService([string] $Name,[string] $Service,[byte[]] $Frame,[int] $Expected) {
    $id = "$Service-$Name"
    $file = "subject-$id"
    Write-Fresh "$scope/$file" $Frame
    Start-Stage $id "bin/trame-$Service.exe" @('--stdin') -Policy input -InputFile $file -Timeout 30000 -Expected @($Expected)
    $response = "logs/$id.out"
    $wire = [IO.File]::ReadAllText("$scope/$response",$utf8)
    Start-Stage "$id-reply" $exchangeCompiler @('canonical',$response)
    $compact = [IO.File]::ReadAllText("$scope/logs/$id-reply.out",$utf8)
    if ($Service -eq 'adversary') { $compact += [char]10 }
    if ($wire -cne $compact -or $wire.Contains('released')) { throw "Noncanonical or unauthorized service result $id" }
    $wire
}
function Test-PairPort {
    $author = [IO.File]::ReadAllBytes("$scope/$vectorDir/contract.trc")
    $critic = [IO.File]::ReadAllBytes("$scope/$vectorDir/independent.trc")
    $left = Get-CompactDigest (Get-ExchangeHash $author)
    $other = $utf8.GetString($critic)
    foreach ($case in 'agree','timing','bound','revision','objective','missing','trailing','magic') {
        Invoke-Group "pair-$case" {
            $right = switch ($case) {
                'timing' { $other.Replace('maxTicks 16','maxTicks 17') }
                'bound' { $other.Replace('lt 2048 k','le 2048 k') }
                'revision' { $other.Replace('revision 1','revision 2') }
                'objective' { $other.Replace('split-v1','another') }
                'missing' { $other.Replace('effects [] ','') }
                default { $other }
            }
            $records = [byte[][]]::new(2)
            $records[0] = $author
            $records[1] = $utf8.GetBytes($right)
            $pin = Get-CompactDigest (Get-ExchangeHash $records[1])
            $frame = New-SubjectFrame 'TRPAIR1' $records
            $agree = $case -eq 'agree'
            if ($case -eq 'trailing') { $frame = [byte[]]($frame + 0) }
            if ($case -eq 'magic') { $frame[0] = 0 }
            $status = if ($agree) { 0 } else { 4 }
            $reply = Invoke-SubjectService $case 'pair' $frame $status
            if ($case -cin 'magic','trailing') {
                if (!$reply.Contains('author ~ ') -or !$reply.Contains(' critic ~ ')) { throw "Pair bad frame $case" }
            } elseif (!$reply.Contains("author $left ") -or !$reply.Contains(" critic $pin ")) { throw 'Pair digest' }
            if (!$reply.Contains(' format trame.pair/1 ')) { throw 'Pair format' }
            if ($agree) {
                if (!$reply.Contains(' checked 65536 code alignment.equal ') -or !$reply.EndsWith(' input ~ status agreement)')) {
                    throw 'Pair agreement'
                }
            } elseif (!$reply.Contains(' checked 0 ') -or !$reply.EndsWith(' status reject)')) { throw "Wrong pair finding $case" }
            if ($case -eq 'bound' -and !$reply.Contains(' input 2048 ')) { throw 'First contract disagreement' }
        }
    }
}
function Confirm-Preflight([string] $Name,[string] $Contract,[string] $Program,[string] $Regressions = '') {
    $id = "plan-$Name"
    $call = @('preflight',$Contract,'--source',$Program)
    if ($Regressions) { $call += @('--tests',$Regressions) }
    Start-Stage "$id-preflight" $exchangeCompiler $call
    Start-Stage "$id-observe" $exchangeCompiler @('observe',$Program)
    Start-Stage "$id-encode" $exchangeCompiler @('encode-um16',$Program)
    Start-Stage "$id-binary" $exchangeCompiler @('observe',"logs/$id-encode.out",'--binary')
    $stream = [IO.File]::ReadAllBytes("$scope/logs/$id-preflight.out")
    foreach ($suffix in 'observe','binary') {
        Confirm-ExchangeBytes $stream ([IO.File]::ReadAllBytes("$scope/logs/$id-$suffix.out")) "$id-$suffix"
    }
    $records = [byte[][]]::new(3)
    $records[0] = [IO.File]::ReadAllBytes("$scope/$Contract")
    $records[1] = [IO.File]::ReadAllBytes("$scope/$Program")
    $records[2] = [IO.File]::ReadAllBytes("$scope/logs/$id-encode.out")
    $inputs = @((Get-ExchangeRef 'contract' $records[0]),(Get-ExchangeRef 'source' $records[1]),
        (Get-ExchangeRef 'binary' $records[2])) -join ' '
    $frame = New-SubjectFrame 'TRADV1' $records
    $first = Invoke-SubjectService $Name 'adversary' $frame 0
    $again = Invoke-SubjectService "$Name-replay" 'adversary' $frame 0
    if ($first -cne $again -or !$first.StartsWith("!1 (diagnostics [] format trame.adversary-result/1 inputs [$inputs] status checked value (evidence [") -or
        !$first.Contains(" format trame.challenge-result/1 inputs [$inputs] model UM16/1 stages [")) {
        throw 'Challenge replay or identity mismatch'
    }
    foreach ($stage in 'source','binary') {
        $referenceRow = Get-ExchangeRef "$stage-stream" $stream
        if (!$first.Contains(" replay $referenceRow stage $stage)")) { throw "Divergent challenge stream $stage" }
    }
    if ($Name -eq 'public') {
        $bad = $frame.Clone()
        $bad[-1] = 255
        foreach ($kind in 'framing','binary') {
            $submitted = $bad
            if ($kind -eq 'framing') { $submitted = [byte[]]($frame + 0) }
            $result = Invoke-SubjectService "bad-$kind" 'adversary' $submitted 4
            if (!$result.Contains('diagnostics [(') -or !$result.Contains(' status reject value ~)') -or
                $result.Contains(' inputs ~ ') -ne ($kind -eq 'framing')) { throw 'Adversary diagnostic scope' }
        }
    }
}
function Confirm-SynthesisError([string] $Label,[string[]] $Tokens,[int] $Exit,[int] $Code,[int] $At = -1) {
    Start-Stage $Label $exchangeCompiler $Tokens @($Exit)
    $raw = [IO.File]::ReadAllText("$scope/logs/$Label.out",$utf8)
    if (!$raw.StartsWith("!1 (code $Code exit $Exit format trame.local/1 ") -or
        ($At -ge 0 -and !$raw.TrimEnd().EndsWith(" value $At)"))) { throw "Unexpected proposal diagnostic $raw" }
}
function New-ContractCase([string] $Name,[string] $Outputs,[int] $Ticks = 64) {
    $file = "inputs/contract-$Name.trc"
    Write-Record "$scope/$file" ("!1 (effects [] format um.contract/1 input u16 maxTicks $Ticks " +
        "objective $Name outputs [$Outputs] profile UM16 revision 1)")
    $file
}
function Confirm-PublicPaths([string] $Name,[int[]] $Counts) {
    $stream = [IO.File]::ReadAllBytes("$scope/logs/plan-$Name-preflight.out")
    $paths = [ordered]@{}
    $offset = 0
    for ($k=0; $k -lt 65536; ++$k) {
        if ([BitConverter]::ToUInt16($stream,$offset) -ne $k) { throw "Path input $k" }
        $ticks = [int]$stream[$offset+8]
        if ($ticks -lt 1 -or $ticks -gt 64) { throw "Invalid path length for $Name" }
        $key = [Convert]::ToHexString($stream,$offset+9,2*$ticks)
        if (!$paths.Contains($key)) { $paths[$key] = 0 }
        ++$paths[$key]
        $offset += 9 + 2*$ticks
    }
    if ($offset -ne $stream.Length -or ($paths.Values -join ',') -cne ($Counts -join ',')) {
        throw "Changed path distribution for $Name"
    }
}
function Test-Proposal([string] $Name,[string] $Contract,[switch] $Partition) {
    $label = "produce-$Name"
    $call = @('propose',$Contract)
    if ($Partition) { $call += '--partition' }
    Start-Stage $label $exchangeCompiler $call
    Start-Stage "$label-repeat" 'C2/program.exe' $call
    Confirm-ExchangeBytes ([IO.File]::ReadAllBytes("$scope/logs/$label.out")) (
        [IO.File]::ReadAllBytes("$scope/logs/$label-repeat.out")) "$label fixed point"
    Confirm-Preflight $Name $Contract "logs/$label.out"
    switch -CaseSensitive ($Name) {
        'direct' { Confirm-PublicPaths $Name @(2049,63487) }
        'square' { Confirm-PublicPaths $Name @(256,65280) }
        'equal' { Confirm-PublicPaths $Name @(1,65535) }
        'large' { Confirm-PublicPaths $Name @(65536) }
    }
}
function Test-Synthesis {
    Test-PairPort
    $public = "$vectorDir/contract.trc"
    $example = "$vectorDir/split.trame"
    $ordinary = 'inputs/ordinary.trc'
    Write-Record "$scope/$ordinary" '!1 [(input 2049 expected [1 0 0]) (expected [0 0 2048] input 0) (input 2048 expected [0 2048 0])]'
    Invoke-Group 'preflight-public' { Confirm-Preflight 'public' $public $example $ordinary }
    Invoke-Group 'direct-public' { Test-Proposal 'direct' $public }
    Invoke-Group 'partition-public' { Test-Proposal 'partition' $public -Partition }
    Invoke-Group 'proposal-regressions' {
        $base = @('preflight',$public,'--source',$example,'--tests')
        $bad = 'inputs/regression-contradiction.trc'
        New-Mutation $ordinary $bad '[0 0 2048]' '[0 0 2047]'
        Confirm-SynthesisError 'regression-contradiction' ($base + $bad) 4 245 0
        $extra = 'inputs/regression-extra.trc'
        New-Mutation $ordinary $extra 'input 2049' 'x 0 input 2049'
        Confirm-SynthesisError 'regression-extra' ($base + $extra) 4 244
        $wrong = 'inputs/regression-wrong.trame'
        New-Mutation $example $wrong 'ret 5 6 6' 'ret 6 6 6'
        $other = 'inputs/regression-both.trame'
        New-Mutation $wrong $other 'ret 6 4 3' 'ret 6 3 4'
        $fixed = @('preflight',$public,'--source',$other)
        Confirm-SynthesisError 'ordered-first' ($fixed + @('--tests',$ordinary)) 4 241 2049
        Confirm-SynthesisError 'full-first' $fixed 4 241 0
    }
    $square = '[if [lt k 256] [mul k k] 65535] [if [lt k 256] [sub 255 k] 0] [if [lt k 256] 0 1]'
    $single = '[if [eq k 40017] 5 13] [if [eq k 40017] k k] [if [eq k 40017] 11 17]'
    $mix = '[if [lt [sub k 37] 0] [add 2 k] [sub k 31]] [if [eq [mul k k] 49] 91 [if [le 65535 k] 8 1]] [add [if [le k 5] k 1] 11]'
    $term = '[sub [add k 65535] 65535]'
    $left = $right = 'k'
    for ($i=1; $i -le 4; ++$i) {
        $left = "[sub [add $left $i] $i]"
        $j = $i + 4
        $right = "[sub [add $right $j] $j]"
    }
    $full = "[if [lt k 1000] $left $right] [if [lt k 1000] 0 0] [if [lt k 1000] 0 0]"
    $big = '[mul 65535 65535]'
    for ($i=0; $i -lt 4; ++$i) { $big = "[mul $big $big]" }
    $wide = "[if [lt [sub 0 $big] 0] k [sub 0 1]] [sub $big $big] 0"
    $simple = [ordered]@{
        equal='[if [eq k 0] 10 1] [if [eq k 0] 20 2] [if [eq k 0] 30 3]'
        large="$term 0 k"
        square=$square; singleton=$single; cancellation="$term $term [add [sub 0 k] k]"; full=$full
    }
    foreach ($case in $simple.Keys) {
        Invoke-Group "direct-$case" { Test-Proposal $case (New-ContractCase $case $simple[$case]) }
    }
    Invoke-Group 'kit-generation' {
        $test = '[lt [add k 1] 2]'
        $broken = New-ContractCase 'wrap' "[if $test 1 0] [if $test 1 0] [if $test 1 0]" 16
        Confirm-SynthesisError 'kit-wrap' @('propose',$broken) 4 241 65535
        $always = '[le 0 k]'
        $dead = New-ContractCase 'always' "[if $always 1 0] [if $always 0 1] [if $always 0 0]" 16
        Confirm-SynthesisError 'kit-dead' @('propose',$dead) 4 243
        $cut = 'inputs/contract-short.trc'
        New-Mutation $public $cut 'maxTicks 16' 'maxTicks 1'
        Confirm-SynthesisError 'kit-ticks' @('preflight',$cut,'--source',$example) 4 242 0
        $shape = New-ContractCase 'shape' '[if [lt k 256] [mul k k] 65535] 0 1'
        Confirm-SynthesisError 'kit-shape' @('propose',$shape) 5 240
        $tree = 'k'
        for ($i=1; $i -lt 12; ++$i) { $tree = "[sub $tree $i]" }
        # The mathematical value at zero is already invalid. The same
        # expression with an offset then isolates the register bound.
        $negative = New-ContractCase 'negative' "$tree 0 1"
        Confirm-SynthesisError 'kit-negative' @('propose',$negative) 4 238 0
        $pool = New-ContractCase 'exhausted' "[add $tree 66] 0 1"
        Confirm-SynthesisError 'kit-budget' @('propose',$pool) 5 239
    }
    Invoke-Group 'synthesis-constant-zero' { Test-Proposal 'constant-zero' (New-ContractCase 'constant-zero' '0 0 0' 1) }
    Invoke-Group 'synthesis-big-integers' { Test-Proposal 'big-integers' (New-ContractCase 'big-integers' $wide) -Partition }
    Invoke-Group 'synthesis-dead' {
        $condition = '[if [lt k 0] 7 0]'
        $contract = New-ContractCase 'dead' "$condition $condition $condition"
        Confirm-SynthesisError 'direct-dead' @('propose',$contract) 4 243
        Test-Proposal 'no-dead' $contract -Partition
    }
    Invoke-Group 'synthesis-overflow' {
        $predicate = '[lt [add k 1] 2]'
        $contract = New-ContractCase 'overflow' "[if $predicate 91 17] [if $predicate 0 0] [if $predicate 0 0]" 16
        Confirm-SynthesisError 'direct-overflow' @('propose',$contract) 4 241 65535
        Test-Proposal 'repair-overflow' $contract -Partition
    }
    Invoke-Group 'synthesis-distinct' {
        $contract = New-ContractCase 'distinct' $mix 32
        Confirm-SynthesisError 'direct-distinct' @('propose',$contract) 5 240
        Test-Proposal 'repair-distinct' $contract -Partition
    }
    Invoke-Group 'synthesis-reuse' {
        $x = 'k'
        for ($i=1; $i -le 9; ++$i) { $x = "[add $x $i]" }
        $x = "[sub $x 45]"
        $contract = New-ContractCase 'reuse' "$x $x k" 21
        $tight = New-ContractCase 'tight' "$x $x k" 20
        Confirm-SynthesisError 'direct-pool' @('propose',$contract) 5 239
        Test-Proposal 'reuse' $contract -Partition
        Confirm-SynthesisError 'tight-ticks' @('propose',$tight,'--partition') 4 242 0
    }
    Invoke-Group 'synthesis-partition-limit' {
        $many = '0'
        for ($i=1; $i -le 10; ++$i) { $many = "[if [eq k $($i*2)] $i $many]" }
        $contract = New-ContractCase 'many' "$many 0 1"
        Confirm-SynthesisError 'many-regions' @('propose',$contract,'--partition') 5 239
    }
    Invoke-Group 'synthesis-term-bounds' {
        $deep = '0'
        for ($i=0; $i -lt 32; ++$i) { $deep = "[add 0 $deep]" }
        $contract = New-ContractCase 'too-deep' "$deep 0 0"
        Confirm-SynthesisError 'terms-deep' @('propose',$contract) 5 237
        $large = New-ContractCase 'too-large' "[add [add $big $big] [add $big $big]] 0 0"
        Confirm-SynthesisError 'terms-large' @('propose',$large) 5 237
        $range = New-ContractCase 'range' '[add k 1] 0 0'
        Confirm-SynthesisError 'terms-range' @('propose',$range) 4 238 65535
        $cold = New-ContractCase 'cold' '[if [eq k k] k [unknown 1 1]] 0 0'
        Confirm-SynthesisError 'terms-cold' @('propose',$cold) 4 236
    }
}
