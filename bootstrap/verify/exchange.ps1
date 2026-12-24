# Rebuild the public example, including the mandatory refusal. Original
# attachments are opaque Git data. No role selects a tool, path or program.
$exampleRoot = '4d8c27365c4e45f930a17736f7ec0c8982c44a0ed979d2bb77c7924bd215887c'
$exampleRun = 'public-split-1'
$exampleText = @('objective','history','contract','independent','review','challenge-log','request',
    'verdict','tools','generator','environment','policy','generation-log','challenge-results','test-plan','mutations')
$exampleOpaque = [ordered]@{
    model='design/spec/02-um16.md'; compiler='design/tools/um16.mjs'
    runner='design/tools/replay-example.mjs'; checker='design/tools/test-exchange.mjs'
}
$exampleStages = @('source','preopt','postopt','target','binary')
$exampleRoles = $exampleText + @($exampleOpaque.Keys) + $exampleStages + @($exampleStages | ForEach-Object { "$_-stream" })
$reference = [regex]"\(bytes (?:0|[1-9][0-9]*) name ([a-z0-9][a-z0-9._-]{0,95}) sha256 (?:'[0-9][0-9a-f]{63}'|[a-f][0-9a-f]{63})\)"
$vectorDir = 'implementation/wire/vectors'
$exchangeCompiler = 'C3/program.exe'
$inventoryReader = 'bin/trame-inventory.exe'

function Save-ExchangeArchive {
    $rev = '79a5362874dedf732e85b72ecbc31013fb75aef7'
    New-PrivateDirectory "$batch/archive"
    foreach ($role in $exampleOpaque.Keys) {
        $spec = [Diagnostics.ProcessStartInfo]::new((Get-Command git.exe -CommandType Application | Select-Object -First 1).Source)
        $spec.UseShellExecute = $false
        $spec.RedirectStandardOutput = $true
        $spec.WorkingDirectory = $repo
        foreach ($arg in @('--no-replace-objects','cat-file','blob',($rev + ':' + $exampleOpaque[$role]))) {
            $spec.ArgumentList.Add($arg)
        }
        $proc = [Diagnostics.Process]::Start($spec)
        $mem = [IO.MemoryStream]::new()
        try {
            $proc.StandardOutput.BaseStream.CopyTo($mem)
            $proc.WaitForExit()
            if ($proc.ExitCode -or $mem.Length -lt 1 -or $mem.Length -gt 16384) { throw "Missing $role at $rev" }
            Write-Fresh "$batch/archive/$role" $mem.ToArray()
        } finally { $mem.Dispose(); $proc.Dispose() }
    }
}
function Get-ExchangeHash([byte[]] $Bytes) {
    [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($Bytes)).ToLowerInvariant()
}
function Get-ExchangeRef([string] $Name,[byte[]] $Bytes) {
    $pin = Get-CompactDigest (Get-ExchangeHash $Bytes)
    "(bytes $($Bytes.Length) name $Name sha256 $pin)"
}
function Confirm-ExchangeBytes([byte[]] $A,[byte[]] $B,[string] $Name) {
    if ($A.Length -ne $B.Length -or ![Convert]::ToBase64String($A).Equals([Convert]::ToBase64String($B))) {
        throw "Different exact bytes for $Name"
    }
}
function Resolve-Exchange([string] $Name,[switch] $Rebind) {
    if ($Name -cnotin $exampleRoles -or !$objects.ContainsKey($Name)) { throw "Unknown role $Name" }
    if ($resolved.ContainsKey($Name)) { return $resolved[$Name] }
    if (!$active.Add($Name)) { throw "Cyclic $Name" }
    if ($Name -cin $exampleText) {
        $text = $utf8.GetString($objects[$Name])
        $builder = [Text.StringBuilder]::new()
        $from = 0
        foreach ($match in $reference.Matches($text)) {
            $ref = Resolve-Exchange $match.Groups[1].Value -Rebind:$Rebind
            if (!$Rebind -and $ref -cne $match.Value) { throw "Stale reference from $Name to $ref" }
            [void]$builder.Append($text,$from,($match.Index - $from)).Append($ref)
            $from = $match.Index + $match.Length
        }
        if ($Rebind) {
            [void]$builder.Append($text,$from,($text.Length - $from))
            $objects[$Name] = $utf8.GetBytes($builder.ToString())
        }
    }
    [void]$active.Remove($Name)
    $resolved[$Name] = Get-ExchangeRef $Name $objects[$Name]
    $resolved[$Name]
}
function Get-ExchangeGraph([hashtable] $Objects,[switch] $Rebind) {
    $resolved = [hashtable]::new([StringComparer]::Ordinal)
    $active = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
    if ($Objects.Count -ne 30) { throw 'Expected exactly 30 public roles' }
    [void](Resolve-Exchange 'verdict' -Rebind:$Rebind)
    if (!$Rebind -and $resolved.Count -ne 30) { throw 'Unreachable public role' }
    $resolved
}

# These controls deliberately rewrite every downstream digest. The external
# reviewed root and the authority checks must survive a coherent rewrite.
function Confirm-Example([hashtable] $Objects) {
    $refs = Get-ExchangeGraph $Objects
    $objective = $utf8.GetString($Objects['objective'])
    $review = $utf8.GetString($Objects['review'])
    $request = $utf8.GetString($Objects['request'])
    $policy = $utf8.GetString($Objects['policy'])
    $verdict = $utf8.GetString($Objects['verdict'])
    if (!$objective.Contains(' id split-v1 origin example parent ~ text ') -or
        $utf8.GetString($Objects['history']) -cne "!1 [$($refs.objective)]") { throw 'Public provenance' }
    if (!$policy.Contains('authenticatedActors [] authority example blindReview -') -or
        !$policy.EndsWith(' release -)') -or !$review.EndsWith(' outcome aligned)') -or
        !$verdict.Contains(' format um.verdict/1 released ~ request ') -or
        !$verdict.EndsWith(' status reject)') -or
        $verdict -cnotmatch 'diagnostics \[\(code intent\.example [^)]+\) \(code review\.missing [^)]+\)\]') {
        throw 'Public exercise cannot release a candidate'
    }
    if ((Get-ExchangeHash $Objects['verdict']) -cne $exampleRoot) { throw 'Changed public exercise' }
    if ($request -cnotmatch ' run public-split-1 stages (\[.+\]) tools ') { throw 'Request inventory' }
    $stages = $Matches[1]
    if ($utf8.GetString($Objects['test-plan']) -cne "!1 (domain [0 65535] stages $stages step 1)") {
        throw 'Test plan inventory'
    }
    $receipts = [IO.File]::ReadAllText("$scope/$vectorDir/replay.trc",$utf8)
    if ((Get-Pin "$scope/$vectorDir/replay.trc") -cne 'f9b967f854b42c2ffb5420217be2730adc43877e987ea0f653baf53bcb19c889' -or
        $receipts -cnotmatch '^!1 \(scope example-only stages (\[.+\])\)$') { throw 'Frozen stage replay' }
    $results = $Matches[1]
    if (!$verdict.Contains(" stages $results status reject)")) { throw 'Different verdict and replay' }
    $controls = $utf8.GetString($Objects['challenge-results'])
    if (!$controls.Contains('dead (outcome nonzero pc 4) mode public-controls')) { throw 'Unbound coverage control' }
    $text = [regex]::Match($objective," text '([^']+)'\)$").Groups[1].Value
    $clauses = [regex]::Matches($review,'\(claims \[([^]]+)\] end ([0-9]+) start ([0-9]+)\)')
    $cursor = 0
    foreach ($c in $clauses) {
        $end = [int]$c.Groups[2].Value
        $start = [int]$c.Groups[3].Value
        if ($start -lt $cursor -or $end -le $start -or $end -gt $text.Length -or
             $text.Substring($cursor,($start-$cursor)).Trim()) { throw 'Unmapped objective bytes' }
        foreach ($claim in $c.Groups[1].Value.Split(' ')) {
            if ($claim -cnotmatch '^/(input|outputs/[012]|effects|maxTicks)$') { throw "Invalid claim $claim" }
        }
        $cursor = $end
    }
    if ($clauses.Count -ne 5 -or $cursor -ne $text.Length) { throw 'Clause coverage' }
    $bindings = "!1 (contract $($refs.contract) format trame.inventory-inputs/1 independent $($refs.independent) model UM16/1 run $exampleRun stages $stages)"
    @{bindings=$bindings; results=$results; refs=$refs}
}
function Test-ExchangeChanges([hashtable] $Baseline,[hashtable] $Authority) {
    $refs = $Authority.refs
    $first = "(artifact $($refs.source) exclusion ~ name source)"
    $second = "(artifact $($refs.preopt) exclusion ~ name preopt)"
    $verdict = $utf8.GetString($Baseline['verdict'])
    $diagnostics = [regex]::Match($verdict,'diagnostics \[.+?\] format').Value
    $edits = @(
        @('objective','origin example','origin human'),
        @('history',"]"," $($refs.objective)]"),
        @('contract','maxTicks 16','maxTicks 17'),
        @('independent','[if [lt 2048 k] 1 0]','7'),
        @('review','end 36','end 35'),
        @('review','[/input]','[/missing]'),
        @('review','outcome aligned','outcome unresolved'),
        @('request',"$first $second","$second $first"),
        @('request','UM16 virtual instruction semantics only','skip difficult hardware'),
        @('request'," $($refs['test-plan'])",''),
        @('policy','release -','release +'),
        @('policy','authenticatedActors []','authenticatedActors [forged-human]'),
        @('generation-log','blindReview -','blindReview +'),
        @('generation-log','modelCalls 0','modelCalls 1'),
        @('generator','mode public-import','mode autonomous'),
        @('environment','wordBits 16','wordBits 32'),
        @('test-plan','domain [0 65535]','domain [0 2048]'),
        @('challenge-log',"'At most includes 2048. Reject a success condition of k less than 2048.'",'waived'),
        @('challenge-results','[boundary 2048]','[boundary 2049]'),
        @('verdict',$diagnostics,'diagnostics [] format','released ~',"released $($refs.binary)",'status reject','status eligible')
    )
    foreach ($edit in $edits) {
        $copy = $Baseline.Clone()
        $name = $edit[0]
        $text = $utf8.GetString($copy[$name])
        for ($i=1; $i -lt $edit.Count; $i+=2) {
            if (!$edit[$i] -or !$text.Contains($edit[$i])) { throw "Stale edit $name" }
            $text = $text.Replace($edit[$i],$edit[$i+1])
        }
        $copy[$name] = $utf8.GetBytes($text)
        [void](Get-ExchangeGraph $copy -Rebind)
        try { [void](Confirm-Example $copy) } catch {
            if ($name -eq 'objective' -and $_.Exception.Message -cne 'Public provenance') { throw }
            continue
        }
        throw "Accepted rebound edit $name"
    }
    foreach ($role in 'model','compiler','runner','checker','binary','source-stream','objective','tools','source','binary-stream') {
        $copy = $Baseline.Clone()
        $copy[$role] = $copy[$role].Clone()
        $copy[$role][0] = $copy[$role][0] -bxor 1
        if ($role -cin 'model','compiler','runner','checker','binary','source-stream') {
            [void](Get-ExchangeGraph $copy -Rebind)
        }
        try { [void](Confirm-Example $copy) } catch { continue }
        throw "Accepted raw mutation $role"
    }
    foreach ($mode in 'missing','surplus','cycle') {
        $copy = $Baseline.Clone()
        if ($mode -eq 'missing') { $copy.Remove('mutations') }
        if ($mode -eq 'surplus') { $copy['extra'] = [byte[]]::new(0) }
        if ($mode -eq 'cycle') { $copy['request'] = $utf8.GetBytes("!1 [$($refs.verdict)]") }
        try { [void](Confirm-Example $copy) } catch { continue }
        throw "Accepted $mode"
    }
}

function New-ExchangeFrame([byte[][]] $Records) {
    $data = [IO.MemoryStream]::new()
    $writer = [IO.BinaryWriter]::new($data)
    try {
        $writer.Write([byte[]](84,82,73,78,86,49,0,0))
        if ($Records.Count -ne 8) { throw 'Eight inputs required' }
        foreach ($record in $Records) {
            if ($record.Length -gt 4194304) { throw 'Inventory record bound' }
            $writer.Write([uint32]$record.Length)
            $writer.Write($record)
        }
        $writer.Flush()
        return ,$data.ToArray()
    } finally { $writer.Dispose(); $data.Dispose() }
}
function Invoke-ExchangeFrame([string] $Label,[byte[]] $Frame,[int] $Expected) {
    $file = "frame-$Label"
    $out = "inventory-$Label"
    Write-Fresh "$scope/$file" $Frame
    Start-Stage $out $inventoryReader @('--stdin',$out) -Expected @($Expected) -Policy input -Timeout 30000 -InputFile $file
    if ($Expected) {
        $reply = [IO.File]::ReadAllText("$scope/logs/$out.out",$utf8)
        if ((Test-Path -LiteralPath "$scope/$out") -or !$reply.StartsWith('!1 (diagnostics [(') -or
            !$reply.EndsWith(' format trame.inventory-result/1 stages [] status reject)')) {
            throw "Malformed inventory refusal $Label"
        }
    }
}
function Test-ExchangeStreams([hashtable] $Registry,[hashtable] $Authority,[string] $Out) {
    $expected = @('stage-results.trc') + @($exampleStages | ForEach-Object { "$_-stream" })
    $files = @(Get-ChildItem -LiteralPath "$scope/$Out" -Force)
    if ($files.Count -ne $expected.Count) { throw 'Missing or surplus inventory files' }
    foreach ($item in $files) {
        Assert-PlainPath $item.FullName
        if ($item.PSIsContainer -or $item.Name -cnotin $expected) { throw "Invalid inventory member $item" }
    }
    $result = "$Out/stage-results.trc"
    Start-Stage "$Out-canonical" $exchangeCompiler @('canonical',$result)
    $disk = [IO.File]::ReadAllBytes("$scope/$result")
    foreach ($name in $Out,"$Out-canonical") {
        Confirm-ExchangeBytes $disk ([IO.File]::ReadAllBytes("$scope/logs/$name.out")) $name
    }
    $text = $utf8.GetString($disk)
    $head = '!1 (bindings ' + $Authority.bindings.Substring(3) + ' evidence ['
    $tail = "] format trame.inventory-result/1 run $exampleRun stages $($Authority.results) status checked)"
    if (!$text.StartsWith($head,[StringComparison]::Ordinal) -or !$text.EndsWith($tail,[StringComparison]::Ordinal) -or
        $text.Contains('released') -or [regex]::Matches($text,'\(bitmap_bytes 8192 executed_paths \[').Count -ne 5) {
        throw 'Unbound or divergent inventory evidence'
    }
    foreach ($stage in $exampleStages) {
        $name = "$stage-stream"
        $fresh = [IO.File]::ReadAllBytes("$scope/$Out/$name")
        Confirm-ExchangeBytes $Registry[$name] $fresh $name
        if (!$text.Contains(" subject $($Authority.refs[$stage]) terminals [") -or
            (Get-ExchangeRef $name $fresh) -cne $Authority.refs[$name]) { throw "Wrong subject $stage" }
    }
}
function Test-ExchangeInventory([hashtable] $Registry,[hashtable] $Authority) {
    $roles = @('contract','independent') + $exampleStages
    $records = [byte[][]]::new(8)
    $records[0] = $utf8.GetBytes($Authority.bindings)
    $paths = @('inputs/public-bindings.trc')
    for ($i=0; $i -lt $roles.Count; ++$i) {
        $records[$i+1] = $Registry[$roles[$i]]
        $paths += "inputs/public-$($roles[$i])"
    }
    for ($i=0; $i -lt 8; ++$i) {
        Write-Fresh "$scope/$($paths[$i])" $records[$i]
    }
    $frame = New-ExchangeFrame $records
    Invoke-Group 'inventory-stdin' {
        Invoke-ExchangeFrame 'public' $frame 0
        Test-ExchangeStreams $Registry $Authority 'inventory-public'
    }
    Invoke-Group 'inventory-files' {
        Start-Stage 'inventory-files' $inventoryReader (@('--files') + $paths + @('inventory-files')) -Timeout 30000
        Test-ExchangeStreams $Registry $Authority 'inventory-files'
    }
    Invoke-Group 'inventory-existing' {
        New-PrivateDirectory "$scope/inventory-existing"
        Start-Stage 'inventory-existing' $inventoryReader (@('--files') + $paths + @('inventory-existing')) @(6) -Timeout 30000
        if (@(Get-ChildItem -LiteralPath "$scope/inventory-existing" -Force).Count) { throw 'Existing destination modified' }
    }
    Invoke-Group 'inventory-identical' {
        Confirm-ExchangeBytes ([IO.File]::ReadAllBytes("$scope/logs/inventory-public.out")) (
            [IO.File]::ReadAllBytes("$scope/logs/inventory-files.out")) 'inventory routes'
    }
    $bad = $frame.Clone()
    $bad[-1] = $bad[-1] -bxor 1
    $legacy = $records.Clone()
    $legacy[0] = $utf8.GetBytes('{}')
    $badFrames = [ordered]@{
        stale=$bad; short=[byte[]]$frame[0..($frame.Length-2)]; extra=[byte[]]($frame + 0)
        legacy=(New-ExchangeFrame $legacy)
    }
    foreach ($case in $badFrames.Keys) {
        Invoke-Group "inventory-$case" { Invoke-ExchangeFrame $case $badFrames[$case] 4 }
    }
    $changed = $paths.Clone()
    $changed[1] = $paths[2]
    Invoke-Group 'inventory-file-swap' {
        Start-Stage 'inventory-file-swap' $inventoryReader (@('--files') + $changed + @('inventory-swap')) @(4)
        if (Test-Path -LiteralPath "$scope/inventory-swap") { throw 'Accepted different contract' }
    }
}

# The accepted vectors carry the program edits and first counterexample
# for each numerical challenge. A second edit has all the same results and
# tick counts. It must still be refused for a missing branch outcome.
function Test-ExchangeMutation([string] $Name,[object[]] $Changes,[int] $First,
                               [hashtable] $Registry,[hashtable] $Authority) {
    $source = $utf8.GetString($Registry['source'])
    $lines = $source.Split([char]10)
    foreach ($edit in $Changes) { $lines[[int]$edit.Groups[1].Value+1] = $edit.Groups[2].Value }
    $new = $utf8.GetBytes(($lines -join [char]10))
    if ((Get-ExchangeHash $new) -ceq (Get-ExchangeHash $Registry['source'])) { throw "Unchanged $Name" }
    $path = "inputs/mutation-$Name.trame"
    Write-Fresh "$scope/$path" $new
    $label = "observe-$Name"
    Start-Stage $label $exchangeCompiler @('observe',$path)
    $stream = [IO.File]::ReadAllBytes("$scope/logs/$label.out")
    $originalStream = $Registry['source-stream']
    $found = -1
    $zeros = $ones = $old = $next = 0
    for ($k=0; $k -lt 65536; ++$k) {
        if ([BitConverter]::ToUInt16($stream,$next) -ne $k -or [BitConverter]::ToUInt16($originalStream,$old) -ne $k) {
            throw "Wrong row $Name $k"
        }
        if ([BitConverter]::ToUInt64($stream,$next) -ne [BitConverter]::ToUInt64($originalStream,$old)) {
            if ($found -eq -1) { $found = $k }
        }
        $ticks = $stream[$next+8]
        if ($ticks -lt 1 -or $ticks -gt 64) { throw 'Observation bound' }
        if ($First -lt 0) {
            if ($ticks -ne $originalStream[$old+8]) { throw "Coverage edit changed ticks at $k" }
            for ($step=0; $step -lt $ticks; ++$step) {
                if ($stream[$next+9+2*$step] -eq 4) {
                    $outcome = $stream[$next+10+2*$step]
                    if ($outcome -eq 1) { ++$zeros } elseif ($outcome -eq 2) { ++$ones } else { throw 'Missing branch outcome' }
                }
            }
        }
        $old += 9 + 2*$originalStream[$old+8]
        $next += 9 + 2*$ticks
    }
    if ($next -ne $stream.Length -or $old -ne $originalStream.Length -or $found -ne $First) { throw "Wrong witness $Name" }
    if ($First -lt 0) {
        if ($ones -or $zeros -ne 2049) { throw 'Wrong coverage edge' }
    } elseif (!$utf8.GetString($Registry['challenge-results']).Contains("[$Name $found]")) { throw "Unlisted witness $Name" }

    # The identity pipeline is not allowed to discard an unreachable outcome.
    # Encode the candidate as submitted, with all five bindings renewed.
    Start-Stage "encode-$Name" $exchangeCompiler @('encode-um16',$path)
    $binary = [IO.File]::ReadAllBytes("$scope/logs/encode-$Name.out")
    $records = [byte[][]]::new(8)
    $records[1] = $Registry['contract']
    $records[2] = $Registry['independent']
    $metadata = $Authority.bindings
    for ($i=0; $i -lt 5; ++$i) {
        $stage = $exampleStages[$i]
        $records[$i+3] = $new
        if ($i -eq 4) { $records[$i+3] = $binary }
        $metadata = $metadata.Replace($Authority.refs[$stage],(Get-ExchangeRef $stage $records[$i+3]))
    }
    $records[0] = $utf8.GetBytes($metadata)
    Invoke-ExchangeFrame "mutant-$Name" (New-ExchangeFrame $records) 4
    $response = [IO.File]::ReadAllText("$scope/logs/inventory-mutant-$Name.out",$utf8)
    if ($First -lt 0) {
        if (!$response.Contains('code coverage.outcome ') -or !$response.Contains('nonzero at PC 4')) {
            throw 'Coverage-only counterexample not detected'
        }
    } elseif (!$response.Contains(" input $found ")) { throw "Unexpected independent diagnostic $Name" }
}
function Test-ExchangeControls([hashtable] $Registry,[hashtable] $Authority) {
    $mutations = $utf8.GetString($Registry['mutations'])
    $cases = [regex]::Matches($mutations,"\(\bfirst ([0-9]+) id ([a-z-]+) index [0-9]+ reason 'result mismatch' replace \[[a-z0-9 ]+\]\)")
    if ($cases.Count -ne 5) { throw 'Missing public mutations' }
    foreach ($m in $cases) {
        $change = [regex]::Match($m.Value,"index ([0-9]+) reason 'result mismatch' replace \[([a-z0-9 ]+)\]")
        $name = $m.Groups[2].Value
        Invoke-Group "example-$name" { Test-ExchangeMutation $name @($change) ([int]$m.Groups[1].Value) $Registry $Authority }
    }
    $changes = [regex]::Matches($mutations,'index ([0-9]+) replace \[([a-z0-9 ]+)\]')
    if ($changes.Count -ne 2) { throw 'Missing coverage edits' }
    Invoke-Group 'example-coverage' { Test-ExchangeMutation 'coverage' $changes -1 $Registry $Authority }
    $stream = $Registry['source-stream']
    foreach ($offset in 0,2,8,9,14,43029,43031,'duplicate','short','long') {
        $bad = $stream.Clone()
        if ([string]$offset -ceq 'duplicate') { $bad[21] = $bad[22] = 0 }
        elseif ([string]$offset -ceq 'short') { [Array]::Resize[byte]([ref]$bad,($bad.Length-1)) }
        elseif ([string]$offset -ceq 'long') { [Array]::Resize[byte]([ref]$bad,($bad.Length+1)) }
        else { $bad[$offset] = $bad[$offset] -bxor 1 }
        $binding = Get-ExchangeRef 'source-stream' $bad
        if ($binding -ceq $Authority.refs['source-stream']) { throw "Stream change $offset missed" }
        try { Confirm-ExchangeBytes $bad $stream 'changed stream' } catch { continue }
        throw "Accepted observation change at $offset"
    }
}
function Test-CompactRecords {
    $cases = [ordered]@{
        'map'=@("!1 (z + b - a [~ () []] x 18446744073709551615)","!1 (a [~ () []] b - x 18446744073709551615 z +)")
        'quote'=@("!1 ('\u{61}' '\u{0a}' b 'x y' c '\u{2f}q')","!1 (a '\n' b 'x y' c /q)")
        'utf8'=@("!1 ('😀' 0 '已' 1)","!1 ('已' 1 '😀' 0)")
        'scalar'=@("!1 'yes'",'!1 yes')
        'system'=@('!s1 (name m entry f decls [])','!s1 (decls [] entry f name m)')
        'web'=@('!w1 (z + a -)','!w1 (a - z +)')
        'um'=@(('!u1'+[char]13+[char]10+'  ret  0 0   0'),('!u1'+[char]10+'ret 0 0 0'+[char]10))
        'depth'=@(('!1 '+('['*128)+'0'+(']'*128)),('!1 '+('['*128)+'0'+(']'*128)))
    }
    foreach ($case in $cases.Keys) {
        Invoke-Group "compact-$case" {
            $file = "inputs/compact-$case"
            Write-Record "$scope/$file" $cases[$case][0]
            Start-Stage "compact-$case" $exchangeCompiler @('canonical',$file)
            Confirm-ExchangeBytes ([IO.File]::ReadAllBytes("$scope/logs/compact-$case.out")) (
                $utf8.GetBytes($cases[$case][1])) $case
        }
    }
    $bad = @('{}','!1 (format um.program/1)','!1 (format trame.web-app/1)','!1 (format trame.systems/1)',
             "!1 (a 1 '\u{61}' 2)",'!s1 (profile UM-S)','!w1 (format x)','!1 00','!1 18446744073709551616',
             '!1 (x[] y [])','!1 [1[2]]','!1 (x 1) []','!1 (x 1 x 2)',"!1 '\u{d800}'","!1 '\u{110000}'",
             ('!1 '+('['*129)+'0'+(']'*129)),('!u1'+[char]10+'ret 00 0 0'),('!u1'+[char]10+'ret 0 0 0 1'))
    for ($i=0; $i -lt $bad.Count; ++$i) {
        Invoke-Group "compact-bad-$i" {
            $file = "inputs/compact-bad-$i"
            Write-Record "$scope/$file" $bad[$i]
            Start-Stage "compact-bad-$i" $exchangeCompiler @('canonical',$file) @(4)
        }
    }
}
function Test-Exchange {
    $before = $script:failures.Count
    Test-CompactRecords
    $registry = [hashtable]::new([StringComparer]::Ordinal)
    foreach ($name in $exampleOpaque.Keys) { $registry[$name] = [IO.File]::ReadAllBytes("$batch/archive/$name") }
    foreach ($name in $exampleText + @('replay','expected','source')) {
        $path = "$vectorDir/$name.trc"
        if ($name -eq 'source') { $path = "$vectorDir/split.trame" }
        $bytes = [IO.File]::ReadAllBytes("$scope/$path")
        Start-Stage "example-canonical-$name" $exchangeCompiler @('canonical',$path)
        Confirm-ExchangeBytes $bytes ([IO.File]::ReadAllBytes("$scope/logs/example-canonical-$name.out")) $name
        if ($name -cin $exampleRoles) { $registry[$name] = $bytes }
    }
    if ((Get-Pin "$scope/$vectorDir/expected.trc") -cne 'ed932f735f6b3dbd3c97ccc5500980476605e97473e9445fe7f262566660977f') {
        throw 'Public UM16 expectation changed'
    }
    $expected = [IO.File]::ReadAllText("$scope/$vectorDir/expected.trc",$utf8)
    if ($expected -cnotmatch " binaryHex '([a-f0-9]+)' ") { throw 'Expected UM16 image' }
    $binary = [Convert]::FromHexString($Matches[1])
    Start-Stage 'example-encode' $exchangeCompiler @('encode-um16',"$vectorDir/split.trame")
    Confirm-ExchangeBytes $binary ([IO.File]::ReadAllBytes("$scope/logs/example-encode.out")) 'encoded binary'
    foreach ($name in 'source','post','program') {
        Confirm-ExchangeBytes $binary ([IO.File]::ReadAllBytes("$scope/products/um16/$name.um16")) $name
    }
    $prior = "$vectorDir/split.trame"
    foreach ($stage in $exampleStages) {
        $options = @()
        $path = $prior
        if ($stage -eq 'binary') {
            $path = 'products/um16/program.um16'
            $options = @('--binary')
        } elseif ($stage -ne 'source') {
            Start-Stage "public-$stage" $exchangeCompiler @('canonical',$prior)
            $path = "logs/public-$stage.out"
            $prior = $path
        }
        $registry[$stage] = [IO.File]::ReadAllBytes("$scope/$path")
        Start-Stage "observe-$stage" $exchangeCompiler (@('observe',$path) + $options)
        $registry["$stage-stream"] = [IO.File]::ReadAllBytes("$scope/logs/observe-$stage.out")
    }
    $authority = Confirm-Example $registry
    Invoke-Group 'public-changes' { Test-ExchangeChanges $registry $authority }
    Invoke-Group 'public-inventory' { Test-ExchangeInventory $registry $authority }
    Invoke-Group 'public-mutations' { Test-ExchangeControls $registry $authority }
    $stream = $registry['source-stream']
    $at = 0
    foreach ($k in 0,1,2047,2048,2049,2050,65535) {
        while ([BitConverter]::ToUInt16($stream,$at) -lt $k) { $at += 9+2*$stream[$at+8] }
        Start-Stage "public-k-$k" $exchangeCompiler @('run-um16',"$vectorDir/split.trame","$k")
        $row = [IO.File]::ReadAllBytes("$scope/logs/public-k-$k.out")
        $last = $at + 8 + 2*$stream[$at+8]
        Confirm-ExchangeBytes $row ([byte[]]$stream[$at..$last]) "row $k"
    }
    foreach ($arg in '01','65536','-1') {
        Start-Stage "public-bad-k-$arg" $exchangeCompiler @('run-um16',"$vectorDir/split.trame",$arg) @(2)
    }
    foreach ($offset in 0,4,5,6,8,19,27,36,39) {
        $bad = $binary.Clone()
        $bad[$offset] = 255
        $file = "inputs/invalid-um16-$offset"
        Write-Fresh "$scope/$file" $bad
        Start-Stage "public-bad-image-$offset" $exchangeCompiler @('observe',$file,'--binary') @(4)
    }
    if ($script:failures.Count -ne $before) { throw 'Public exercise incomplete' }
    $report = '!1 (authority public-fixture-only diagnostics [intent.example review.missing] format trame.exchange-regression/1 inputsPerStage 65536 liveTrial - refusalVerified + released ~ roles 30 stages 5 status reject streamBytesPerStage 1249282 verification checked)'
    Write-Record "$scope/exchange.trc" ($report + [char]10)
    Write-Host $report
}
