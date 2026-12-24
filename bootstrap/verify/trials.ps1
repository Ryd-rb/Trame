# Developer regressions only. The original source interpreter supplies
# observations. Nothing here determines a translation or release verdict.
function Get-WordBytes([uint64[]] $Items) {
    $b = [byte[]]::new(8*$Items.Length)
    [Buffer]::BlockCopy($Items,0,$b,0,$b.Length)
    return ,$b
}
function Get-DwordBytes([uint32[]] $Items) {
    $b = [byte[]]::new(4*$Items.Length)
    [Buffer]::BlockCopy($Items,0,$b,0,$b.Length)
    return ,$b
}
function New-TrialRegion([int] $Size,[int] $Width = 8,[hashtable] $Seed = @{},
                         [hashtable] $Written,[switch] $Full,[switch] $Exact,[switch] $Mutable) {
    $write = $Mutable -or $Full -or $Exact -or $null -ne $Written
    $tag = if ($write) { '+' } else { '-' }
    $entries = foreach ($at in $Seed.Keys | Sort-Object) {
        $raw = [byte[]]$Seed[$at]
        if ($raw.Length) { "[$at '$([Convert]::ToHexString($raw).ToLowerInvariant())']" }
    }
    @{text="[$Width $Size $tag [$($entries -join ' ')]]";size=$Size;writable=$write;full=$Full.IsPresent;
        exact=$Exact.IsPresent;seed=$Seed;written=($Written ?? @{})}
}
function New-TrialInput([byte[]] $Bytes,[int] $Width=8) {
    New-TrialRegion $Bytes.Length $Width @{0=$Bytes}
}
function New-TrialWords([uint64[]] $Values) { New-TrialInput (Get-WordBytes $Values) }
function Add-Trial([string] $Name,[string] $Values,[string] $Expected,[array] $Regions = @(),
                   [hashtable] $Trace,[long] $Fuel = 1000000) {
    $watch = if ($null -ne $Trace) { '+' } else { '-' }
    $regionsText = @($Regions | ForEach-Object { $_.text }) -join ' '
    $trials.Add(@{name=$Name;expected=$Expected;regions=$Regions;trace=$Trace;
        text="[$Name [$Values] [$regionsText] $watch $Fuel]"})
}
function Read-TrialBytes([IO.BinaryReader] $Reader,[int] $Size) {
    $raw = $Reader.ReadBytes($Size)
    if ($raw.Length -ne $Size) { throw 'Truncated guest observation' }
    return ,$raw
}
function Confirm-TrialRegion([IO.BinaryReader] $Reader,$Memory) {
    $n = $Memory.size
    $actual = Read-TrialBytes $Reader $n
    $ready = Read-TrialBytes $Reader $n
    if ($Memory.full -and [array]::IndexOf($ready,[byte]0) -ne -1) { throw 'Incomplete guest initialization' }
    if ($Memory.exact) {
        $bytes = [byte[]]::new($n)
        $marks = [byte[]]::new($n)
        foreach ($group in $Memory.seed,$Memory.written) {
            foreach ($at in $group.Keys) {
                $part = [byte[]]$group[$at]
                [array]::Copy($part,0,$bytes,[int]$at,$part.Length)
                [array]::Fill[byte]($marks,1,[int]$at,$part.Length)
            }
        }
        if (![Linq.Enumerable]::SequenceEqual[byte]($bytes,$actual)) { throw 'Changed guest bytes' }
        if (![Linq.Enumerable]::SequenceEqual[byte]($marks,$ready)) { throw 'Changed guest initialization' }
    } else {
        foreach ($at in $Memory.written.Keys) {
            $part = [byte[]]$Memory.written[$at]
            for ($i=0; $i -lt $part.Length; ++$i) {
                if ($ready[$at+$i] -ne 1 -or $part[$i] -ne $actual[$at+$i]) { throw "Guest field at $at byte $i" }
            }
        }
    }
}
function Confirm-TrialAccesses([IO.BinaryReader] $Reader,[hashtable] $Trace) {
    $n = $Reader.ReadUInt64()
    if (!$Trace) {
        if ($n) { throw 'Unexpected guest observations' }
        return
    }
    if ($Trace.Contains('length') -and $n -ne $Trace.length) { throw "Guest access count $n" }
    $stores = [Collections.Generic.List[string]]::new()
    $loads = @{}
    for ($i=0; $i -lt $n; ++$i) {
        $kind = $Reader.ReadUInt64()
        $object = $Reader.ReadUInt64()
        $offset = $Reader.ReadUInt64()
        $width = $Reader.ReadUInt64()
        $lo = $Reader.ReadUInt64()
        $hi = $Reader.ReadUInt64()
        $row = "$object $offset $width $lo $hi"
        if ($Trace.Contains('event') -and $i -eq $Trace.index -and "$kind $row" -cne $Trace.event) {
            throw "Guest event $i differs"
        }
        if ($kind -eq 4) { $stores.Add($row) }
        elseif ($kind -eq 3) {
            $key = "$object $offset $width"
            $loads[$key] = 1 + [int]$loads[$key]
        } else { throw 'Unexpected guest memory event' }
    }
    if ($Trace.Contains('stores') -and $stores.Count -ne $Trace.stores) { throw 'Guest store count' }
    if ($Trace.Contains('ordered') -and ($stores -join '/') -cne ($Trace.ordered -join '/')) { throw 'Guest store order' }
    if ($Trace.Contains('once')) {
        foreach ($key in $Trace.once) { if ($loads[$key] -ne 1) { throw "Expected one read of $key" } }
    }
}
function Confirm-TrialReply([string] $File,$Case) {
    $fileReader = [IO.BinaryReader]::new([IO.File]::OpenRead($File))
    try {
        $n = $fileReader.ReadUInt64()
        if ($n -gt 256) { throw 'Guest response arity' }
        $items = for ($i=0; $i -lt $n; ++$i) {
            $type = $fileReader.ReadUInt64()
            $lo = $fileReader.ReadUInt64()
            $hi = $fileReader.ReadUInt64()
            if ($type -eq 6 -and $hi -eq 0) { "$lo" }
            elseif ($type -eq 1 -and $hi -eq 0 -and $lo -le 1) { if ($lo -eq 1) { '+' } else { '-' } }
            elseif ($type -eq 3 -and $hi -eq 0 -and $lo -le 255) { "[u8 $lo]" }
            elseif ($type -eq 7) { "[u128 $lo $hi]" }
            else { throw "Unexpected guest result type $type bits $lo $hi" }
        }
        if ($Case.expected -ceq 'denied') {
            if (($items -join ' ') -cnotmatch '^\[u8 [1-9][0-9]*\] [0-9]+ [0-9]+$') { throw 'Driver accepted a negative case' }
        } elseif (($items -join ' ') -cne $Case.expected) { throw "Expected '$($Case.expected)', received '$($items -join ' ')'" }
        Confirm-TrialAccesses $fileReader $Case.trace
        foreach ($region in $Case.regions) {
            if ($region.writable) { Confirm-TrialRegion $fileReader $region }
        }
        $completed = $fileReader.ReadUInt64()
        if (!$completed -or $fileReader.BaseStream.Position -ne $fileReader.BaseStream.Length) { throw 'Guest reply framing' }
        $Case.completed = $completed
    } finally { $fileReader.Dispose() }
}
function Invoke-Trials([string] $Group) {
    if (!$trials.Count) { throw "Empty group $Group" }
    $path = "guest-$Group.trc"
    $folder = "guest-$Group"
    $rows = @($trials | ForEach-Object { $_.text }) -join [char]10
    Write-Record "$scope/$path" "!1 (format trame.trials/1 calls [$rows])"
    Start-Stage $folder $interpreter @('trials','compiler.trc',$path,$folder)
    if (@(Get-ChildItem -LiteralPath "$scope/$folder" -Force).Count -ne $trials.Count) { throw 'Guest result count' }
    for ($j=0; $j -lt $trials.Count; ++$j) {
        $record = $trials[$j]
        Invoke-Group "$Group-$j-$($record.name)" { Confirm-TrialReply "$scope/$folder/$j.bin" $record }
    }
}

function Test-ProducerMemory {
    $trials = [Collections.Generic.List[object]]::new()
    foreach ($row in @(@('0','+ 1 0'),@('00042','- 1 0'),@(' 42]','+ 3 42'),
        @('18446744073709551615','+ 20 18446744073709551615'),@('18446744073709551616','- 19 0'),
        @('12x','- 2 0'),@('name','- 4 0'),@('','- 0 0'))) {
        $raw = $utf8.GetBytes($row[0])
        Add-Trial wire_nat "[ptr 0 0] $($raw.Length) 0" $row[1] @((New-TrialInput $raw 1))
    }
    $v = [uint64]::Parse('ff000123456789ab',[Globalization.NumberStyles]::HexNumber)
    $pattern = (Get-WordBytes @($v,0))
    foreach ($len in 0,1,3,4,8,9,16) {
        $end = 3+$len
        foreach ($cap in 0,($end-1),$end) {
            $written = @{}
            if ($len -and $cap -eq $end) { $written[3] = $pattern[0..($len-1)] }
            Add-Trial xnum "[ptr 0 0] $cap 3 $v $len" "$end" @((New-TrialRegion 24 1 -Exact -Written $written))
        }
    }
    foreach ($row in @(@(3,20,20),@(7,8,8),@(8,24,24),@(3,20,19),@(9,9,9),@(9,5,5))) {
        $a,$b,$cap = $row
        $written = @{}
        if ($a -lt $b -and $b -le $cap) { $written[$a] = [byte[]]::new($b-$a) }
        $trace = if ($a -eq 3 -and $cap -eq 20) { @{length=10;index=5;event='4 0 8 8 0 0'} }
        Add-Trial xzero "[ptr 0 0] $cap $a $b" '' @((New-TrialRegion 32 -Exact -Written $written)) -Trace $trace
    }
    $m = [uint64]::MaxValue
    $code = New-TrialWords @(17,8,$m,7,5,9,0)
    foreach ($cap in 0,104,154) {
        foreach ($row in @(@(0,0,100,114,'498b8610000000498b9618000000'),@(1,1,114,134,'48b9ff0000000000000049b80000000000000000'),
                           @(2,3,134,154,'49b9050000000000000049ba0900000000000000'))) {
            $reg,$i,$start,$end,$hex = $row
            $trace = if (!$cap) { @{length=1;once=@("0 $($i*8) 8")} }
            $written = @{}
            if ($cap -ge $end) { $written[$start]=[Convert]::FromHexString($hex) }
            elseif ($cap -eq 104 -and !$reg) { $written[$start]=[Convert]::FromHexString('498b86') }
            $dst = New-TrialRegion 160 1 -Exact -Written $written
            Add-Trial xoperand "[ptr 1 0] $cap $start [ptr 0 0] $i $reg" "$end" @($code,$dst) -Trace $trace
        }
    }
    Add-Trial xstage '[ptr 1 0] 0 100 [ptr 0 0] 0' '196 3' @($code,(New-TrialRegion 160 1 -Exact))
    foreach ($row in @(@(@(),0,@{}),@(@(7,0),0,@{}),@(@(1,2,0),0,@{}),@(@(8,255,0),0,@{}),
        @(@(17,0),0,@{}),@(@(16),0,@{0=6}),@(@(16,8,$m,7,2,3,0),7,@{0=6;1=8;3=7}),
        @((@(16)*256+@(0)),257,@{}),@((@(16)*257+@(0)),0,@{}))) {
        $raw,$end,$saved = $row
        $n = $raw.Length
        if ($n -gt 256) { for ($i=0; $i -lt $n-1; ++$i) { $saved[$i] = 6 } }
        $seed = @{0=(Get-WordBytes $n);((64+5*$n)*8)=(Get-WordBytes 6)}
        $written = @{}
        $indices = @($saved.Keys | Sort-Object)
        $ordered = foreach ($i in $indices) {
            $at = (64+6*$n+$i)*8
            $written[$at] = Get-WordBytes $saved[$i]
            "1 $at 8 $($saved[$i]) 0"
        }
        $once = @($indices | ForEach-Object { "0 $($_*8) 8" })
        $scratch = New-TrialRegion 14960 8 $seed -Exact -Written $written
        $mem = @((New-TrialWords $raw),$scratch)
        Add-Trial nvalues "[ptr 0 0] $n [ptr 1 0] 1 0" "$end" $mem -Trace @{ordered=@($ordered);once=$once}
        if ($end -eq 7) {
            Add-Trial nvalue '[ptr 0 0] 7 [ptr 1 0] 1 1' '3' @($mem[0],(New-TrialRegion 14960 8 ($seed+$written) -Exact))
            Add-Trial nadvance '[ptr 0 0] 3' '6' @($mem[0])
        }
    }
    $code = New-TrialWords @(1,16,7,5,6,0,6,7,0,6,0)
    $seed = @{0=(Get-WordBytes 11);16=(Get-WordBytes 2);696=(Get-WordBytes 3)}
    Add-Trial edge_sig '[ptr 0 0] [ptr 1 0] 2 0' '-' @($code,(New-TrialRegion 1152 8 $seed.Clone() -Exact))
    $seed[608] = Get-WordBytes 6
    $seed[1048] = Get-WordBytes 6
    Add-Trial value_sig '[ptr 0 0] [ptr 1 0] 9 1' '-' @($code,(New-TrialRegion 1152 8 $seed.Clone() -Exact))
    $seed[1056] = Get-WordBytes 7
    $mem = @($code,(New-TrialRegion 1152 8 $seed -Exact))
    Add-Trial edge_sig '[ptr 0 0] [ptr 1 0] 3 0' '+' $mem
    foreach ($row in @(@(8,5,'+'),@(6,5,'-'),@(6,2,'-'),@(7,2,'+'))) {
        Add-Trial value_sig "[ptr 0 0] [ptr 1 0] $($row[0]) $($row[1])" $row[2] $mem
    }
    Add-Trial arg_type '[ptr 0 0] [ptr 1 0] 2' '7 5' $mem
    Invoke-Trials 'operands'
}

# Word indexes below use the compiler's scratch and map layout, not byte offsets.
function New-TrialTable([int] $Count,[hashtable] $Initial,[hashtable] $Expected=@{},[switch] $ReadOnly) {
    $seed = @{}
    $written = @{}
    foreach ($k in $Initial.Keys) { $seed[8*$k] = Get-WordBytes $Initial[$k] }
    if ($ReadOnly) {
        if ($Expected.Count) { throw 'Read-only trial cannot have expected stores' }
        return New-TrialRegion (8*$Count) 8 $seed
    }
    foreach ($k in $Expected.Keys) { $written[8*$k] = Get-WordBytes $Expected[$k] }
    New-TrialRegion (8*$Count) 8 $seed -Exact -Written $written
}
function Test-ProducerDecode {
    $trials = [Collections.Generic.List[object]]::new()
    foreach ($row in @(@(@(),0,0),@(@(0),0,1),@(@(6,0),1,2),@(@(13,0),0,0),@(@(12),0,0),
        @((@(6)*256+@(0)),0,257),@((@(6)*257+@(0)),0,0))) {
        $raw,$start,$end = $row
        Add-Trial ntypes "[ptr 0 0] $($raw.Length) $start" "$end" @((New-TrialWords $raw))
    }
    $hole = New-TrialRegion 0 -Exact
    Add-Trial same_sig '[ptr 0 0] 0 0' '+' @((New-TrialWords @(0))) -Trace @{length=0}
    Add-Trial value_sig '[ptr 0 0] [ptr 1 0] 0 1' '-' @((New-TrialWords @(16,0)),$hole)
    Add-Trial nbind '[ptr 0 0] [ptr 1 0] 4 5 6' '4' @($hole,$hole)
    Add-Trial nvalue_tag '[ptr 0 0] 10 [ptr 1 0] 2 4 17' '5' @(
        ($hole),(New-TrialTable 129 @{115=8} @{128=8})) -Trace @{length=2;once=@('1 920 8');ordered=@('1 1024 8 8 0')}
    # Referencing a result of the current instruction is invalid. The prefix effects
    # (including already decoded operands) and result bindings must still be exact.
    Add-Trial nstep '[ptr 0 0] 6 [ptr 1 0] 1 0 8' '0 3' @(
        (New-TrialWords @(8,1,2,0,17,0)),(New-TrialTable 125 @{0=6} @{95=@(1,2);118=4;124=0})) -Trace @{
            ordered=@('1 760 8 1 0','1 768 8 2 0','1 944 8 4 0','1 992 8 0 0')}
    Add-Trial nstep '[ptr 0 0] 7 [ptr 1 0] 1 0 8' '0 3' @(
        (New-TrialWords @(8,1,2,0,16,17,0)),(New-TrialTable 135 @{0=7;99=3} @{110=3;100=@(1,2);127=4;134=0})) -Trace @{
            ordered=@('1 880 8 3 0','1 800 8 1 0','1 808 8 2 0','1 1016 8 4 0','1 1072 8 0 0')}
    Add-Trial nstep '[ptr 0 0] 6 [ptr 1 0] 1 0 8' '6 2' @(
        (New-TrialWords @(8,6,0,16,16,0)),(New-TrialTable 125 @{0=6;94=6} @{95=6;103=@(6,6);118=3;124=0}))
    Add-Trial ins_sig '[ptr 0 0] 6 [ptr 1 0] 0' '+' @(
        (New-TrialWords @(8,6,0,16,16,0)),(New-TrialTable 119 @{0=6;103=@(6,6);118=3}))
    Add-Trial ins_sig '[ptr 0 0] 6 [ptr 1 0] 0' '-' @(
        (New-TrialWords @(8,6,6,0,16,0)),(New-TrialTable 119 @{118=4}))
    Add-Trial ins_sig '[ptr 0 0] 8 [ptr 1 0] 0' '-' @(
        (New-TrialWords @(26,6,0,16,17,18,19,0)),(New-TrialTable 137 @{0=8;115=@(1,6,6);136=3}))
    foreach ($pc in 1,2) {
        $head = @{68=1;72=0;76=1}
        $code = New-TrialWords @(2,0,3,0)
        if ($pc -eq 1) {
            Add-Trial nblock '[ptr 0 0] 4 [ptr 1 0] [ptr 2 0] 2 0 0 0 1' '[u8 71] 2 0' @(
                $code,(New-TrialTable 107 @{0=4} $head),(New-TrialTable 13 @{8=$pc}))
        } else {
            Add-Trial nblock '[ptr 0 0] 4 [ptr 1 0] [ptr 2 0] 2 0 0 0 1' '[u8 0] 4 2' @(
                $code,(New-TrialTable 107 @{0=4} ($head+@{94=0;98=0;102=3;106=0})),(New-TrialTable 13 @{8=$pc} @{12=3}))
        }
    }
    foreach ($row in @('8 0 6 6 0 6 +','15 0 1 1 0 1 -','16 0 6 3 0 6 +','17 0 7 6 0 7 -',
            '18 0 7 3 0 7 -','18 0 8 3 0 8 +','19 0 1 1 0 1 +','20 0 1 0 0 1 +','20 0 1 1 0 1 -',
            '22 0 2 2 0 2 -','23 0 2 2 0 1 -','24 0 2 2 0 1 +','25 0 1 1 0 1 -','26 0 1 2 2 2 +',
            '27 0 2 12 0 2 +','28 0 2 0 0 6 +','29 3 6 0 0 3 +','30 3 6 0 0 3 -','30 8 3 0 0 8 +',
            '31 2 2 0 0 2 -','31 7 2 0 0 7 +','32 5 2 5 0 0 +','32 5 2 5 0 5 -')) {
        Add-Trial simple_sig $row.Substring(0,$row.Length-2) $row.Substring($row.Length-1)
    }
    Invoke-Trials 'decoder'
}
function Test-ProducerSizing {
    $trials = [Collections.Generic.List[object]]::new()
    foreach ($row in @(@('xstart','1234',14),@('xguard','0',0),@('xguard','1',17),@('xcommit','2',19),
            @('xsave','7 +',14),@('xsave','9 -',14),@('xcopy','0',0),@('xcopy','256',31))) {
        $name,$values,$n = $row
        Add-Trial $name "[ptr 0 0] 0 11 $values" "$(11+$n)" @((New-TrialRegion 0 -Exact)) -Trace @{length=0}
        Add-Trial $name "[ptr 0 0] $n 0 $values" "$n" @((New-TrialRegion $n 1 -Full)) -Trace @{stores=$n}
    }
    $zero = New-TrialRegion 0 -Exact
    foreach ($row in @(@(33,@(0),67),@(3,@(0),32),@(3,@(16,0),91),@(33,@(16,0),126))) {
        $op,$argsList,$size = $row
        $code = New-TrialWords (@($op)+$argsList)
        $n = 1+$argsList.Length
        $table = New-TrialTable (65+9*$n) @{0=$n;(64+9*$n)=1}
        $trace = @{stores=0;once=@('1 8 8')}
        Add-Trial xtransfer "[ptr 0 0] 0 0 [ptr 1 0] [ptr 2 0] [ptr 3 0] 0 $op" "$size 0" @($zero,$code,$table,$zero) -Trace $trace
    }
    $hi = [uint64]::Parse('0123456789abcdef',[Globalization.NumberStyles]::HexNumber)
    $lo = [uint64]::Parse('fedcba9876543210',[Globalization.NumberStyles]::HexNumber)
    foreach ($cap in 0,17,18) {
        $bytes = if ($cap -eq 18) { @{2=(Get-WordBytes @($lo,$hi))} } else { @{} }
        Add-Trial xbytes "[ptr 0 0] $cap 2 [u128 $lo $hi] 16" '18' @((New-TrialRegion 20 1 -Exact -Written $bytes))
    }
    Invoke-Trials 'sizing'
}

function Get-TrialSpan([int] $Start,[int] $End) {
    ([uint64]$End -shl 32) -bor [uint64]$Start
}
function Test-ProducerStreams {
    $trials = [Collections.Generic.List[object]]::new()
    # Both padding thresholds, unaligned input, and carry into a further block.
    foreach ($n in 0,1,3,55,56,63,64,65,119,120,127,128,129) {
        $raw = [byte[]]::new($n)
        for ($i=0; $i -lt $n; ++$i) { $raw[$i]=($i*73+101) -band 255 }
        $digest = [Security.Cryptography.SHA256]::HashData($raw)
        $expected = $utf8.GetBytes([Convert]::ToHexString($digest).ToLowerInvariant())
        $inputBlock = New-TrialRegion ($n+1) 1 @{1=$raw}
        $dst = New-TrialRegion 66 1 -Exact -Written @{1=$expected}
        Add-Trial sha256_hex "[ptr 0 1] $n [ptr 1 0] 136 [ptr 2 1] 64" '[u8 0] 64' @(
            $inputBlock,(New-TrialRegion 1088 -Mutable),$dst)
        if ($n -eq 64) {
            $head = for ($i=0; $i -lt 8; ++$i) { [Convert]::ToUInt64([Convert]::ToHexString($digest,4*$i,4),16) }
            $loads = @(0..7 | ForEach-Object { "0 $($_*8) 8" })
            Add-Trial sh_hex '[ptr 0 0] [ptr 1 1]' '' @((New-TrialWords $head),$dst) -Trace @{length=72;stores=64;once=$loads}
        }
    }
    $hole = New-TrialRegion 0 -Exact
    foreach ($row in @(@(135,64),@(136,63))) {
        Add-Trial sha256_hex "[ptr 0 0] 0 [ptr 1 0] $($row[0]) [ptr 2 0] $($row[1])" '[u8 78] 0' @($hole,$hole,$hole)
    }
    $lf = [char]10
    $tab = [char]9
    foreach ($row in @(@("F$($tab)x$lf$($lf)B$($tab)a$($lf)S$($tab)27$($tab)b$lf",27,0),
            @("S$($tab)7$($tab)no-lf",7,1),@("S$($tab)42x$tab$lf",0,0),
            @("S$($tab)5242891$tab$lf",0,0),@('B',0,0),@('',0,0))) {
        $bytes = $utf8.GetBytes($row[0])
        $n = $bytes.Length
        Add-Trial row_pc "[ptr 0 0] $n 0" "$($row[1]) $($n+$row[2])" @((New-TrialInput $bytes 1))
        Add-Trial row_end "[ptr 0 0] $n $n" "$($n+1)" @((New-TrialInput $bytes 1)) -Trace @{length=0}
    }
    $src = New-TrialInput $utf8.GetBytes('  [a [b]]') 1
    $dst = New-TrialTable 12 @{} @{8=@(27,4,91,98)}
    Add-Trial map_site_cached '[ptr 0 0] 9 4 90 1 9 2 [ptr 1 0] 8 27' '+' @($src,$dst)
    foreach ($row in @('1 8 2','3 9 2','1 9 3')) {
        Add-Trial map_site_cached "[ptr 0 0] 9 4 90 $row [ptr 1 0] 8 27" '-' @($src,$hole) -Trace @{stores=0}
    }
    Add-Trial map_site '[ptr 0 0] 9 [ptr 1 0] 4 2 [ptr 2 0] 8 27' '+' @(
        $src,(New-TrialTable 8 @{4=@(4,90,98,1)}),$dst)
    $prefix = New-TrialInput $utf8.GetBytes('ABCd') 1
    foreach ($row in @(@('ABCd',4,'+','+'),@('ABcD',2,'-','+'),@('ABCx',3,'-','-'),@('ZBCd',0,'-','-'))) {
        $mem = @($prefix,(New-TrialInput $utf8.GetBytes($row[0]) 1))
        Add-Trial byte_equal '[ptr 0 0] [ptr 1 0] 4' $row[2] $mem
        Add-Trial first_change '[ptr 0 0] 4 [ptr 1 0] 4' "$($row[1])" $mem
        Add-Trial bundle_fold '[ptr 0 0] [ptr 1 0] 4' $row[3] $mem
    }
    Add-Trial first_change '[ptr 0 0] 4 [ptr 1 0] 2' '2' @($prefix,(New-TrialInput $utf8.GetBytes('AB') 1))
    Add-Trial byte_equal '[ptr 0 0] [ptr 1 0] 0' '+' @($hole,$hole)
    $hash = 'a'*64
    foreach ($row in @(@("[[x '$hash']",1,'[u8 0] 71 2 3 5'),@("][x '$hash']",1,'[u8 4] 1 0 0 0'),
            @("] [x '$hash']",1,'[u8 0] 72 3 4 6'),@('])',0,'[u8 1] 0 0 0 0'),@(']) x',0,'[u8 4] 1 0 0 0'))) {
        $bytes = $utf8.GetBytes($row[0])
        Add-Trial module_row "[ptr 0 0] $($bytes.Length) $($row[1])" $row[2] @((New-TrialInput $bytes 1))
    }
    foreach ($row in @(@('con', '-'),@('AUX.trame','-'),@('coM9.more','-'),@('LPT0','-'),@('com10','+'),
            @('abc.con','+'),@('.h','-'),@('a.','-'),@('a..x','-'),@('a-b_0.trame','+'),@('a:b','-'),@('','-'))) {
        $bytes = $utf8.GetBytes($row[0])
        Add-Trial path_leaf "[ptr 0 0] 0 $($bytes.Length)" $row[1] @((New-TrialInput $bytes 1))
    }
    Invoke-Trials 'streams'
}

function Test-ProducerArguments {
    $trials = [Collections.Generic.List[object]]::new()
    $wide = [Text.Encoding]::Unicode
    foreach ($row in @(@('x','[u8 0] 0 1 1'),@('  "α β" q','[u8 0] 3 6 7'),
        @(' "z"','[u8 0] 2 3 4'),@('','[u8 1] 0 0 0'),@('""','[u8 2] 0 0 0'),
        @('"x"y','[u8 2] 0 0 0'),@('"x','[u8 2] 0 0 0'),@('x"','[u8 2] 0 0 0'),
        @(('q'*1900),'[u8 0] 0 1900 1900'),@(('q'*1901),'[u8 2] 0 0 0'))) {
        Add-Trial command_arg '[ptr 0 0] 0' $row[1] @((New-TrialInput $wide.GetBytes($row[0]+[char]0) 2))
    }
    foreach ($n in 12,13) {
        $line = $wide.GetBytes(('x '*$n)+[char]0)
        $ranges = foreach ($i in 0..11) { Get-TrialSpan (2*$i) (2*$i+1) }
        $block = New-TrialRegion (65536+$line.Length) 8 @{65536=$line} -Exact -Written @{256=(Get-WordBytes $ranges)}
        $expected = if ($n -eq 12) { '12' } else { '0' }
        Add-Trial command_spans '[ptr 0 0]' $expected @($block) -Trace @{stores=12}
    }
    $line = $wide.GetBytes('  a/b\c')
    $ctl = New-TrialRegion (65536+$line.Length) 8 @{65536=$line;256=(Get-WordBytes (Get-TrialSpan 2 7))} -Exact
    foreach ($parent in '+','-') {
        $len = if ($parent -eq '+') { 4 } else { 5 }
        $bytes = $wide.GetBytes('a/b\c'.Substring(0,$len)+[char]0)
        Add-Trial path_copy "[ptr 0 0] [ptr 1 0] 0 $parent" "$len" @(
            $ctl,(New-TrialRegion 12 2 -Exact -Written @{0=$bytes})) -Trace @{stores=6}
    }
    Add-Trial wide_string '[ptr 0 0] 1 [u128 6513249 0]' '4' @(
        (New-TrialRegion 12 2 -Exact -Written @{2=$wide.GetBytes('abc'+[char]0)}))
    foreach ($row in @(@('abc','[u128 6513249 0]'),@('é','[u128 0 0]'),@(('a'*17),'[u128 0 0]'))) {
        $line = $wide.GetBytes($row[0])
        $ctl = New-TrialRegion (65536+$line.Length) 8 @{65536=$line;256=(Get-WordBytes (Get-TrialSpan 0 $row[0].Length))} -Exact
        Add-Trial command_key '[ptr 0 0] 0' $row[1] @($ctl)
    }
    foreach ($row in @(@('c:\\x.EXE','+'),@('C:\\a b\\ä.Exe','+'),@('x:\\x.\u{65}Xe','+'),@('x:\\x.exť','-'),
            @('x:\\foo.\\x.exe','-'),@('x:\\a \\\\x.exe','-'),@('C:/x.exe','-'),@('q:','-'),@('c:\\x.exe.','-'))) {
        $bytes = $utf8.GetBytes($row[0])
        Add-Trial cl_service_path "[ptr 0 0] $(Get-TrialSpan 0 $bytes.Length)" $row[1] @((New-TrialInput $bytes 1))
    }
    Invoke-Trials 'arguments'
}

function Test-ProducerTokens {
    $trials = [Collections.Generic.List[object]]::new()
    foreach ($row in @(@('zA_0;','+ 4'),@('(', '+ 1'),@("''",'+ 2'),@('abcé','+ 5'),@('','- 0'),
            @('abc[','- 3'),@('d]','- 1'),@('\','- 0'),@('^^~','+ 3'),@(('a'+[char]127),'- 1'))) {
        $raw = $utf8.GetBytes($row[0])
        Add-Trial r2_end "[ptr 0 0] $($raw.Length) 0" $row[1] @((New-TrialInput $raw 1))
    }
    foreach ($row in @(@([byte[]]@(97,195),'- 1'),@([byte[]]@(255),'- 0'))) {
        Add-Trial r2_end "[ptr 0 0] $($row[0].Length) 0" $row[1] @((New-TrialInput $row[0] 1))
    }
    foreach ($row in @(@('','-'),@('_','+'),@('4a','-'),@('a4','+'),@('a\u{34}','+'),@('aé','-'),
            @(('x'*63+'\u{78}'),'+'),@(('x'*65),'-'))) {
        $raw = $utf8.GetBytes($row[0])
        Add-Trial r2_identifier "[ptr 0 0] 0 $($raw.Length)" $row[1] @((New-TrialInput $raw 1))
    }
    foreach ($row in @(@('a\u{62}c','[u128 6513249 0]'),@('é','[u128 0 0]'),
            @('1234567812345678','[u128 4050765991979987505 4050765991979987505]'),@(('a'*17),'[u128 0 0]'))) {
        $raw = $utf8.GetBytes($row[0])
        Add-Trial wire_text "[ptr 0 0] 0 $($raw.Length)" $row[1] @((New-TrialInput $raw 1))
    }
    foreach ($row in @(@('1f','- 31'),@('A','- 0'),@('0123456789abcde\u{66}','+ 81985529216486895'),
            @('ffffffffffffffff','+ 18446744073709551615'),@(('f'*17),'- 0'),@('fê','- 0'))) {
        $raw = $utf8.GetBytes($row[0])
        Add-Trial wire_hex "[ptr 0 0] 0 $($raw.Length)" $row[1] @((New-TrialInput $raw 1))
    }
    foreach ($row in @(@('80000000','9223372036854775818'),@('FffffFfF','18446744069414584330'),@('0','10'),
            @('0x1','0'),@('123456789','0'),@('\u{61}','42949672970'),@('','0'))) {
        $raw = $utf8.GetBytes($row[0])
        Add-Trial k_hex '[ptr 0 0] [ptr 1 0] 1' $row[1] @(
            (New-TrialInput $raw 1),(New-TrialTable 3 @{1=@(5,(Get-TrialSpan 0 $raw.Length))}))
    }
    # The value header of the hit is outside the read grant.
    $key = Get-TrialSpan 0 1
    $src = New-TrialInput $utf8.GetBytes('a') 1
    $tree = New-TrialTable 7 @{1=1795;3=@(1285,$key)}
    Add-Trial r2_find '[ptr 0 0] [ptr 1 0] 1 [u128 97 0]' '5' @($src,$tree)
    Add-Trial r2_find '[ptr 0 0] [ptr 1 0] 1 [u128 0 0]' '5' @($src,(New-TrialTable 7 @{1=1795;3=1282}))
    Invoke-Trials 'tokens'
}
function Test-ProducerBindings {
    $trials = [Collections.Generic.List[object]]::new()
    $src = New-TrialInput $utf8.GetBytes('cba\u{61}') 1
    $c = Get-TrialSpan 0 1
    $b = Get-TrialSpan 1 2
    $a = Get-TrialSpan 2 3
    $also = Get-TrialSpan 3 9
    $hidden = ([uint64]1 -shl 63) -bor $a
    Add-Trial span_order "[ptr 0 0] $a [ptr 0 0] $also" '0' @($src)
    Add-Trial span_order "[ptr 0 0] $b [ptr 0 0] $also" '2' @($src)
    Add-Trial k_name_equal "[ptr 0 0] $hidden $also" '-' @($src) -Trace @{length=0}
    Add-Trial k_name_equal "[ptr 0 0] $also $a" '+' @($src)
    $block = @{0=2;8=@($b,1,$a,10)}
    Add-Trial k_rebind "[ptr 0 0] [ptr 1 0] $also 266" '+' @($src,(New-TrialTable 12 $block @{11=266}))
    Add-Trial k_rebind "[ptr 0 0] [ptr 1 0] $b 266" '-' @($src,(New-TrialTable 12 $block))
    Add-Trial k_rebind "[ptr 0 0] [ptr 1 0] $also 266" '-' @(
        $src,(New-TrialTable 12 @{0=2;8=$a;10=$hidden})) -Trace @{stores=0}
    $left = New-TrialTable 14 @{0=3;8=@($c,1,$a,10,$b,1)}
    $right = New-TrialTable 16398 @{4=0} @{4=1;16384=@(3,3,0,0,0);16392=@($a,266,$b,4294967553,$c,8589934849)}
    Add-Trial k_fresh '[ptr 0 0] [ptr 1 0] [ptr 2 0]' '0' @($src,$right,$left)
    $dst = New-TrialTable 16398 @{16385=3;16392=$b;16394=$c;16396=$also}
    Add-Trial k_edge_args '[ptr 0 0] [ptr 1 0] [ptr 2 0] 0 [ptr 3 0] 1' '4' @(
        $src,$dst,(New-TrialTable 12 $block),(New-TrialTable 4 @{0=99} @{1=@(1,0,10)}))
    $names = @{0=3;1=@($c,$a,$b)}
    $table = New-TrialTable 4 $names
    foreach ($row in @(@(0,"2 $a"),@($also,"3 $b"),@($b,"1 $c"),@($c,'0 0'))) {
        Add-Trial g_after "[ptr 0 0] [ptr 1 0] $($row[0])" $row[1] @($src,$table)
    }
    Add-Trial g_find "[ptr 0 0] [ptr 1 0] $also 1 4 2" '5' @($src,(New-TrialTable 6 @{1=$b;5=$a}))
    Add-Trial g_insert "[ptr 0 0] [ptr 1 0] $also 9 1" '-' @($src,$table) -Trace @{stores=0;once=@('1 0 8')}
    Add-Trial g_insert "[ptr 0 0] [ptr 1 0] $a 9 1" '+' @(
        $src,(New-TrialTable 258 @{0=0} @{0=@(1,$a);129=9;257=1}))
    $env = $names+@{129=@(78,79,80);257=@(1,0,1)}
    Add-Trial g_clone '[ptr 0 0] [ptr 1 0]' '' @((New-TrialTable 260 $env),(New-TrialTable 260 @{} $env)) -Trace @{stores=10}
    Add-Trial g_carry '[ptr 0 0] [ptr 1 0]' '' @((New-TrialTable 260 $env),(New-TrialTable 131 @{0=2} @{129=@(78,79)})) -Trace @{
        ordered=@('1 1032 8 78 0','1 1040 8 79 0')}
    Invoke-Trials 'bindings'
}

function Test-ProducerShader {
    $trials = [Collections.Generic.List[object]]::new()
    $hole = New-TrialRegion 0 -Exact
    Add-Trial sp_words '[ptr 0 0] 5 [ptr 1 0] 0' '' @($hole,$hole) -Trace @{length=0}
    $before = @{40=(Get-WordBytes 201);688=(Get-WordBytes 202)}
    $after = @{40=(Get-WordBytes 202);72=(Get-WordBytes 1);804=(Get-DwordBytes 777)}
    Add-Trial sp_words '[ptr 0 0] 5 [ptr 1 0] 3' '' @(
        (New-TrialRegion 808 8 $before -Exact -Written $after),(New-TrialWords @(777,[uint64]::MaxValue,11))) -Trace @{
            once=@('1 0 8','1 8 8','1 16 8','0 40 8','0 688 8')
            ordered=@('0 804 4 777 0','0 40 8 202 0','0 72 8 1 0','0 72 8 1 0')}
    $signatures = @{10=3;16384=5;16452=@(6,1);16520=@(6,2,47,5,7)}
    Add-Trial sp_signature '[ptr 0 0] 6 [ptr 1 0] 2' '47' @(
        (New-TrialTable 16525 $signatures),(New-TrialWords @(5,7))) -Trace @{stores=0}
    # t=2, bits=0. Only the low half of the multiplier survives the left shift.
    $slot = 131072 + [int]((0x7f4a7c15L*2) -shr 14)
    $cache = @{$slot=@((1L -shl 40),((9L -shl 40) + (2L -shl 32)))}
    Add-Trial sp_constant '[ptr 0 0] 2 0' '9' @((New-TrialTable ($slot+2) $cache)) -Trace @{length=2;stores=0}
    Add-Trial sp_flush '[ptr 0 0] 7' '' @((New-TrialTable 88 @{6=@(12582912,12582913);87=12582912} @{9=1})) -Trace @{stores=1}
    Add-Trial sp_flush '[ptr 0 0] 8' '' @((New-TrialTable 89 @{6=12582912;8=16515072;88=16515072} @{6=12582912;8=16515072})) -Trace @{stores=2}
    $v = Get-DwordBytes 12345678
    $before = @{48=(Get-WordBytes @(12582911,12582913));696=(Get-WordBytes 12582912);50331648=$v}
    $after = @{48=(Get-WordBytes @(12582912,12582912));50331644=$v}
    Add-Trial sp_flush '[ptr 0 0] 7' '' @((New-TrialRegion 50331652 8 $before -Exact -Written $after)) -Trace @{
        ordered=@('0 50331644 4 12345678 0','0 48 8 12582912 0','0 56 8 12582912 0')}
    Invoke-Trials 'shader-words'
}

function Test-ProducerSchedule {
    $trials = [Collections.Generic.List[object]]::new()
    $hole = New-TrialRegion 0 -Exact
    Add-Trial us_copy '[ptr 0 0] [ptr 1 0] 0' '' @($hole,$hole) -Trace @{length=0}
    Add-Trial us_copy '[ptr 0 0] [ptr 1 0] 2' '' @(
        (New-TrialWords (1..6)),(New-TrialTable 6 @{} @{0=(1..6)})) -Trace @{
            length=12;index=3;event='4 1 0 8 1 0';stores=6}
    $m = [uint64]::MaxValue
    foreach ($next in 0,6) {
        $dst = New-TrialTable 768 @{} @{765=@(9,$m,42)}
        $want = if ($next) { '- 0 0' } else { '+ 4 256' }
        Add-Trial us_stage '[ptr 0 0] 0 [ptr 1 0] [ptr 2 0] 255' $want @(
            (New-TrialWords @(7,$m,42,$next)),$hole,$dst) -Trace @{
                length=7;once=@('0 0 8','0 24 8');ordered=@('2 6120 8 9 0',"2 6128 8 $m 0",'2 6136 8 42 0')}
    }
    Add-Trial us_stage '[ptr 0 0] 0 [ptr 1 0] [ptr 2 0] 0' '+ 2 1' @(
        (New-TrialWords @(16,0)),(New-TrialWords @(12,7,42)),(New-TrialTable 3 @{} @{0=@(12,7,42)})) -Trace @{once=@('0 0 8')}
    Add-Trial us_load_bytes '[ptr 0 0] 0' '[u128 0 0]' @($hole)
    Add-Trial us_load_bytes '[ptr 0 0] 16' "[u128 42 $m]" @((New-TrialInput (Get-WordBytes @(42,$m)) 1)) -Trace @{
        length=16;index=0;event='3 0 15 1 255 0'}
    Add-Trial us_fill_bytes '[ptr 0 1] 3 [u8 171]' '' @((New-TrialRegion 5 1 -Exact -Written @{1=@(171,171,171)})) -Trace @{
        ordered=@('0 1 1 171 0','0 2 1 171 0','0 3 1 171 0')}
    foreach ($row in @(@('0\u{31}00','+',2,'+ 2','0100'),@('0002','+',2,'- 0','00'),
            @('ffF0','-',2,'- 0','ff'),@('ff0','-',2,'- 0','ff'),@('ff01','-',1,'- 0','ff'),@('ff01','-',2,'+ 2','ff01'))) {
        $s,$marks,$cap,$expected,$hex = $row
        $raw = $utf8.GetBytes($s)
        Add-Trial us_hex_span "[ptr 0 0] 0 $($raw.Length) [ptr 1 0] $cap $marks" $expected @(
            (New-TrialInput $raw 1),(New-TrialRegion $cap 1 -Exact -Written @{0=[Convert]::FromHexString($hex)}))
    }
    $name = Get-TrialSpan 0 1
    $src = New-TrialInput $utf8.GetBytes('x') 1
    $tree = New-TrialTable 11 @{1=@(2817,2,1793,1,1797,$name,2817,1,8589937413,(Get-TrialSpan 2 3))}
    foreach ($row in @(@('y y','+ 0'),@('x y','+ 3'),@('y x','+ 7'),@('x x','- 0'))) {
        Add-Trial us_find "[ptr 0 0] [ptr 1 0] 1 0 [ptr 2 0] $name" $row[1] @((New-TrialInput $utf8.GetBytes($row[0]) 1),$tree,$src)
    }
    Add-Trial us_refers '[ptr 0 0] 2 42' '+' @((New-TrialTable 6 @{0=11;3=12;5=42})) -Trace @{length=3}
    Add-Trial us_refers '[ptr 0 0] 1 42' '-' @((New-TrialTable 3 @{0=11;2=42})) -Trace @{length=1}
    Add-Trial us_stack_clear '[ptr 0 0] [ptr 1 0] 42 0 2' '+' @($hole,(New-TrialTable 18 @{15=2;17=0}))
    Add-Trial us_stack_clear '[ptr 0 0] [ptr 1 0] 42 1 2' '-' @(
        $hole,(New-TrialTable 1839107 @{1839104=@(12,0,42)})) -Trace @{length=2}
    Add-Trial us_ready '[ptr 0 0] [ptr 1 0] [ptr 2 0] 1' '3' @(
        $hole,$hole,(New-TrialTable 1310737 @{1310736=3})) -Trace @{length=1}
    $reg = 1839104
    $mem = @{$reg=(1..9)}
    foreach ($start in 0,1) {
        $dest = 1-$start
        $values = if ($start) { 4..9 } else { 1..6 }
        $layers = if ($start) { 0,1 } else { 1,0 }
        $stores = foreach ($layer in $layers) {
            foreach ($k in 0..2) {
                $i = $layer*3+$k
                "0 $(( $reg + 3*$dest + $i )*8) 8 $($values[$i]) 0"
            }
        }
        $block = New-TrialTable ($reg+9) $mem @{($reg+3*$dest)=$values}
        Add-Trial us_move_regs "[ptr 0 0] $start $dest 2" '' @($block) -Trace @{length=12;ordered=$stores}
    }
    Add-Trial us_move_regs '[ptr 0 0] 1 1 2' '' @($hole) -Trace @{length=0}
    Invoke-Trials 'scheduler'
}

function Test-ProducerDMA {
    # Replies contain the entire writable grant plus its initialization
    # bytes. Keep each group below the 128 MiB transport bound.
    $trials = [Collections.Generic.List[object]]::new()
    $hole = New-TrialRegion 0 -Exact
    $object = @(1,1,0,8,8,0,0,1)
    $loan = @{10=1;18=1;24=0;1183744=$object;1261568=@(2,7,1,4,3,1,0,0,0,1,2,0)}
    $read = New-TrialTable 1261580 $loan -ReadOnly
    # Ignore nonmatching ticket bounds, even if those words are not readable.
    Add-Trial us_excluded '[ptr 0 0] 1 1 0 1' '- 0' @(
        (New-TrialTable 3 @{0=1;2=2} -ReadOnly)) -Trace @{length=2;once=@('0 0 8','0 16 8')}
    foreach ($span in @(@(4,0),@([uint64]::MaxValue,2))) {
        Add-Trial us_excluded '[ptr 0 0] 1 1 0 1' '+ 1' @(
            (New-TrialTable 5 @{0=1;2=1;3=$span} -ReadOnly)) -Trace @{stores=0}
    }
    # The half-open loan [4,7) is exclusive until finish, including
    # after completion or visibility. Refusal must not release object 1.
    foreach ($query in '1 0 4','1 7 1','2 4 1') {
        Add-Trial us_dma_clear "[ptr 0 0] $query" '+' @($read)
    }
    foreach ($query in '1 3 2','1 4 1','1 6 2','1 0 8','1 0 0','1 18446744073709551615 1') {
        Add-Trial us_dma_clear "[ptr 0 0] $query" '-' @($read)
    }
    Add-Trial us_retire '[ptr 0 0] 1 1' '-' @($read) -Trace @{stores=0}
    $pool = $loan.Clone()
    $pool[1183744] = @(1,4,0,8,8,2,0,1)
    foreach ($bytes in 8,7) {
        $pool[4138] = $bytes
        Add-Trial us_free '[ptr 0 0] 1 1 0 2' '-' @((New-TrialTable 1261580 $pool -ReadOnly)) -Trace @{stores=0}
    }
    Add-Trial us_dma_clear '[ptr 0 0] 1 4 1' '+' @((New-TrialTable 1261580 @{18=1;1261568=0} -ReadOnly))
    Add-Trial us_dma_clear '[ptr 0 0] 1 0 1' '-' @((New-TrialTable 19 @{18=4097} -ReadOnly)) -Trace @{length=1}
    Add-Trial us_receive '[ptr 0 0] 1 5 7 [ptr 1 0] [ptr 2 0]' '-' @(
        (New-TrialTable 19 @{18=4097} -ReadOnly),(New-TrialWords @(0,1)),$hole)
    # Even sufficient rights cannot override a loan. Refuse before
    # touching the permission workspace, object bytes or result slots.
    $full = [uint64]::Parse('9223372036854775808')
    $owned = $loan.Clone()
    $owned[24] = 1
    $owned[3674112] = @(1,1,0,8,0,$full)
    $scratch = @{2625536=@(0,8,0,$full)}
    $blocked = New-TrialTable 3674118 $owned -ReadOnly
    foreach ($write in '+','-') {
        Add-Trial us_access_op "[ptr 0 0] 1 1 4 1 [ptr 1 0] [ptr 2 0] $write" '-' @(
            $blocked,$hole,$hole) -Trace @{stores=0}
    }
    $values = New-TrialWords @(12,3,1,7,2,0)
    foreach ($direction in 0,1) {
        Add-Trial us_submit "[ptr 0 0] 1 5 7 $direction [ptr 1 0] [ptr 2 0] 7" '-' @(
            $blocked,$values,$hole) -Trace @{stores=0}
    }
    foreach ($pair in @(@(4096,1),@(0,2))) {
        Add-Trial us_submit "[ptr 0 0] 1 5 7 $($pair[1]) [ptr 1 0] [ptr 2 0] 7" '-' @(
            (New-TrialTable 19 @{18=$pair[0]} -ReadOnly),$values,$hole) -Trace @{stores=0}
    }
    $broken = @{10=1;18=1;1261570=@([uint64]::MaxValue,0,8)}
    Add-Trial us_receive '[ptr 0 0] 1 5 7 [ptr 1 0] [ptr 2 0]' '-' @(
        (New-TrialTable 1261573 $broken -ReadOnly),(New-TrialWords @(0,1)),$hole) -Trace @{stores=0}
    Invoke-Group 'dma-guard' { Invoke-Trials 'dma-guard' }
    $trials.Clear()

    # A noncanonical Boolean cannot reach its destination register.
    $badBit = $owned.Clone()
    $badBit[18] = 0
    $badBit[5246976] = 2
    $badBit[6817792] = 1
    Add-Trial us_access_op '[ptr 0 0] 1 1 0 11 [ptr 1 0] [ptr 2 0] -' '-' @(
        (New-TrialTable 6817793 $badBit $scratch),$hole,$hole)
    Invoke-Group 'dma-boolean' { Invoke-Trials 'dma-boolean' }
    $trials.Clear()

    # A missing full share cannot retire the object or complete a ticket.
    $bare = @{10=1;18=0;24=0;1183744=$object}
    $gap = @{2625536=@(0,8,0,0)}
    Add-Trial us_retire '[ptr 0 0] 1 1' '-' @((New-TrialTable 2625540 $bare $gap))
    $visible = $bare.Clone()
    $visible[18] = 1
    $visible[1261568] = @(3,7,1,0,8,1,0,8,0,1,2,4)
    Add-Trial us_receive '[ptr 0 0] 1 5 7 [ptr 1 0] [ptr 2 0]' '-' @(
        (New-TrialTable 2625540 $visible $gap),(New-TrialWords @(0,1)),$hole)
    Invoke-Group 'dma-missing' { Invoke-Trials 'dma-missing' }
    $trials.Clear()

    # Reject an overflowing credit before debiting its sender. A transfer
    # to the same holder must still prove that it owns the requested share.
    $both = $bare.Clone()
    $both[24] = 2
    $both[3674112] = @(1,1,0,8,0,$full,2,1,0,8,0,$full)
    Add-Trial us_grant "[ptr 0 0] 1 2 1 0 8 [u128 0 $full] 1" '-' @((New-TrialTable 3674124 $both $scratch))
    Add-Trial us_grant "[ptr 0 0] 1 1 1 0 8 [u128 0 $full] 0" '-' @((New-TrialTable 2625540 $bare $gap))
    Invoke-Group 'dma-credit' { Invoke-Trials 'dma-credit' }
    $trials.Clear()

    # Compare complete scratch and persistent tables for both commit
    # and refusal without relying on the caller's final publication.
    $free = $owned.Clone()
    $free[18] = 0
    $free[1183744] = $pool[1183744]
    $free[4138] = 12
    $release = @{24=0;4138=4;1183744=0;1183751=0;2625536=@(0,8,0,0)}
    Add-Trial us_free '[ptr 0 0] 1 1 0 2' '+' @((New-TrialTable 3674118 $free $release))
    $moved = @{1183751=2;2625536=@(0,8,0,$full);3674112=@(2,1,0,8,0,$full)}
    Add-Trial us_grant "[ptr 0 0] 1 2 1 0 8 [u128 0 $full] 1" '+' @(
        (New-TrialTable 3674118 $free $moved))
    Invoke-Group 'dma-commit' { Invoke-Trials 'dma-commit' }
    $trials.Clear()

    $half = [uint64]::Parse('4611686018427387904')
    Add-Trial us_adjust "[ptr 0 0] 1 1 0 8 [u128 0 $half] - 262144" '-' @(
        (New-TrialTable 3674118 $free @{2625536=@(0,8,0,$half)}))
    Invoke-Trials 'dma-capacity'
}

function Test-ProducerUM16 {
    $trials = [Collections.Generic.List[object]]::new()
    foreach ($row in @('2 123 77 0 123','3 65535 1 4 0','4 0 1 1 65535','5 19 19 6 1',
        '5 65535 0 0 0','6 0 65535 0 0','6 65535 65535 15 1','7 10 5 1 0','8 10 15 3 5',
        '9 10 5 2 15','10 65535 1 15 1','10 321 0 0 321','11 3 9 15 32768','11 9 0 0 9',
        '12 65535 65535 6 1','13 65535 1 0 0','13 0 1 2 1','13 5 5 2 0')) {
        $split = $row.LastIndexOf(' ')
        Add-Trial um_alu $row.Substring(0,$split) $row.Substring($split+1)
    }
    # Even a branch to its fallthrough has two distinct logical observations.
    $image = New-TrialInput @(16,0,1,0,18,0,0,0) 4
    foreach ($k in 0,65535) {
        $v = if ($k) { [uint64]281474976710655 } else { [uint64]0 }
        $taken = if ($k) { 0 } else { 1 }
        $regs = @($k)+(@(0)*15)
        $dest = New-TrialTable 16 @{} @{0=$regs}
        Add-Trial um_run "[ptr 0 0] [ptr 1 0] $k" "$v 2 3 $taken" @($image,$dest)
        $raw = [byte[]]$(if ($k) { @(255)*8 } else { @(0)*8 })
        $bytes = $raw + @(2,0,(2-$taken),1,4)
        Add-Trial observe_write "[ptr 0 0] [ptr 1 0] 1 $k $v 2 3 $taken" '14' @(
            $image,(New-TrialRegion 15 1 -Exact -Written @{1=$bytes})) -Trace @{stores=13}
    }
    $jump = New-TrialInput @(17,0,2,0,18,1,0,1,18,0,1,1) 4
    $regs = @(7)+(@(0)*15)
    Add-Trial um_run '[ptr 0 0] [ptr 1 0] 7' '7 2 5 0' @($jump,(New-TrialTable 16 @{} @{0=$regs}))
    $mask = '9223372036854776065'
    Add-Trial um_marks "[ptr 0 0] $mask 17 72" '' @((New-TrialTable 136 @{} @{72=17;80=17;135=17})) -Trace @{
        ordered=@('0 576 8 17 0','0 640 8 17 0','0 1080 8 17 0')}
    Add-Trial um_marks '[ptr 0 0] 0 17 8' '' @((New-TrialRegion 0 -Exact)) -Trace @{length=0}
    $arm = New-TrialInput @(16,0,2,0,18,0,1,1,18,0,1,1) 4
    $ret = New-TrialInput @(18,0,1,1) 4
    foreach ($row in @(@(42,1,'241 0 0 5 0'),@(7,1,'242 0 0 5 0'),@(7,2,'0 7 2 5 0'))) {
        $after = @{21100=$regs}
        $second = New-TrialRegion 0 -Exact
        if ($row[1] -eq 2) { $after[21120]=$regs; $second=$jump }
        Add-Trial sy_observation "[ptr 0 0] [ptr 1 0] [ptr 2 0] 7" $row[2] @(
            (New-TrialTable 100008 @{4=$row[1];100007=$row[0]} $after),$jump,$second)
    }
    $board = New-TrialTable 100008 @{4=2;100007=7} @{21100=$regs;21120=$regs}
    Add-Trial sy_observation '[ptr 0 0] [ptr 1 0] [ptr 2 0] 7' '246 7 2 5 0' @($board,$jump,$arm)
    Add-Trial sy_observation '[ptr 0 0] [ptr 1 0] [ptr 2 0] 7' '246 7 2 5 0' @($board,$jump,$ret)
    Invoke-Trials 'finite-machine'
}

function Test-ProducerSynthesis {
    $trials = [Collections.Generic.List[object]]::new()
    $terms = @{0=@(3,3,2,3);38=@(0,0,0,0);44=@(1,1,0,0);50=@(12,1,2,0)}
    $dag = New-TrialTable 60 $terms
    $raw = $terms.Clone()
    $raw[44]=@(1,1,0,4)
    Add-Trial sy_equal '[ptr 0 0] [ptr 1 0]' '+' @($dag,(New-TrialTable 60 $raw))
    $different = $raw.Clone()
    $different[50]=@(12,1,1,0)
    Add-Trial sy_equal '[ptr 0 0] [ptr 1 0]' '-' @($dag,(New-TrialTable 60 $different))
    Add-Trial sy_intern '[ptr 0 0] 12 1 2' '3' @($dag) -Trace @{stores=0}
    Add-Trial sy_intern '[ptr 0 0] 12 2 1' '4' @((New-TrialTable 60 $terms @{0=4;56=@(12,2,1,0)})) -Trace @{
        ordered=@('0 448 8 12 0','0 456 8 2 0','0 464 8 1 0','0 472 8 0 0','0 0 8 4 0')}
    Add-Trial sy_live '[ptr 0 0] 3' '' @((New-TrialTable 60 $terms @{41=3;47=4;53=4}))
    Add-Trial sy_fold '[ptr 0 0] 12 1 2' '1' @($dag)
    Add-Trial sy_fold '[ptr 0 0] 4 1 1' '4' @((New-TrialTable 60 $terms @{0=4;56=@(1,0,0,0)}))
    $bind = @{72=@(16,3,4,5,4);96=@(1,13)}
    Add-Trial sy_active '[ptr 0 0] [ptr 1 0] 1' '1' @(
        (New-TrialTable 98 $bind),(New-TrialTable 42 @{0=0} @{0=1;38=@(1,13,0,0)}))
    $same = @{6=1;8=@(17,5,0,0,17,5,0,0)}
    Add-Trial sy_region '[ptr 0 0] 65535' '+' @((New-TrialTable 30005 $same @{30004=65535})) -Trace @{stores=1}
    $wide = [uint64]::MaxValue
    $hole = New-TrialRegion 0 -Exact
    Add-Trial sy_compare '[ptr 0 0] [ptr 1 0] 2 3' '1' @($hole,$hole)
    Add-Trial sy_compare '[ptr 0 0] [ptr 1 0] 0 0' '0' @($hole,$hole)
    Add-Trial sy_compare '[ptr 0 0] [ptr 1 0] 2 2' '2' @(
        (New-TrialTable 4 @{3=7}),(New-TrialTable 4 @{3=6})) -Trace @{length=2}
    $top = New-TrialWords @(1,0,$wide)
    $one = New-TrialWords @(1,0,1)
    $neg = New-TrialWords @(1,1,1)
    $zero = New-TrialWords @(0,0,0,0)
    $base = New-TrialWords @(2,0,0,1)
    $squared = New-TrialTable 66 @{} @{0=@(2,0,1,([uint64]::Parse('18446744073709551614')))}
    Add-Trial sy_product '[ptr 0 0] [ptr 1 0] [ptr 2 0] 1 1 0' '' @($squared,$top,$top)
    Add-Trial sy_product '[ptr 0 0] [ptr 1 0] [ptr 2 0] 0 1 1' '' @(
        (New-TrialTable 66 @{} @{0=@(0,0,0,0)}),$zero,$neg)
    Add-Trial sy_sum '[ptr 0 0] [ptr 1 0] [ptr 2 0] 1 1 0 -' '' @(
        (New-TrialTable 66 @{} @{0=@(2,0,0,1)}),$top,$one)
    Add-Trial sy_sum '[ptr 0 0] [ptr 1 0] [ptr 2 0] 2 1 0 +' '' @(
        (New-TrialTable 66 @{} @{0=@(1,0,$wide,0,0)}),$base,$one)
    foreach ($row in @(@(3,$one,$neg,@(0,0,0,0)),@(4,$zero,$one,@(1,1,1,0)),
            @(5,$neg,$one,@(1,0,1,0)),@(6,$one,$neg,@(0,0,0,0)),@(13,$one,$neg,@(0,0,0,0)))) {
        Add-Trial sy_calculate "[ptr 0 0] [ptr 1 0] [ptr 2 0] $($row[0])" '' @(
            (New-TrialTable 66 @{} @{0=$row[3]}),$row[1],$row[2])
    }
    # if (k < 1) k else 1, k, 1. The inactive arm must keep its old witness.
    foreach ($k in 0,7) {
        $raw = @{1=@(1,3,4);72=@(16,2,3,4,0,0,0);80=@(13,3,4);88=@(0,0);96=@(1,1)}
        $after = @{8=@(0,0,0,0);76=4;78=8;2332=@(0,0,0,0);2398=@(1,0,7,0);2464=@(1,0,1,0)}
        $want = '+ 4295426049'
        if (!$k) {
            $after = @{8=@(2,0,0,0);76=3;77=1;2332=@(1,0,1,0);2398=@(0,0,0,0);2464=@(1,0,1,0)}
            $want = '+ 4294967296'
        }
        Add-Trial sy_expected "[ptr 0 0] $k" $want @((New-TrialTable 2468 $raw $after))
    }
    # Equal high limbs, terminal carry/borrow through a full 63-limb payload.
    $all = New-TrialWords (@(63,0)+(@($wide)*63))
    $full = @(64,0)+(@(0)*63)+@(1)
    Add-Trial sy_compare '[ptr 0 0] [ptr 0 0] 63 63' '0' @($all) -Trace @{length=126}
    Add-Trial sy_compare '[ptr 0 0] [ptr 1 0] 2 2' '1' @($base,(New-TrialWords @(2,0,1,1))) -Trace @{length=4}
    Add-Trial sy_sum '[ptr 0 0] [ptr 1 0] [ptr 2 0] 63 1 0 -' '' @(
        (New-TrialTable 66 @{} @{0=$full}),$all,$one)
    $power = New-TrialWords (@(63,0)+(@(0)*62)+@(1))
    $diff = @(62,1)+(@($wide)*62)+@(0,0)
    Add-Trial sy_sum '[ptr 0 0] [ptr 1 0] [ptr 2 0] 63 1 1 +' '' @(
        (New-TrialTable 66 @{} @{0=$diff}),$power,$one)
    # (2^128 - 1)^2 = 2^256 - 2*2^128 + 1
    $pair = New-TrialWords @(2,0,$wide,$wide)
    $answer = @(4,1,1,0,([uint64]::Parse('18446744073709551614')),$wide)
    Add-Trial sy_product '[ptr 0 0] [ptr 1 0] [ptr 1 0] 2 2 1' '' @(
        (New-TrialTable 66 @{} @{0=$answer}),$pair)
    Add-Trial sy_product '[ptr 0 0] [ptr 1 0] [ptr 2 0] 63 1 0' '' @(
        (New-TrialTable 66 @{} @{0=(@(63,0)+(@($wide)*63)+@(0))}),$all,$one)
    $initial = @{1=1;72=@(4,2,3);80=@(0);88=@(1,1)}
    $expected = @{8=@(0,0,0,0);2266=@(1,1,1,0);2332=@(0,0,0,0);2398=@(1,0,1,0)}
    Add-Trial sy_expected '[ptr 0 0] 0' '- 1' @((New-TrialTable 2402 $initial $expected))
    $initial[72]=@(3,2,3)
    $expected[2266]=@(1,0,65536,0)
    $expected[2332]=@(1,0,65535,0)
    Add-Trial sy_expected '[ptr 0 0] 65535' '- 1' @((New-TrialTable 2402 $initial $expected))
    # Nested choices, an existing witness and the last possible first witness.
    $initial = @{1=@(1,4,4);72=@(16,4,2,5,0,12,0);80=@(16,4,3,5,0,0,0);88=0;96=@(1,1)}
    $expected = @{8=@(6,0,0,0);76=@(2,12);84=@(3,65536);2398=@(1,0,65535,0);2464=@(1,0,1,0)}
    Add-Trial sy_expected '[ptr 0 0] 65535' '+ 4295098367' @((New-TrialTable 2468 $initial $expected))
    Invoke-Trials 'synthesis-terms'
}

function Test-ProducerDomain {
    # Two distinct br0 outcomes with the same destination. Independently
    # construct every result, both path masks and the ordered byte stream.
    $trials = [Collections.Generic.List[object]]::new()
    $code = [byte[]]@(16,0,1,0,18,0,0,0)
    $image = New-TrialInput $code 4
    $raw = New-TrialInput ([byte[]]@(85,77,49,54,1,0,2,0)+$code) 8
    $outputs = [uint64[]]::new(65536)
    $paths = [uint64[]]::new(131072)
    $bytes = [byte[]]::new(851968)
    for ($k=0; $k -lt 65536; ++$k) {
        $outputs[$k] = 4295032833L * $k
        $paths[2*$k] = 3
        $i = 13*$k
        for ($j=0; $j -lt 8; $j+=2) {
            $bytes[$i+$j] = $k -band 255
            $bytes[$i+$j+1] = $k -shr 8
        }
        $bytes[$i+8] = 2
        $bytes[$i+10] = 2
        $bytes[$i+11] = 1
        $bytes[$i+12] = 4
    }
    $bytes[10] = 1
    $paths[1] = 1
    $regs = @(65535)+(@(0)*15)
    $witness = @(65536)*128
    $witness[0]=1
    $witness[1]=0
    $witness[64]=0
    $ledger = @(2,131072,2,1,3,3,1,0)+$witness
    Add-Trial um_domain '[ptr 0 0] [ptr 1 0] - [ptr 2 0] [ptr 3 0] [ptr 4 0]' '+ 131072 0' @(
        $raw,(New-TrialTable 65536 @{} @{0=$outputs}),(New-TrialTable 16 @{} @{0=$regs}),
        (New-TrialTable 131072 @{} @{0=$paths}),(New-TrialTable 136 @{} @{0=$ledger})) -Fuel 100000000
    $witness[0]=65536
    Add-Trial um_domain '[ptr 0 0] [ptr 1 0] + [ptr 2 0] [ptr 3 0] [ptr 4 0]' '- 0 1' @(
        $raw,(New-TrialWords @(0,0)),(New-TrialTable 16 @{} @{0=(@(1)+(@(0)*15))}),
        (New-TrialTable 2 @{} @{0=@(3,1)}),(New-TrialTable 136 @{} @{0=2;3=@(1,3);8=$witness}))
    $initial = @{1=@(1,2,3);72=@(0,0);80=@(0,0);88=@(0,0)}
    $atom = @(1,0,65535,0)
    $written = @{8=@(0,0,0,0);2266=$atom;2332=$atom;2398=$atom;100000=$outputs}
    Add-Trial sy_domain '[ptr 0 0] -' '0 0' @((New-TrialTable 165536 $initial $written)) -Fuel 100000000
    $setup = @{4=2;16=0;100000=$outputs}
    $written = @{21100=$regs;21120=$regs;21208=(@(65536)*128)}
    Add-Trial sy_scan '[ptr 0 0] [ptr 1 0] [ptr 2 0] [ptr 3 0] 2' '0 0 851968' @(
        (New-TrialTable 165536 $setup $written),$image,$image,(New-TrialRegion 851968 1 -Exact -Written @{0=$bytes})) -Fuel 100000000
    $setup = @{4=2;16=1;165535=0;400000=65535}
    $hole = New-TrialRegion 0 -Exact
    Add-Trial sy_scan '[ptr 0 0] [ptr 1 0] [ptr 2 0] [ptr 3 0] 2' '241 1 65535' @(
        (New-TrialTable 400001 $setup @{21100=$regs}),$image,$hole,$hole)
    Invoke-Trials 'finite-domain'
}

function Test-ProducerTables {
    $trials = [Collections.Generic.List[object]]::new()
    $seed = @{48=(Get-WordBytes @(64,64))}
    $written = @{48=(Get-WordBytes @(62,65));496=(Get-WordBytes @(0,1,2))}
    Add-Trial search_enqueue '[ptr 0 0] 0 0' '' @((New-TrialRegion 8192 8 $seed -Exact -Written $written))
    $seed = @{48=(Get-WordBytes @(63,65));496=(Get-WordBytes @(0,1,2))}
    $written = @{48=(Get-WordBytes @(61,68));488=(Get-WordBytes @(256,257,1,2,259,261,322))}
    Add-Trial search_enqueue '[ptr 0 0] 1 9223372036854775813' '' @((New-TrialRegion 8192 8 $seed -Exact -Written $written))
    foreach ($n in 1,2,63,64) {
        $raw = [byte[]](@(90)*(8+4*$n))
        $raw[6] = $n
        $raw[7] = 0
        foreach ($index in -1,0,($raw.Length-1),6) {
            $other = $raw.Clone()
            $want = '-'
            if ($index -ge 0) { $other[$index] = $other[$index] -bxor 1; $want = '+' }
            Add-Trial search_unique "[ptr 0 0] [ptr 1 0] $n 1" $want @(
                (New-TrialRegion (8192+$raw.Length) 8 @{8192=$other}),(New-TrialInput $raw))
        }
    }
    $a = @(11)*16
    $b = $a.Clone()
    $b[1] = 12
    $first = $a+@(1)
    $merged = $first.Clone()
    $merged[1] = 132081
    $seed = @{8696=(Get-WordBytes 0)}
    foreach ($row in @(@($a,$first,17),@($a,$first,0),@($b,$merged,1),@($a,$merged,0))) {
        $new = @{8568=(Get-WordBytes $row[1])}
        $facts = New-TrialRegion 8704 8 $seed -Exact -Written $new
        Add-Trial fact_merge '[ptr 0 0] [ptr 1 0] 63' '' @($facts,(New-TrialWords $row[0])) -Trace @{stores=$row[2]}
        $seed = $new
    }
    Invoke-Trials 'search'
}
function Test-ProducerIntern {
    $trials = [Collections.Generic.List[object]]::new()
    $table = 10518528
    $capacity = $table+8*524288
    $last = $table+8*524285
    $seed = @{40=(Get-WordBytes 524285);$table=(Get-WordBytes @(0,524283))}
    $written = @{40=(Get-WordBytes 524288);$last=(Get-WordBytes @(2,7,8))}
    $words = New-TrialWords @(7,8,9)
    foreach ($row in @(@(0,0,'0',0),@(0,2,'524285',4),@(0,2,'524285',0),@(8,2,'524288',0),@(0,0,'0',0))) {
        $offset,$size,$response,$count = $row
        if ($trials.Count -eq 3) { Invoke-Trials 'intern-fill'; $trials.Clear() }
        $memory = if ($count) { New-TrialRegion $capacity 8 $seed -Exact -Written $written }
                  else { New-TrialRegion $capacity 8 $seed -Exact }
        Add-Trial front_intern "[ptr 0 0] [ptr 1 $offset] $size" $response @($memory,$words) -Trace @{stores=$count}
        if ($count) { $seed = $seed.Clone(); $seed[40]=$written[40]; $seed[$last]=$written[$last] }
    }
    Invoke-Trials 'intern'
}
function Test-ProducerDecimal {
    $trials = [Collections.Generic.List[object]]::new()
    foreach ($text in '-0','0.','+.5','1','3.141592653589793','16777217','16777219',
        '1.000000059604644775390625','1.000000178813934326171875',
        '1.00000005960464477539062500000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000001',
        '1e-46','-1e-45','7.006492321624085354618647916449581e-46','1.17549435e-38',
        '3.40282346638528859811704183484516925440e38','3.4028236e38','0e+999999999',
        '-1e999999999999999','6e-99999999999','.','+','1..0','.e1','2e','1e--1','1_2','1.2.3',
        '1e10000000x','1e-1000000000x','1.999999999999999998','0.000000000123456789e10') {
        $number = [single]0
        $expected = if ([single]::TryParse($text,[Globalization.NumberStyles]::Float,
            [Globalization.CultureInfo]::InvariantCulture,[ref]$number)) {
            "+ $([BitConverter]::SingleToUInt32Bits($number))"
        } else { '- 0' }
        Add-Trial binary32 "[ptr 0 0] 0 $($text.Length) [ptr 1 0]" $expected @(
            (New-TrialInput $utf8.GetBytes($text) 1),(New-TrialRegion 384 -Mutable)) -Fuel 5000000
    }
    $m = [uint64]4294967295
    # Propagating the borrow into the top limb may shorten the value. With an
    # untouched nonzero suffix the normalized length must not shrink.
    Add-Trial dp_sub '[ptr 0 0] [ptr 1 0]' '' @(
        (New-TrialTable 4 @{0=@(3,0,0,1)} @{0=@(2,$m,$m,0)}),(New-TrialWords @(1,1)))
    Add-Trial dp_sub '[ptr 0 0] [ptr 1 0]' '' @(
        (New-TrialTable 4 @{0=@(3,4,0,1)} @{1=3}),(New-TrialWords @(1,1))) -Trace @{stores=1}
    Add-Trial dp_sub '[ptr 0 0] [ptr 1 0]' '' @(
        (New-TrialTable 3 @{0=@(2,7,9)} @{0=@(0,0,0)}),(New-TrialWords @(2,7,9)))
    foreach ($power in 0,1,8,9,10,17,18,19,37,127,128,129) {
        $text = '1'+('0'*$power)+'e-'+$power
        Add-Trial binary32 "[ptr 0 0] 0 $($text.Length) [ptr 1 0]" '+ 1065353216' @(
            (New-TrialInput $utf8.GetBytes($text) 1),(New-TrialRegion 384 -Mutable)) -Fuel 5000000
    }
    Invoke-Trials 'decimal'
}

function Test-PlayerLimits {
    $trials = [Collections.Generic.List[object]]::new()
    $max = [uint32]::MaxValue
    $flags = @(2)*32
    foreach ($row in @(@(32,2147483648,2,31),@(7,127,6,$max),@(4,15,2,3),@(0,0,0,$max),@(33,1,0,$max))) {
        $n,$mask,$required,$want = $row
        $words = if ($n -gt 32) { New-TrialRegion 0 } else { New-TrialWords $flags }
        Add-Trial wp_memory_type "[ptr 0 0] $n $mask $required" "$want" @($words)
    }
    $flags[1]=$flags[3]=3
    Add-Trial wp_memory_type '[ptr 0 0] 4 15 2' '1' @((New-TrialWords $flags))
    Add-Trial wp_surface_format '[ptr 0 0] 3' '37' @((New-TrialInput (Get-DwordBytes @(44,1,37,0,44,0))))
    Add-Trial wp_surface_format '[ptr 0 0] 4097' '0' @((New-TrialRegion 0))
    foreach ($row in @(@(0,$max,$max,80,10,'+ 800 280 3 8'),@(2,300,240,80,10,'+ 300 240 2 8'),
        @(2,300,240,80,0,'- 0 0 0 0'),@(2,300,240,801,1,'- 0 0 0 0'))) {
        $a,$b,$c,$d,$e,$want = $row
        $caps = Get-DwordBytes @(1,$a,$b,$c,$d,60,800,600,0,0,0,$e)
        Add-Trial wp_chain_size '[ptr 0 0] 845 280' $want @((New-TrialInput $caps))
    }
    foreach ($row in @(@(255,256,'-'),@(255,255,'+'),@(254,255,'-'),@(0,0,'-'))) {
        $n,$zero,$want = $row
        $record = [byte[]](@(120)*260)
        $record[$zero] = 0
        Add-Trial wp_ext "[ptr 0 0] 1 [ptr 1 0] $n" $want @(
            (New-TrialInput $record 1),(New-TrialInput ([byte[]](@(120)*$n)) 1))
    }
    Add-Trial wp_sync '5 2' '+ 65536 98304 1024 384'
    Add-Trial wp_sync '3 2' '- 0 0 0 0'
    $profileWords = New-TrialRegion 208 8 @{160=(Get-WordBytes 8);176=(Get-WordBytes 1)}
    foreach ($row in @(@('+ - 9 9 9','1 - + 8'),@('+ + 9 9 9','2 + + 0'),@('- + 9 9 9','0 - - 0'),@('- + 9 8 9','3 - - 0'))) {
        Add-Trial wp_draw_mode "[ptr 0 0] $($row[0])" $row[1] @($profileWords)
    }
    Add-Trial wp_sizes '[ptr 0 0] 0 1' '+ 48 16 3 37 7297 23' @((New-TrialWords @(1,48,16,3)))
    Add-Trial wp_sizes '[ptr 0 0] 0 1' '- 0 0 0 0 0 0' @((New-TrialWords @(0,0,0,0)))
    $p = [uint64[]]::new(64)
    $p[12] = 1
    $p[23] = 32
    $p[44] = 32
    $p[45] = 1
    foreach ($row in @(@(32,4,2,256,128,'+','+'),@(32,4,2,256,128,'-','-'),@(32,4,2,256,127,'+','-'),
        @(32,4,2,255,128,'+','-'),@(32,0,2,256,128,'+','-'),@($max,$max,$max,$max,$max,'+','-'))) {
        $p[41],$p[42],$p[43],$invocations,$bytes,$int64,$want = $row
        Add-Trial wp_group_limits "[ptr 0 0] [ptr 1 0] $int64" $want @(
            (New-TrialWords $p),(New-TrialWords @($max,$max,$max,$invocations,$bytes)))
    }
    $p[14] = 1
    $p[24]=$p[25]=46
    $p[47] = 1
    $p[49] = 2
    foreach ($row in @(@(0,8,893,'+'),@(0,9,893,'-'),@(1,8,893,'-'),@(0,8,894,'-'),@(0,8,$max,'+'))) {
        $p[46],$p[48],$p[50],$want = $row
        Add-Trial wp_dispatch_limits '[ptr 0 0] [ptr 1 0]' $want @((New-TrialWords $p),(New-TrialWords @(1,8,2)))
    }
    $p = [uint64[]]::new(36)
    $p[3]=$p[7]=$p[32]=1
    $p[5]=$max
    $p[9]=2
    $p[17]=28
    $p[20]=30
    $p[29]=897
    foreach ($short in 0..7) {
        $limits = @(1,1,1,1,1,1,2)
        $want = if ($short -lt 7) { --$limits[$short]; '-' } else { '+' }
        Add-Trial wp_descriptor_limits '[ptr 0 0] [ptr 1 0]' $want @((New-TrialWords $p),(New-TrialWords $limits))
    }
    foreach ($row in @(@($max,7,3588,'+'),@($max,6,3588,'-'),@($max,7,3587,'-'),@(0,8,3588,'-'),@(0,9,3588,'+'))) {
        $p[5],$allocations,$range,$want = $row
        Add-Trial wp_buffer_limits '[ptr 0 0] [ptr 1 0] 2' $want @(
            (New-TrialWords $p),(New-TrialWords @($allocations,2,2,2,$range)))
    }
    Invoke-Trials 'player-limits'
}
function Test-PlayerCounters {
    $trials = [Collections.Generic.List[object]]::new()
    $m = [uint64]::MaxValue
    $r = New-TrialRegion 72 -Exact -Written @{0=(Get-WordBytes @(1,0,0,0,0,0,1,3,1))}
    Add-Trial wp_ticks "[ptr 0 0] [ptr 1 0] [ptr 2 0] 3 3 $m" '+' @(
        $r,(New-TrialWords @(2,0,2)),(New-TrialWords @(1,0,1,1,$m,3)))
    $r = New-TrialRegion 72 -Written @{0=(Get-WordBytes @(1,3,0))}
    Add-Trial wp_ticks '[ptr 0 0] [ptr 1 0] [ptr 2 0] 1 1 255' '+' @(
        $r,(New-TrialWords @(0)),(New-TrialWords @(254,1)))
    foreach ($seq in @(@(),@(7),(@(7)*43),(96..0),@($m,5,5,0,7,1,9223372036854775808UL))) {
        [uint64[]]$sorted = $seq.Clone()
        [array]::Sort($sorted)
        $r = New-TrialRegion ($seq.Length*8) 8 @{0=(Get-WordBytes $seq)} -Exact -Written @{0=(Get-WordBytes $sorted)}
        Add-Trial wp_time_sort "[ptr 0 0] $($seq.Length)" '' @($r)
    }
    foreach ($row in @(@('2 64',"+ 12 24 $m + +"),@('2 0','+ 12 0 0 + -'),@('1073741824 32','- 0 0 0 - -'),
        @('2 65','- 0 0 0 - -'),@('2 36','+ 12 24 68719476735 + +'))) {
        $n,$width = $row[0].Split(' ')
        Add-Trial wp_query_plan "1 $n 2 $width + - +" $row[1]
    }
    foreach ($row in @(@('2001 0 1056964608','+ 1'),@('1999 0 1065353216','+ 1'),@("$m 8192 1",'+ 0'),
        @('0 1 1065353216','+ 18446744073709551'),@('0 8192 2139095039',"+ $m"),
        @('0 0 2139095040','- 0'),@('0 0 4290772992','- 0'),@('1 8193 1065353216','- 0'))) {
        Add-Trial wp_micros $row[0] $row[1]
    }
    foreach ($row in @(@('9223372036854775808 + 1','-9223372036854775808'),@("$m - 1","$m"),
        @('0 + 3','000'),@("$m + 3",'-001'))) {
        $len = $row[1].Length
        $end = $len+1
        $bytes = $utf8.GetBytes($row[1])
        Add-Trial wp_format "[ptr 0 0] $end 1 $($row[0])" "+ $end" @((New-TrialRegion $end 1 -Exact -Written @{1=$bytes}))
        Add-Trial wp_format "[ptr 0 0] $len 1 $($row[0])" '- 1' @((New-TrialRegion $len 1 -Exact))
    }
    # A complete diagnostic is atomic with respect to the caller's span.
    foreach ($row in @(@('0','00000000'),@('1','00000001'),@('2','00000002'),
        @('4','00000004'),@('8','00000008'),@('16','00000010'),@('3735928559','deadbeef'),
        @('4294967295','ffffffff'))) {
        $bytes = $utf8.GetBytes("device compute fault mask 0x$($row[1])" + [char]10)
        Add-Trial wp_fault_line "[ptr 0 1] 37 $($row[0])" '37' @((New-TrialRegion 39 1 -Exact -Written @{1=$bytes}))
        Add-Trial wp_fault_line "[ptr 0 0] 36 $($row[0])" '0' @((New-TrialRegion 37 1 -Exact))
    }
    Add-Trial wp_fault_line '[ptr 0 0] 37 4294967296' '0' @((New-TrialRegion 37 1 -Exact))
    Add-Trial wp_fault_line "[ptr 0 0] 37 $m" '0' @((New-TrialRegion 37 1 -Exact))
    Add-Trial wp_percentiles '[ptr 0 0] 20' '+ 10 19 20 20 210 0' @((New-TrialWords (1..20)))
    Add-Trial wp_percentiles '[ptr 0 0] 2' "+ $m $m $m $m 18446744073709551614 1" @((New-TrialWords @($m,$m)))
    Add-Trial wp_percentiles '[ptr 0 0] 2' '- 0 0 0 0 0 0' @((New-TrialWords @($m,0)))
    Invoke-Trials 'player-counters'
}

function Test-PlayerInputs {
    $trials = [Collections.Generic.List[object]]::new()
    foreach ($row in @(@('+00001','-','+ 1'),@('200000','-','+ 200000'),@('-2147483648','+','+ 2147483648'),
        @('-0','+','+ 0'),@('0','-','- 0'),@('200001','-','- 0'),@('2147483648','+','- 0'),
        @('-2147483649','+','- 0'),@('+','+','- 0'),@(' 1','+','- 0'),@('42x','+','- 0'))) {
        $text,$signed,$want = $row
        $bytes = [Text.Encoding]::Unicode.GetBytes($text)
        Add-Trial wp_number "[ptr 0 0] $($text.Length) $signed" $want @((New-TrialInput $bytes))
    }
    foreach ($row in @(@('1536 -','1'),@('1536 +','2'),@('512 +','3'),@('10 -','4'),
        @('12 -','0'),@('34 +','5'),@('18 +','5'),@('48 +','0'))) {
        Add-Trial wp_option_rules $row[0] $row[1]
    }
    foreach ($row in @(@('',1,'+ 0'),@('61',1,'- 0'),@('61',2,'+ 1'),@('f0908080',3,'+ 2'),
        @('f0908080',2,'- 0'),@('eda080',8,'- 0'),@('c080',8,'- 0'),@('f4908080',8,'- 0'),
        @('e282',8,'- 0'),@('6100',8,'- 0'))) {
        $hex,$cap,$want = $row
        $inputBytes = [Convert]::FromHexString($hex)
        $expected = @{}
        if ($want.StartsWith('+')) { $expected[0] = [Text.Encoding]::Unicode.GetBytes($utf8.GetString($inputBytes)+[char]0) }
        Add-Trial wp_wide_text "[ptr 0 0] $($inputBytes.Length) [ptr 1 0] $cap" $want @(
            (New-TrialInput $inputBytes 1),(New-TrialRegion ($cap*2) 2 -Written $expected))
    }
    Add-Trial wp_window_box '1917 1075 + +' '2147483648 1920 1080 4294967295 4294967294'
    foreach ($row in @(@('+ -',@(0,0,0,0,1,64,22,38,0,128,255,127,255,255,0,0),
            @(16385,4294934528,32767,4294967295,0,22,38),1),@('+ +',@(),(@(0)*7),1),@('- -',@(),(@(0)*7),0))) {
        $controls,$raw,$packet,$active = $row
        $fields = @{16=(Get-DwordBytes ($packet+@($active)));52=(Get-DwordBytes 1)}
        $dst = New-TrialRegion 64 4 -Written $fields -Exact
        Add-Trial wp_pad_packet "[ptr 0 0] [ptr 1 0] + $controls" '' @($dst,(New-TrialInput $raw 1))
    }
    $want = Get-DwordBytes @(7,0,0,0,0,0,10,65536,0,0,0,0)
    Add-Trial wp_queue_event '[ptr 0 0] 1024 10 1 2 3 1' '2' @((New-TrialRegion 48 4 -Exact -Written @{0=$want}))
    $raw = Get-DwordBytes @(8,1,0,0,0,0,9,0,0,0,0,0,8,0,0,0,0,0)
    $dst = New-TrialRegion 96 4 -Exact -Written @{48=(Get-DwordBytes 1);64=$raw[24..47]}
    Add-Trial wp_events '[ptr 0 0] [ptr 1 0] 3 + +' '-' @($dst,(New-TrialInput $raw 4))
    foreach ($row in @(@('514 0 2147549183 0','2 65536 4294967295 4294934528 0 3 3'),
        @('516 0 0 0','1 65536 0 0 1 0 1'),@("512 0 0 $(0xff5157aaU)",'0 0 0 0 0 0 0'),
        @("522 $(0xff880000U) 0 0",'4 4294967176 0 0 0 0 0'),@('256 65 1073741824 0','0 0 0 0 0 0 0'),
        @('257 65 1073741824 0','6 65 0 0 0 0 0'),@('2 0 0 0','0 0 0 0 0 0 4'))) {
        Add-Trial wp_translate $row[0] $row[1]
    }
    foreach ($row in @(@('2 2 0 2044 1','+ 2 2 2050 2 1'),@('2050 2 5 4 6','+ 2 11 10 11 6'),
        @('2 2 10 4 3','+ 2 2 10 2 10'),@('2050 2 2044 1 1','- 0 0 0 0 0'),@('2 2 0 0 1','- 0 0 0 0 0'))) {
        Add-Trial wp_place $row[0] $row[1]
    }
    Invoke-Trials 'player-inputs'
}

# These are byte-level Win64 service arguments. The interpreter cannot
# follow the synthetic addresses or call a graphics API.
function Add-PlayerBlock([string] $Name,[int] $Size,[string] $Values,[string] $Want,
                         [hashtable] $Fields,[byte[]] $Source = @()) {
    $out = New-TrialRegion $Size -Full -Written $Fields
    Add-Trial $Name "[ptr 0 0] $Values" $Want @($out,(New-TrialInput $Source))
}
function Test-PlayerRecords {
    $trials = [Collections.Generic.List[object]]::new()
    $a = 0x7ffc10000000L
    foreach ($active in 0,1) {
        $on,$off = if ($active) { '+','-' } else { '-','+' }
        Add-PlayerBlock wp_graphics_info 768 "$a $($a+1) $($a+2) $($a+3) $($a+4) 37 $off $on" '' @{
            8=(Get-WordBytes ($a+672));16=(Get-DwordBytes (128*$active));552=(Get-DwordBytes (1-$active))
            104=(Get-WordBytes ($a+2));180=(Get-DwordBytes 1);184=(Get-WordBytes @(($a+1),($a+3)))
            228=(Get-DwordBytes 16);232=(Get-WordBytes @(($a+1),($a+4)))
        }
        Add-PlayerBlock wp_compute_info 96 "$($a+3) $($a+4) $($a+5) $on" '' @{
            16=(Get-DwordBytes $active);44=(Get-DwordBytes 32);72=(Get-WordBytes @(($a+4),0))
        }
        $dest = if ($active) { 40 } else { 48 }
        $other = 88-$dest
        $data = 64+8*$active
        Add-PlayerBlock wp_binding 96 "$a $($a+128) 7 $on $($a+2) 512" '' @{
            $dest=(Get-WordBytes ($a+64));$other=(Get-WordBytes 0);$data=(Get-WordBytes ($a+2))
        }
        Add-PlayerBlock wp_submit_info 192 "$a 1 2 3 4 5 $on" '' @{
            48=(Get-WordBytes ($a+144));104=(Get-WordBytes (($a+168)*$active));184=(Get-DwordBytes (5*$active))
        }
        Add-PlayerBlock wp_instance_info 224 "$a 11 12 13 14 15 16 $on" '' @{
            108=(Get-DwordBytes ((1 -shl 22) -bor (3 -shl 12)));8=(Get-WordBytes (($a+160)*$active))
            48=(Get-DwordBytes (2+2*$active))
        }
        foreach ($amd in 0,($a+1)) {
            $khr = ($a+2)*$active
            $first = if ($amd) { $amd } else { $khr }
            Add-PlayerBlock wp_device_info 512 "$a 3 $a $amd $khr $off" '' @{
                8=(Get-WordBytes ($a+128+80*$active));48=(Get-DwordBytes (1+[int]($amd -ne 0)+$active))
                248=(Get-WordBytes $first);432=(Get-DwordBytes (1-$active))
            }
        }
    }
    $plan = [uint64[]]::new(40)
    $plan[3]=$plan[20]=32
    $plan[9]=3
    $plan[32]=$plan[36]=$plan[37]=1
    $plan[35]=31
    Add-PlayerBlock wp_sets 1024 "$a [ptr 1 0] - 2" '+' @{
        24=(Get-WordBytes ($a+128));56=(Get-DwordBytes 2);80=(Get-DwordBytes @(7,2,1,4))
        128=(Get-DwordBytes @(0,1,1,17))
    } (Get-WordBytes $plan)
    $plan[9]=0
    Add-PlayerBlock wp_sets 1024 "$a [ptr 1 0] - 2" '+' @{24=(Get-WordBytes 0);64=(Get-WordBytes 0)} (Get-WordBytes $plan)
    Add-PlayerBlock wp_sets 1024 "$a [ptr 1 0] + 2" '-' @{} (Get-WordBytes $plan)
    $plan[3]=31
    Add-PlayerBlock wp_sets 1024 "$a [ptr 1 0] + 2" '+' @{
        80=(Get-DwordBytes @(7,64));872=(Get-DwordBytes @(31,7,1,32))
    } (Get-WordBytes $plan)
    Add-PlayerBlock wp_sampler_info 80 '' '' @{
        20=(Get-DwordBytes @(1,1,1,2,2,2));68=(Get-DwordBytes ([BitConverter]::SingleToUInt32Bits(1000)))
    }
    # No native service runs here. wp_reply reads a preloaded failure.
    # Check every argument and the exact handle slot on both paths.
    $device = @{0=(Get-WordBytes 5);128=(Get-WordBytes $a);328=(Get-WordBytes 11);3224=(Get-WordBytes 77)}
    $sampler = Get-DwordBytes @(31,0,0,0,0,1,1,1,2,2,2,0,0,0,0,0,0,([BitConverter]::SingleToUInt32Bits(1000)),0,0)
    $created = @{8=(Get-WordBytes @(114,11,($a+393216),0,($a+508000)));3224=(Get-WordBytes 0)
        393216=$sampler;508000=(Get-WordBytes 0)}
    Add-Trial wp_make_sampler '[ptr 0 0]' '-' @((New-TrialRegion 508008 8 $device -Exact -Written $created))
    $release = @{0=0;41=11;398=0;402=0;403=77}
    $done = @{1=@(115,11,77,0,0);398=0;402=0;403=0;2784=[uint64[]]::new(64)}
    Add-Trial wp_images_drop '[ptr 0 0] [ptr 1 0]' '' @(
        (New-TrialTable 2848 $release $done),(New-TrialTable 8 @{7=0} -ReadOnly))
    Add-PlayerBlock wp_dependency 160 "$a $($a+512) 1 3 2 5" '+' @{
        56=(Get-WordBytes ($a+64));104=(Get-WordBytes 4294967296);120=(Get-WordBytes @([uint64]::MaxValue,($a+512)))
    }
    foreach ($extent in 1,3,1920,16777216) {
        Add-PlayerBlock wp_render_info 192 "$a $($a+8) $extent 3 +" '+' @{
            168=(Get-DwordBytes ([BitConverter]::SingleToUInt32Bits($extent)));124=(Get-DwordBytes 0);48=(Get-WordBytes ($a+80))
        }
    }
    foreach ($limits in '1 1 1','4096 1 13','13 3 4','1 2048 0') {
        Add-Trial wp_mip_region "[ptr 0 0] $limits" '-' @((New-TrialRegion 0))
    }
    Add-PlayerBlock wp_mip_region 80 '13 3 3' '+' @{28=(Get-DwordBytes @(3,1,1));68=(Get-DwordBytes @(1,1,1))}
    Add-PlayerBlock wp_resource_info 168 "13 3 4 37 23 $a" '+' @{112=(Get-WordBytes $a);152=(Get-DwordBytes 4)}
    $caps = Get-DwordBytes @(2,2,640,480,1,1,1024,1024,1,0,4,8)
    Add-PlayerBlock wp_swap_info 104 "$a [ptr 1 0] 44 800 600" '+ 640 480' @{
        80=(Get-DwordBytes @(4,8,2,1));96=(Get-WordBytes 0)
    } $caps
    $families = Get-DwordBytes @(3,0,32,0,0,0,3,1,65,0,0,0,1,1,64,0,0,0,7,1,0,0,0,0)
    $regions = @((New-TrialInput $families 4),(New-TrialInput (Get-DwordBytes @(1,1,1,1)) 4))
    Add-Trial wp_queue_family '[ptr 0 0] [ptr 1 0] 4 +' '3 0' $regions
    Add-Trial wp_queue_family '[ptr 0 0] [ptr 1 0] 4 -' '2 64' $regions
    Invoke-Trials 'player-records'
}

function Add-DriverTrial([int[]] $Capacity,[string[]] $Parts,[long] $Fuel=100000000,
                         [switch] $Refuse,[switch] $WrongLength) {
    $source = $utf8.GetBytes(($Parts -join ''))
    $lengths = @($Parts | ForEach-Object { $utf8.GetByteCount($_) })
    if ($WrongLength) { $lengths[0]=$utf8.GetByteCount($right) }
    $regions = @((New-TrialInput $source 1),(New-TrialWords $lengths))
    $values = "[ptr 0 0] $($source.Length) [ptr 1 0] $($Parts.Length)"
    for ($i=0; $i -lt 8; ++$i) {
        $size = $Capacity[$i]
        $width = if ($i -in 1,3) { 1 } else { 8 }
        $grant = if ($i -in 0,2) { [int]($size/8) } else { $size }
        $values += " [ptr $($i+2) 0] $grant"
        if ($Refuse -or !$i) { $regions += New-TrialRegion $size $width -Mutable }
        else { $regions += New-TrialRegion $size $width -Written @{0=$files[$i-1]} }
    }
    $expected = if ($Refuse) { 'denied' } else { "[u8 0] 2 $($files[5].Length)" }
    Add-Trial build_exe $values $expected $regions -Fuel $Fuel
}
function Test-DriverSites {
    $base = "$work/cases/native"
    $left = "$base/halve.trame"
    $right = [IO.File]::ReadAllText("$scope/$base/choose.trame",$utf8)
    # The cold arm cannot run on this input. The name give is already in
    # halve, where it belongs to a different function's site index.
    $all = $right.Replace("[hit [[u32 '0']]]","[cold [[u32 '0']]]").Replace('[end ret [res]]]',
        '[end ret [res]]] [cold [[v u32]] [] [give ret [v]]]')
    if (!$all.Contains('[cold [[v u32]]') -or !$all.Contains("[cold [[u32 '0']]]")) { throw 'Missing cold site' }
    Invoke-Group 'c0-scoped-site' {
        Write-Record "$scope/scoped-site.trame" $all
        $list = @($left,'scoped-site.trame')
        New-Descriptor 'scoped-site.trc' $list
        Test-Program 'scoped-site' 'windows-x64' 'scoped-site.trc' -Compiler 'C0/program.exe' `
            -Parts $list -Descriptor 'scoped-site.trc' -RunExit 42
    }
    foreach ($row in @(@('terminator','first'),@('step','again'),@('alias',"'ag\u{61}in'"))) {
        $case,$spelling = $row
        $label = "repeat-$case"
        Invoke-Group $label {
            $candidate = $all.Replace('[give ret [v]]',"[$spelling ret [v]]")
            $start = $candidate.LastIndexOf("[$spelling ret [v]]",[StringComparison]::Ordinal) + 1
            if ($start -lt 1) { throw 'Missing repeated site' }
            Write-Record "$scope/$label.trame" $candidate
            New-Descriptor "$label.trc" @($left,"$label.trame")
            Deny-Program $label 'windows-x64' "$label.trc" -Compiler 'C0/program.exe'
            $text = [IO.File]::ReadAllText("$scope/logs/$label-deny.out",$utf8)
            if ($text.TrimEnd() -cne "!1 (code 30 exit 4 format trame.local/1 part 1 value $start)") {
                throw "Duplicate site not attributed to the second original declaration in $case"
            }
        }
    }
}

function Test-DriverGrants {
    $trials = [Collections.Generic.List[object]]::new()
    Add-Trial private_status '65' '5'
    Add-Trial private_status '66' '4'
    Add-Trial private_status '67' '4'
    Add-Trial private_status '68' '5'
    Invoke-Trials 'import-status'
    $paths = @("$work/cases/native/halve.trame","$work/cases/native/choose.trame")
    New-Descriptor 'choose.trc' $paths
    Test-Program 'choose' windows-x64 'choose.trc' -Parts $paths -Descriptor 'choose.trc' -RunExit 42
    Invoke-Group 'unique-module-names' {
        New-Mutation $paths[1] 'same-name.trame' 'name Right' 'name Left'
        New-Descriptor 'same-name.trc' @($paths[0],'same-name.trame')
        Deny-Program 'same-name' 'windows-x64' 'same-name.trc'
        $diagnostic = [IO.File]::ReadAllText("$scope/logs/same-name-deny.out",$utf8)
        if ($diagnostic.TrimEnd() -cne '!1 (code 66 exit 4 format trame.local/1 part 1 value 10)') {
            throw 'Duplicate module name lost the original part or byte offset'
        }
    }
    $left,$right = @($paths | ForEach-Object { [IO.File]::ReadAllText("$scope/$_",$utf8) })
    $files = [Collections.Generic.List[byte[]]]::new()
    $exact = @(131072)
    foreach ($file in 'linked.trame','code.words','sites.tsv','origins.bin','map.bin','program.exe','build.bin') {
        $bytes = [IO.File]::ReadAllBytes("$scope/products/choose/$file")
        $files.Add($bytes)
        $exact += $bytes.Length
    }
    $trials = [Collections.Generic.List[object]]::new()
    $small = @(131072,4096,4096,4096,4096,8192,131072,56)
    $pair = @($left,$right)
    Add-DriverTrial $small $pair
    Add-DriverTrial $exact $pair
    foreach ($i in 0..7) {
        $short = $exact.Clone()
        if (!$i) { $short[0]=0 } elseif ($i -eq 2) { $short[$i]-=8 } else { --$short[$i] }
        Add-DriverTrial $short $pair -Refuse
    }
    $import = $right.Replace('[import halve','[import bool procedure bool_contract] [import halve')
    $wrong = $right.Replace('floor_half','ceil_half')
    $cold = $right.Replace("u32 '0'","u64 '0'")
    foreach ($parts in @(@($right),@($right,$left),@($left,$left,$right),@($left,$wrong),@($left,$import),
        @($left,$cold),@($left,($right+' +')),@($left,'',$right))) {
        Add-DriverTrial $small $parts -Refuse
    }
    Add-DriverTrial $small @($left) -Refuse -WrongLength
    Invoke-Trials 'driver'
    $ticks = $trials[1].completed
    if ($ticks -lt 2) { throw 'Missing measured logical completion count' }
    $trials.Clear()
    Add-DriverTrial $exact $pair $ticks
    Invoke-Trials 'exact-fuel'
    if ($trials[0].completed -ne $ticks) { throw 'Run changed at its exact logical budget' }
    $trials.Clear()
    $short = $ticks-1
    Add-DriverTrial $exact $pair $short
    Write-Record "$scope/fuel.trc" "!1 (format trame.trials/1 calls [$($trials[0].text)])"
    Start-Stage 'fuel-limit' $interpreter @('trials','compiler.trc','fuel.trc','fuel-limit') @(2)
    $failure = [IO.File]::ReadAllText("$scope/logs/fuel-limit.err",$utf8)
    if (!$failure.Contains('status trials-fault') -or !$failure.Contains("logical fault 2 after $short completed instructions") -or
        (Test-Path -LiteralPath "$scope/fuel-limit/0.bin")) { throw 'Incorrect one-short fuel boundary' }
}
function Test-DriverSources {
    $helper = 'bootstrap/surface/compute/helper.trame'
    $graph = 'bootstrap/surface/compute/graph.trame'
    Invoke-Group 'helper-source' { Test-Program 'helper' 'kernel/1' $helper }
    Invoke-Group 'graph-source' { Test-Program 'graph' 'graphics/1' $graph }
    $i=0
    foreach ($case in @(@($helper,'entry triangular','entry nope'),@($helper,'fn triangular i','fn triangular b'),
        @($helper,'return */ n add n 1 2','return triangular n'),@($helper,'fn triangular i n','fn triangular i n n'),
        @($graph,'words output 64','words output 0'),@($graph,'uv.x','uv.z'),@($graph,'fn plot f4','fn plot f3'),
        @($graph,"vertex 'triangle'","fragment 'triangle'"))) {
        $target = if ($case[0] -ceq $helper) { 'kernel/1' } else { 'graphics/1' }
        $id = "invalid-module-$i"
        Invoke-Group $id {
            $file = "inputs/$id.trame"
            New-Mutation $case[0] $file $case[1] $case[2]
            Deny-Program $id $target $file -Expected @(4,5)
        }
        ++$i
    }
    foreach ($file in 'code.words','sites.tsv') {
        $length = [IO.FileInfo]::new("$scope/C3/$file").Length
        foreach ($offset in 0,([math]::Floor($length/2)),($length-1)) {
            $id = "driver-$($file.Split('.')[0])-$offset"
            Invoke-Group $id {
                $bytes = [IO.File]::ReadAllBytes("$scope/C3/$file")
                $bytes[$offset] = $bytes[$offset] -bxor 1
                $subject = "inputs/$id"
                Write-Fresh "$scope/$subject" $bytes
                $words = if ($file -ceq 'code.words') { $subject } else { 'C3/code.words' }
                $sites = if ($file -ceq 'sites.tsv') { $subject } else { 'C3/sites.tsv' }
                Start-Stage $id $checker @('words','bound/sources.bin','bound/lengths.bin','C3/linked.trame',$words,$sites) @(2)
            }
        }
    }
}
