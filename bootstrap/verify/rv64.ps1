# Public producer claims only. Actual source, target, binary, coverage and
# contract checking belong to the independently built recovery verifier.
function Get-RegionFile([string] $Folder,[string] $Name) {
    $file = "$scope/$Folder/$Name"
    $length = ([IO.FileInfo]::new($file)).Length
    $digest = Get-CompactDigest (Get-Pin $file)
    "(bytes $length name $Name sha256 $digest)"
}
function Add-RegionText([string] $Folder,[string] $Name,[string] $Text) {
    Write-Record "$scope/$Folder/$Name" $Text
    Get-RegionFile $Folder $Name
}
function Copy-Region([string] $From,[string] $To,[string[]] $Omit = @()) {
    New-PrivateDirectory "$scope/$To"
    foreach ($item in Get-ChildItem -LiteralPath "$scope/$From" -Force -File) {
        if ($item.Name -cnotin $Omit) {
            Copy-Bound $item.FullName "$scope/$To/$($item.Name)" (Get-Pin $item.FullName)
        }
    }
}
function Expand-Region([string] $Id) {
    $root = "products/$Id"
    $dir = "bundles/$Id"
    New-PrivateDirectory "$scope/$dir"
    foreach ($name in 'selection.trc','cuts.trc','target-cuts.trc','binary-cuts.trc','code.bin') {
        Copy-Bound "$scope/$root/$name" "$scope/$dir/$name" (Get-Pin "$scope/$root/$name")
    }
    $stream = [IO.BinaryReader]::new([IO.File]::OpenRead("$scope/$root/claims.bin"))
    try {
        foreach ($name in 'producer-replay.trc','loader.trc','package.trc','bundle.trc','source.trame','portable.trc') {
            $count = $stream.ReadUInt64()
            if (!$count -or $count -gt 4194304) { throw "Invalid $name size" }
            $data = $stream.ReadBytes([int]$count)
            if ($data.Length -ne $count) { throw "Incomplete $name" }
            $file = if ($name -eq 'portable.trc') { "inputs/$Id-portable.trc" } else { "$dir/$name" }
            Write-Fresh "$scope/$file" $data
        }
        if ($stream.BaseStream.Position -ne $stream.BaseStream.Length) { throw 'Extra claim bytes' }
    } finally { $stream.Dispose() }
    Start-Stage "$Id-bundle" $checker @('rv-bundle',$dir)
    Copy-Region $dir "requests/$Id"
    $source = "$scope/inputs/$Id-portable.trc"
    Copy-Bound $source "$scope/requests/$Id/portable.trc" (Get-Pin $source)
}
function New-RegionRequest([string] $Id,[string] $Subject,[string] $Contract,[int] $Ticks,
                           [string] $Attachment,[bool] $Rewritten,[byte[]] $Pin) {
    $dir = "requests/$Id"
    Copy-Bound "$scope/$Subject" "$scope/$dir/input.trame" (Get-Pin "$scope/$Subject")
    $src = Get-RegionFile $dir 'input.trame'
    $post = Get-RegionFile $dir 'source.trame'
    $ir = Get-RegionFile $dir 'selection.trc'
    $pkg = Get-RegionFile $dir 'package.trc'
    $contractRef = Add-RegionText $dir 'contract.trc' $Contract
    $abi = Add-RegionText $dir 'abi.trc' '!1 (clobbers [5 6 7 13 14 15 16 17 28 29 30 31] format trame.rv64i-abi/1 input 10 outputs [10 11 12])'
    $limits = Add-RegionText $dir 'limits.trc' "!1 (format trame.rv64i-limits/1 max_ticks $Ticks)"
    $environment = Add-RegionText $dir 'environment' 'trame.rv64i-pure-region-environment/1'
    $observations = Add-RegionText $dir 'observations' 'trame.um16-full-logical-observations/1'
    $features = Add-RegionText $dir 'features' 'trame.rv64i-base-register-features/1'
    $model = Add-RegionText $dir 'model' 'trame.rv64i.register-model/1;isa=20260120;rv32i=2.1;rv64i=2.1;le;ialign=32;no-memory;no-traps;identity-loader'
    $public = Add-RegionText $dir 'public-development' 'Public control. No admission or protected authority.'
    # The historical source binding is part of the frozen request. Today's
    # actual compiler and checker identities are logged by Start-Stage.
    $tool = Add-RegionText $dir 'tool.trc' $Attachment
    $bound = ''
    if ($Pin.Length) {
        Write-Fresh "$scope/$dir/pin-0" $Pin
        $bytes = Get-RegionFile $dir 'pin-0'
        $claim = Add-RegionText $dir 'pin-0.trc' "!1 (abi $abi asset code format trame.rv64i-byte-pin-contract/1 length $($Pin.Length) offset 0 package $pkg source $src)"
        $bound = "(asset code bytes $bytes contract $claim offset 0)"
    }
    $plan = Add-RegionText $dir 'plan.trc' "!1 (abi $abi environment $environment faults ~ features $features format trame.target-plan/1 limits $limits observations $observations pins [$bound] profile rv64i/1 source $src)"
    $artifacts = @($src,$src,$post,$ir,$pkg)
    $keys = @('source','preopt','postopt','target','binary')
    $stages = for ($i=0; $i -lt 5; ++$i) {
        "(artifact $($artifacts[$i]) exclusion ~ stage $($keys[$i]))"
    }
    $stages += "(artifact ~ exclusion 'Pure register CPU region without circuit implementation' stage circuit)"
    $stages += "(artifact ~ exclusion 'Healthy RV64I model without fault inputs' stage faults)"
    $names = @('portable.trc','portable.trc','target-cuts.trc','binary-cuts.trc')
    $relations = for ($i=0; $i -lt 4; ++$i) {
        $from = $artifacts[$i]
        $to = $artifacts[$i+1]
        $cuts = Get-RegionFile $dir $names[$i]
        $method = if ($i -ge 2) { 'exhaustive-u16/1' } elseif ($i -eq 1 -and $Rewritten) { 'full-state-u16/1' } else { 'identity-source/1' }
        $version = if ($method -eq 'full-state-u16/1') { 2 } else { 1 }
        $proof = Add-RegionText $dir "proof-$i.trc" "!1 (cuts $cuts format trame.rv64i-finite-proof/$version from $from method $method to $to)"
        "(cuts $cuts from $from proof $proof to $to)"
    }
    $maps = Add-RegionText $dir 'maps.trc' "!1 (format trame.target-maps/1 relations [$($relations -join ' ')])"
    $envelope = "!1 (contract $contractRef evidence [] format trame.target-request/1 history $public maps $maps model $model objective $public package $pkg plan $plan review $public run $Id stages [$($stages -join ' ')] tools $tool)"
    Write-Record "$scope/$dir.trc" $envelope
    Start-Stage "$Id-request" $checker @('rv-request',"$dir.trc",$dir)
}
function Test-RegionCorruption {
    $from = 'bundles/split-short-mask'
    $dest = 'bundles/wrong-code'
    Copy-Region $from $dest @('code.bin')
    $bad = [IO.File]::ReadAllBytes("$scope/$from/code.bin")
    $bad[0] = $bad[0] -bxor 1
    Write-Fresh "$scope/$dest/code.bin" $bad
    Start-Stage 'region-code' $checker @('rv-bundle',$dest) @(4)
    $dest = 'bundles/wrong-history'
    Copy-Region $from $dest @('cuts.trc','target-cuts.trc','bundle.trc')
    $bundle = [IO.File]::ReadAllText("$scope/$from/bundle.trc",$utf8)
    foreach ($name in 'cuts.trc','target-cuts.trc') {
        New-Mutation "$from/$name" "$dest/$name" '[2 1] [6 0] [7 4]' '[2 1] [6 0] [6 0] [7 4]'
        $bundle = $bundle.Replace((Get-RegionFile $from $name),(Get-RegionFile $dest $name))
    }
    Write-Record "$scope/$dest/bundle.trc" $bundle
    Start-Stage 'region-history' $checker @('rv-bundle',$dest) @(4)
}
function Test-RequestMutation([string] $Variant) {
    $from = 'requests/fixed-generic'
    $dest = "requests/changed-$Variant"
    $request = [IO.File]::ReadAllText("$scope/$from.trc",$utf8)
    if ($Variant -eq 'stale') {
        Copy-Region $from $dest @('loader.trc')
        Write-Record "$scope/$dest/loader.trc" ([IO.File]::ReadAllText("$scope/$from/loader.trc",$utf8) + ' ')
    } else {
        $member = if ($Variant -eq 'features') { 'features' } else { 'pin-0' }
        Copy-Region $from $dest @($member,'plan.trc')
        if ($Variant -eq 'features') {
            Write-Record "$scope/$dest/$member" 'uninstalled-accelerator'
        } else {
            $bytes = [IO.File]::ReadAllBytes("$scope/$from/$member")
            $bytes[0] = $bytes[0] -bxor 1
            Write-Fresh "$scope/$dest/$member" $bytes
        }
        New-Mutation "$from/plan.trc" "$dest/plan.trc" (Get-RegionFile $from $member) (Get-RegionFile $dest $member)
        $request = $request.Replace((Get-RegionFile $from 'plan.trc'),(Get-RegionFile $dest 'plan.trc'))
    }
    Write-Record "$scope/$dest.trc" $request
    # The request still names the installed base profile. Changed bytes
    # contradict that contract even if the new byte string names a feature.
    Start-Stage "region-$Variant" $checker @('rv-request',"$dest.trc",$dest) @(4)
    if ($Variant -eq 'features') {
        $reason = [IO.File]::ReadAllText("$scope/logs/region-features.err",$utf8)
        if ($reason.TrimEnd() -cne "!1 (format trame.recovery-result/1 status divergence part 0 offset 0 message 'RV base feature scope first byte differs: source 116, supplied 117')") {
            throw 'Missing first differing RV feature byte'
        }
    }
}
function Test-ChangedJoin {
    $from = 'requests/join-optimized'
    $dest = 'requests/wrong-join'
    Copy-Region $from $dest @('source.trame','proof-1.trc','proof-2.trc','maps.trc')
    New-Mutation "$from/source.trame" "$dest/source.trame" 'mulw 0 0 1' 'shl 0 0 3'
    $before = Get-RegionFile $from 'source.trame'
    $after = Get-RegionFile $dest 'source.trame'
    $maps = [IO.File]::ReadAllText("$scope/$from/maps.trc",$utf8).Replace($before,$after)
    foreach ($file in 'proof-1.trc','proof-2.trc') {
        New-Mutation "$from/$file" "$dest/$file" $before $after
        $maps = $maps.Replace((Get-RegionFile $from $file),(Get-RegionFile $dest $file))
    }
    Write-Record "$scope/$dest/maps.trc" $maps
    $request = [IO.File]::ReadAllText("$scope/$from.trc",$utf8).Replace($before,$after)
    Write-Record "$scope/$dest.trc" $request.Replace((Get-RegionFile $from 'maps.trc'),(Get-RegionFile $dest 'maps.trc'))
    Start-Stage 'region-join' $checker @('rv-request',"$dest.trc",$dest) @(4)
}
function Test-Region([string] $Id,[string] $Choice,[string] $Subject,[string] $Contract,
                     [int] $Ticks,[string] $Attachment,[string] $Evidence,
                     [byte[]] $Pin = @(),[switch] $Denied) {
    $plan = "inputs/$Id-plan.trc"
    $pinText = ''
    if ($Pin.Length) { $pinText = "[0 '$([Convert]::ToHexString($Pin).ToLowerInvariant())']" }
    Write-Record "$scope/$plan" "!1 (base '0000000000010000' format trame.rv64/1 pins [$pinText] profile $Choice)"
    if ($Denied) {
        Deny-Program $Id 'rv64-lab/1' $Subject @('--plan',$plan)
        return
    }
    $options = if ($Id -eq 'split-generic') { ,@() } else { @('--plan',$plan) }
    Test-Program $Id 'rv64-lab/1' $Subject -Options $options -Descriptor $plan
    Expand-Region $Id
    New-RegionRequest $Id $Subject $Contract $Ticks $Attachment ($Choice -eq 'powers') $Pin
    $code = Get-CompactDigest (Get-Pin "$scope/requests/$Id/code.bin")
    $body = Get-CompactDigest (Get-Pin "$scope/requests/$Id/source.trame")
    $request = Get-CompactDigest (Get-Pin "$scope/requests/$Id.trc")
    # These are retained public candidate identities, never a checker verdict.
    $pattern = 'code ' + [regex]::Escape($code) + '( name [a-z-]+)? request ' + [regex]::Escape($request) +
        ' response [a-f0-9'']+ source ' + [regex]::Escape($body) + ' steps (\d+) ticks (\d+)'
    if ($Evidence -cnotmatch $pattern) { throw "Different retained subject $Id request $request" }
    $steps = [long]$Matches[2]
    $logical = [long]$Matches[3]
    $cuts = [IO.File]::ReadAllText("$scope/requests/$Id/target-cuts.trc",$utf8)
    $rows = [regex]::Matches($cuts,'\[(\d+) (\d+) \[((?:\[\d+ \d+\] ?)+)\] \[((?:\[code \d+ \w+\] ?)+)\] \[x10 x11 x12\]\]')
    $next = 0
    foreach ($row in $rows) {
        $lo = [int]$row.Groups[1].Value
        $hi = [int]$row.Groups[2].Value
        if ($lo -ne $next -or $hi -lt $lo) { throw 'Noncontiguous cuts' }
        $logical -= ($hi-$lo+1) * [regex]::Matches($row.Groups[3].Value,'\[').Count
        $steps -= ($hi-$lo+1) * [regex]::Matches($row.Groups[4].Value,'\[').Count
        $next = $hi + 1
    }
    if ($next -ne 65536 -or $steps -or $logical) { throw "Region histories changed $Id" }
}
function Test-Regions {
    foreach ($dir in 'requests','bundles') { New-PrivateDirectory "$scope/$dir" }
    $public = [IO.File]::ReadAllText("$scope/benchmarks/hardware/evidence/rv64.trc",$utf8)
    $split = 'examples/split.trame'
    $contract = [IO.File]::ReadAllText("$scope/examples/split.contract.trc",$utf8)
    $sourceHash = Get-CompactDigest (Get-Pin "$scope/$split")
    $contractHash = Get-CompactDigest (Get-Pin "$scope/examples/split.contract.trc")
    $tool = "!1 (contract $contractHash format trame.public-hardware/1 source $sourceHash)"
    $profiles = @('generic','reference','mask','short-branch','short-mask')
    foreach ($choice in $profiles) {
        Invoke-Group "split-$choice" { Test-Region "split-$choice" $choice $split $contract 16 $tool $public }
    }
    Invoke-Group 'mutated-bundle' { Test-RegionCorruption }
    Invoke-Group 'fixed-regions' {
        $pin = [byte[]]([IO.File]::ReadAllBytes("$scope/bundles/split-generic/code.bin")[0..3])
        foreach ($choice in $profiles) {
            Invoke-Group "fixed-$choice" {
                Test-Region "fixed-$choice" $choice $split $contract 16 $tool $public $pin -Denied:($choice -ne 'generic')
            }
        }
        foreach ($variant in 'pin','features','stale') {
            Invoke-Group "mutated-$variant" { Test-RequestMutation $variant }
        }
        $pin[0] = $pin[0] -bxor 1
        foreach ($choice in $profiles) {
            Invoke-Group "blocked-$choice" { Test-Region "blocked-$choice" $choice $split $contract 16 $tool $public $pin -Denied }
        }
    }
    foreach ($name in 'small','large','other') {
        $path = "inputs/$name.trame"
        $n = if ($name -eq 'small') { 37 } else { 60000 }
        $ticks = if ($name -eq 'other') { 1 } else { 16 }
        $values = if ($name -eq 'other') { 'k k k' } else {
            "[if [le k $n] 0 1] [if [le k $n] k 0] [if [le k $n] [sub $n k] 0]"
        }
        $case = "!1 (effects [] format um.contract/1 input u16 maxTicks $ticks objective $name outputs [$values] profile UM16 revision 1)"
        if ($name -eq 'other') {
            Write-Record "$scope/$path" "!u1`nret 0 0 0`n"
        } else {
            Write-Record "$scope/$path" "!u1`nmov 9 0`nconst 0 $n`nule 5 9 0`nbr0 5 6`nsubw 0 0 9`nret 6 9 0`nconst 15 1`nret 15 6 6`n"
        }
        foreach ($choice in $profiles) {
            $deny = ($name -eq 'other' -and $choice -ne 'generic') -or ($name -eq 'large' -and $choice.StartsWith('short-'))
            Invoke-Group "$name-$choice" { Test-Region "$name-$choice" $choice $path $case $ticks $tool $public -Denied:$deny }
        }
    }
    $powers = [IO.File]::ReadAllText("$scope/bootstrap/portable/evidence/powers.trc",$utf8)
    if ($powers -cnotmatch ' tool (\(compiler [^()]+\))\)\s*$') { throw 'Missing historical source binding' }
    $attachment = '!1 ' + $Matches[1]
    $doubled = '[if [le k 32767] [mul k 2] [sub [mul k 2] [mul 256 256]]]'
    $cases = @(
        @('double',3,"$doubled k 2","const 1 2`nmulw 2 0 1`nret 2 0 1"),
        @('scale',7,'[if [le k 8191] [mul 8 k] 0] [if [le k 8191] 1 0] [if [le k 8191] 8 0]',
          "const 1 8191`nule 2 0 1`nbr0 2 7`nconst 3 8`nmulw 0 0 3`nmov 4 2`nret 0 4 3`nret 6 2 6"),
        @('join',8,"$doubled [if [le k 8191] [mul 8 k] $doubled] [if [le k 8191] 8 2]",
          "const 1 2`nmulw 2 1 0`nconst 3 8191`nule 4 0 3`nbr0 4 6`nconst 1 8`nmulw 0 0 1`nret 2 0 1")
    )
    foreach ($row in $cases) {
        $name,$ticks,$values,$source = $row
        $path = "inputs/$name.trame"
        Write-Record "$scope/$path" "!u1`n$source`n"
        $case = "!1 (effects [] format um.contract/1 input u16 maxTicks $ticks objective $name outputs [$values] profile UM16 revision 1)"
        Invoke-Group "$name-original" { Test-Region "$name-original" 'generic' $path $case $ticks $attachment $powers }
        Invoke-Group "$name-optimized" { Test-Region "$name-optimized" 'powers' $path $case $ticks $attachment $powers }
    }
    Invoke-Group 'changed-join' { Test-ChangedJoin }
    Write-Record "$scope/inputs/late.trame" "!u1`nret 0 0 0`njmp 0`n"
    Deny-Program 'power-late' 'rv64-lab/1' 'inputs/late.trame' @('--plan','inputs/join-optimized-plan.trc')
    Write-Record "$scope/inputs/cold.trame" "!u1`nret 0 0 0`nret 1 1 1`n"
    Deny-Program 'region-cold' 'rv64-lab/1' 'inputs/cold.trame'
    foreach ($row in @(@('unaligned','0000000000010001',''),@('overrun','fffffffffffffffc',''),
                       @('partial','0000000000010000',"[0 '00']"),@('overlap','0000000000010000',"[0 '00000000'] [0 '00000000']"))) {
        $label,$address,$range = $row
        $path = "inputs/region-$label.trc"
        Write-Record "$scope/$path" "!1 (base '$address' format trame.rv64/1 pins [$range] profile generic)"
        Deny-Program "region-$label" 'rv64-lab/1' $split @('--plan',$path)
    }
}
