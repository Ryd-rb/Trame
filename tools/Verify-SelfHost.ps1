#requires -Version 7.5
# Public development campaign. This launcher selects original sources and
# new outputs. Only the separate verifier can validate a translation.
[CmdletBinding()]
param(
    [ValidateSet('All','Prepare','Controls','Recovery','Compare','Programs','Install','Device','Measure')]
    [string] $Mode = 'All',
    [ValidatePattern('^[a-zA-Z0-9][a-zA-Z0-9_-]{0,62}$')]
    [string] $Session = ('run-' + [guid]::NewGuid().ToString('N')),
    [ValidateRange(1,4)][int] $Jobs = 3,
    [string] $Reference,
    [string] $VCVars,
    [string] $SignatureLibrary,
    [string] $Validator
)
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
if (!$IsWindows -or ![Environment]::Is64BitProcess) { throw 'Windows x64 is required' }
if (($Mode -eq 'Compare') -ne [bool]$Reference) { throw 'Supply -Reference only with -Mode Compare' }
$repo = Split-Path -Parent $PSScriptRoot
$work = 'progress/provisional/self-host/compiler-01/work'
$batch = Join-Path $repo "private/self-host-$Session"
$build = Join-Path $repo ".trame-build/self-host-tools/$Session"
$tools = Join-Path $batch 'tools'
$script:failures = [Collections.Generic.List[string]]::new()
$script:pins = @{}
$script:scope = $batch
$utf8 = [Text.UTF8Encoding]::new($false,$true)
$player = "$work/player.trame"
$hardware = 'progress/provisional/devices/ports-01/work/library/hardware.trame'
$checker = 'bin/recovery-verify.exe'
$interpreter = 'bin/recovery.exe'
$seedGrammar = @('progress/0001-compact.md','design/spec/13-systems-format.md','design/spec/15-lowering.md')
$inputNames = $seedGrammar + @('bootstrap/rivo/seed/seed.trame','bootstrap/rivo/seed/pins.trc',
    'bootstrap/rivo/seed/evidence/chain.trc',$hardware,'compiler.trc','client.trc','bootstrap/rebuild/evidence/batch.trc',
    "$work/preview.html.in",'browser/Colorfield.html','examples/rgb565.trame',
    'examples/split.trame','examples/split.contract.trc','benchmarks/hardware/evidence/rv64.trc',
    'bootstrap/portable/evidence/powers.trc','examples/put.trame','examples/palette.trame',
    'tools/Verify-SelfHost.ps1','tools/Export-Trame.ps1','tools/History.ps1','tools/Session.ps1','tools/Project.ps1','tools/Compare.ps1',
    'progress/retirement.json','KIT-SHA256','design/SHA256SUMS',
    'design/fixtures/lowering.json','design/examples/systems/put.trame','design/examples/systems/contract.json',
    'design/examples/systems/traces.json','design/examples/split/split.trame',
    'design/fixtures/isa.json','design/fixtures/proof.json','design/fixtures/split.json','design/examples/split/expected.json',
    'design/examples/split/contract.json','design/tasks.json','design/acceptance.json','design/spec/02-um16.md','progress/closed-01.tar.br',
    'implementation/profile/um16.trc','design/examples/external/offsets.sqlite','design/examples/external/observe.json',
    'design/examples/external/batch.json','design/examples/external/guarded.json',
    'bootstrap/verify/INSTALLED.md','bootstrap/verify/launch.cpp')
. (Join-Path $repo 'tools/Export-Trame.ps1')
Write-Host "Self-host session $Session mode $Mode at $batch"

function Invoke-Group([string] $GroupLabel,[scriptblock] $GroupBody) {
    try { & $GroupBody }
    catch {
        $reason = "$GroupLabel $($_.Exception.Message) $($_.ScriptStackTrace)"
        $script:failures.Add($reason)
        Write-Warning $reason
    }
}
function Get-VerificationWidth([string] $Activity) {
    $free = 0L
    try { $free = [int64](Get-CimInstance Win32_OperatingSystem -ErrorAction Stop).FreePhysicalMemory * 1024L }
    catch { Write-Warning 'No memory estimate available. Using one worker.' }
    $cpus = [Environment]::ProcessorCount
    $reserve = 3GB
    $perJob = if ($Activity -ceq 'tools') { 2500MB } else { 2GB }
    $byMemory = [int][math]::Max(1.0,[math]::Floor(($free-$reserve)/$perJob))
    $byCpu = [math]::Max(1,[int][math]::Floor($cpus/3))
    $width = [math]::Min([math]::Min($byMemory,$byCpu),$Jobs)
    Write-Host "Scheduling $Activity at $width workers with $free bytes free and $cpus processors"
    $width
}
function Invoke-ParallelStages([string] $Activity,[array] $Plans,[int] $Width = 0) {
    $labels = [Collections.Generic.HashSet[string]]::new([StringComparer]::OrdinalIgnoreCase)
    foreach ($spec in $Plans) {
        if ($spec.label -cnotmatch '^[A-Za-z0-9][A-Za-z0-9_-]{0,62}$' -or !$labels.Add($spec.label)) {
            throw 'Need distinct stage names'
        }
    }
    if ($Width -eq 0) { $width = Get-VerificationWidth $Activity }
    elseif ($Width -lt 1 -or $Width -gt $Jobs) { throw 'Worker count outside the campaign limit' }
    $running = [Collections.Generic.List[object]]::new()
    $results = [ordered]@{}
    $next = 0
    try {
        while ($next -lt $Plans.Count -or $running.Count) {
            while ($next -lt $Plans.Count -and $running.Count -lt $width) {
                $plan = $Plans[$next++]
                $label = $plan.label
                $results.Add($label,$false)
                Invoke-Group "launch-$label" {
                    $tmp = "$batch/tmp/$label"
                    New-PrivateDirectory $tmp
                    if ($Activity -ceq 'tools') { New-PrivateDirectory $plan.dir }
                    $expected = if ($Activity -ceq 'scheduler-control') { $plan.exit } else { 0 }
                    $active = Invoke-Logged $plan.program $plan.arguments $plan.dir "$batch/logs/$label" `
                        -Background -Temporary $tmp -Expected @($expected)
                    $running.Add(@{task=$active;spec=$plan})
                }
            }
            if (!$running.Count) { continue }
            $pending = [Threading.Tasks.Task[]]@(foreach ($item in $running) { $item.task.finished })
            $index = [Threading.Tasks.Task]::WaitAny($pending)
            $item = $running[$index]
            $running.RemoveAt($index)
            $label = $item.spec.label
            Invoke-Group "join-$label" {
                Complete-Logged $item.task
                $results[$label] = $true
            }
        }
    } finally {
        foreach ($item in $running) { Invoke-Group "drain-$($item.spec.label)" { Complete-Logged $item.task } }
    }
    $results
}
function Test-VerificationSchedule {
    $count = [math]::Min(2,(Get-VerificationWidth 'scheduler-control'))
    $command = @'
$ErrorActionPreference = 'Stop'
$root = $args[0]
$id = $args[1]
$name = "probe-$id"
if ($env:TEMP -cne $env:TMP -or (Split-Path -Leaf $env:TEMP) -cne $name) { throw 'Shared temporary directory' }
[IO.File]::WriteAllText("$root/$name.ready",$env:TEMP)
if ($args[2] -eq '2' -and [int]$id -lt 2) {
    $peer = 1-[int]$id
    $until = [DateTime]::UtcNow.AddSeconds(30)
    while (![IO.File]::Exists("$root/probe-$peer.ready")) {
        if ([DateTime]::UtcNow -gt $until) { throw 'Parallel stage missing' }
        [Threading.Thread]::Sleep(10)
    }
}
[Console]::Write("probe-$id")
[Console]::Error.Write("observed-$id")
exit ([int]$args[3])
'@
    $plans = @(foreach ($id in 0..3) {
        $exit = if ($id -eq 0) { 7 } else { 0 }
        $call = @('-NoProfile','-NonInteractive','-CommandWithArgs',$command,"$scope/tmp","$id","$count","$exit")
        @{label="probe-$id";program=(Join-Path $PSHOME 'pwsh.exe');dir=$scope;arguments=$call;exit=$exit}
    })
    $refused = $false
    try { $null = Invoke-ParallelStages 'scheduler-control' @($plans[0],$plans[0]) $count }
    catch { if ($_.Exception.Message -cne 'Need distinct stage names') { throw }; $refused = $true }
    if (!$refused) { throw 'Scheduled two writers on one log' }
    $observed = Invoke-ParallelStages 'scheduler-control' $plans $count
    foreach ($plan in $plans) {
        $log = "$batch/logs/$($plan.label)"
        $meta = [IO.File]::ReadAllText("$log.end",$utf8) | ConvertFrom-Json
        if (!$observed[$plan.label] -or $meta.exit -ne $plan.exit -or $meta.elapsedMs -lt 0 -or
            [IO.File]::ReadAllText("$log.stdout",$utf8) -cne $plan.label -or
            [IO.File]::ReadAllText("$log.stderr",$utf8) -cne $plan.label.Replace('probe','observed')) {
            throw "Lost stage result $log"
        }
    }
}
function Invoke-FullCampaign {
    $program = Join-Path $PSHOME 'pwsh.exe'
    $driver = Join-Path $repo 'tools/Verify-SelfHost.ps1'
    function New-CampaignStage([string] $Step) {
        $call = @('-NoProfile','-NonInteractive','-File',$driver,'-Mode',$Step,'-Session',$Session,'-Jobs',"$Jobs")
        foreach ($option in 'VCVars','SignatureLibrary','Validator') {
            $value = Get-Variable -Name $option -ValueOnly
            if ($value) { $call += @("-$option",[IO.Path]::GetFullPath($value,(Get-Location).ProviderPath)) }
        }
        @{label="campaign-$Step";program=$program;arguments=$call;dir=$repo}
    }
    # Each child has its own compiler products, logs and temporary files.
    $stages = @((New-CampaignStage 'Recovery'),(New-CampaignStage 'Controls'))
    $completed = Invoke-ParallelStages 'reconstruction' $stages
    if ($completed['campaign-Recovery']) {
        $outcomes = Invoke-ParallelStages 'consumers' @((New-CampaignStage 'Programs'))
        if ($completed['campaign-Controls'] -and $outcomes['campaign-Programs']) {
            $null = Invoke-ParallelStages 'installation' @((New-CampaignStage 'Install'))
        }
    }
}
function Get-InputManifest {
    $entries = [ordered]@{}
    $files = @($inputNames)
    foreach ($sub in 'bootstrap/recovery','bootstrap/verify','bootstrap/host','bootstrap/surface/sample','bootstrap/surface/compute',
              'bootstrap/rivo/seed/controls',"$work/cases",'stdlib','implementation/wire/vectors','implementation/formalizer-demo/development') {
        $dir = Join-Path $repo $sub
        foreach ($item in Get-ChildItem -LiteralPath $dir -File -Recurse | Sort-Object FullName) {
            if ($item.Extension -cin '.trame','.trc','.hpp','.h','.cpp','.ps1','.cs') {
                $files += [IO.Path]::GetRelativePath($repo,$item.FullName).Replace('\','/')
            }
        }
    }
    foreach ($file in $files) { $entries[$file] = Get-Pin (Join-Path $repo $file) }
    foreach ($descriptor in 'compiler.trc','client.trc') {
        $parts = Get-SourceParts $descriptor
        foreach ($file in $parts.Keys) { $entries[$file] = $parts[$file] }
    }
    $entries
}
function Get-SourceParts([string] $Descriptor) {
    $entries = [ordered]@{}
    $raw = [IO.File]::ReadAllText((Join-Path $repo $descriptor),$utf8)
    $modules = [regex]::Matches($raw,"\[([A-Za-z0-9._/-]+\.trame) '([0-9a-f]{64})'\]")
    if ($modules.Count -lt 17 -or $modules.Count -gt 256) { throw 'Compiler part count' }
    foreach ($row in $modules) {
        $file = $row.Groups[1].Value
        if ($file -notmatch '^[A-Za-z0-9_][a-zA-Z0-9._-]*(/[a-zA-Z0-9_][a-zA-Z0-9._-]*)*\.trame$') {
            throw "Noncanonical source location $file"
        }
        $hash = Get-Pin (Join-Path $repo $file)
        if ($hash -cne $row.Groups[2].Value) { throw "Compiler source mismatch $file" }
        $entries.Add($file,$hash)
    }
    $entries
}
function Confirm-ToolBytes([string] $Label,[byte[]] $First,[byte[]] $Second) {
    if ([Linq.Enumerable]::SequenceEqual[byte]($First,$Second)) { return }
    $i = 0
    while ($i -lt $First.Length -and $i -lt $Second.Length -and $First[$i] -eq $Second[$i]) { ++$i }
    $a = [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($First))
    $b = [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($Second))
    throw "$Label differs at byte $i, SHA-256 $a versus $b"
}
function Confirm-ToolInputs([string] $Label,[Collections.IDictionary] $First,[Collections.IDictionary] $Second) {
    foreach ($set in 'inputs','libraries') {
        $left = $First[$set]
        $right = $Second[$set]
        if (!$left.Count -or $left.Count -ne $right.Count) { throw "$Label changed $set count" }
        foreach ($path in $left.Keys) {
            if ($left[$path] -cne $right[$path]) { throw "$Label changed $set member $path" }
        }
    }
}
function Save-ToolInputs([string] $Name,[string] $Source,[string] $Output,[string] $Directory,[string] $Label) {
    $record = Get-Content -Raw -LiteralPath "$Directory/$Name.includes.json" | ConvertFrom-Json
    $vc = [IO.Path]::GetFullPath($env:VCToolsInstallDir).TrimEnd('\') + '\'
    $sdk = [IO.Path]::GetFullPath($env:WindowsSdkDir).TrimEnd('\') + '\'
    $root = [IO.Path]::GetFullPath($repo).TrimEnd('\') + '\'
    $unit = [IO.Path]::GetFullPath($record.Data.Source)
    if ($unit -ine [IO.Path]::GetFullPath($Source)) { throw "Unexpected source $unit" }
    $sources = [ordered]@{}
    foreach ($item in @($unit) + @($record.Data.Includes)) {
        $path = [IO.Path]::GetFullPath($item)
        if ($path.StartsWith($root,[StringComparison]::OrdinalIgnoreCase)) {
            $relative = $path.Substring($root.Length).Replace('\','/')
            if ($relative -notmatch '^bootstrap/(recovery|verify)/[^/]+\.(cpp|hpp|h)$' -or
                !$inventory.Contains($relative) -or $inventory[$relative] -cne (Get-Pin $path)) {
                throw "Undeclared verification input $path"
            }
        } elseif (!$path.StartsWith($vc,[StringComparison]::OrdinalIgnoreCase) -and
                  !$path.StartsWith($sdk,[StringComparison]::OrdinalIgnoreCase)) {
            throw "Unexpected system include $path"
        }
        $sources[$path] = Get-Pin $path
    }
    $libs = [ordered]@{}
    foreach ($log in 'stdout','stderr') {
        foreach ($line in [IO.File]::ReadLines("$batch/logs/$Label.$log")) {
            if ($line -match '\b(D9002|LNK4044)\b') { throw "Ignored build option for $Name. $line" }
            if ($line -notmatch '(?i)\b([A-Z]:[\\/][^":\r\n]*?\.lib)\b') { continue }
            $lib = [IO.Path]::GetFullPath($Matches[1])
            if (!$lib.StartsWith($vc,[StringComparison]::OrdinalIgnoreCase) -and
                !$lib.StartsWith($sdk,[StringComparison]::OrdinalIgnoreCase)) { throw "Unexpected link input $lib" }
            if ([IO.File]::Exists($lib) -and !$libs.Contains($lib)) { $libs[$lib] = Get-Pin $lib }
        }
    }
    if (!$libs.Count) { throw "No library records for $Name" }
    $facts = [ordered]@{source=$unit;inputs=$sources;libraries=$libs;object=(Get-Pin "$Directory/$Name.obj");
        map=(Get-Pin "$Directory/$Name.map");image=(Get-Pin "$Directory/$Output")}
    Write-Record "$batch/logs/$Label.inputs.json" ($facts | ConvertTo-Json -Depth 4)
    Copy-Bound "$Directory/$Name.map" "$batch/logs/$Label.map" $facts.map
    if ($Label.StartsWith('repeat-',[StringComparison]::Ordinal)) {
        $primary = Get-Content -Raw -LiteralPath "$batch/logs/build-$Name.inputs.json" | ConvertFrom-Json -AsHashtable
        Confirm-ToolInputs $Name $primary $facts
    }
}
function Get-CampaignPin {
    $config = @('inputs.json','build.json','tools.json') | ForEach-Object { Get-Pin "$batch/$_" }
    [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($utf8.GetBytes(($config -join ' ')))).ToLowerInvariant()
}
function Confirm-Campaign([string] $Required) {
    $marker = "$batch/logs/$Required-recovery-passed"
    if (!(Test-Path -LiteralPath $marker -PathType Leaf) -or
        [IO.File]::ReadAllText($marker,$utf8) -cne (Get-CampaignPin)) {
        throw "$Required needs to pass on these exact inputs first"
    }
}
function Build-Tools {
    New-PrivateDirectory $batch
    New-PrivateDirectory $build
    New-PrivateDirectory $tools
    Initialize-Boundary $batch
    . (Join-Path $repo 'bootstrap/verify/exchange.ps1')
    Save-ExchangeArchive
    $inventory = Get-InputManifest
    Write-Record "$batch/inputs.json" ($inventory | ConvertTo-Json -Depth 4)
    if (!$VCVars) {
        $VCVars = Join-Path ([Environment]::GetFolderPath('ProgramFilesX86')) 'Microsoft Visual Studio/2022/BuildTools/VC/Auxiliary/Build/vcvars64.bat'
    }
    Assert-PlainPath $VCVars
    if ($VCVars -match '["&|%!\r\n]') { throw 'Use an ordinary Visual Studio path' }
    # Import the compiler environment for this process only.
    $processInfo = [Diagnostics.ProcessStartInfo]::new($env:ComSpec)
    $processInfo.UseShellExecute = $false
    $processInfo.RedirectStandardOutput = $true
    $processInfo.CreateNoWindow = $true
    $processInfo.Arguments = '/d /c call "' + $VCVars + '" >nul && set'
    $setup = [Diagnostics.Process]::Start($processInfo)
    try {
        $lines = $setup.StandardOutput.ReadToEnd()
        $setup.WaitForExit()
        if ($setup.ExitCode) { throw 'Developer toolchain unavailable' }
    } finally { $setup.Dispose() }
    $variables = 'PATH','VCToolsInstallDir','WindowsSdkDir','WindowsSDKVersion','VCToolsVersion'
    $values = @{}
    foreach ($row in $lines.Split([char]10)) {
        if ($row.TrimEnd() -match '^([^=]+)=(.*)$' -and $Matches[1] -in $variables) {
            $values[$Matches[1]] = $Matches[2]
        }
    }
    foreach ($key in $variables) {
        if (!$values[$key]) { throw "Missing $key in developer environment" }
        [Environment]::SetEnvironmentVariable($key,$values[$key],'Process')
    }
    foreach ($name in 'CL','_CL_','LINK','_LINK_') { [Environment]::SetEnvironmentVariable($name,$null,'Process') }
    $cl = Join-Path $env:VCToolsInstallDir 'bin/Hostx64/x64/cl.exe'
    $link = Join-Path $env:VCToolsInstallDir 'bin/Hostx64/x64/link.exe'
    $sdkLib = Join-Path $env:WindowsSdkDir ('Lib/' + $env:WindowsSDKVersion.TrimEnd('\'))
    $sdkInc = Join-Path $env:WindowsSdkDir ('Include/' + $env:WindowsSDKVersion.TrimEnd('\'))
    $env:LIB = (@((Join-Path $env:VCToolsInstallDir 'lib/x64'),"$sdkLib/ucrt/x64","$sdkLib/um/x64") -join ';')
    $env:INCLUDE = (@((Join-Path $env:VCToolsInstallDir 'include'),"$sdkInc/ucrt","$sdkInc/shared",
        "$sdkInc/um","$sdkInc/winrt","$sdkInc/cppwinrt") -join ';')
    $env:VSLANG = '1033'
    $toolset = @{compiler=(Get-Pin $cl); linker=(Get-Pin $link); setup=(Get-Pin $VCVars);
        version=$env:VCToolsVersion; kit=$env:WindowsSDKVersion; include=$env:INCLUDE; lib=$env:LIB}
    # Detached verification is exercised by trusted-host controls only.
    # The system and installed compiler PATHs are never searched.
    if (!$SignatureLibrary) { $SignatureLibrary = Join-Path $env:ProgramFiles 'Git/mingw64/bin/libcrypto-3-x64.dll' }
    $toolset.signatureLibrary = [IO.Path]::GetFullPath($SignatureLibrary)
    $toolset.signatureHash = if (Test-Path -LiteralPath $toolset.signatureLibrary -PathType Leaf) {
        Get-Pin $toolset.signatureLibrary
    } else { $null }
    $toolset.sqlite = Get-Pin (Join-Path ([Environment]::SystemDirectory) 'winsqlite3.dll')
    Write-Record "$batch/build.json" ($toolset | ConvertTo-Json)
    $recipe = [ordered]@{ launch='verify/launch.cpp'; protocol='verify/protocol.cpp';'recovery-verify'='recovery/main.cpp';
        recovery='recovery/main.cpp';'trame-inventory'='recovery/inventory_main.cpp';
        'trame-pair'='recovery/pair_main.cpp';'trame-adversary'='recovery/adversary_main.cpp';
        'recovery-service-tests'='recovery/service_tests.cpp';
        'recovery-event-io-tests'='recovery/event_io_tests.cpp';
        'recovery-bootstrap-io-tests'='recovery/bootstrap_io_tests.cpp';
        'recovery-trials-tests'='recovery/trials_tests.cpp';
        'recovery-historical-tests'='recovery/historical_tests.cpp';
        'recovery-proof-tests'='recovery/proof_tests.cpp';'recovery-scope-tests'='recovery/scope_tests.cpp';
        'recovery-preview-tests'='recovery/preview_tests.cpp';
        'recovery-approval-bridge-tests'='recovery/approval_bridge_tests.cpp';
        'recovery-approval-tests'='recovery/approval_tests.cpp';'trame-approval'='recovery/approval_bridge.cpp';
        'trame-closure'='recovery/closure_main.cpp';'recovery-closure-tests'='recovery/closure_tests.cpp';
        'recovery-inventory-tests'='recovery/inventory_tests.cpp';'recovery-tests'='recovery/tests.cpp' }
    $installed = [ordered]@{}
    $plans = @(foreach ($name in $recipe.Keys) {
        $source = Join-Path $repo ("bootstrap/" + $recipe[$name])
        $library = $name -ceq 'trame-approval'
        $file = if ($library) { "$name.dll" } else { "$name.exe" }
        $options = @('/nologo','/std:c++17','/MT','/O2','/EHsc','/utf-8','/W4','/Gy','/bigobj','/showIncludes',
                     '/sourceDependencies',"$name.includes.json","/Fo$name.obj","/Fe$file")
        if ($library) { $options += '/LD' }
        if ($name -eq 'recovery-verify') { $options += '/DRECOVERY_VERIFY_ONLY' }
        $options += @($source,'/link','/Brepro','/INCREMENTAL:NO','/OPT:REF','/VERBOSE:LIB',"/MAP:$name.map")
        @{label="build-$name";program=$cl;arguments=$options;dir="$build/$name";name=$name;source=$source;file=$file}
    })
    $command = 'Add-Type -Path $args[0] -OutputAssembly $args[1] -ErrorAction Stop'
    $source = "$repo/bootstrap/host/Vault.cs"
    $params = @('-NoProfile','-NonInteractive','-CommandWithArgs',$command,$source,"$build/private-storage/Vault.dll")
    $plans += @{label='build-private-storage';program=(Join-Path $PSHOME 'pwsh.exe');arguments=$params;
        dir="$build/private-storage";name='private-storage';source=$source;file='Vault.dll'}
    # Recompile the root tools last, from source in separate directories.
    # Keep both dependency records. Only the first set may enter the kit.
    $again = foreach ($plan in $plans) {
        if ($plan.name -cnotin 'launch','recovery','recovery-verify') { continue }
        $copy = $plan.Clone()
        $copy.label = "repeat-$($plan.name)"
        $copy.dir = "$build/$($copy.label)"
        $copy
    }
    if ($again.Count -ne 3) { throw 'Incomplete independent tool rebuild plan' }
    $plans += $again
    $results = Invoke-ParallelStages 'tools' $plans
    foreach ($item in $plans) {
        if (!$results[$item.label]) { continue }
        $name = $item.name
        $file = $item.file
        Invoke-Group "bind-$($item.label)" {
            if ($file -cne 'Vault.dll') { Save-ToolInputs $name $item.source $file $item.dir $item.label }
            $output = Join-Path $item.dir $file
            $pin = Get-Pin $output
            if ($item.label.StartsWith('repeat-',[StringComparison]::Ordinal)) {
                if (!$installed.Contains($file)) { throw "Missing primary tool $file" }
                Confirm-ToolBytes $name ([IO.File]::ReadAllBytes("$tools/$file")) ([IO.File]::ReadAllBytes($output))
                if ($pin -cne $installed[$file]) { throw "Changed tool receipt $file" }
            } else {
                Copy-Bound $output "$tools/$file" $pin
                $installed[$file] = $pin
            }
        }
    }
    if ($failures.Count -or $installed.Count -ne $recipe.Count+1) {
        Write-Record "$batch/logs/failed-tools.txt" ($failures -join [Environment]::NewLine)
        throw "One or more verification tools failed to build. See $batch/logs/failed-tools.txt"
    }
    Write-Record "$batch/tools.json" ($installed | ConvertTo-Json)
}
function Select-Scope([string] $Folder) {
    $script:scope = $Folder
    Assert-PlainPath $scope
    $script:pins = @{}
    foreach ($name in $installed.Keys) {
        if ($name -cnotin 'launch.exe','Vault.dll','trame-approval.dll') { $script:pins["bin/$name"] = $installed[$name] }
    }
}
function Test-SourceSelection {
    foreach ($file in $original.Keys) {
        $pin = Get-Pin (Join-Path $repo $file)
        if ($pin -cne $original[$file]) { throw "Source changed after freeze $file" }
    }
}
function Copy-StageFiles($Sources,[switch] $Additional) {
    foreach ($file in $pins.Keys) {
        if (!$file.StartsWith('bin/',[StringComparison]::Ordinal)) { continue }
        if ($Additional -and $file -ceq $checker) { continue }
        Copy-Bound (Join-Path $tools (Split-Path $file -Leaf)) "$scope/$file" $pins[$file]
    }
    foreach ($file in $Sources.Keys) {
        if ($Additional -and $compilerInputs.Contains($file)) { continue }
        if ([IO.Path]::GetExtension($file) -cin '.trame','.trc') {
            Copy-Bound (Join-Path $repo $file) (Join-Path $scope $file) $original[$file]
        }
    }
}
function Copy-Inputs([string] $Destination,[switch] $CompilerOnly) {
    New-PrivateDirectory $Destination
    Initialize-Boundary $Destination
    Select-Scope $Destination
    $subjects = $original
    if ($CompilerOnly) {
        $subjects = $compilerInputs
        $script:pins = @{$interpreter=$pins[$interpreter]; $checker=$pins[$checker]}
    }
    Copy-StageFiles $subjects
    $seen = [ordered]@{}
    foreach ($file in Get-ChildItem -LiteralPath $Destination -File -Recurse -Force) {
        if ($file.Extension -cnotin '.trame','.trc','.exe') { throw "Unexpected installed file $file" }
        $relative = [IO.Path]::GetRelativePath($Destination,$file.FullName).Replace('\','/')
        if (!$subjects.Contains($relative) -and !$pins.ContainsKey($relative)) { throw "Unexpected input $relative" }
        $seen.Add($relative,(Get-Pin $file.FullName))
    }
    if ($CompilerOnly) {
        if ($seen.Count -ne $subjects.Count+2) { throw 'Unexpected bootstrap input count' }
        Write-Record "$scope/logs/bootstrap-inputs.json" ($seen | ConvertTo-Json)
    }
}
function Test-OriginalInputs($Sources = $original) {
    foreach ($file in $Sources.Keys) {
        if ([IO.Path]::GetExtension($file) -cin '.trame','.trc' -and (Get-Pin "$scope/$file") -cne $original[$file]) {
            throw "Attempted source substitution $file"
        }
    }
}
function Close-Bootstrap {
    # The interpreter leaves the successor workspace before C0 first runs.
    $archive = "$batch/seed-recovery"
    New-PrivateDirectory $archive
    $source = Join-Path $scope $interpreter
    Assert-PlainPath $source
    if ((Get-Pin $source) -cne $pins[$interpreter]) { throw 'Changed bootstrap interpreter' }
    Move-Item -LiteralPath $source -Destination (Join-Path $archive 'recovery.exe') -ErrorAction Stop
    $pins.Remove($interpreter)
}
function Confirm-GenerationTools([string] $Folder,[hashtable] $Expected) {
    $count = 0
    foreach ($file in Get-ChildItem -LiteralPath $Folder -Force -File -Recurse) {
        if ($file.Extension -in '.dll','.lib','.a','.obj','.rlib','.rmeta','.node','.rs','.js','.mjs','.cjs','.jsx' -or
            $file.Name -in 'Cargo.toml','Cargo.lock','rust-toolchain','rust-toolchain.toml') { throw "Unexpected build input $($file.Name)" }
        if ($file.Extension -ine '.exe') { continue }
        $relative = [IO.Path]::GetRelativePath($Folder,$file.FullName).Replace('\','/')
        if (!$Expected.ContainsKey($relative)) { throw "Unexpected executable $relative" }
        if ((Get-Pin $file.FullName) -cne $Expected[$relative]) { throw "Changed executable $relative" }
        ++$count
    }
    if ($count -ne $Expected.Count) { throw 'Incomplete executable set' }
}
function Test-GenerationTools {
    $dir = "$scope/tmp/tools-probe"
    New-PrivateDirectory $dir
    $expected = @{'approved.exe'=$pins[$checker]}
    Copy-Bound "$scope/$checker" "$dir/approved.exe" $pins[$checker]
    Confirm-GenerationTools $dir $expected
    foreach ($leaf in 'source.rs','extra.exe','ghost.dll','Cargo.lock','extra.rlib','metadata.rmeta',
            'runtime.node','runner.js','loader.cjs','runner.mjs','preview.jsx','rust-toolchain.toml') {
        $message = if ($leaf -ceq 'extra.exe') { 'Unexpected executable' } else { 'Unexpected build input' }
        $path = "$dir/$leaf"
        Write-Record $path 'inert rejection control'
        try {
            Confirm-GenerationTools $dir $expected
            throw "Undeclared file accepted $path"
        } catch { if (!$_.Exception.Message.StartsWith($message,[StringComparison]::Ordinal)) { throw } }
        [IO.File]::Delete($path)
    }
    foreach ($bytes in @([byte[]](9,3,7),[byte[]](9,3),[byte[]](9,3,5,0))) {
        $at = if ($bytes.Length -eq 4) { 3 } else { 2 }
        try {
            Confirm-ToolBytes 'probe' ([byte[]](9,3,5)) $bytes
            throw 'Changed tool stream accepted'
        } catch { if (!$_.Exception.Message.StartsWith("probe differs at byte $at,",[StringComparison]::Ordinal)) { throw } }
    }
    $expectedRoot = @{inputs=@{header='v1'};libraries=@{library='v1'}}
    foreach ($bad in @(@{inputs=@{header='v2'};libraries=$expectedRoot.libraries},
                      @{inputs=$expectedRoot.inputs;libraries=@{other='v1'}},
                      @{inputs=$expectedRoot.inputs;libraries=@{}})) {
        try {
            Confirm-ToolInputs 'root' $expectedRoot $bad
            throw 'Changed tool inputs accepted'
        } catch { if (!$_.Exception.Message.StartsWith('root changed ',[StringComparison]::Ordinal)) { throw } }
    }
    # Retired selectors cannot inject a predecessor, even in a comparison.
    $driver = Get-Command (Join-Path $repo 'tools/Verify-SelfHost.ps1') -CommandType ExternalScript
    $modes = $driver.Parameters['Mode'].Attributes | Where-Object { $_ -is [Management.Automation.ValidateSetAttribute] }
    if ($driver.Parameters.ContainsKey('Stage0') -or $driver.Parameters.ContainsKey('Route') -or
        'Bridge' -in $modes.ValidValues -or 'Compare' -notin $modes.ValidValues) {
        throw 'Bootstrap selector boundary'
    }
    $expected['approved.exe'] = '0'*64
    try {
        Confirm-GenerationTools $dir $expected
        throw 'Substituted executable accepted'
    } catch { if ($_.Exception.Message -cne 'Changed executable approved.exe') { throw } }
}
function Save-Generation([string] $Name) {
    $file = "$Name/program.exe"
    $before = Get-Pin "$scope/$file"
    Start-Stage "$Name-admit" $checker @('check-bound','bound/sources.bin','bound/lengths.bin','compiler.trc',$Name)
    if ($Name -ne 'C0') {
        Start-Stage "$Name-compare" $checker @('generations','compiler.trc','C0',$Name)
    }
    if ((Get-Pin "$scope/$file") -cne $before) { throw "Changed $Name executable during admission" }
    $script:pins[$file] = $before
    $products = [ordered]@{}
    foreach ($member in Get-ChildItem -LiteralPath "$scope/$Name" -File -Force | Sort-Object Name) {
        $products[$member.Name] = Get-Pin $member.FullName
    }
    if ($products.Count -ne 11) { throw 'Compiler package membership' }
    Write-Record "$scope/logs/$Name-products.json" ($products | ConvertTo-Json)
}
function Invoke-Reconstruction {
    Copy-Inputs "$batch/recovery" -CompilerOnly
    Start-Stage 'freeze' $interpreter @('freeze','compiler.trc','bound')
    $stream = @('compare','bound/sources.bin','bound/lengths.bin')
    Start-Stage 'C0-build' $interpreter @('bootstrap','compiler.trc','C0') -Timeout 86400000
    Save-Generation 'C0'
    Close-Bootstrap
    foreach ($number in 1..3) {
        Confirm-GenerationTools $scope $pins
        Test-OriginalInputs $compilerInputs
        $source = 'C' + ($number - 1)
        $next = "C$number"
        Start-Stage "$next-build" "$source/program.exe" @('build','compiler.trc','--target','windows-x64',
            '--out',$next,'--events') -Observe $stream -Timeout 86400000
        Save-Generation $next
    }
    Confirm-GenerationTools $scope $pins
    Start-Stage 'all-generations' $checker @('generations','compiler.trc','C0','C1','C2','C3')
    $digest = Get-Pin "$scope/C3/manifest.trc"
    Start-Stage 'compiler-check' 'C2/program.exe' @('check','C3','--expect',$digest)
    Start-Stage 'compiler-replay' 'C3/program.exe' @('replay','C3','--out','confirmed','--expect',$digest)
    Save-Generation 'confirmed'
    Confirm-GenerationTools $scope $pins
    Start-Stage 'compiler-refuse-pin' 'C2/program.exe' @('check','C3','--expect',('0' * 64)) @(4)
    Test-OriginalInputs $compilerInputs
    Write-Record "$scope/generations.json" ($pins | ConvertTo-Json)
}
function Select-Generation([string] $Label = $Mode) {
    Confirm-Campaign 'Recovery'
    Select-Scope "$batch/recovery"
    Test-OriginalInputs $compilerInputs
    $chain = Get-Content -Raw -LiteralPath "$scope/generations.json" | ConvertFrom-Json -AsHashtable
    foreach ($number in 0..3) {
        $file = "C$number/program.exe"
        if ($chain[$file] -cne (Get-Pin "$scope/$file")) { throw "Changed compiler $file" }
        $script:pins[$file] = $chain[$file]
    }
    Start-Stage "$Label-identity" $checker @('generations','compiler.trc','C0','C1','C2','C3','confirmed')
    if ($Mode -eq 'Programs') { Copy-StageFiles $original -Additional }
    Test-OriginalInputs
}
function Compare-Generations {
    Confirm-Campaign 'Recovery'
    Select-Scope "$batch/recovery"
    Test-OriginalInputs $compilerInputs
    $prior = [IO.Path]::TrimEndingDirectorySeparator([IO.Path]::GetFullPath($Reference,(Get-Location).Path))
    Assert-PlainPath $prior
    if ($prior -eq $scope -or (Get-Pin "$prior/compiler.trc") -cne $original['compiler.trc']) {
        throw 'Expected a separate run with the same compiler sources'
    }
    # The other run contributes data only. Always use this run's admitted checker.
    $stages = @('C0','C1','C2','C3','confirmed')
    $other = foreach ($step in $stages) {
        $dir = Join-Path $prior $step
        Assert-PlainPath $dir
        $dir
    }
    Start-Stage 'cross-bootstrap' $checker (@('generations','compiler.trc') + $stages + @($other))
    Test-OriginalInputs $compilerInputs
}
function New-Descriptor([string] $File,[string[]] $Parts) {
    $rows = foreach ($part in $Parts) {
        $pin = Get-Pin "$scope/$part"
        "[$part '$pin']"
    }
    Write-Record "$scope/$File" ("!1 (format trame.sources/1 modules [" + ($rows -join ' ') + '])')
}
function Deny-Program([string] $Id,[string] $Target,[string] $Source,
                      [string[]] $Options = @(),[int[]] $Expected = @(4),[string] $Compiler = 'C2/program.exe') {
    $dir = "products/$Id"
    Start-Stage "$Id-deny" $Compiler (@('build',$Source,'--target',$Target,'--out',$dir) + $Options) $Expected
    if (Test-Path -LiteralPath "$scope/$dir") { throw "Unexpected publication $dir" }
}
function New-Mutation([string] $Source,[string] $Dest,[string] $Old,[string] $New) {
    $raw = [IO.File]::ReadAllText("$scope/$Source",$utf8)
    if ($raw.IndexOf($Old,[StringComparison]::Ordinal) -lt 0) { throw "Missing mutation site in $Source" }
    Write-Record "$scope/$Dest" ($raw.Replace($Old,$New))
}
function Test-Finite([string] $Target) {
    $id = $Target.Split('/')[0]
    Test-Program $id $Target 'examples/split.trame'
    # The source and history buffers have byte grants. The first table
    # spans both arms of split, including its exact branch boundary.
    $source = [IO.File]::ReadAllBytes("$scope/products/$id/source.um16")
    $paths = [IO.File]::ReadAllBytes("$scope/products/$id/paths.bin")
    if ($source.Length -ne 40 -or [BitConverter]::ToUInt16($source,6) -ne 8 -or $paths.Length -ne 2097152) {
        throw "Unexpected finite source or history extent for $id"
    }
    foreach ($x in 0,2048,2049,65535) {
        $seen,$taken = if ($x -le 2048) { 63,0 } else { 199,4 }
        if ([BitConverter]::ToUInt64($paths,16*$x) -ne $seen -or
            [BitConverter]::ToUInt64($paths,16*$x+8) -ne $taken) { throw "Wrong source history for $id at $x" }
    }
    if ($Target -notin 'rv64i/1','x86-64/1','aarch64/1') { return }
    # The unoptimized candidate must satisfy the plan before alternatives
    # are considered. Bind its entire instruction region, including setup.
    $costs = [IO.File]::ReadAllBytes("$scope/products/$id/costs.bin")
    $first = 2*136*8 + 16
    $post = [int][BitConverter]::ToUInt64($costs,$first)
    $map = [int][BitConverter]::ToUInt64($costs,$first+24)
    $bytes = [int][BitConverter]::ToUInt64($costs,$first+32)
    $body = $first + 40
    if ($bytes -le 0 -or $post -ne $source.Length -or
        [Convert]::ToHexString($costs,$body,$post) -cne [Convert]::ToHexString($source)) {
        throw "Missing original candidate for $id"
    }
    $code = [byte[]]::new($bytes)
    [array]::Copy($costs,($body+$post+$map),$code,0,$bytes)
    $pin = [Convert]::ToHexString($code).ToLowerInvariant()
    $plan = "inputs/$id-pin.trc"
    $wrong = "inputs/$id-stale.trc"
    Write-Record "$scope/$plan" "!1 (base '0000000000010000' format rivo.m2/1 pins [[0 '$pin']] profile $Target)"
    Test-Program "$id-pin" $Target 'examples/split.trame' -Options @('--plan',$plan) -Descriptor $plan
    $pinned = [IO.File]::ReadAllBytes("$scope/products/$id-pin/code.bin")
    if (![Linq.Enumerable]::SequenceEqual[byte]($code,$pinned)) { throw "Changed pinned region for $id" }
    $code[0] = $code[0] -bxor 1
    New-Mutation $plan $wrong $pin ([Convert]::ToHexString($code).ToLowerInvariant())
    $rejects = @{'stale'=$wrong}
    if ($id -ceq 'rv64i') {
        # The shorter RV winner differs inside the mandatory baseline.
        $winner = [IO.File]::ReadAllBytes("$scope/products/$id/code.bin")
        $only = "inputs/$id-winner.trc"
        New-Mutation $plan $only $pin ([Convert]::ToHexString($winner).ToLowerInvariant())
        $rejects['winner-only'] = $only
    }
    foreach ($case in $rejects.Keys) {
        $label = "$id-$case"
        Deny-Program $label $Target 'examples/split.trame' @('--plan',$rejects[$case])
        $why = [IO.File]::ReadAllText("$scope/logs/$label-deny.out",$utf8)
        if ($why -cnotmatch '^!1 \(code 91 exit 4 format trame\.local/1 part 0 value \d+\)\s*\z') {
            throw "Unexpected plan rejection in $label"
        }
    }
    foreach ($change in @(@('source-history','paths.bin',32784),@('winner','costs.bin',2184),
                         @('original-cost','costs.bin',($first+8)))) {
        $label,$member,$offset = $change
        $to = "inputs/$id-$label"
        New-Tampered "products/$id" $to $member $offset
        Start-Stage "$id-$label-refuse" $checker @('check-bound',"bindings/$id/sources.bin",
            "bindings/$id/lengths.bin","bindings/$id/input.trc",$to) @(2)
        Start-Stage "$id-$label-local" 'C3/program.exe' @('check',$to) @(4)
    }
}
function Confirm-C0Build([string] $Id,[string] $Target,[string] $Source,[switch] $Device) {
    $out = "replays/c0-$Id"
    $bound = "bindings/$Id"
    $build = @('build',$Source,'--target',$Target,'--out',$out)
    $compare = @('compare-packages',"$bound/sources.bin","$bound/lengths.bin","$bound/input.trc","products/$Id",$out)
    if ($Device) {
        $build += @('--player',$player)
        $compare += @($player)
    }
    Start-Stage "c0-$Id-build" 'C0/program.exe' $build
    Start-Stage "c0-$Id-compare" $checker $compare
    if ((Get-Pin "$scope/$out/program.exe") -cne $pins["products/$Id/program.exe"]) {
        throw "C0 application changed after admission for $Id"
    }
}
function Test-Native {
    $case = "$work/cases/native"
    Invoke-Group 'calendar' { Test-Program 'calendar' 'windows-x64' "$case/calendar.trame" -RunExit 97 }
    Invoke-Group 'wide' { Test-Program 'wide' 'windows-x64' "$case/pairs.trame" -RunExit 31 }
    foreach ($fault in 'overflow','recurse') {
        Invoke-Group $fault { Test-Program $fault 'windows-x64' "$case/$fault.trame" -RunExit 5 }
    }
    Invoke-Group 'library-client' {
        $parts = @('stdlib/numbers/scalar.trame',"$case/freight.trame")
        New-Descriptor 'freight.trc' $parts
        Test-Program 'freight' 'windows-x64' 'freight.trc' -Parts $parts -Descriptor 'freight.trc' -RunExit 77
        Invoke-Group 'c0-library' { Confirm-C0Build 'freight' 'windows-x64' 'freight.trc' }
        New-Mutation 'freight.trc' 'stale.trc' (Get-Pin "$scope/$($parts[1])") ('0' * 64)
        Deny-Program 'stale' 'windows-x64' 'stale.trc'
        New-Descriptor 'forward.trc' @($parts[1],$parts[0])
        Deny-Program 'forward' 'windows-x64' 'forward.trc'
        $diagnostic = [IO.File]::ReadAllText("$scope/logs/forward-deny.out",$utf8)
        if ($diagnostic.TrimEnd() -cne '!1 (code 67 exit 4 format trame.local/1 part 0 value 48)') {
            throw 'Forward reference did not identify its original import'
        }
        New-Descriptor 'duplicate.trc' @($parts[0],$parts[0],$parts[1])
        Deny-Program 'duplicate' 'windows-x64' 'duplicate.trc'
        New-Mutation $parts[1] 'wrong.trame' 'ceil_div_contract' 'other_contract'
        New-Descriptor 'wrong.trc' @($parts[0],'wrong.trame')
        Deny-Program 'contract' 'windows-x64' 'wrong.trc'
    }
    Invoke-Group 'local-call' {
        # The operand named call is a local. Only a declaration can require
        # an imported procedure, even when that procedure is never called.
        New-Mutation "$case/pairs.trame" 'local.trame' 'ready' 'call'
        Test-Program 'local' 'windows-x64' 'local.trame' -RunExit 31
        New-Mutation 'local.trame' 'unresolved.trame' 'decls [' 'decls [ [import bool procedure bool_contract]'
        Deny-Program 'unresolved' 'windows-x64' 'unresolved.trame'
    }
    Invoke-Group 'rename' {
        New-Mutation "$case/pairs.trame" 'renamed.trame' 'product' 'multiplyPair'
        New-Mutation 'renamed.trame' 'spaced.trame' ' [fn ' "  [fn    "
        Test-Program 'names' 'windows-x64' 'spaced.trame' -RunExit 31
        New-Mutation "$case/pairs.trame" 'cold.trame' "[u32 '51']" "[u64 '51']"
        Deny-Program 'cold' 'windows-x64' 'cold.trame'
        New-Mutation "$case/pairs.trame" 'extra.trame' '])' ']) +'
        Deny-Program 'extra' 'windows-x64' 'extra.trame'
    }
    foreach ($target in 'um16/1','web-um16/1','rv64i/1','x86-64/1','aarch64/1') {
        Invoke-Group $target { Test-Finite $target }
    }
    Invoke-Group 'kernel-module' { Test-Program 'kernel' 'kernel/1' 'bootstrap/surface/sample/clock.trame' }
    Invoke-Group 'graphics' {
        Test-Program 'graphics' 'graphics/1' 'bootstrap/surface/sample/dial.trame'
        Test-Shader 'standalone' 'products/graphics/graphics.spv'
    }
}
function Test-SeedInvocation([string] $Name,[string] $Suffix,[bigint] $Word,
                              [int] $Read = 16,[int] $Write = 16,[int] $Fuel = 200) {
    $id = "seed-$Name-$Suffix"
    $hex = [Convert]::ToHexString($Word.ToByteArray($true,$false)).ToLowerInvariant().PadRight(32,'0')
    $job = "inputs/$id.trc"
    Write-Record "$scope/$job" ("!1 (args [[ptr 0 0] [ptr 1 0]] buffers [[16 '$hex' $Read 0] " +
        "[16 '' 16 $Write]] format rivo.job/1 fuel $Fuel)")
    Invoke-SeedRun $id $Name $job "inputs/export-$Name.bin"
    $expected = if ($Fuel -eq 2) { 'fuel' }
                elseif ($Read -lt 16 -or $Write -lt 16) { 'grant' }
                elseif ($Name -eq 'division' -and ($Word % 64) -eq 0) { 'division-by-zero' }
                else { 'ok' }
    $record = [IO.File]::ReadAllText("$scope/products/$id/result.trc",$utf8)
    if ($record -cnotmatch ("\bstatus " + $expected + ' ticks (\d+) trace ')) { throw "Seed outcome $id" }
    $ticks = [int]$Matches[1]
    $digest = Get-CompactDigest (Get-Pin "$scope/products/$id/result.trc")
    $prior = [regex]::Match($seedReceipt,'\['+$Name+' [^[]+\[((?:\[[^\]]+\] ?)+)\]')
    if (!$prior.Success) { throw "Unbound seed series $Name" }
    $rows = [regex]::Matches($prior.Groups[1].Value,'\[[^\]]+\]')
    $ordinal = switch ($Suffix) {
        'read' { $samples[$Name].Count+1 }
        'write' { $samples[$Name].Count }
        'fuel' { $samples[$Name].Count+2 }
        'rollback' { $samples[$Name].Count+3 }
        default { [int]$Suffix }
    }
    if ($rows[$ordinal].Value -cne "[$expected $ticks $digest]") { throw "Seed observation differs $id" }
}
function Test-Systems {
    $mask = [bigint]::Pow(2,128) - 1
    $samples = [ordered]@{
        arithmetic=@(0,1,39,([bigint]::Pow(2,125)+15),$mask)
        loop=@(0,1,5,6,15,($mask-12))
        division=@(1,37,$mask,0,64)
        edges=@(0,6,7,$mask)
    }
    foreach ($name in $samples.Keys) {
        $index = 0
        foreach ($word in $samples[$name]) {
            Invoke-Group "seed-$name-$index" { Test-SeedInvocation $name "$index" $word }
            ++$index
        }
        Invoke-Group "seed-$name-write" { Test-SeedInvocation $name 'write' 1 -Write 0 }
        Invoke-Group "seed-$name-read" { Test-SeedInvocation $name 'read' 1 -Read 0 }
        Invoke-Group "seed-$name-fuel" { Test-SeedInvocation $name 'fuel' 1 -Fuel 2 }
    }
    Invoke-Group 'rollback' { Test-SeedInvocation 'division' 'rollback' 37 -Write 2 }
    Invoke-Group 'static' { Test-Program 'sys-static' 'rivo.sys-x64/1' 'examples/put.trame' }
    Invoke-Group 'scheduled' {
        Test-Program 'scheduled-static' 'systems/1' 'examples/put.trame'
        foreach ($kind in 'products','replays') {
            $events = [IO.FileInfo]::new("$scope/$kind/scheduled-static/events.bin")
            if (!$events.Exists -or $events.Length -ne 0) { throw "Expected empty static event file in $kind" }
        }
    }
    foreach ($case in 'put','outside','denied','actor','short','overrun') {
        Invoke-Group "schedule-$case" {
            $job = @('--job',"$work/cases/systems/$case.trc")
            if ($case -in 'put','outside') {
                Test-Program "schedule-$case" 'systems/1' 'examples/put.trame' -Options $job
                if ([IO.FileInfo]::new("$scope/products/schedule-$case/events.bin").Length -eq 0) {
                    throw "Missing scheduled execution history for $case"
                }
            } else {
                Deny-Program "schedule-$case" 'systems/1' 'examples/put.trame' $job @(4,5)
            }
        }
    }
}
function Test-PortJob([string] $Label,[string] $Entry,[string] $Values,[string] $Ports,
                      [string] $Objects = '',[string] $Schedule = '',[string] $Faults = '',
                      [switch] $Reject,[string] $Change = '',[string] $Replacement = '') {
    Invoke-Group "port-$Label" {
        $id = "port-$Label"
        $job = "inputs/$id.trc"
        $text = $portModel.Replace('entry gpio_update args [[15 0] [3 0]] objects []',
            "entry $Entry args [$Values] objects [$Objects]")
        $events = if ($Faults) { "faults [$Faults] " } else { '' }
        $text = $text.Replace('ports [[0 input read 165 0] [0 output write 163 0]] schedule []',
            "ports [$Ports] " + $events + "schedule [$Schedule]")
        if ($Change) {
            if (!$text.Contains($Change)) { throw "Missing $id mutation" }
            $text = $text.Replace($Change,$Replacement)
        }
        Write-Record "$scope/$job" $text
        if ($Reject) { Deny-Program $id 'systems/1' $hardware @('--job',$job) @(4,5) }
        else { Test-Program $id 'systems/1' $hardware -Options @('--job',$job) }
    }
}
function Test-Ports {
    $portModel = [IO.File]::ReadAllText("$scope/$work/cases/ports/gpio.trc",$utf8)
    $source = [IO.File]::ReadAllBytes("$scope/$hardware")
    $binding = 'PortsModel ' + $source.Length + " '" + (Get-Pin "$scope/$hardware") + "'"
    if ($portModel.Split($binding,[StringSplitOptions]::None).Length -ne 17) { throw 'Device registry binding' }
    Invoke-Group 'ports-default' {
        Test-Program 'port-gpio' 'systems/1' $hardware -Options @('--job',"$work/cases/ports/gpio.trc")
    }
    $normal = '[0 input read 0 0]'
    $task = '[task 0 0]'
    $arm = "[flip Model1 0 input 7] $task $task $task $task $task"
    $grant = '[Model1 0 input 7]'
    Test-PortJob 'alarm' 'alarm' '' $normal
    Test-PortJob 'escaped' "'al\u{61}rm'" '' $normal
    Test-PortJob 'alarm-fault' 'alarm' '' $normal -Schedule $arm -Faults $grant
    Test-PortJob 'other-revision' 'alarm' '' $normal -Schedule $arm -Faults '[Model2 0 input 7]' -Reject
    Test-PortJob 'location' 'alarm' '' $normal -Schedule $arm -Faults '[Model1 0 input 6]' -Reject
    Test-PortJob 'write-fault' 'alarm' '' $normal -Faults '[Model1 0 output 7]' -Reject
    Test-PortJob 'range' 'alarm' '' $normal -Faults '[Model1 0 input 32]' -Reject
    Test-PortJob 'unbound' 'alarm' '' $normal -Change '[device 2]' -Replacement '' -Reject
    Test-PortJob 'port-width' 'alarm' '' $normal -Change 'sample read u16' -Replacement 'sample read u8' -Reject
    Test-PortJob 'queue' 'alarm' '' "$normal $normal" -Reject
    Test-PortJob 'import' 'gpio' '' $normal -Reject
    Test-PortJob 'unknown' 'inexistent' '' $normal -Reject
    Test-PortJob 'old-format' 'alarm' '' $normal -Change 'trame.run/2' -Replacement 'trame.run/1' -Reject
    Test-PortJob 'uart' 'uart_send' '[65 0] [3 0]' '[1 status read 0 0] [1 status read 1 0] [1 tx write 65 0]'
    Test-PortJob 'uart-stall' 'uart_send' '[65 0] [2 0]' '[1 status read 0 0] [1 status read 0 0]'
    Test-PortJob 'uart-none' 'uart_send' '[65 0] [0 0]' ''
    Test-PortJob 'uart-lost' 'uart_send' '[65 0] [1 0]' '[1 status read 1 0] [1 tx write 66 0]' -Reject
    Test-PortJob 'elapsed' 'timer_elapsed' '[18446744073709551614 0]' '[2 counter read 3 0]'
    Test-PortJob 'spi' 'spi_exchange' '[37 0]' '[3 tx write 37 0] [3 status read 1 0] [3 rx read 255 0]'
    Test-PortJob 'spi-busy' 'spi_exchange' '[37 0]' '[3 tx write 37 0] [3 status read 0 0]'
    foreach ($ack in 1,0) {
        Test-PortJob "i2c-$ack" 'i2c_write' '[127 0] [42 0]' (
            "[4 control write 1 0] [4 address write 254 0] [4 tx write 42 0] [4 status read $ack 0] [4 control write 2 0]")
    }
    Test-PortJob 'i2c-invalid' 'i2c_write' '[128 0] [42 0]' ''
    Test-PortJob 'adc' 'adc_sample' '[15 0]' '[5 channel write 15 0] [5 control write 1 0] [5 status read 1 0] [5 sample read 61699 0]'
    Test-PortJob 'adc-busy' 'adc_sample' '[15 0]' '[5 channel write 15 0] [5 control write 1 0] [5 status read 0 0]'
    Test-PortJob 'adc-invalid' 'adc_sample' '[16 0]' ''
    $buf = "[1 '00000000' '00000000']"
    $dma = '[1 1] [3 0]'
    $close = "[visible 6 1] $task $task"
    $complete = "[complete 6 1 0 2 '6162']"
    Test-PortJob 'dma' 'dma_receive' $dma '' $buf "$task [timeout 6 1] $complete $close"
    Test-PortJob 'dma-cancel' 'dma_receive' $dma '' $buf "$task [cancel 6 1] [cancelled 6 1] $close"
    Test-PortJob 'dma-race' 'dma_receive' $dma '' $buf "$task [cancel 6 1] $complete $close"
    Test-PortJob 'dma-no-return' 'dma_receive' $dma '' $buf "$task [timeout 6 1] $task $task" -Reject
    Test-PortJob 'dma-early' 'dma_receive' $dma '' $buf "$task $complete $task $task" -Reject
    Test-PortJob 'dma-long' 'dma_receive' $dma '' $buf "$task [complete 6 1 0 4 '01020304'] $close" -Reject
    Test-PortJob 'dma-stale' 'dma_receive' $dma '' $buf "$task $complete $complete $close" -Reject
    Test-PortJob 'dma-wrong' 'dma_receive' $dma '' $buf "$task [complete 6 2 0 2 '6162'] $close" -Reject
    $send = "$task [complete 6 1 0 3 ''] $close"
    Test-PortJob 'send' 'dma_send' $dma '' "[1 '00616263' '00010101']" $send
    Test-PortJob 'uninitialized' 'dma_send' $dma '' "[1 '00616263' '00010001']" $send -Reject
}
function Test-Browser {
    $base = "$work/cases/web"
    $app = "$base/clicks-app.trame"
    $module = "$base/clicks.trame"
    $pair = @('--module',$module)
    Invoke-Group 'web-palette' { Test-Program 'web-palette' 'web-app/1' 'examples/palette.trame' }
    Invoke-Group 'web-toggle' { Test-Program 'web-toggle' 'web-app/1' "$base/toggle.trame" }
    Invoke-Group 'web-clicks' { Test-Program 'web-clicks' 'web-app/1' $app @($app,$module) $pair }
    Invoke-Group 'web-missing' { Deny-Program 'web-missing' 'web-app/1' $app }
    Invoke-Group 'web-extra' { Deny-Program 'web-extra' 'web-app/1' "$base/toggle.trame" $pair }
    Invoke-Group 'web-stale' {
        New-Mutation $module 'inputs/alias.trame' 'state' 'other'
        Deny-Program 'web-stale' 'web-app/1' $app @('--module','inputs/alias.trame')
    }
    Invoke-Group 'web-hook' {
        New-Mutation $app 'inputs/missing.trame' 'view display' 'view unknown'
        Deny-Program 'web-hook' 'web-app/1' 'inputs/missing.trame' $pair @(4,5)
    }
    Invoke-Group 'web-cold' {
        New-Mutation $module 'inputs/web-cold.trame' "[u16 '1']" "[u32 '1']"
        New-Mutation $app 'inputs/cold-app.trame' (Get-Pin "$scope/$module") (Get-Pin "$scope/inputs/web-cold.trame")
        Deny-Program 'web-cold' 'web-app/1' 'inputs/cold-app.trame' @('--module','inputs/web-cold.trame')
    }
    foreach ($row in @(@('queue','queue 1','queue 0',4),@('guards','guard arg','guard +',5),
        @('read','decimal left','decimal arg',4),@('duplicate','[left right]','[right right]',4))) {
        Invoke-Group $row[0] {
            $name = "web-$($row[0])"
            New-Mutation "$base/toggle.trame" "inputs/$name.trame" $row[1] $row[2]
            Deny-Program $name 'web-app/1' "inputs/$name.trame" -Expected @($row[3])
        }
    }
}
function New-Tampered([string] $From,[string] $To,[string] $Member,[int] $At) {
    New-PrivateDirectory "$scope/$To"
    foreach ($item in Get-ChildItem -LiteralPath "$scope/$From" -Force -File) {
        if ($item.Name -cnotin @($Member,'manifest.trc')) {
            Copy-Bound $item.FullName "$scope/$To/$($item.Name)" (Get-Pin $item.FullName)
        }
    }
    $raw = [IO.File]::ReadAllBytes("$scope/$From/$Member")
    $raw[$At] = $raw[$At] -bxor 1
    Write-Fresh "$scope/$To/$Member" $raw
    $old = Get-CompactDigest (Get-Pin "$scope/$From/$Member")
    $new = Get-CompactDigest (Get-Pin "$scope/$To/$Member")
    New-Mutation "$From/manifest.trc" "$To/manifest.trc" $old $new
}
function Test-Refusals {
    foreach ($member in 'program.exe','origins.bin','map.bin','sites.tsv','code.words','linked.trame') {
        Invoke-Group "tamper-$member" {
            $label = 'corrupt-' + $member.Split('.')[0]
            $to = "inputs/$label"
            New-Tampered 'products/wide' $to $member -1
            Start-Stage "$label-refuse" $checker @('check',$to) @(2)
            Start-Stage "$label-local" 'C3/program.exe' @('check',$to) @(4)
        }
    }
    Invoke-Group 'consistent-wrong' {
        # The same wrong program, including a renewed digest, in both
        # generations. This must fail even when a byte comparison agrees.
        New-Tampered 'C3' 'inputs/wrong1' 'program.exe' 0x5000
        New-Tampered 'C3' 'inputs/wrong2' 'program.exe' 0x5000
        Start-Stage 'wrong-generations' $checker @('generations','compiler.trc','inputs/wrong1','inputs/wrong2') @(2)
    }
    Invoke-Group 'substitute' {
        Start-Stage 'substitute' $checker @('check-bound','bindings/wide/sources.bin',
            'bindings/wide/lengths.bin','bindings/wide/input.trc','products/names') @(2)
    }
    Invoke-Group 'unexpected-file' {
        $to = 'inputs/extra'
        New-PrivateDirectory "$scope/$to"
        foreach ($file in Get-ChildItem -LiteralPath "$scope/products/wide" -File) {
            Copy-Bound $file.FullName "$scope/$to/$($file.Name)" (Get-Pin $file.FullName)
        }
        Write-Record "$scope/$to/extra" 'unknown'
        Start-Stage 'extras-refuse' $checker @('check',$to) @(2)
        Start-Stage 'extras-local' 'C2/program.exe' @('check',$to) @(4)
    }
    Invoke-Group 'occupied' {
        $pin = Get-Pin "$scope/products/wide/manifest.trc"
        Start-Stage 'occupied' 'C2/program.exe' @('build',"$work/cases/native/calendar.trame",
            '--target','windows-x64','--out','products/wide') @(6)
        if ((Get-Pin "$scope/products/wide/manifest.trc") -cne $pin) { throw 'Occupied product replaced' }
        Start-Stage 'retained' $checker @('check','products/wide')
    }
}
function Get-SectionPin([byte[]] $Bytes,[int] $First,[int] $End) {
    $sha = [Security.Cryptography.SHA256]::Create()
    try { [Convert]::ToHexString($sha.ComputeHash($Bytes,$First,($End-$First))) }
    finally { $sha.Dispose() }
}
function Test-AppOptions {
    $alt = 'inputs/alt'
    New-PrivateDirectory "$scope/$alt"
    foreach ($file in $compute[0..3]) {
        $leaf = Split-Path -Leaf $file
        if ($leaf -eq 'main.trame') { $leaf = 'compute2.trame' }
        Copy-Bound "$scope/$file" "$scope/$alt/$leaf" $original[$file]
    }
    $path = 'inputs/alternate-root.trc'
    Write-Record "$scope/$path" '!1 (format trame.device/1 unit compute2)'
    $args2 = @('--player',$player,'--unit','compute2')
    Test-Program 'alt-root' 'device/1' $alt -Options $args2 -Descriptor $path
    Confirm-Application 'alt-root' -Device
    foreach ($file in 'code.words','linked.trame','program.exe') {
        if ((Get-Pin "$scope/products/alt-root/$file") -cne (Get-Pin "$scope/products/scan/$file")) {
            throw "Root filename affected $file"
        }
    }
    foreach ($entry in @(@('path','..\bad'),@('dot','file.name'),@('number','12'),@('device','LPT1'),
                         @('long',('a'*65)))) {
        Deny-Program "bad-unit-$($entry[0])" 'device/1' $alt @('--player',$player,'--unit',$entry[1])
    }
    Deny-Program 'surface-unit' 'surface/1' $sample @('--unit','main') @(2)
    Deny-Program 'device-tune' 'device/1' $scan @('--tune',$path) @(2)
    Start-Stage 'other-root' $checker @('application-bound',$alt,$player,'products/scan/input.trc','products/alt-root') @(2)
}
function Test-AppFeedback {
    $app = 'inputs/feedback'
    New-PrivateDirectory "$scope/$app"
    foreach ($file in $clock[0..3]) {
        $leaf = Split-Path -Leaf $file
        if ($leaf -ceq 'clock.trame') {
            New-Mutation $file "$app/$leaf" '    return */ a b c' ("    if eq a 0 ::" + [char]10 +
                '      return 0' + [char]10 + '    return */ a b c')
        } else { Copy-Bound "$scope/$file" "$scope/$app/$leaf" $original[$file] }
    }
    $request = 'inputs/training.trc'
    Write-Record "$scope/$request" '!1 (format trame.training/1 runs [[812 0 60] [4294967172 1 245]])'
    $option = @('--player',$player)
    Test-Program 'trained' 'surface/1' $app -Options ($option + @('--train',$request)) -Descriptor $request
    Confirm-Application 'trained' -Instrumented
    $result = 'logs/trained-train.out'
    $profile = [IO.File]::ReadAllText("$scope/$result",$utf8)
    if (!$profile.Contains('branches [[0 305]') -or !$profile.Contains('runs [[812 0 60 3932160] [4294967172 1 245 16056320]]')) {
        throw 'Training cases or branch counts'
    }
    Test-Program 'guided' 'surface/1' $app -Options ($option + @('--tune',$result)) -Descriptor $result
    Confirm-Application 'guided' -Tuned
    Test-Program 'unguided' 'surface/1' $app -Options $option
    Confirm-Application 'unguided'
    foreach ($member in 'code.words','origins.bin','sites.tsv','linked.trame','map.bin') {
        $equal = (Get-Pin "$scope/products/guided/$member") -ceq (Get-Pin "$scope/products/unguided/$member")
        if (!$equal) { throw "Tuning changed $member" }
    }
    $normal = [IO.File]::ReadAllBytes("$scope/products/unguided/program.exe")
    $guided = [IO.File]::ReadAllBytes("$scope/products/guided/program.exe")
    $start = 0x5000
    $extent = [BitConverter]::ToUInt32($guided,0x1d8+12)
    if ($extent -le $start -or $extent -gt $normal.Length -or
        (Get-SectionPin $normal $start $extent) -ceq (Get-SectionPin $guided $start $extent)) {
        throw 'No change to the selected instructions'
    }
    Start-Stage 'plain-cannot-train' 'products/unguided/program.exe' @('--train') @(1)
    Deny-Program 'unbound-profile' 'surface/1' $sample ($option + @('--tune',$result))
    Deny-Program 'wrong-mode' 'surface/1' $app ($option + @('--tune',$request))
    foreach ($item in @(@('zero-steps',' 60]',' 0]'),@('step-cap',' 60]',' 4097]'),
                         @('aggregate','812 0 60]','812 0 4096] [13 1 4096]'),
                         @('seed','4294967172','4294967296'),@('unknown','runs','tasks'))) {
        $file = "inputs/$($item[0]).trc"
        New-Mutation $request $file $item[1] $item[2]
        Deny-Program "train-$($item[0])" 'surface/1' $app ($option + @('--train',$file))
    }
    foreach ($item in @(@('lost','[0 305]',''),@('extra','[0 305]','[0 305] [0 0]'),
                         @('budget','[0 305]','[0 18446744073709551615]'),
                         @('signed','[0 305]','[0 -1]'))) {
        $file = "inputs/count-$($item[0]).trc"
        New-Mutation $result $file $item[1] $item[2]
        Deny-Program "tune-$($item[0])" 'surface/1' $app ($option + @('--tune',$file))
    }
    $wrong = 'inputs/sum.trc'
    New-Mutation $result $wrong '3932160]' '3932161]'
    Test-Program 'changed-total' 'surface/1' $app -Options ($option + @('--tune',$wrong)) -Descriptor $wrong
    Start-Stage 'detect-sum' 'products/changed-total/program.exe' @('--train') @(1)
}
function Test-Applications {
    $sample = 'bootstrap/surface/sample'
    $scan = 'bootstrap/surface/compute'
    $clock = @("$sample/main.trame","$sample/clock.trame","$sample/dial.trame","$sample/README.trame",$player)
    $compute = @("$scan/main.trame","$scan/helper.trame","$scan/parallel.trame","$scan/graph.trame",$player)
    Invoke-Group 'clock' { Test-Program 'clock' 'surface/1' $sample $clock @('--player',$player) }
    Invoke-Group 'scan' {
        Test-Program 'scan' 'device/1' $scan $compute @('--player',$player)
        Invoke-Group 'c0-device' { Confirm-C0Build 'scan' 'device/1' $scan -Device }
    }
    Invoke-Group 'runtime-pin' {
        New-Mutation $player 'inputs/other-player.trame' 'WinPlayerV1' 'BadPlayerV1'
        Deny-Program 'other-player' 'device/1' $scan @('--player','inputs/other-player.trame') @(4,5)
    }
    Invoke-Group 'clock-admission' { Confirm-Application 'clock' }
    Invoke-Group 'scan-admission' { Confirm-Application 'scan' -Device }
    Invoke-Group 'device-entry' { Test-AppOptions }
    Invoke-Group 'cpu-guidance' { Test-AppFeedback }
    Invoke-Group 'independent-graphics' { Test-Shader 'standalone-graph' 'products/graph/graphics.spv' }
    Write-Record "$scope/programs.json" ($pins | ConvertTo-Json)
}
function Test-ClientResult([string] $Label,[string] $Id,[string[]] $Tokens,
                           [int] $Status,[string] $Pattern,[switch] $Fixture) {
    $policy = if ($Fixture) { 'service' } else { 'audit' }
    $name = "client-command-$Label"
    Start-Stage $name "products/$Id/program.exe" $Tokens @($Status) -Policy $policy -Timeout 120000
    $text = [IO.File]::ReadAllText("$scope/logs/$name.out",$utf8)
    if ($text -cnotmatch '\A!1 \(diagnostics \[[^\r\n]*\] exit ([0-6]) format trame.result/1 run [^ \r\n]+ value .+\)\n\z' -or
        [int]$Matches[1] -ne $Status -or $text -cnotmatch $Pattern) {
        throw "Unexpected protected-command result $name"
    }
}
function Test-Clients {
    $descriptor = [IO.File]::ReadAllText("$scope/client.trc",$utf8)
    $parts = @([regex]::Matches($descriptor,"\[([A-Za-z0-9._/-]+\.trame) '([0-9a-f]{64})'\]") |
        ForEach-Object { $_.Groups[1].Value })
    Invoke-Group 'client-default' {
        Test-Program 'client' 'client/1' 'client.trc' -Parts $parts -Descriptor 'client.trc'
        Start-Stage 'client-no-authority' $checker @('check','products/client') @(3)
        $reason = [IO.File]::ReadAllText("$scope/logs/client-no-authority.err",$utf8)
        if ($reason.TrimEnd() -cne "!1 (format trame.recovery-result/1 status unsupported part 0 offset 0 message 'client verification requires the separately selected complete client descriptor')") {
            throw 'The checker must require a separately selected client descriptor'
        }
    }
    $invalid = @(
        @('missing-target','build','o','--profile','UM-S','--out','dir'),
        @('duplicate-option','build','o','--target','web','--out','d','--out','d'),
        @('mixed','build','o','--target','web-um16','--profile','UM-S','--out','d'),
        @('noncanonical','run','dir','01'), @('out-of-range','run','dir','65536'),
        @('missing-scope','analyze','task1','--out','d'),
        @('identifier','explain','../x'), @('empty','replay',''), @('drive','replay','C:ambiguous'),
        @('redirect','build','source','--target','windows-x64','--out','x'),
        @('switch','replay','--service'), @('fallback','build','o','--profile','UM16','--out','d','--disable-check','true'))
    foreach ($row in $invalid) {
        Invoke-Group $row[0] {
            Test-ClientResult $row[0] 'client' $row[1..($row.Count-1)] 4 'code command\.invalid '
        }
    }
    Invoke-Group 'missing-service' {
        Test-ClientResult 'missing-service' 'client' @('build','o','--profile','UM16','--out','d') 5 'protected Trame host is not installed'
        Test-ClientResult 'missing-profile' 'client' @('build','o','--profile','other','--out','d') 5 'requested profile is unsupported'
    }
    Invoke-Group 'client-substitute-source' {
        $last = $parts[-1]
        $alt = 'alternate.trame'
        $other = [IO.File]::ReadAllText("$scope/$last",$utf8) + " "
        Write-Record "$scope/$alt" $other
        $old = Get-Pin "$scope/$last"
        $changed = $descriptor.Replace($last,$alt).Replace($old,(Get-Pin "$scope/$alt"))
        Write-Record "$scope/alternate.trc" $changed
        Deny-Program 'client-other' 'client/1' 'alternate.trc'
        Deny-Program 'client-plain' 'client/1' $last
        Deny-Program 'wrong-descriptor' 'client/1' 'compiler.trc'
    }
    $hostPath = [IO.Path]::GetFullPath("$scope/bin/protocol.exe")
    $literal = $hostPath.Replace('\','\\').Replace("'","\'")
    $approved = $installed['protocol.exe']
    $fixed = "service ['$literal' '$approved']"
    New-Mutation 'client.trc' 'fixed-client.trc' 'service ~' $fixed
    New-Mutation 'fixed-client.trc' 'wrong-client.trc' $approved ('0' * 64)
    Invoke-Group 'client-bad-identity' {
        Test-Program 'stale-client' 'client/1' 'wrong-client.trc' -Parts $parts -Descriptor 'wrong-client.trc'
        Test-ClientResult 'stale' 'stale-client' @('explain','task1') 4 'code host\.identity '
    }
    Invoke-Group 'client-binding' {
        Test-Program 'fixed-client' 'client/1' 'fixed-client.trc' -Parts $parts -Descriptor 'fixed-client.trc'
        Start-Stage 'client-other-binding' $checker @('check','products/fixed-client','client.trc') @(2)
        New-Mutation 'fixed-client.trc' 'relative-client.trc' $literal 'protocol.exe'
        Deny-Program 'client-relative' 'client/1' 'relative-client.trc'
    }
    Invoke-Group 'bound-client-commands' {
        Test-ClientResult 'build' 'fixed-client' @('build','my objective','--source','src\..\space x.trame',
            '--target','web','--out','new result\') 0 'value \(bytes 7 name manifest sha256 a{64}\)' -Fixture
        Test-ClientResult 'run' 'fixed-client' @('run','the package','65535') 0 'value \(result \[7 10 65535\] ticks 64\)' -Fixture
        Test-ClientResult 'replay' 'fixed-client' @('replay','the package') 0 'name verdict ' -Fixture
        Test-ClientResult 'analyze' 'fixed-client' @('analyze','task1','--scope','my scope','--out','my report') 0 'run task1 value \(bytes 7 name report ' -Fixture
        Test-ClientResult 'explain' 'fixed-client' @('explain','task1') 0 'run task1 value \(bytes 7 name report ' -Fixture
    }
    foreach ($op in 'nonce','wrong','role','duplicate','extra','tail','mismatch','limit','oversized','pressure','refused') {
        Invoke-Group "reply-$op" {
            $status = 4
            $pattern = if ($op -in 'nonce','wrong','mismatch') { 'code command\.invalid ' } else { 'code host\.reply ' }
            if ($op -in 'limit','oversized') { $status = 5; $pattern = 'code host\.incomplete ' }
            if ($op -in 'pressure','refused') { $status = 5; $pattern = 'code goal\.open detail ''retained λ\\nresult'' input 7 witness ~' }
            Test-ClientResult "reply-$op" 'fixed-client' @('explain',$op) $status $pattern -Fixture
        }
    }
}
function Test-Programs {
    foreach ($dir in 'bindings','products','inputs','replays') { New-PrivateDirectory "$scope/$dir" }
    Test-Native
    . (Join-Path $repo 'bootstrap/verify/library.ps1')
    Test-NativeCollections
    . (Join-Path $repo 'bootstrap/verify/trials.ps1')
    Invoke-Group 'driver-grants' { Test-DriverGrants }
    Invoke-Group 'driver-sites' { Test-DriverSites }
    Invoke-Group 'driver-sources' { Test-DriverSources }
    Invoke-Group 'kit-programs' {
        Import-Vault
        . (Join-Path $repo 'bootstrap/verify/kit.ps1')
        Test-KitPrograms
    }
    Invoke-Group 'public-exchange' { . (Join-Path $repo 'bootstrap/verify/exchange.ps1'); Test-Exchange }
    Invoke-Group 'synthesis' {
        . (Join-Path $repo 'bootstrap/verify/exchange.ps1')
        . (Join-Path $repo 'bootstrap/verify/synthesis.ps1')
        Test-Synthesis
    }
    Invoke-Group 'public-readings' {
        . (Join-Path $repo 'bootstrap/verify/storage.ps1')
        . (Join-Path $repo 'bootstrap/verify/exchange.ps1')
        . (Join-Path $repo 'bootstrap/verify/synthesis.ps1')
        . (Join-Path $repo 'bootstrap/verify/reading.ps1')
        Test-ReadingExample
    }
    Invoke-Group 'specialization' {
        Import-Vault
        . (Join-Path $repo 'bootstrap/verify/storage.ps1')
        . (Join-Path $repo 'bootstrap/verify/scope.ps1')
        Test-Specialization
    }
    Invoke-Group 'private-closure' {
        Import-Vault
        . (Join-Path $repo 'bootstrap/verify/storage.ps1')
        . (Join-Path $repo 'bootstrap/verify/closure.ps1')
        Test-PrivateClosure
    }
    Invoke-Group 'authored-source' { . (Join-Path $repo 'bootstrap/verify/source.ps1'); Test-AuthoredSource }
    Invoke-Group 'rv64-regions' { . (Join-Path $repo 'bootstrap/verify/rv64.ps1'); Test-Regions }
    . (Join-Path $repo 'bootstrap/verify/seed.ps1')
    $seedReceipt = [IO.File]::ReadAllText("$scope/bootstrap/rivo/seed/evidence/chain.trc",$utf8)
    Test-Stages
    Test-Systems
    Invoke-Group 'seed-cold' { Test-SeedMutation }
    Invoke-Group 'ports' { Test-Ports }
    Test-Browser
    Test-Refusals
    Invoke-Group 'client-campaign' { Test-Clients }
    Test-Applications
    Test-OriginalInputs
}
function Import-Vault {
    $record = Get-Content -LiteralPath "$batch/build.json" -Raw | ConvertFrom-Json -AsHashtable
    $sqlite = Join-Path ([Environment]::SystemDirectory) 'winsqlite3.dll'
    if ((Get-Pin $sqlite) -cne $record.sqlite) { throw 'System storage library changed' }
    if ((Get-Pin "$tools/Vault.dll") -cne $installed['Vault.dll']) { throw 'Storage implementation changed' }
    $loaded = 'Trame.Storage.Vault' -as [type]
    if (!$loaded) { Add-Type -LiteralPath "$tools/Vault.dll"; $loaded = 'Trame.Storage.Vault' -as [type] }
    if (!$loaded -or (Get-Pin $loaded.Assembly.Location) -cne $installed['Vault.dll']) { throw 'Unexpected storage implementation' }
}
function Test-Controls {
    Select-Scope "$batch/controls"
    Invoke-Group 'independent-controls' { Start-Stage 'controls' 'bin/recovery-tests.exe' }
    Invoke-Group 'trial-transport' {
        Start-Stage 'trial-io' 'bin/recovery-trials-tests.exe' @('trial-transport')
        Start-Stage 'no-checker-trials' $checker @('trials','compiler.trc','inputs/not-used','no-trials') @(3)
        if (Test-Path -LiteralPath "$scope/no-trials") { throw 'Read-only verifier admitted a developer run' }
    }
    Invoke-Group 'bootstrap-transport' {
        Start-Stage 'bootstrap-io' 'bin/recovery-bootstrap-io-tests.exe' @('bootstrap-transport')
    }
    Invoke-Group 'event-transport' { Start-Stage 'event-io' 'bin/recovery-event-io-tests.exe' }
    Invoke-Group 'independent-inference' { Start-Stage 'proof-controls' 'bin/recovery-proof-tests.exe' }
    Invoke-Group 'public-derivations' {
        New-PrivateDirectory "$scope/inputs"
        . (Join-Path $repo 'bootstrap/verify/kit.ps1')
        Test-KitDerivations
    }
    Invoke-Group 'historical-subjects' {
        . (Join-Path $repo 'bootstrap/verify/kit.ps1')
        Test-HistoricalSubjects
    }
    Invoke-Group 'independent-scope' { Start-Stage 'scope-controls' 'bin/recovery-scope-tests.exe' }
    Invoke-Group 'independent-preview' {
        Copy-Bound "$repo/$work/preview.html.in" "$scope/preview-template" $original["$work/preview.html.in"]
        Start-Stage 'preview-controls' 'bin/recovery-preview-tests.exe' @('preview-template')
    }
    Invoke-Group 'independent-um16' { Start-Stage 'um16-controls' 'bin/recovery-inventory-tests.exe' }
    Invoke-Group 'independent-services' { Start-Stage 'service-controls' 'bin/recovery-service-tests.exe' }
    Invoke-Group 'independent-closure' {
        Copy-Bound "$batch/archive/model" "$scope/model" '2743501937b003c641533550f4b1f51d8bdb3fb947b2637a778df61f604542ce'
        Start-Stage 'closure-controls' 'bin/recovery-closure-tests.exe' @('model','implementation/profile/um16.trc')
    }
    Invoke-Group 'approval-controls' {
        Copy-Bound "$batch/archive/model" "$scope/approval-model" '2743501937b003c641533550f4b1f51d8bdb3fb947b2637a778df61f604542ce'
        Start-Stage 'approval-controls' 'bin/recovery-approval-tests.exe' @('approval-model','implementation/profile/um16.trc')
    }
    Invoke-Group 'approval-adapter' {
        Import-Vault
        $path = "$tools/trame-approval.dll"
        $pin = $installed['trame-approval.dll']
        $adapter = [Trame.Storage.ApprovalVerifier]::Install($path,$pin)
        . (Join-Path $repo 'bootstrap/verify/storage.ps1')
        Assert-Denied 'changed approval verifier' {
            [Trame.Storage.ApprovalVerifier]::Install($path,('0'*64))
        } 'already bound'
        $zero = [byte[]]@(0)
        $missing = [IO.Path]::GetFullPath("$scope/absent")
        $answer = $adapter.Confirm($missing,"$missing.trc",'development',$zero,$zero,$zero,$zero,$zero,$null,$null)
        if ($answer -notin 4,5,6) { throw 'Malformed approval input accepted' }
    }
    Invoke-Group 'approval-ffi' {
        $path = "$tools/trame-approval.dll"
        $pin = $installed['trame-approval.dll']
        $test = 'recovery-approval-bridge-tests.exe'
        if ((Get-Pin "$tools/$test") -cne $installed[$test] -or (Get-Pin $path) -cne $pin) { throw 'Verifier tool mismatch' }
        # The trusted host control deliberately loads the separate verifier
        # library. Keep this boundary outside compiler process admission.
        Invoke-Logged "$tools/$test" @($path,$pin,"$batch/archive/model","$scope/implementation/profile/um16.trc") $scope "$scope/logs/approval-ffi"
    }
    Invoke-Group 'signature-interface' {
        Import-Vault
        . (Join-Path $repo 'bootstrap/verify/storage.ps1')
        Test-DetachedVerification
    }
    Invoke-Group 'private-storage' {
        Import-Vault
        . (Join-Path $repo 'bootstrap/host/package.ps1')
        . (Join-Path $repo 'bootstrap/verify/storage.ps1')
        Test-Vault
    }
    foreach ($case in 'Test-HostCommands','Test-ScoringBoundary','Test-PrivateTransitions') {
        Invoke-Group $case {
            Import-Vault
            . (Join-Path $repo 'bootstrap/host/commands.ps1')
            . (Join-Path $repo 'bootstrap/verify/storage.ps1')
            & $case
        }
    }
    Invoke-Group 'schedule' { Test-VerificationSchedule }
    Invoke-Group 'generation-tools' { Test-GenerationTools }
    Invoke-Group 'paired-arithmetic' { & (Join-Path $repo 'tools/Compare.ps1') -SelfTest }
    Invoke-Group 'source-bindings' {
        . (Join-Path $repo 'bootstrap/verify/project.ps1')
        Test-SourceRefresh
    }
    Invoke-Group 'coordinator-restart' {
        . (Join-Path $repo 'bootstrap/verify/project.ps1')
        Test-Coordinator
    }
    foreach ($check in 'all','legacy') {
        Invoke-Group "project-$check" { & (Join-Path $repo 'tools/Project.ps1') $check }
    }
    Invoke-Group 'coordinator-reservations' { & (Join-Path $repo 'tools/Session.ps1') provisional list | Out-Null }
    Invoke-Group 'closed-archive' { & (Join-Path $repo 'tools/History.ps1') check -WithGit }
    Invoke-Group 'frozen-design' { & (Join-Path $repo 'tools/History.ps1') reference }
    Invoke-Group 'no-creation' {
        Start-Stage 'checker-read-only' $checker @('freeze','compiler.trc','refused') @(3)
        if (Test-Path -LiteralPath "$scope/refused") { throw 'Check-only binary wrote a snapshot' }
    }
    . (Join-Path $repo 'bootstrap/verify/trials.ps1')
    foreach ($case in 'Test-ProducerMemory','Test-ProducerTables','Test-ProducerIntern','Test-ProducerDecimal',
             'Test-ProducerDecode','Test-ProducerSizing','Test-ProducerStreams','Test-ProducerArguments',
             'Test-ProducerTokens','Test-ProducerBindings','Test-ProducerShader','Test-ProducerSchedule','Test-ProducerDMA',
             'Test-ProducerUM16','Test-ProducerSynthesis','Test-ProducerDomain',
             'Test-PlayerLimits','Test-PlayerCounters','Test-PlayerInputs','Test-PlayerRecords') {
        Invoke-Group $case { & $case }
    }
    Invoke-Group 'compiler-corpus' {
        Start-Stage 'corpus' $interpreter @('corpus','compiler.trc','bootstrap/rebuild/evidence/batch.trc')
    }
    Invoke-Group 'port-library' { Start-Stage 'hardware' $interpreter @('hardware',$hardware) }
    Invoke-Group 'libraries' { Start-Stage 'libraries' $interpreter @('libraries','stdlib') }
    foreach ($case in Get-ChildItem -LiteralPath "$scope/$work/cases/zuno" -Filter '*.trc' -File) {
        Invoke-Group $case.Name {
            Start-Stage "guest-$($case.BaseName)" $interpreter @('exercise','compiler.trc',"$work/cases/zuno/$($case.Name)")
        }
    }
    Test-OriginalInputs
}
function New-Installation([string] $Kit) {
    $apps = Get-Content -Raw -LiteralPath "$scope/programs.json" | ConvertFrom-Json -AsHashtable
    $client = 'products/client/program.exe'
    Start-Stage 'install-client' $checker @('check-bound','bindings/client/sources.bin',
        'bindings/client/lengths.bin','client.trc','products/client','client.trc')
    New-PrivateDirectory $Kit
    $expected = [ordered]@{}
    $files = @(
        @('bin/tramec-native.exe',"$scope/C3/program.exe",$pins['C3/program.exe']),
        @('bin/tramec.exe',"$scope/$client",$apps[$client]),
        @('bin/emit.trame',"$scope/bootstrap/rivo/sys/emit.trame",$original['bootstrap/rivo/sys/emit.trame']),
        @('bin/preview.html.in',"$repo/$work/preview.html.in",$original["$work/preview.html.in"]),
        @('bin/Colorfield.html',"$repo/browser/Colorfield.html",$original['browser/Colorfield.html']),
        @('bin/player.trame',"$scope/$player",$original[$player]),
        @('verify/launch.exe',"$tools/launch.exe",$installed['launch.exe']),
        @('verify/recovery-verify.exe',"$tools/recovery-verify.exe",$installed['recovery-verify.exe']),
        @('Export-Trame.ps1',"$repo/tools/Export-Trame.ps1",$original['tools/Export-Trame.ps1']),
        @('README.md',"$repo/bootstrap/verify/INSTALLED.md",$original['bootstrap/verify/INSTALLED.md']),
        @('stdlib/devices/hardware.trame',"$scope/$hardware",$original[$hardware])
    )
    foreach ($path in $original.Keys) {
        if ($path -clike 'stdlib/*.trame') { $files += ,@($path,"$scope/$path",$original[$path]) }
    }
    foreach ($item in $files) {
        $leaf,$sourcePath,$hash = $item
        $expected.Add($leaf,$hash)
        Copy-Bound $sourcePath "$Kit/$leaf" $hash
    }
    $members = Get-InstallInventory $Kit
    if ([regex]::Matches($members,'\[[A-Za-z0-9_]').Count -ne $expected.Count) { throw 'Unexpected installation contents' }
    foreach ($key in $expected.Keys) {
        if ((Get-Pin "$Kit/$key") -cne $expected[$key]) { throw "Installed file changed $key" }
    }
    Write-Record "$Kit/install.trc" $members
    Get-Pin "$Kit/install.trc"
}
function Test-InstalledCompiler([string] $Consumer,[string] $KitName,[string] $Digest,[string] $Prior) {
    $scope = $Consumer
    $kit = "$scope/$KitName"
    Confirm-Installation $kit $Digest
    $tools = "$kit/verify"
    $compiler = "$KitName/bin/tramec-native.exe"
    $client = "$KitName/bin/tramec.exe"
    $checker = "$KitName/verify/recovery-verify.exe"
    $pins = @{}
    foreach ($item in $compiler,$client,$checker) { $pins.Add($item,(Get-Pin "$scope/$item")) }
    $descriptor = [IO.File]::ReadAllText("$repo/compiler.trc",$utf8)
    $modules = [regex]::Matches($descriptor,"\[([A-Za-z0-9._/-]+\.trame) '([0-9a-f]{64})'\]")
    $parts = @($modules | ForEach-Object { $_.Groups[1].Value })
    foreach ($file in @('compiler.trc')+$parts) {
        Copy-Bound (Join-Path $repo $file) (Join-Path $scope $file) $original[$file]
    }
    New-ProgramBinding 'clean' 'windows-x64' $parts 'compiler.trc'
    $src = 'bindings/clean/sources.bin'
    $lengths = 'bindings/clean/lengths.bin'
    $declared = @($parts) + @('compiler.trc',$src,$lengths,'bindings/clean/input.trc')
    foreach ($file in Get-ChildItem -LiteralPath $scope -Recurse -File -Force) {
        $rel = [IO.Path]::GetRelativePath($scope,$file.FullName).Replace('\','/')
        if (!$rel.StartsWith("$KitName/") -and $rel -cnotin $declared) { throw "Unexpected reconstruction input $rel" }
    }
    # This tree has the installation, original sources and their independent
    # concatenation only. No earlier compiler products or bootstrap interpreter.
    Start-Stage 'installed-self' $compiler @('build','compiler.trc','--target','windows-x64',
        '--out','next','--events') -Observe @('compare',$src,$lengths) -Timeout 86400000
    Start-Stage 'installed-check' $checker @('check-bound',$src,$lengths,'compiler.trc','next')
    Start-Stage 'installed-compare' $checker @('generations','compiler.trc',$Prior,'next')
    if ($pins[$compiler] -cne (Get-Pin "$scope/next/program.exe")) { throw 'The installed compiler changed its own bytes' }
    $pin = Get-Pin "$scope/next/manifest.trc"
    Start-Stage 'installed-replay' $compiler @('replay','next','--out','confirmed','--expect',$pin)
    Start-Stage 'installed-final' $checker @('generations','compiler.trc',$Prior,'next','confirmed')
    Start-Stage 'installed-client-refusal' $client @('explain','task1') @(5)
    if ([IO.File]::ReadAllText("$scope/logs/installed-client-refusal.out",$utf8) -cnotmatch 'protected Trame host is not installed') {
        throw 'Missing service refusal'
    }
    foreach ($file in @('compiler.trc')+$parts) {
        if ((Get-Pin "$scope/$file") -cne $original[$file]) { throw "Installed self-build changed source $file" }
    }
    # A library supplied by the kit and a separately bound client.
    $library = "$KitName/stdlib/numbers/scalar.trame"
    $sample = "$work/cases/native/freight.trame"
    Copy-Bound "$repo/$sample" "$scope/freight.trame" $original[$sample]
    $clientParts = @($library,'freight.trame')
    New-Descriptor 'freight.trc' $clientParts
    foreach ($folder in 'products','replays') { New-PrivateDirectory "$scope/$folder" }
    Test-Program 'installed-freight' 'windows-x64' 'freight.trc' -Compiler $compiler `
        -Parts $clientParts -Descriptor 'freight.trc' -RunExit 77
    Confirm-Installation $kit $Digest
}
function Test-InstalledExport([string] $Kit,[string] $Digest,[string] $Name,[string] $Directory,
                              [bool] $Gpu,[int[]] $Training = @()) {
    $source = "$scope/$Directory"
    $parent = Split-Path -Parent $Kit
    $dest = "$parent/$Name.exe"
    $evidence = "$parent/$Name-export"
    $driver = Join-Path $Kit 'Export-Trame.ps1'
    if ((Get-Pin $driver) -cne $original['tools/Export-Trame.ps1']) { throw 'Unbound installation script' }
    & $driver -Application $source -OutputFile $dest -Evidence $evidence -InstallationPin $Digest `
        -Device:$Gpu -Portable -Tune $Training -ShaderValidator $Validator
    if ((Get-Pin $dest) -cne (Get-Pin "$evidence/products/candidate/program.exe")) { throw "Export copy $Name" }
    if (!$Training.Count -and (Get-Pin $dest) -cne (Get-Pin "$scope/products/$Name/program.exe")) {
        throw "Installed build differs from earlier application $Name"
    }
    Confirm-Installation $Kit $Digest
}
function Test-InstalledProduct([string] $Kit,[string] $Digest,[string] $Name,[string] $Profile,
                               [string] $SourceFile,[string] $Result,[hashtable] $Options = @{}) {
    $parent = Split-Path -Parent $Kit
    $dest = "$parent/checked-$Name"
    $evidence = "$parent/$Name-delivery"
    $driver = Join-Path $Kit 'Export-Trame.ps1'
    if ((Get-Pin $driver) -cne $original['tools/Export-Trame.ps1']) { throw 'Unbound installation script' }
    & $driver -Source "$scope/$SourceFile" -Target $Profile -Product $dest -Evidence $evidence `
        -InstallationPin $Digest -ShaderValidator $Validator @Options
    foreach ($member in 'manifest.trc',$Result) {
        if ((Get-Pin "$dest/$member") -cne (Get-Pin "$scope/products/$Name/$member")) {
            throw "Changed $Name product $member"
        }
    }
    Confirm-Installation $Kit $Digest
}
function Test-InstalledRefusal([string] $Kit,[string] $Digest) {
    $parent = Split-Path -Parent $Kit
    $dest = "$parent/refused"
    $occupied = "$parent/refusal-existing"
    New-PrivateDirectory $occupied
    Write-Record "$occupied/keep" 'preserve'
    $driver = Join-Path $Kit 'Export-Trame.ps1'
    $file = "$scope/$work/cases/native/pairs.trame"
    $pin = Get-Pin $file
    if ((Get-Pin $driver) -cne $original['tools/Export-Trame.ps1']) { throw 'Unbound installation script' }
    foreach ($case in 'pin','existing','invalid') {
        $path = if ($case -eq 'existing') { $occupied } else { $dest }
        $inputFile = if ($case -eq 'invalid') { "$scope/cold.trame" } else { $file }
        $binding = if ($case -eq 'pin') { '0'*64 } else { $Digest }
        $refused = $false
        $log = "$parent/refuse-$case"
        try {
            & $driver -Source $inputFile -Target windows-x64 -Product $path -InstallationPin $binding -Evidence $log
        } catch {
            $reason = $_.Exception.Message
            $refused = switch ($case) {
                'pin' { $reason -ceq 'Installation pin mismatch' }
                'existing' { $reason -ceq 'Use an unused product path' }
                'invalid' { $reason -match 'exited 4, see' }
            }
        }
        if (!$refused -or (Test-Path -LiteralPath $dest) -or (Test-Path -LiteralPath "$dest.pending") -or
            [IO.File]::ReadAllText("$occupied/keep",$utf8) -cne 'preserve' -or
            (Get-Pin $file) -cne $pin) { throw "Product refusal failed $case" }
    }
    Confirm-Installation $Kit $Digest
}
function Install-DevelopmentTools {
    if ($failures.Count) { throw 'Earlier verification is incomplete' }
    Confirm-Campaign 'Controls'
    Confirm-Campaign 'Programs'
    Select-Generation 'install'
    $consumer = "$batch/installed-recovery"
    New-PrivateDirectory $consumer
    Initialize-Boundary $consumer
    $stage = "$consumer/Trame.pending"
    $digest = New-Installation $stage
    $fail = $false
    try { Confirm-Installation $stage ('0'*64) } catch { $fail = $true }
    if (!$fail) { throw 'Accepted an unrelated installation pin' }
    Invoke-Group 'clean-self-build' { Test-InstalledCompiler $consumer 'Trame.pending' $digest "$scope/C3" }
    Invoke-Group 'fresh-native' {
        Test-InstalledProduct $stage $digest 'wide' 'windows-x64' "$work/cases/native/pairs.trame" 'program.exe'
    }
    Invoke-Group 'fresh-systems' {
        Test-InstalledProduct $stage $digest 'schedule-put' 'systems/1' 'examples/put.trame' 'result.trc' `
            @{Job="$scope/$work/cases/systems/put.trc"}
    }
    Invoke-Group 'fresh-web' {
        Test-InstalledProduct $stage $digest 'web-um16' 'web-um16/1' 'examples/split.trame' 'program.wasm'
    }
    Invoke-Group 'fresh-preview' {
        $script = "$stage/Export-Trame.ps1"
        if ((Get-Pin $script) -cne $original['tools/Export-Trame.ps1']) { throw 'Unbound installation script' }
        $dest = "$consumer/preview.html"
        & $script -Source "$scope/examples/split.trame" -Target 'preview/1' -Product $dest `
            -Evidence "$consumer/preview-evidence" -InstallationPin $digest
        Start-Stage 'fresh-transport' $checker @('preview',"$stage/bin/preview.html.in",'products/web-um16/program.wasm',$dest)
        Start-Stage 'reject-template' 'C3/program.exe' @('preview','examples/split.trame','--template','compiler.trc') @(4)
        Start-Stage 'reject-truncated' $checker @('preview',"$stage/bin/preview.html.in",'products/web-um16/program.wasm',"$stage/bin/preview.html.in") @(4)
    }
    Invoke-Group 'fresh-refusals' { Test-InstalledRefusal $stage $digest }
    Invoke-Group 'fresh-cpu' { Test-InstalledExport $stage $digest 'clock' 'bootstrap/surface/sample' $false }
    Invoke-Group 'fresh-device' { Test-InstalledExport $stage $digest 'scan' 'bootstrap/surface/compute' $true }
    Invoke-Group 'fresh-tuned' {
        Test-InstalledExport $stage $digest 'tuned' 'bootstrap/surface/sample' $false @(812,0,60,-124,1,245)
    }
    if ($failures.Count) { throw 'Installation controls failed' }
    Confirm-Installation $stage $digest
    Test-SourceSelection
    $kit = "$consumer/Trame"
    [IO.Directory]::Move($stage,$kit)
    Confirm-Installation $kit $digest
    Write-Record "$batch/logs/install-recovery.trc" "!1 (format trame.installed/1 route recovery sha256 '$digest')"
    Write-Host "Verified development installation $kit SHA-256 $digest"
}
function Select-Applications {
    Select-Generation
    $apps = Get-Content -Raw -LiteralPath "$scope/programs.json" | ConvertFrom-Json -AsHashtable
    foreach ($id in 'clock','scan') {
        $exe = "products/$id/program.exe"
        if ($apps[$exe] -cne (Get-Pin "$scope/$exe")) { throw "Changed $id executable" }
        Start-Stage "$Mode-$id-admit" $checker @('check-bound',"bindings/$id/sources.bin",
            "bindings/$id/lengths.bin","bindings/$id/input.trc","products/$id",$player)
        $script:pins[$exe] = $apps[$exe]
    }
}
function Test-Report([string] $Text,[int] $N) {
    $reports = [regex]::Matches($Text,'(?m)^retired (\d+) ([-\d ]+)\r?$')
    $submission = [regex]::Matches($Text,'(?m)^submitted=(\d+) retries=\d+\r?$')
    if ($reports.Count -ne $N -or $submission.Count -ne 1 -or $submission[0].Groups[1].Value -cne "$N") {
        throw 'Incomplete retirement'
    }
    for ($i=0; $i -lt $N; ++$i) {
        $k = $i + 1
        $sum = [int]([Math]::Ceiling($k / 2.0) * 64)
        $wanted = "0 0 1 101 $k $sum -1 $($k % 2) 1920 1080 2080 1"
        if ([int]$reports[$i].Groups[1].Value -ne $i -or $reports[$i].Groups[2].Value -cne $wanted) {
            throw "Wrong retired state at $i"
        }
    }
    $final = [regex]::Matches($Text,'(?m)^device report ([-\d ]+)\r?$')
    if ($final.Count -ne 1 -or $final[0].Groups[1].Value -cne $wanted) { throw 'Missing final state' }
    if ($Text -cnotmatch '(?m)^host run through drain us=\d+\r?$' -or
        $Text -cnotmatch "(?m)^host command recording n=$N ") { throw 'Missing host timing' }
}
function Test-Pipelines([string] $Diagnostics,[int] $N) {
    $quick = if ($N -eq 33) { 'true' } else { 'false' }
    if ($Diagnostics -cnotmatch "(?m)^Vulkan pipeline workers=[1-3] disable_optimization=$quick\r?$") {
        throw 'Missing pipeline configuration'
    }
    foreach ($kernel in 'init','control','prefix','inspect','TrameDraw') {
        if ($Diagnostics -cnotmatch "(?m)^Vulkan pipeline $kernel bytes=[1-9]\d*\r?$" -or
            $Diagnostics -cnotmatch "(?m)^Vulkan created $kernel us=\d+\r?$") {
            throw "Missing pipeline creation for $kernel"
        }
    }
}
function Test-Frames([string] $Text,[int] $N) {
    $rows = [regex]::Matches($Text,'(?m)^frame_time ([^\r\n]+)\r?$')
    if ($rows.Count -ne $N -or !$Text.Contains("frame_time_summary retained=$N dropped=0")) { throw 'Frame count' }
    for ($i=0; $i -lt $N; ++$i) {
        $row = @{}
        foreach ($field in $rows[$i].Groups[1].Value.Split(' ')) {
            if ($field -cnotmatch '^([a-z0-9_]+)=(\d+)$') { throw "Frame field $field" }
            $row.Add($Matches[1],[uint64]$Matches[2])
        }
        $visible = $N -ne 31 -and !($N -eq 30 -and $i -in 1,4)
        if ($row.index -ne $i -or $row.rendered -ne [int]$visible -or
            $row.host_submit_interval_valid -ne [int]($i -gt 0) -or
            $row.host_present_return_interval_valid -ne [int]($i -gt 0 -and $visible) -or
            $row.host_fence_observed_interval_valid -ne [int]($i -gt 0) -or
            $row.gpu_end_interval_valid -ne [int]($row.gpu_available -and $i -gt 0) -or
            (!$visible -and $row.gpu_graphics_us -ne 0) -or $row.gpu_frame_us -lt $row.gpu_graphics_us -or
            $row.host_attempt_us -lt $row.host_submit_us) { throw "Frame ordering at $i" }
    }
}
function Test-Devices {
    Select-Applications
    $exe = 'products/scan/program.exe'
    $base = @('--validation','--workload')
    foreach ($n in 1,2,7,24,29,30,31,33) {
        Invoke-Group "scan-$n" {
            $flags = @('--probe',"$n",'--case','0','--samples') + $base
            if ($n -eq 24) { $flags += '--kernel-totals' }
            if ($n -eq 30) { $flags += '--lifecycle' }
            if ($n -eq 31) { $flags += '--compute-only' }
            if ($n -eq 33) { $flags += '--fast-compile' }
            if ($n -ge 29) { $flags += '--frame-times' }
            Start-Stage "device-$n" $exe $flags -Policy device -Timeout 120000
            $text = [IO.File]::ReadAllText("$scope/logs/device-$n.out",$utf8)
            $diagnostics = [IO.File]::ReadAllText("$scope/logs/device-$n.err",$utf8)
            Test-Pipelines $diagnostics $n
            if ($text -cmatch '(?m)^Vulkan (pipeline|created) ' -or
                $diagnostics -cmatch '(?m)^(retired |device report |frame_time |Vulkan validation reports=)') {
                throw 'Unexpected player diagnostic or stream'
            }
            Test-Report $text $n
            if ($n -ge 29) {
                Test-Frames $text $n
                if ($text -cmatch '(?m)^GPU (prefix|pass \d+) ') { throw 'Unexpected kernel or pass detail' }
            } elseif ($text -cmatch '(?m)^frame_time ') { throw 'Unexpected frame detail' }
            if ($n -eq 30) {
                foreach ($message in 'lifecycle rejected missing features, insufficient limits and unavailable memory',
                    'Vulkan presentation rebuilt for 1919x1080','Vulkan presentation rebuilt for 1920x1080') {
                    if ($text -cnotmatch ('(?m)^' + [regex]::Escape($message) + '\r?$')) {
                        throw "Missing lifecycle evidence $message"
                    }
                }
            }
            if ($n -eq 24 -and $text -cmatch '(?m)^GPU frame execution ') {
                foreach ($pattern in '^GPU kernel total init n=1 ','^GPU kernel total prefix n=24 ',
                                      '^kernel_us prefix 0( \d+){24}\r?$') {
                    if ($text -cnotmatch ('(?m)' + $pattern)) { throw "Missing aggregate $pattern" }
                }
                if ($text -cmatch '(?m)^(GPU prefix |kernel_us init )') { throw 'Unexpected aggregate detail' }
            }
            if ($text -cmatch '(?m)^GPU prefix ') {
                foreach ($pass in '00 triangle / plot target=image-0','01 triangle / composite target=display',
                    '02 triangle / plot target=display') {
                    if ($text -cnotmatch "(?m)^GPU pass $pass n=") { throw "Missing GPU pass $pass" }
                }
            }
        }
    }
    $faults = @(8,2,1,4,16,4)
    for ($i=1; $i -le $faults.Count; ++$i) {
        Invoke-Group "scan-fault-$i" {
            Start-Stage "device-fault-$i" $exe (@('--probe','1','--case',"$i") + $base) @(1) -Policy device -Timeout 120000
            $text = [IO.File]::ReadAllText("$scope/logs/device-fault-$i.out",$utf8)
            $diagnostics = [IO.File]::ReadAllText("$scope/logs/device-fault-$i.err",$utf8)
            $mask = 'device compute fault mask 0x' + $faults[$i-1].ToString('x8')
            $lines = [regex]::Matches($diagnostics,'(?m)^device compute fault mask [^\r\n]*')
            if ($lines.Count -ne 1 -or $lines[0].Value -cne $mask -or $text.Contains('device compute fault mask ')) {
                throw "Incorrect fault diagnostic, expected $mask on stderr"
            }
        }
    }
    $lifecycle = '--lifecycle requires --probe 6 or longer, --workload, --validation and rendering'
    $modeMessage = 'select one mode, use --isa, --validation and --workload with --probe'
    $i=0
    foreach ($case in @(
        @($exe,$lifecycle,(@('--probe','5','--lifecycle') + $base)),
        @($exe,$lifecycle,(@('--probe','6','--compute-only','--lifecycle') + $base)),
        @($exe,'--kernel-totals and --frame-times select different timestamp scopes',
            (@('--probe','1','--kernel-totals','--frame-times') + $base)),
        @($exe,'device timing, samples and --fast-compile require --probe',@('--fast-compile')),
        @($exe,$modeMessage,@('--validation')),
        @('products/clock/program.exe','--samples requires --profile',@('--samples')),
        @('products/clock/program.exe',$modeMessage,@('--profile','2','--check')))) {
        Invoke-Group "bad-options-$i" {
            Start-Stage "bad-options-$i" $case[0] $case[2] @(1) -Policy device -Timeout 60000
            $text = [IO.File]::ReadAllText("$scope/logs/bad-options-$i.out",$utf8)
            $diagnostics = [IO.File]::ReadAllText("$scope/logs/bad-options-$i.err",$utf8)
            if ($text.Length -ne 0 -or $diagnostics -cnotmatch ('(?m)^' + [regex]::Escape($case[1]) + '\r?$')) {
                throw "Missing option diagnostic $($case[1]) on stderr"
            }
        }
        ++$i
    }
    Start-Stage 'clock-probe' 'products/clock/program.exe' (@('--probe','8','--case','0') + $base) -Policy device -Timeout 120000
}
if ($Mode -in 'Prepare','All') { Build-Tools }
Assert-PlainPath $batch
$installed = Get-Content -Raw -LiteralPath "$batch/tools.json" | ConvertFrom-Json -AsHashtable
$original = Get-Content -Raw -LiteralPath "$batch/inputs.json" | ConvertFrom-Json -AsHashtable
foreach ($file in $installed.Keys) {
    if ((Get-Pin "$tools/$file") -cne $installed[$file]) { throw "Tool identity changed $file" }
}
Test-SourceSelection
$compilerInputs = Get-SourceParts 'compiler.trc'
$compilerInputs.Add('compiler.trc',$original['compiler.trc'])
if ($Mode -eq 'All') { Invoke-FullCampaign }
if ($Mode -eq 'Controls') {
    Invoke-Group 'public-controls' { Copy-Inputs "$batch/controls"; Test-Controls }
}
if ($Mode -eq 'Recovery') {
    Invoke-Group 'recovery-chain' { Invoke-Reconstruction }
}
if ($Mode -eq 'Compare') {
    Invoke-Group 'compare-generations' { Compare-Generations }
}
if ($Mode -eq 'Programs') {
    Invoke-Group 'programs' { Select-Generation; Test-Programs }
}
if ($Mode -eq 'Install') { Invoke-Group 'installation' { Install-DevelopmentTools } }
if ($Mode -eq 'Device') { Invoke-Group 'physical-application' { Test-Devices } }
if ($Mode -eq 'Measure') {
    # Explicit, isolated command. Do not mix with builds, debuggers or other probes.
    Select-Applications
    Start-Stage 'clock-profile' 'products/clock/program.exe' @('--profile','241','--case','0','--seed','810') -Policy measure
    Start-Stage 'scan-profile' 'products/scan/program.exe' @('--probe','120','--workload','--case','0') -Policy measure
}
Test-SourceSelection
if ($failures.Count) {
    Write-Record "$batch/logs/$Mode-recovery-failures.txt" ($failures -join [Environment]::NewLine)
    throw "$($failures.Count) verification groups failed. See $batch"
}
Write-Record "$batch/logs/$Mode-recovery-passed" (Get-CampaignPin)
Write-Host "Completed development campaign $Mode at $batch. Protected and release checks remain separate."
