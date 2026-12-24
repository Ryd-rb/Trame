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
        '-1e999999999999999','6e-99999999999','.','+','1..0','.e1','2e','1e--1','1_2','1.2.3') {
        $number = [single]0
        $expected = if ([single]::TryParse($text,[Globalization.NumberStyles]::Float,
            [Globalization.CultureInfo]::InvariantCulture,[ref]$number)) {
            "+ $([BitConverter]::SingleToUInt32Bits($number))"
        } else { '- 0' }
        Add-Trial binary32 "[ptr 0 0] 0 $($text.Length) [ptr 1 0]" $expected @(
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
function Test-DriverGrants {
    $paths = @("$work/cases/native/halve.trame","$work/cases/native/choose.trame")
    New-Descriptor 'choose.trc' $paths
    Test-Program 'choose' windows-x64 'choose.trc' -Parts $paths -Descriptor 'choose.trc' -RunExit 42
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
    $wrong = $right.Replace('floor_half','ceil_half')
    $cold = $right.Replace("u32 '0'","u64 '0'")
    foreach ($parts in @(@($right),@($right,$left),@($left,$left,$right),@($left,$wrong),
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
