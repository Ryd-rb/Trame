# Closed scalar experiment only. Formatting adds whitespace and never
# supplies machine bytes. The independent verifier checks both layouts.
function Read-SeedTuple([int] $Depth) {
    if ($Depth -gt 12 -or $cursor.at -ge $symbols.Count) { throw 'Seed tuple bound' }
    $token = $symbols[$cursor.at].Value
    ++$cursor.at
    if ($token -cne '[') {
        if ($token -ceq ']') { throw 'Extra close' }
        return $token
    }
    $items = [Collections.Generic.List[object]]::new()
    while ($cursor.at -lt $symbols.Count -and $symbols[$cursor.at].Value -cne ']') {
        $items.Add((Read-SeedTuple ($Depth+1)))
    }
    if ($cursor.at -ge $symbols.Count) { throw 'Missing close' }
    ++$cursor.at
    return ,$items.ToArray()
}
function Get-SeedLocal([int] $Number) {
    if ($Number -lt 0 -or $Number -ge 240) { throw 'Seed slot' }
    $v = $Number + 3
    [string]$nibbles[$v%16] + $nibbles[$v -shr 4]
}
function Get-SeedField([string] $Value,[int] $Width) {
    if ($Value.Length -gt $Width) { throw "Seed field exceeds $Width" }
    $Value.PadRight($Width)
}
function Get-SeedEdge([object[]] $Arm) {
    if ($Arm.Count -ne 2 -or $Arm[1] -isnot [array] -or !$labels.ContainsKey($Arm[0])) { throw 'Seed branch' }
    $types = $labels[$Arm[0]]
    if ($Arm[1].Count -ne $types.Count) { throw 'Seed edge arity' }
    for ($a=0; $a -lt $types.Count; ++$a) {
        if ($locals[$Arm[1][$a]] -cne $types[$a][1]) { throw 'Seed edge type' }
    }
    (Get-SeedField ($Arm[0] + ' [') 16) + (Get-SeedField (($Arm[1] -join '  ') + ']]') 64)
}
function Format-Seed([string] $Text) {
    $prefix = '!s1 (name A entry f decls [[fn f [ptr ptr] [] spec '
    if ($Text.Length -ge 131072 -or $Text -cmatch '[^\x20-\x7e\n\r\t]') { throw 'Seed characters' }
    $flat = ($Text.Trim() -creplace '\s+',' ').Replace('[ ','[').Replace(' ]',']')
    if (!$flat.StartsWith($prefix,[StringComparison]::Ordinal) -or !$flat.EndsWith(']])')) { throw 'Seed signature' }
    $body = $flat.Substring($prefix.Length,$flat.Length-$prefix.Length-3)
    $symbols = [regex]::Matches($body,'\[|\]|[^\[\] ]+')
    $cursor = @{at=0}
    $blocks = Read-SeedTuple 0
    $letters = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz'
    $nibbles = 'PABCDEFGHIJKLMNO'
    if ($cursor.at -ne $symbols.Count -or $blocks.Count -lt 1 -or $blocks.Count -gt 52) { throw 'Seed blocks' }
    $labels = [hashtable]::new([StringComparer]::Ordinal)
    $headers = for ($b=0; $b -lt $blocks.Count; ++$b) {
        $block = $blocks[$b]
        $params = $block[1]
        if ($block.Count -ne 4 -or $params.Count -gt 15 -or $params -isnot [array] -or
            $block[0] -cne ([string]$nibbles[$params.Count]+$letters[$b])) { throw 'Seed block label' }
        $labels.Add($block[0],$params)
        $fields = for ($j=0; $j -lt $params.Count; ++$j) {
            $pair = $params[$j]
            if ($pair.Count -ne 2 -or $pair[0] -cne (Get-SeedLocal $j) -or
                $pair[1] -cnotin 'ptr','u128','i128','u32','u16','u8','bool') { throw 'Seed parameter' }
            '[' + ($pair -join ' ') + ']'
        }
        '[' + $block[0] + ' [' + ($fields -join ' ') + '] ['
    }
    $headers = @($headers)
    if ($headers[0] -cne '[BA [[CP ptr] [DP ptr]] [') { throw 'Seed entry' }
    $signatures = [hashtable]::new([StringComparer]::Ordinal)
    foreach ($op in 'addw','subw','mulw','div','rem','and','or','xor') { $signatures[$op] = 'u128 u128 u128' }
    foreach ($op in 'eq','lt','le') { $signatures[$op] = 'bool u128 u128' }
    foreach ($op in 'shl','lsr') { $signatures[$op] = 'u128 u128 u8' }
    foreach ($t in 'u8','i128','u32','u16') { $signatures["cast $t"] = "$t u128" }
    $signatures['cast u128'] = 'u128 u32'
    $signatures['off'] = 'ptr ptr i128'
    foreach ($t in 'u128','u32') { $signatures["load $t"] = "$t ptr" }
    foreach ($t in 'u128','u32','u16') { $signatures["store $t"] = "- ptr $t" }
    $lines = [Collections.Generic.List[string]]::new()
    $lines.Add((Get-SeedField ($prefix + '[' + $headers[0]) 95))
    $site = 0
    foreach ($block in $blocks) {
        $locals = [hashtable]::new([StringComparer]::Ordinal)
        foreach ($pair in $block[1]) { $locals.Add($pair[0],$pair[1]) }
        foreach ($step in $block[2]) {
            if ($step.Count -ne 4 -or $step[1] -isnot [array] -or $step[3] -isnot [array]) { throw 'Seed tuple' }
            $op = $step[2] -join ' '
            if (!$signatures.ContainsKey($op)) { throw "Seed operation $op" }
            $dest,$lhs,$rhs = $signatures[$op].Split(' ')
            $values = $step[3]
            if ($values.Count -ne (1+[int][bool]$rhs) -or $locals[$values[0]] -cne $lhs) { throw 'Seed operand' }
            $next = Get-SeedLocal $locals.Count
            $immediate = $rhs -and $values[1] -is [array]
            $kind = if ($immediate) { 'c' } elseif ($rhs) { 'b' } else { 'a' }
            if ($site -ge 600) { throw 'Seed site bound' }
            $label = $kind + $letters[[math]::Floor($site/52)] + $letters[$site%52]
            ++$site
            if ($dest -ceq '-') {
                $label += '___' + $next
                if ($step[1].Count) { throw 'Store destination' }
                $definition = ' ['
            } else {
                if ($step[1].Count -ne 1 -or ($step[1][0] -join ' ') -cne "$next $dest") { throw 'Seed definition' }
                $definition = " [[$next $dest]"
            }
            if ($label -cne $step[0]) { throw 'Seed site ordinal' }
            $line = (Get-SeedField (" [$label" + $definition) 16) + (Get-SeedField "] [$op]" 15) + '['
            if ($immediate) {
                $pair = $values[1]
                if ($pair.Count -ne 2 -or $pair[0] -cne $rhs -or $pair[1] -cnotmatch "^'(0|[1-9][0-9]{0,38})'$") {
                    throw 'Seed literal'
                }
                $digits = $Matches[1]
                $bits = [int]$rhs.Substring(1) - [int]($rhs -ceq 'i128')
                if ([bigint]::Parse($digits) -ge [bigint]::Pow(2,$bits)) { throw 'Seed literal overflow' }
                $line += (Get-SeedField ($values[0]+"  [$rhs") 15) +
                    ("'"+$digits).PadLeft(1+16*[math]::Ceiling($digits.Length/16)) + "']]]"
            } else {
                if ($rhs -and $locals[$values[1]] -cne $rhs) { throw 'Seed right operand' }
                $line += ($values -join '  ') + ']]'
            }
            $lines.Add((Get-SeedField $line 111))
            if ($dest -cne '-') { $locals.Add($next,$dest) }
        }
        $previous = $lines[$lines.Count-1]
        if (!$previous.EndsWith(' ')) { throw 'Seed block closing space' }
        $lines[$lines.Count-1] = $previous.Substring(0,$previous.Length-1) + ']'
        $end = $block[3]
        if ($site -ge 600) { throw 'Seed terminator bound' }
        $suffix = [string]$letters[[math]::Floor($site/52)] + $letters[$site%52]
        ++$site
        $nextBlock = 1 + $letters.IndexOf([char]$block[0][1])
        if ($nextBlock -eq $blocks.Count) {
            if ($block[2].Count -lt 6 -or ($block[2][-1][2] -join ' ') -cnotin 'store u128','store u16' -or
                $end.Count -ne 3 -or $end[0] -cne "h$suffix" -or $end[1] -cne 'ret' -or $end[2].Count) { throw 'Seed tail' }
            $lines.Add((Get-SeedField " [h$suffix ret []]]]]])" 111))
        } else {
            if ($end.Count -eq 3 -and $end[1] -ceq 'go' -and $end[0] -ceq "g$suffix") {
                $control = (Get-SeedField " [g$suffix go [" 48) + (Get-SeedEdge $end[2])
            } elseif ($end.Count -eq 5 -and $end[1] -ceq 'if' -and $end[0] -ceq "f$suffix" -and
                      $locals[$end[2]] -ceq 'bool') {
                $head = (Get-SeedField " [f$suffix if " 32) + $end[2] + ' ['
                $control = (Get-SeedField $head 48) + (Get-SeedEdge $end[3]) + (Get-SeedField ' [' 16) + (Get-SeedEdge $end[4])
            } else { throw 'Seed control' }
            $lines.Add((Get-SeedField ((Get-SeedField ($control+']]') 240)+$headers[$nextBlock]) 447))
        }
    }
    $out = ($lines -join [char]10) + [char]10
    if (($out.Trim() -creplace '\s+',' ').Replace('[ ','[').Replace(' ]',']') -cne $flat) { throw 'Seed token change' }
    $out
}
function Test-SeedLayout {
    $source = [IO.File]::ReadAllText("$scope/bootstrap/rivo/seed/controls/division.trame",$utf8)
    $cases = @(
        @('entry f','entry q'),@('spec [[BA','spec [[BB'),@('CP ptr','AP ptr'),@('aAA','bAA'),
        @('___FP','___GP'),@('store u16','store u32'),@('load u128','load u16'),
        @('[cast i128]','[bits i128]'),@('[div] [EP GP]','[div] [EP KP]'),
        @("'42'","'65536'"),@("'42'","'042'"),@("'0'","'170141183460469231731687303715884105728'"),
        @('[hAK ret []]','[hAK ret [CP]]')
    )
    $bad = foreach ($case in $cases) {
        if (!$source.Contains($case[0])) { throw 'Seed layout mutation' }
        $source.Replace($case[0],$case[1])
    }
    $bad += $source.Substring(0,$source.IndexOf('[cAB')) + $source.Substring($source.IndexOf('[bAJ')).Replace(
        'bAJ___MP','bAB___FP').Replace('DP LP','DP EP').Replace('hAK','hAC')
    if ($bad.Count -ne 14) { throw 'Incomplete seed exclusions' }
    foreach ($case in $bad) {
        try { $null = Format-Seed $case } catch { continue }
        throw 'Invalid seed layout accepted'
    }
}
function Get-SeedHash([byte[]] $Bytes) {
    [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($Bytes)).ToLowerInvariant()
}
function New-SeedSource([string] $Name,[string] $Raw) {
    $dir = "inputs/$Name"
    New-PrivateDirectory "$scope/$dir"
    $pin = Get-SeedHash ($utf8.GetBytes($Raw))
    $source = "!1 (format rivo.systems/1 main A modules [[A a.trame '$pin']] signatures [[spec [ptr ptr] []]])"
    Write-Record "$scope/$dir/manifest.trc" ((Get-SeedField $source 175)+[char]10)
    Write-Record "$scope/$dir/a.trame" $Raw
}
function New-SeedJob([string] $Name,[int] $Fuel = 62480) {
    $stream = [IO.MemoryStream]::new()
    try {
        foreach ($file in 'manifest.trc','a.trame') {
            $bytes = [IO.File]::ReadAllBytes("$scope/inputs/$Name/$file")
            $stream.Write([BitConverter]::GetBytes([uint64]$bytes.Length))
            $stream.Write($bytes)
        }
        $n = $stream.Length
        $frame = $stream.ToArray()
    } finally { $stream.Dispose() }
    $hex = Get-CompactDigest ([Convert]::ToHexString($frame).ToLowerInvariant())
    $job = "!1 (args [[ptr 0 0] [ptr 1 0]] buffers [[$n $hex $n 0] [130000 '' 130000 130000]] format rivo.job/1 fuel $Fuel)"
    Write-Record "$scope/inputs/$Name-$Fuel.trc" $job
    Get-CompactDigest (Get-SeedHash $frame)
}
function Invoke-SeedRun([string] $Id,[string] $Name,[string] $Job = '',[string] $Program = '') {
    $dir = "inputs/$Name"
    $options = @()
    if ($Job) { $options += @('--job',$Job) }
    if ($Program) { $options += @('--image',$Program) }
    Test-Program $Id 'rivo.sys-x64/1' $dir -Parts @("$dir/a.trame") -Options $options -Descriptor "$dir/manifest.trc"
}
function Get-SeedProgram([string] $Id) {
    $result = [IO.File]::ReadAllText("$scope/products/$Id/result.trc",$utf8)
    if ($result -cnotmatch 'returns \[\] status ok ticks (\d+) trace ') { throw "Seed compilation failed $Id" }
    $ticks = [int]$Matches[1]
    if ($result -cnotmatch "\[130000 '?([a-f0-9]+)'? 130000 130000\]") { throw "Empty seed product $Id" }
    $bytes = [Convert]::FromHexString($Matches[1])
    Write-Fresh "$scope/inputs/$Id.bin" $bytes
    $ticks
}
function Compare-SeedForm([string] $Name,[string] $Raw,[string] $Image) {
    New-SeedSource "$Name-raw" $Raw
    Invoke-SeedRun "compact-$Name" "$Name-raw"
    $before = "products/compact-$Name"
    $after = "products/$Image"
    if ((Get-Pin "$scope/$before/code.bin") -cne (Get-Pin "$scope/$after/code.bin")) { throw "Compact code $Name" }
    $left = [IO.File]::ReadAllText("$scope/$before/sites.trc",$utf8)
    $right = [IO.File]::ReadAllText("$scope/$after/sites.trc",$utf8)
    $a = Get-CompactDigest (Get-Pin "$scope/inputs/$Name-raw/manifest.trc")
    $b = Get-CompactDigest (Get-Pin "$scope/inputs/$Name/manifest.trc")
    if ($a -ceq $b -or !$left.Contains("source $a") -or $left.Replace("source $a","source $b") -cne $right) {
        throw "Compact site binding $Name"
    }
}
function Test-SeedChain {
    $pinFile = "$scope/bootstrap/rivo/seed/pins.trc"
    $binding = [IO.File]::ReadAllText($pinFile,$utf8)
    if (!$binding.Contains('format rivo.seed-pins/1') -or
        !$seedReceipt.Contains('pins ' + (Get-CompactDigest (Get-Pin $pinFile)))) { throw 'Seed control identity' }
    foreach ($spec in $seedGrammar) {
        if (!$binding.Contains("[$spec " + (Get-CompactDigest $original[$spec]) + ']')) { throw "Seed grammar $spec" }
    }
    $subject = [IO.File]::ReadAllText("$scope/bootstrap/rivo/seed/seed.trame",$utf8)
    New-SeedSource 'seed' (Format-Seed $subject)
    $source = New-SeedJob 'seed'
    $job = 'inputs/seed-62480.trc'
    $dir = 'products/seed-chain'
    $keys = [ordered]@{
        source=$source; host=(Get-CompactDigest (Get-SeedHash ($utf8.GetBytes('!1 (files [] format rivo.deps/1)'))))
        job=(Get-CompactDigest (Get-Pin "$scope/$job")); manifest=(Get-CompactDigest (Get-Pin "$scope/inputs/seed/manifest.trc"))
    }
    foreach ($key in $keys.Keys) {
        if (!$binding.Contains("$key "+$keys[$key])) { throw "Seed binding $key" }
    }
    Test-Program 'seed-chain' 'rivo.chain/1' 'inputs/seed' -Parts @('inputs/seed/a.trame') -Options @('--job',$job) `
        -Descriptor 'inputs/seed/manifest.trc' -Command @('bootstrap','inputs/seed','--job',$job,'--out',$dir)
    $artifacts = @{chain='evidence.trc'; image='sites.trc'; code='code.bin'; result='result.trc'}
    foreach ($key in $artifacts.Keys) {
        $pin = Get-CompactDigest (Get-Pin "$scope/$dir/$($artifacts[$key])")
        if (!$binding.Contains("$key $pin")) { throw "Seed output $key" }
    }
    $ticks = Get-SeedProgram 'seed-chain'
    $length = ([IO.FileInfo]::new("$scope/inputs/seed-chain.bin")).Length
    if ($length -ne 41766 -or $ticks -ne 62268 -or
        (Get-Pin "$scope/inputs/seed-chain.bin") -cne (Get-Pin "$scope/$dir/code.bin")) { throw 'Seed compiler result' }
    Compare-SeedForm 'seed' $subject 'seed-chain'
    $short = New-SeedJob 'seed' 62267
    if ($short -cne $source) { throw 'Short frame identity' }
    Invoke-SeedRun 'compiler-short' 'seed' 'inputs/seed-62267.trc' 'inputs/seed-chain.bin'
    $pin = Get-CompactDigest (Get-Pin "$scope/products/compiler-short/result.trc")
    if (!$seedReceipt.Contains("short [62267 $pin]")) { throw 'Seed rollback or tick discrepancy' }
    Deny-Program 'chain-short' 'rivo.chain/1' 'inputs/seed' @('--job','inputs/seed-62267.trc') @(4,5)
    New-Mutation $job 'inputs/wrong-grant.trc' "130000 '' 130000 130000" "130000 '' 130000 129999"
    Deny-Program 'chain-grant' 'rivo.chain/1' 'inputs/seed' @('--job','inputs/wrong-grant.trc')
    New-Mutation $job 'inputs/wrong-frame.trc' 'b0000000000000002131' 'b0000000000000002132'
    Deny-Program 'chain-frame' 'rivo.chain/1' 'inputs/seed' @('--job','inputs/wrong-frame.trc')
    New-Tampered $dir 'inputs/false-chain' 'evidence.trc' -2
    Start-Stage 'chain-fraud' $checker @('check','inputs/false-chain') @(2)
}
function Export-SeedControl([string] $Name,[string] $Raw) {
    New-SeedSource $Name (Format-Seed $Raw)
    $frame = New-SeedJob $Name
    $id = "export-$Name"
    Invoke-SeedRun $id 'seed' "inputs/$Name-62480.trc" 'inputs/seed-chain.bin'
    $ticks = Get-SeedProgram $id
    $length = ([IO.FileInfo]::new("$scope/inputs/$id.bin")).Length
    $compiled = Get-CompactDigest (Get-Pin "$scope/inputs/$id.bin")
    $digest = Get-CompactDigest (Get-Pin "$scope/products/$id/result.trc")
    Invoke-SeedRun "form-$Name" $Name
    if ((Get-Pin "$scope/products/form-$Name/code.bin") -cne (Get-Pin "$scope/inputs/$id.bin")) {
        throw "Generation two emitted different $Name bytes"
    }
    Compare-SeedForm $Name $Raw "form-$Name"
    if ($Name.StartsWith('tail-')) { return }
    if (!$seedReceipt.Contains("[$Name $frame $digest $ticks $compiled $length [")) { throw "Seed export $Name" }
}
function Test-SeedTails {
    $cases = [Collections.Generic.List[string]]::new()
    $offsets = @([Collections.Generic.HashSet[int]]::new(),[Collections.Generic.HashSet[int]]::new())
    $parts = @{
        a=@('i128','cast i128','EP'); b=@('u128','and','EP EP')
        c=@('u128','and',"EP [u128 '340282366920938463463374607431768211455']")
    }
    foreach ($pattern in 'aaa','aac','acc','ccc','aab','abc','abb','bbc') {
        $middle = for ($i=0; $i -lt 3; ++$i) {
            $key = [string]$pattern[$i]
            $type,$op,$params = $parts[$key]
            '['+$key+'A'+'BCD'[$i]+' [['+'FGH'[$i]+"P $type]] [$op] [$params]]"
        }
        foreach ($literal in 0,1) {
            $name = "tail-$pattern$literal"
            Invoke-Group $name {
                $store = if ($literal) { "[cAF___JP [] [store u16] [DP [u16 '65535']]]]" }
                         else { '[bAF___JP [] [store u128] [DP EP]]]' }
                $subject = @('!s1 (name A entry f decls [[fn f [ptr ptr] [] spec [[BA [[CP ptr] [DP ptr]] [',
                    '[aAA [[EP u128]] [load u128] [CP]]') + $middle +
                    @('[aAE [[IP i128]] [cast i128] [EP]]',$store,'[hAG ret []]]]]])')
                Export-SeedControl $name ($subject -join [char]10)
                $code = "inputs/export-$name.bin"
                $length = ([IO.FileInfo]::new("$scope/$code")).Length
                if (!$cases.Count -and $length -ne 468) { throw 'Minimum seed code' }
                $map = [IO.File]::ReadAllText("$scope/products/form-$name/sites.trc",$utf8)
                $sites = [regex]::Matches($map,'\[[^ \[\]]+ [^ \[\]]+ [^ \[\]]+ (\d+) (\d+)\]')
                $lo = [int]$sites[6].Groups[1].Value
                $width = if ($literal) { 98 } else { 92 }
                if ($sites.Count -ne 9 -or [int]$sites[5].Groups[1].Value+64 -ne $lo -or
                    [int]$sites[5].Groups[2].Value -ne $lo -or [int]$sites[6].Groups[2].Value -ne $lo+$width) {
                    throw 'Seed scratch edge map'
                }
                $pos = $lo % 16
                if ($pos%2 -ne 1 -or !$offsets[$literal].Add($pos)) { throw 'Repeated or even final store offset' }
                $job = "inputs/call-$name.trc"
                $one = '01' + '00'*15
                Write-Record "$scope/$job" "!1 (args [[ptr 0 0] [ptr 1 0]] buffers [[16 '$one' 16 0] [16 '' 16 16]] format rivo.job/1 fuel 7)"
                Invoke-SeedRun "call-$name" $name $job $code
                $result = [IO.File]::ReadAllText("$scope/products/call-$name/result.trc",$utf8)
                $want = if ($literal) { 'ffff' } else { "'$one'" }
                if (!$result.Contains("[16 $want 16 16]") -or !$result.Contains('status ok ticks 7 ')) { throw 'Tail call mismatch' }
                $export = Get-CompactDigest (Get-Pin "$scope/products/export-$name/result.trc")
                $observed = Get-CompactDigest (Get-Pin "$scope/products/call-$name/result.trc")
                $cases.Add("[$pattern $literal $pos $length $export $observed]")
            }
        }
    }
    $text = '!1 [' + ($cases -join ' ') + ']'
    $digest = Get-CompactDigest (Get-SeedHash ($utf8.GetBytes($text)))
    Write-Record "$scope/logs/seed-tails.trc" $text
    if ($cases.Count -ne 16 -or !$seedReceipt.Contains("tails [16 $digest]")) { throw 'Seed tail receipt' }
}
function Test-SeedMutation {
    $dir = 'products/seed-edges-0'
    $manifest = [IO.File]::ReadAllText("$scope/$dir/sites.trc",$utf8)
    $result = [IO.File]::ReadAllText("$scope/$dir/result.trc",$utf8)
    if ($result.Contains('cAE') -or $manifest -cnotmatch '\[A f cAE (\d+) (\d+)\]') { throw 'Untaken seed edge' }
    $start = [int]$Matches[1]
    $bytes = [IO.File]::ReadAllBytes("$scope/$dir/code.bin")
    if ([int]$Matches[2]-$start -ne 98 -or [Convert]::ToHexString($bytes,$start+39,10) -cne '48B80100000000000000') {
        throw 'Missing seed immediate'
    }
    $bad = 'inputs/false-edges'
    New-PrivateDirectory "$scope/$bad"
    $bytes[$start+41] = $bytes[$start+41] -bxor 1
    Write-Fresh "$scope/$bad/code.bin" $bytes
    $old = Get-CompactDigest (Get-Pin "$scope/$dir/code.bin")
    $new = Get-CompactDigest (Get-Pin "$scope/$bad/code.bin")
    New-Mutation "$dir/sites.trc" "$bad/sites.trc" $old $new
    $manifest = [IO.File]::ReadAllText("$scope/$dir/manifest.trc",$utf8)
    $sizes = [IO.File]::ReadAllBytes("$scope/$dir/build.bin")
    [BitConverter]::GetBytes([uint64]([IO.FileInfo]::new("$scope/$bad/sites.trc")).Length).CopyTo($sizes,16)
    Write-Fresh "$scope/$bad/build.bin" $sizes
    foreach ($item in Get-ChildItem -LiteralPath "$scope/$dir" -Force -File) {
        $key = $item.Name
        if ($key -ceq 'manifest.trc') { continue }
        if ($key -cin 'code.bin','sites.trc','build.bin') {
            $a = "$key $($item.Length) " + (Get-CompactDigest (Get-Pin $item.FullName))
            $b = "$key $(([IO.FileInfo]::new("$scope/$bad/$key")).Length) " + (Get-CompactDigest (Get-Pin "$scope/$bad/$key"))
            if (!$manifest.Contains($a)) { throw "Seed member $key" }
            $manifest = $manifest.Replace($a,$b)
        } else { Copy-Bound $item.FullName "$scope/$bad/$key" (Get-Pin $item.FullName) }
    }
    Write-Record "$scope/$bad/manifest.trc" $manifest
    Deny-Program 'edges-immediate' 'rivo.sys-x64/1' 'inputs/edges' @('--job',"$dir/job.trc",'--image',"$bad/code.bin")
    Start-Stage 'immediate-deny' $checker @('check',$bad) @(2)
    if ($result -cnotmatch 'ticks (\d+) ') { throw 'Seed trace' }
    $job = 'inputs/edges-stale.trc'
    New-Mutation "$dir/job.trc" $job 'fuel 200' ('fuel ' + ([int]$Matches[1]-1))
    Deny-Program 'edges-extra' 'rivo.sys-x64/1' 'inputs/edges' @('--image',"$dir/code.bin") @(2)
    Invoke-SeedRun 'edges-stale' 'edges' $job 'inputs/export-edges.bin'
    Start-Stage 'stale-seed-deny' $checker @('compare-packages','bindings/seed-edges-0/sources.bin',
        'bindings/seed-edges-0/lengths.bin','bindings/seed-edges-0/input.trc',$dir,'products/edges-stale') @(2)
}
function Test-Fragments {
    $program = 'bin/fragments.exe'
    $source = 'bootstrap/rivo/sys/emit.trame'
    $descriptor = 'inputs/emitter.trc'
    Copy-Bound "$scope/C2/program.exe" "$scope/$program" $pins['C2/program.exe']
    $script:pins[$program] = $pins['C2/program.exe']
    Copy-Bound "$scope/$source" "$scope/bin/emit.trame" $original[$source]
    $pin = Get-CompactDigest $original[$source]
    Write-Record "$scope/$descriptor" ("!1 (format rivo.systems/1 main SysEmitter modules [[SysEmitter emit.trame $pin]] " +
        'signatures [[sys_fragment_contract [u64 u64 u64] [u64 u128 u64 u64 u64]]])')
    Test-Program 'fragments' 'rivo.fragments/1' $source -Descriptor $descriptor -Compiler $program `
        -Command @('fragments','--out','products/fragments')
    if ((Get-Pin "$scope/products/fragments/code.bin") -cne
        'acad0941b53e2f3cfc8009834ee2dc8b6e57225c470135a878fd97cc027ffa64') { throw 'Historical emitter mismatch' }
    Test-Program 'explicit-fragments' 'rivo.fragments/1' $source -Descriptor $descriptor
    Start-Stage 'emitter-both' $checker @('compare-packages','bindings/fragments/sources.bin',
        'bindings/fragments/lengths.bin',$descriptor,'products/fragments','products/explicit-fragments')
    New-Mutation $source 'inputs/other-emitter.trame' 'SysEmitter' 'OtherEmitter'
    Deny-Program 'emitter-other' 'rivo.fragments/1' 'inputs/other-emitter.trame'
}
function Test-Stages {
    . (Join-Path $repo 'bootstrap/host/records.ps1')
    Invoke-Group 'monitor-echo' { Test-MonitorEcho }
    Invoke-Group 'monitor-encoder' { Test-MonitorEncoder }
    Invoke-Group 'monitor-binding' { Test-MonitorBinding }
    Invoke-Group 'driver-targets' { Test-DriverTargets }
    Invoke-Group 'emitter-stages' { Test-Fragments }
    Invoke-Group 'seed-layout' { Test-SeedLayout }
    Invoke-Group 'seed-chain' { Test-SeedChain }
    foreach ($name in 'arithmetic','loop','division','edges') {
        Invoke-Group "export-$name" {
            Export-SeedControl $name ([IO.File]::ReadAllText("$scope/bootstrap/rivo/seed/controls/$name.trame",$utf8))
        }
    }
    Invoke-Group 'tail-layout' { Test-SeedTails }
}

function Test-MonitorEcho {
    $source = 'inputs/echo.trame'
    $job = 'inputs/echo.trc'
    Write-Record "$scope/$source" '!s1 (name Echo entry run decls [[fn run [u8] [u8] echo_contract [[start [[x u8]] [] [done ret [x]]]]]])'
    Write-Record "$scope/$job" "!1 (args [[int '37']] buffers [] format rivo.job/1 fuel 1)"
    Test-Program 'echo' 'rivo.sys-x64/1' $source -Options @('--job',$job)
    $result = Read-ServiceRecord ([IO.File]::ReadAllBytes("$scope/products/echo/result.trc"))
    if ($result.status -cne 'ok' -or $result.ticks -ne 1 -or $result.returns.Length -ne 1 -or
        ($result.returns[0] -join ',') -cne 'int,37') { throw 'Monitored echo' }
    $limited = 'inputs/echo-no-fuel.trc'
    New-Mutation $job $limited 'fuel 1' 'fuel 0'
    Test-Program 'echo-limited' 'rivo.sys-x64/1' $source -Options @('--job',$limited)
    $stop = Read-ServiceRecord ([IO.File]::ReadAllBytes("$scope/products/echo-limited/result.trc"))
    if ($stop.status -cne 'fuel' -or $stop.ticks) { throw 'Zero-fuel completion' }
    $dir = 'inputs/false-echo'
    New-PrivateDirectory "$scope/$dir"
    foreach ($item in Get-ChildItem -LiteralPath "$scope/products/echo" -File) {
        if ($item.Name -cnotin 'manifest.trc','result.trc') {
            Copy-Bound $item.FullName "$scope/$dir/$($item.Name)" (Get-Pin $item.FullName)
        }
    }
    New-Mutation 'products/echo/result.trc' "$dir/result.trc" "returns [[int '37']]" "returns [[int '38']]"
    $before = Get-CompactDigest (Get-Pin "$scope/products/echo/result.trc")
    $after = Get-CompactDigest (Get-Pin "$scope/$dir/result.trc")
    New-Mutation 'products/echo/manifest.trc' "$dir/manifest.trc" $before $after
    Start-Stage 'echo-rebound' 'C3/program.exe' @('check',$dir) @(4)
    Start-Stage 'echo-rebound-peer' $checker @('check',$dir) @(2)
}

function Test-MonitorEncoder {
    $dir = 'inputs/monitor-encoder'
    New-PrivateDirectory "$scope/$dir"
    $units = [ordered]@{
        'scan.trame'='stdlib/bytes/scan.trame'
        'encoder.trame'='progress/provisional/self-host/encoder-01/work/encoder.trame'
    }
    $signatures = [Collections.Generic.SortedDictionary[string,object]]::new([StringComparer]::Ordinal)
    $parts = @()
    $modules = @()
    foreach ($leaf in $units.Keys) {
        $path = $units[$leaf]
        $hash = $original[$path]
        Copy-Bound "$scope/$path" "$scope/$dir/$leaf" $hash
        $text = [IO.File]::ReadAllText("$scope/$dir/$leaf",$utf8)
        if (!$text.StartsWith('!s1 ')) { throw 'Unexpected encoder profile' }
        $unit = Read-ServiceRecord ($utf8.GetBytes('!1 '+$text.Substring(4)))
        $modules += ,@($unit.name,$leaf,$hash)
        $parts += "$dir/$leaf"
        foreach ($decl in $unit.decls) {
            if ($decl[0] -cne 'fn') { continue }
            $key = $decl[4]
            $row = @($key,$decl[2],$decl[3])
            if ($signatures.ContainsKey($key)) { Assert-ServiceValue $signatures[$key] $row $key }
            else { $signatures.Add($key,$row) }
        }
    }
    $descriptor = "$dir/manifest.trc"
    $spec = @{format='rivo.systems/1';main='Um16Encoder';modules=$modules;signatures=@($signatures.Values)}
    Write-Fresh "$scope/$descriptor" (ConvertTo-ServiceRecord $spec)
    $source = [IO.File]::ReadAllBytes("$scope/examples/split.trame")
    $hex = Get-CompactDigest ([Convert]::ToHexString($source).ToLowerInvariant())
    $n = $source.Length
    $job = 'inputs/monitor-encode.trc'
    Write-Record "$scope/$job" ("!1 (args [[ptr 0 0] [int '$n'] [ptr 1 0] [int '40']] buffers " +
        "[[$n $hex $n 0] [40 '' 40 40]] format rivo.job/1 fuel 10000)")
    Test-Program 'monitor-encoder' 'rivo.sys-x64/1' $dir -Parts $parts -Descriptor $descriptor -Options @('--job',$job)
    $record = Read-ServiceRecord ([IO.File]::ReadAllBytes("$scope/products/monitor-encoder/result.trc"))
    if ($record.status -cne 'ok' -or $record.returns.Count -ne 2 -or
        ($record.returns[0] -join ',') -cne 'int,0' -or ($record.returns[1] -join ',') -cne 'int,40' -or
        (Get-ServiceHash ([Convert]::FromHexString($record.buffers[1][1]))) -cne
        '431fea184b7db20a3a9935b4a901002a85718d95fd76f519afb0000243774d34') {
        throw 'Two-module monitored encoder output'
    }
}

function Test-MonitorBinding {
    foreach ($number in 37008,37009) {
        $name = "probe-$number"
        $dir = "inputs/$name"
        New-PrivateDirectory "$scope/$dir"
        Write-Record "$scope/$dir/a.trame" ("!s1 (name Probe entry emit decls [[fn emit [ptr ptr] [] spec " +
            "[[start [[src ptr] [out ptr]] [[write [] [store u16] [out [u16 '$number']]]] [done ret []]]]]])")
        $hash = Get-CompactDigest (Get-Pin "$scope/$dir/a.trame")
        Write-Record "$scope/$dir/manifest.trc" ("!1 (format rivo.systems/1 main Probe modules [[Probe a.trame $hash]] " +
            'signatures [[spec [ptr ptr] []]])')
        $null = New-SeedJob $name 2
        Invoke-SeedRun $name $name "inputs/$name-2.trc"
        $result = Read-ServiceRecord ([IO.File]::ReadAllBytes("$scope/products/$name/result.trc"))
        $hex = [Convert]::ToHexString([BitConverter]::GetBytes([uint16]$number)).ToLowerInvariant()
        if ($result.ticks -ne 2 -or $result.status -cne 'ok' -or $result.buffers[1][1] -cne $hex) {
            throw 'Immediate was not replayed'
        }
        Deny-Program "not-compiler-$number" 'rivo.chain/1' $dir @('--job',"inputs/$name-2.trc") @(5)
    }
    Deny-Program 'immediate-substitution' 'rivo.sys-x64/1' 'inputs/probe-37009' @(
        '--job','inputs/probe-37009-2.trc','--image','products/probe-37008/code.bin')
    Deny-Program 'stale-frame' 'rivo.chain/1' 'inputs/probe-37009' @('--job','inputs/probe-37008-2.trc')
    Start-Stage 'rebound-immediate' $checker @('source-bound','rivo.sys-x64/1','inputs/probe-37009',
        'products/probe-37008','--job','inputs/probe-37009-2.trc') @(2)
}

function Test-DriverTargets {
    Write-Record "$scope/inputs/unseen.trame" "!u1`nconst 2 9`nsubw 1 2 0`nret 1 0 2`n"
    Write-Record "$scope/inputs/bad-register.trame" "!u1`nret 0 0 0`nconst 42 0`n"
    foreach ($type in 'rv64i','x86-64','aarch64') {
        Invoke-Group "unseen-$type" { Test-Program "unseen-$type" "$type/1" 'inputs/unseen.trame' }
        Invoke-Group "bad-register-$type" { Deny-Program "bad-register-$type" "$type/1" 'inputs/bad-register.trame' }
    }
}
