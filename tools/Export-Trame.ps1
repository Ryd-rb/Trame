#requires -Version 7.2
# Public development export. Only the separate verifier can approve the bytes.
# The same functions are used by the source reconstruction campaign.
[CmdletBinding()]
param(
    [string] $Application,
    [string] $Source,
    [string] $Target,
    [string] $Product,
    [string] $Job,
    [string] $Image,
    [string] $Plan,
    [string] $Module,
    [string] $OutputFile,
    [string] $Evidence,
    [string] $InstallationPin,
    [switch] $Device,
    [string] $Unit,
    [switch] $Portable,
    [int[]] $Tune = @(),
    [string] $ShaderValidator
)

function Assert-PlainPath([string] $Path) {
    $file = [IO.Path]::GetFullPath($Path)
    while ($file) {
        if ([IO.File]::GetAttributes($file) -band [IO.FileAttributes]::ReparsePoint) {
            throw "Refusing redirected path $file"
        }
        $file = [IO.Path]::GetDirectoryName($file)
    }
}
function New-PrivateDirectory([string] $Path) {
    if (Test-Path -LiteralPath $Path) { throw "Fresh directory required at $Path" }
    $parent = Split-Path -Parent $Path
    if (!(Test-Path -LiteralPath $parent)) { New-PrivateDirectory $parent }
    Assert-PlainPath $parent
    New-Item -ItemType Directory -Path $Path | Out-Null
    Assert-PlainPath $Path
}
function Write-Fresh([string] $Path,[byte[]] $Bytes) {
    $f = [IO.File]::Open($Path,[IO.FileMode]::CreateNew,[IO.FileAccess]::Write,[IO.FileShare]::None)
    try { $f.Write($Bytes); $f.Flush($true) } finally { $f.Dispose() }
}
function Write-Record([string] $Path,[string] $Text) { Write-Fresh $Path ($utf8.GetBytes($Text)) }
function Get-Pin([string] $Path) {
    Assert-PlainPath $Path
    (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash.ToLowerInvariant()
}
function Copy-Bound([string] $Source,[string] $Target,[string] $Pin) {
    $parent = Split-Path -Parent $Target
    if (!(Test-Path -LiteralPath $parent)) { New-PrivateDirectory $parent }
    Assert-PlainPath $parent
    Assert-PlainPath $Source
    [IO.File]::Copy($Source,$Target,$false)
    if ((Get-Pin $Target) -cne $Pin) { throw "Input changed during staging $Source" }
}
function Complete-Logged([object] $Task) {
    $status = -1
    try {
        $Task.process.WaitForExit()
        [Threading.Tasks.Task]::WaitAll($Task.copies)
        $status = $Task.process.ExitCode
        if ((Get-Pin $Task.program) -cne $Task.identity) { throw "Tool changed during $($Task.log)" }
    } finally {
        $Task.process.Dispose()
        $Task.stdout.Dispose()
        $Task.stderr.Dispose()
        $end = [DateTime]::UtcNow
        $meta = @{end=$end.ToString('o');elapsedMs=[long]($end-$Task.start).TotalMilliseconds;exit=$status}
        Write-Record "$($Task.log).end" ($meta | ConvertTo-Json -Compress)
    }
    if ($Task.expected -notcontains $status) { throw "$($Task.program) exited $status, see $($Task.log)" }
}
function Invoke-Logged([string] $Program,[string[]] $Parameters,[string] $Directory,
                       [string] $Log,[int[]] $Expected = @(0),[switch] $Background,[string] $Temporary) {
    $start = [DateTime]::UtcNow
    $identity = Get-Pin $Program
    $settings = [Diagnostics.ProcessStartInfo]::new($Program)
    $settings.UseShellExecute = $false
    $settings.CreateNoWindow = $true
    $settings.WorkingDirectory = $Directory
    $settings.RedirectStandardOutput = $true
    $settings.RedirectStandardError = $true
    if ($Temporary) {
        Assert-PlainPath $Temporary
        $settings.Environment['TMP'] = $Temporary
        $settings.Environment['TEMP'] = $Temporary
    }
    foreach ($arg in $Parameters) { $settings.ArgumentList.Add($arg) }
    $info = [ordered]@{start=$start.ToString('o'); path=$Program; sha256=$identity; arguments=$Parameters;
        directory=$Directory; session=$Session; mode=$Mode; temporary=$Temporary}
    Write-Record "$Log.start" ($info | ConvertTo-Json -Depth 4 -Compress)
    $child = [Diagnostics.Process]::new()
    $child.StartInfo = $settings
    $stdout = $stderr = $null
    $started = $false
    try {
        $stdout = [IO.File]::Open("$Log.stdout",'CreateNew','Write','Read')
        $stderr = [IO.File]::Open("$Log.stderr",'CreateNew','Write','Read')
        $started = $child.Start()
        if (!$started) { throw "Cannot launch $Program" }
        $outCopy = $child.StandardOutput.BaseStream.CopyToAsync($stdout)
        $errCopy = $child.StandardError.BaseStream.CopyToAsync($stderr)
        $task = [pscustomobject]@{
            start=$start;identity=$identity;program=$Program;log=$Log;expected=$Expected
            process=$child;stdout=$stdout;stderr=$stderr;copies=[Threading.Tasks.Task[]]@($outCopy,$errCopy)
            finished=$child.WaitForExitAsync()
        }
    } catch {
        if ($started) {
            if (!$child.HasExited) { $child.Kill($true) }
            $child.WaitForExit()
        }
        $child.Dispose()
        if ($stdout) { $stdout.Dispose() }
        if ($stderr) { $stderr.Dispose() }
        $end = [DateTime]::UtcNow
        $meta = @{end=$end.ToString('o');elapsedMs=[long]($end-$start).TotalMilliseconds;exit=-1;error=$_.Exception.Message}
        Write-Record "$Log.end" ($meta | ConvertTo-Json -Compress)
        throw
    }
    if ($Background) { return $task }
    Complete-Logged $task
}
function Initialize-Boundary([string] $Path) {
    foreach ($name in 'logs','tmp','empty','bin') { New-PrivateDirectory (Join-Path $Path $name) }
}
function Start-Stage([string] $Label,[string] $Exe,[string[]] $Arguments = @(),
                     [int[]] $Expected = @(0),[string[]] $Observe = @(),
                     [string] $Policy = 'audit',[int] $Timeout = 3600000,[string] $InputFile = '') {
    if (!$pins.ContainsKey($Exe)) { throw "No prior executable identity for $Exe" }
    if ((Get-Pin "$tools/launch.exe") -cne $installed['launch.exe']) { throw 'Launcher identity changed' }
    $call = @($scope,$Label,"$Timeout",$Policy,$pins[$Exe],$Exe) + $Arguments
    if ($Policy -eq 'input') {
        if ($Observe.Count -or $InputFile -cnotmatch '^[A-Za-z0-9_-]{1,127}$') { throw 'Expected a private input name' }
        $call += @('::',(Get-Pin "$scope/$InputFile"),$InputFile)
    } elseif ($InputFile) { throw 'Unexpected stdin file' }
    if ($Policy -eq 'service') {
        if ($Observe.Count -or $Exe -cne 'products/fixed-client/program.exe') { throw 'Unexpected service caller' }
        $call += @('::',$installed['protocol.exe'],'bin/protocol.exe')
    }
    if ($Observe.Count) { $call += @('::',$pins[$checker],$checker) + $Observe }
    Write-Host "$([DateTime]::UtcNow.ToString('o')) $Label"
    Invoke-Logged "$tools/launch.exe" $call $scope "$scope/logs/$Label-launch" $Expected
}
function Get-CompactDigest([string] $Pin) {
    if ($Pin[0] -in [char[]]'0123456789') { "'$Pin'" } else { $Pin }
}
function New-ProgramBinding([string] $Id,[string] $Target,[string[]] $Parts,[string] $Descriptor) {
    $dir = "$scope/bindings/$Id"
    New-PrivateDirectory $dir
    $source = [IO.MemoryStream]::new()
    $lengths = [IO.MemoryStream]::new()
    try {
        foreach ($file in $Parts) {
            $bytes = [IO.File]::ReadAllBytes("$scope/$file")
            if ($bytes.Length -eq 0) { throw "Empty part $file" }
            $lengths.Write([BitConverter]::GetBytes([uint64]$bytes.Length))
            $source.Write($bytes)
        }
        Write-Fresh "$dir/sources.bin" $source.ToArray()
        Write-Fresh "$dir/lengths.bin" $lengths.ToArray()
    } finally { $source.Dispose(); $lengths.Dispose() }
    if ($Descriptor) { Write-Fresh "$dir/input.trc" ([IO.File]::ReadAllBytes("$scope/$Descriptor")) }
    else {
        $text = "!1 (format trame.single/1 target $Target)"
        if ($Target -eq 'windows-x64') { $text = '!1 (format trame.single/1)' }
        if ($Target -ceq 'web-app/1' -and $Parts.Count -eq 2) { $text = '!1 (format trame.web-source/1 target web-app/1)' }
        if ($Target -ceq 'rv64-lab/1') { $text = "!1 (base '0000000000010000' format trame.rv64/1 pins [] profile generic)" }
        if ($Target -cin 'rv64i/1','x86-64/1','aarch64/1') {
            $text = "!1 (base '0000000000010000' format rivo.m2/1 pins [] profile $Target)"
        }
        Write-Record "$dir/input.trc" $text
    }
}
function Test-Program([string] $Id,[string] $Target,[string] $Source,
                      [string[]] $Parts = @(),[string[]] $Options = @(),[string] $Descriptor = '',
                      [int] $RunExit = -1,[string] $Compiler = 'C2/program.exe',[string[]] $Command = @(),[switch] $Direct) {
    $dir = "products/$Id"
    $again = "replays/$Id"
    $isApp = $Target -cin 'surface/1','device/1'
    $namedOnly = $isApp -and !$Parts.Count
    if ($Direct) {
        $inputs = @("$dir/sources.bin","$dir/lengths.bin","$dir/input.trc")
    } elseif ($namedOnly) {
        if (!$Descriptor) {
            $Descriptor = "inputs/$Id-plain.trc"
            Write-Record "$scope/$Descriptor" "!1 (format trame.single/1 target $Target)"
        }
        $inputs = @("$dir/sources.bin","$dir/lengths.bin",$Descriptor)
    } else {
        if (!$Parts.Count) { $Parts = @($Source) }
        New-ProgramBinding $Id $Target $Parts $Descriptor
        $inputs = @("bindings/$Id/sources.bin","bindings/$Id/lengths.bin","bindings/$Id/input.trc")
    }
    $runtime = @()
    if ($isApp) { $runtime = @($player) }
    if ($Target -ceq 'client/1') { $runtime = @($Descriptor) }
    $call = @('build',$Source,'--target',$Target,'--out',$dir) + $Options
    if ($Command.Count) { $call = $Command }
    Start-Stage "$Id-build" $Compiler $call
    if ($Options.Count -and $Options[0] -eq '--job' -and
          (Get-Pin "$scope/$dir/job.trc") -cne (Get-Pin ([IO.Path]::GetFullPath($Options[1],$scope)))) { throw "Changed $Id job" }
    if ($Options.Count -eq 4 -and $Options[2] -eq '--image' -and
          (Get-Pin "$scope/$dir/code.bin") -cne (Get-Pin ([IO.Path]::GetFullPath($Options[3],$scope)))) { throw "Changed $Id monitored code" }
    $exec = "$dir/program.exe"
    $native = $Target -cin 'windows-x64','surface/1','device/1','client/1'
    if ($native) { $identity = Get-Pin "$scope/$exec" }
    if ($isApp) {
        Start-Stage "$Id-named" $checker @('application-bound',$Source,$player,$inputs[2],$dir)
    } else {
        Start-Stage "$Id-named" $checker (@('source-bound',$Target,$Source,$dir) + $Options)
    }
    if (!$Direct -and !$namedOnly) { Start-Stage "$Id-independent" $checker (@('check-bound') + $inputs + @($dir) + $runtime) }
    $hash = Get-Pin "$scope/$dir/manifest.trc"
    Start-Stage "$Id-check" $Compiler @('check',$dir,'--expect',$hash)
    Start-Stage "$Id-replay" $Compiler @('replay',$dir,'--out',$again,'--expect',$hash)
    Start-Stage "$Id-repeat" $checker (@('compare-packages') + $inputs + @($dir,$again) + $runtime)
    if ($native) {
        if ((Get-Pin "$scope/$exec") -cne $identity) { throw "Changed $Id executable" }
        $pins[$exec] = $identity
        if ($RunExit -ge 0) { Start-Stage "$Id-run" $exec @() @($RunExit) }
    }
}
function Export-ShaderInputs([string] $Id) {
    # Read the already admitted subject for the separate SDK validator.
    $exe = "$scope/products/$Id/program.exe"
    if ((Get-Pin $exe) -cne $pins["products/$Id/program.exe"]) { throw 'Application identity changed' }
    $f = [IO.BinaryReader]::new([IO.File]::OpenRead($exe))
    try {
        $f.BaseStream.Position = 0x1d8
        if ([Text.Encoding]::ASCII.GetString($f.ReadBytes(8)).TrimEnd([char]0) -cne '.app') { throw 'Missing app section' }
        $size = $f.ReadUInt32()
        $f.BaseStream.Position += 8
        $start = $f.ReadUInt32()
        $f.BaseStream.Position = $start + 0x6000
        $plan = $f.ReadUInt64()
        if ($plan -lt 256 -or $plan -gt $size) { throw 'Bad shader payload extent' }
        $f.BaseStream.Position += $plan
        $i = 0
        while ($f.BaseStream.Position -lt $start+$size) {
            $bytes = $f.ReadUInt64()
            if (!$bytes -or $bytes -gt $start+$size-$f.BaseStream.Position) { throw 'Bad shader extent' }
            $data = $f.ReadBytes([int]$bytes)
            if ($data.Length -ne $bytes) { throw 'Short shader' }
            Write-Fresh "$scope/inputs/$Id-$i.spv" $data
            ++$i
        }
        if ($f.BaseStream.Position -ne $start+$size -or !$i) { throw 'Incomplete shader extraction' }
        $i
    } finally { $f.Dispose() }
}
function Test-Shader([string] $Id,[string] $File) {
    $val = $Validator
    if (!$val -and $env:VULKAN_SDK) { $val = Join-Path $env:VULKAN_SDK 'Bin/spirv-val.exe' }
    if (!$val) { $val = (Get-Command -Name 'spirv-val.exe' -CommandType Application).Source }
    $before = Get-Pin "$scope/$File"
    Invoke-Logged $val @('--target-env','vulkan1.2',"$scope/$File") $scope "$scope/logs/$Id-validator"
    if ((Get-Pin "$scope/$File") -cne $before) { throw "Validator input changed $Id" }
}
function Confirm-Application([string] $Id,
                             [switch] $Device,[switch] $Instrumented,[switch] $Tuned) {
    $dir = "products/$Id"
    $exe = "$dir/program.exe"
    $count = Export-ShaderInputs $Id
    if (($Device -and $count -lt 2) -or (!$Device -and $count -ne 1)) { throw "Shader count $Id" }
    for ($i=0; $i -lt $count; ++$i) { Test-Shader "$Id-$i" "inputs/$Id-$i.spv" }
    if ($Device) { return }
    if ($Instrumented -or $Tuned) {
        $feedback = if ($Instrumented) { "logs/$Id-train.out" } else { "$dir/input.trc" }
        Start-Stage "$Id-train" $exe @('--train')
        Start-Stage "$Id-score" $checker @('application-training',"$dir/sources.bin","$dir/lengths.bin",
            "$dir/input.trc",$player,"$dir/linked.trame",$feedback)
        if ($Instrumented) {
            Start-Stage "$Id-refuse" $exe @('--check') @(1)
            return
        }
        if ([IO.File]::ReadAllText("$scope/logs/$Id-train.out",$utf8).Equals("training matched`n") -eq $false) {
            throw 'Tuning changed one or more workloads'
        }
    }
    Start-Stage "$Id-headless" $exe @('--check')
    foreach ($op in 'predicates','witness','trials') {
        $observe = @("surface-$op","$dir/sources.bin","$dir/lengths.bin",$player,"$dir/linked.trame")
        if ($op -ne 'predicates') { $observe += "inputs/$Id-0.spv" }
        Start-Stage "$Id-$op" $exe @("--$op") -Observe $observe
    }
    if ((Get-Pin "$scope/$exe") -cne $pins[$exe]) { throw "Player changed $Id" }
}
function Get-InstallInventory([string] $Root) {
    Assert-PlainPath $Root
    $pending = [Collections.Generic.Stack[string]]::new()
    $pending.Push($Root)
    $found = [Collections.Generic.Dictionary[string,string]]::new([StringComparer]::OrdinalIgnoreCase)
    while ($pending.Count -gt 0) {
        $current = $pending.Pop()
        foreach ($entry in [IO.Directory]::EnumerateFileSystemEntries($current)) {
            Assert-PlainPath $entry
            $rel = [IO.Path]::GetRelativePath($Root,$entry).Replace('\','/')
            if ($rel -cnotmatch '^[A-Za-z0-9_][A-Za-z0-9_./-]*$') { throw "Invalid installed path $rel" }
            if ([IO.Directory]::Exists($entry)) {
                if ($rel -cnotmatch '^(bin|verify|stdlib(/[a-z_]+)?)$' -or
                    ![IO.Directory]::GetFileSystemEntries($entry).Length) {
                    throw "Unexpected or empty directory $rel"
                }
                $pending.Push($entry)
            } elseif ($rel -cne 'install.trc') {
                $found.Add($rel,(Get-Pin $entry))
            }
        }
    }
    $names = [string[]]$found.Keys
    [array]::Sort($names,[StringComparer]::Ordinal)
    $rows = foreach ($name in $names) {
        $bytes = ([IO.FileInfo]::new((Join-Path $Root $name))).Length
        "[$name $bytes '$($found[$name])']"
    }
    '!1 (files [' + ($rows -join ' ') + '] format trame.install/1)'
}
function Confirm-Installation([string] $Root,[string] $Digest) {
    $file = Join-Path $Root 'install.trc'
    if ($Digest -cnotmatch '^[0-9a-f]{64}$' -or (Get-Pin $file) -cne $Digest) { throw 'Installation pin mismatch' }
    $manifest = Get-InstallInventory $Root
    if ([IO.File]::ReadAllText($file,$utf8) -cne $manifest -or (Get-Pin $file) -cne $Digest) {
        throw 'Installation content changed'
    }
}
function Get-AppInventory([string] $Directory) {
    Assert-PlainPath $Directory
    $files = [ordered]@{}
    foreach ($entry in [IO.Directory]::EnumerateFileSystemEntries($Directory)) {
        $leaf = [IO.Path]::GetFileName($entry)
        if (!$leaf.EndsWith('.trame',[StringComparison]::OrdinalIgnoreCase)) { continue }
        Assert-PlainPath $entry
        if (![IO.File]::Exists($entry) -or ([IO.FileInfo]::new($entry)).Length -gt 4194304 -or $files.Contains($leaf)) {
            throw "Expected a unique regular bounded Trame source $leaf"
        }
        $files.Add($leaf,(Get-Pin $entry))
    }
    $files
}
function Confirm-AppInputs([string] $Directory,[Collections.IDictionary] $Known) {
    $files = Get-AppInventory $Directory
    if ($files.Count -ne $Known.Count) { throw 'Source file set changed' }
    foreach ($file in $Known.Keys) {
        if ($file -cnotin $files.Keys -or $Known[$file] -cne $files[$file]) { throw "Changed Trame input $file" }
    }
}
function New-TrainingRecord([int[]] $Values) {
    if (!$Values.Count -or $Values.Count -gt 48 -or ($Values.Count%3)) { throw 'Supply 1 to 16 seed, case and step triples' }
    $total = 0
    $runs = for ($i=0; $i -lt $Values.Count; $i+=3) {
        $seed = [long]$Values[$i] -band 4294967295L
        $case = [long]$Values[$i+1] -band 4294967295L
        $n = $Values[$i+2]
        if ($n -lt 1 -or $n -gt 4096) { throw 'Training steps outside 1..4096' }
        $total += $n
        "[$seed $case $n]"
    }
    if ($total -gt 8192) { throw 'Training exceeds 8192 total steps' }
    '!1 (format trame.training/1 runs [' + ($runs -join ' ') + '])'
}
function Assert-Outside([string] $Parent,[string] $Path) {
    $relative = [IO.Path]::GetRelativePath($Parent,$Path)
    if (![IO.Path]::IsPathRooted($relative) -and $relative -ne '..' -and !$relative.StartsWith('..\')) {
        throw "Keep $Path outside $Parent"
    }
}
function Get-SourcePins([string[]] $Paths) {
    $values = [ordered]@{}
    foreach ($path in $Paths) {
        Assert-PlainPath $path
        if ([IO.Directory]::Exists($path)) {
            foreach ($child in [IO.Directory]::EnumerateFileSystemEntries($path)) {
                if (![IO.File]::Exists($child) -or $values.Count -ge 260) { throw "Invalid source bundle $path" }
                $values.Add($child,(Get-Pin $child))
            }
        } else { $values.Add($path,(Get-Pin $path)) }
    }
    $values
}
function Confirm-SourcePins([string[]] $Paths,[Collections.IDictionary] $Inputs) {
    $current = Get-SourcePins $Paths
    if ($current.Count -ne $Inputs.Count) { throw 'Input set changed during build' }
    foreach ($file in $Inputs.Keys) {
        if ($file -cnotin $current.Keys -or $Inputs[$file] -cne $current[$file]) { throw "Changed input $file" }
    }
}
function Copy-ExportTools([string[]] $Files) {
    New-PrivateDirectory $scope
    Initialize-Boundary $scope
    foreach ($file in $Files) {
        $src = if ($file -ceq $checker) { "$tools/recovery-verify.exe" } else { "$Kit/$file" }
        $pin = Get-Pin $src
        Copy-Bound $src "$scope/$file" $pin
        $pins[$file] = $pin
    }
    Confirm-Installation $Kit $Digest
}
function Export-CheckedProduct([string] $Kit,[string] $Digest,[string] $InputPath,[string] $Profile,
                               [string] $Dest,[string] $Private,[string] $Validation,
                               [Collections.IDictionary] $Arguments) {
    $targets = @('windows-x64','client/1','um16/1','web-um16/1','rv64i/1','x86-64/1','aarch64/1',
        'rv64-lab/1','kernel/1','graphics/1','web-app/1','systems/1','rivo.sys-x64/1',
        'rivo.fragments/1','rivo.chain/1','preview/1','colorfield/1')
    if ($Profile -cnotin $targets) { throw "Unsupported product profile $Profile" }
    $paths = @($InputPath)
    $options = @()
    foreach ($key in $Arguments.Keys) {
        if (!$Arguments[$key]) { continue }
        $file = [IO.Path]::GetFullPath($Arguments[$key],(Get-Location).ProviderPath)
        $paths += $file
        $options += @($key,$file)
    }
    foreach ($path in @($Kit) + $paths) {
        Assert-PlainPath $path
        Assert-Outside $path $Private
        Assert-Outside $path $Dest
    }
    Assert-Outside $Private $Dest
    Assert-Outside $Dest $Private
    Assert-PlainPath ([IO.Path]::GetDirectoryName($Dest))
    $stage = $Dest + '.pending'
    if ((Test-Path -LiteralPath $Dest) -or (Test-Path -LiteralPath $stage)) { throw 'Use an unused product path' }
    $initial = Get-SourcePins $paths
    Confirm-Installation $Kit $Digest
    $scope = $Private
    $tools = "$Kit/verify"
    $validator = $Validation
    $compiler = 'bin/tramec-native.exe'
    $checker = 'bin/recovery-verify.exe'
    $installed = @{'launch.exe'=(Get-Pin "$tools/launch.exe")}
    $pins = @{}
    Copy-ExportTools @($compiler,$checker)
    foreach ($sub in 'products','replays') { New-PrivateDirectory "$scope/$sub" }
    Write-Record "$scope/logs/sources.json" ($initial | ConvertTo-Json)
    if ($Profile -cin 'preview/1','colorfield/1') {
        if ($options.Count -or ![IO.File]::Exists($InputPath)) { throw 'Preview takes a single UM16 source file' }
        $template = "$Kit/bin/preview.html.in"
        if ($Profile -ceq 'colorfield/1') {
            if ($initial[$InputPath] -cne '09857dbd9b42c73ede1449151ac27551e41c607cada18fd01dd2d88031d215a0') {
                throw 'The workshop requires the exact published example'
            }
            $template = "$Kit/bin/Colorfield.html"
        }
        Test-Program 'candidate' 'web-um16/1' $InputPath -Compiler $compiler -Direct
        Start-Stage 'preview' $compiler @('preview',$InputPath,'--template',$template)
        $wasm = 'products/candidate/program.wasm'
        $html = 'logs/preview.out'
        $pin = Get-Pin "$scope/$html"
        Start-Stage 'transport' $checker @('preview',$template,$wasm,$html)
        Copy-Bound "$scope/$html" $stage $pin
        Start-Stage 'delivery-subject' $checker @('source-bound','web-um16/1',$InputPath,'products/candidate')
        Start-Stage 'delivery-page' $checker @('preview',$template,$wasm,$stage)
        Confirm-SourcePins $paths $initial
        Confirm-Installation $Kit $Digest
        if ((Get-Pin $stage) -cne $pin) { throw 'Preview changed before delivery' }
        [IO.File]::Move($stage,$Dest)
        if ((Get-Pin $Dest) -cne $pin) { throw 'Preview changed during delivery' }
        $subject = Get-Pin "$scope/products/candidate/manifest.trc"
        Write-Record "$scope/logs/export.trc" "!1 (format trame.preview-export/1 installation '$Digest' manifest '$subject' page '$pin' target $Profile)"
        Write-Host "Exported $Dest SHA-256 $pin"
        return
    }
    $descriptor = if ($Profile -ceq 'client/1') { $InputPath } else { '' }
    Test-Program 'candidate' $Profile $InputPath -Options $options -Compiler $compiler -Descriptor $descriptor -Direct
    $candidate = 'products/candidate'
    if ($Profile -ceq 'graphics/1') { Test-Shader 'standalone' "$candidate/graphics.spv" }
    Confirm-SourcePins $paths $initial
    Confirm-Installation $Kit $Digest
    $files = [IO.Directory]::GetFileSystemEntries("$scope/$candidate")
    if ($files.Count -ne 11) { throw 'Unexpected product members' }
    New-PrivateDirectory $stage
    $saved = [ordered]@{}
    foreach ($file in $files) {
        $name = [IO.Path]::GetFileName($file)
        $pin = Get-Pin $file
        Copy-Bound $file "$stage/$name" $pin
        $saved.Add($name,$pin)
    }
    Start-Stage 'delivery' $checker (@('source-bound',$Profile,$InputPath,$stage) + $options)
    Confirm-SourcePins $paths $initial
    Confirm-Installation $Kit $Digest
    [IO.Directory]::Move($stage,$Dest)
    if ([IO.Directory]::GetFileSystemEntries($Dest).Count -ne $saved.Count) { throw 'Product count changed' }
    foreach ($file in $saved.Keys) {
        if ((Get-Pin "$Dest/$file") -cne $saved[$file]) { throw "Product changed $file" }
    }
    $id = $saved['manifest.trc']
    Write-Record "$scope/logs/export.trc" "!1 (format trame.product-export/1 installation '$Digest' manifest '$id' target $Profile)"
    Write-Host "Exported $Dest manifest SHA-256 $id"
}
function Export-CheckedApp([string] $Kit,[string] $Digest,[string] $SourceDir,[string] $Dest,[string] $Private,
                           [bool] $Gpu,[string] $Entry,[int[]] $Training,[string] $Validation) {
    foreach ($base in $Kit,$SourceDir) {
        Assert-PlainPath $base
        Assert-Outside $base $Dest
        Assert-Outside $base $Private
    }
    Assert-Outside $Private $Dest
    Assert-PlainPath ([IO.Path]::GetDirectoryName($Dest))
    if (Test-Path -LiteralPath $Dest) { throw 'Use an unused output path' }
    if ([IO.Path]::GetExtension($Dest) -ine '.exe') { throw 'Expected a new .exe path' }
    if ($Gpu -and $Training.Count) { throw 'CPU training requires a surface application' }
    if ($Entry -and (!$Gpu -or $Entry -cnotmatch '^[A-Za-z_][A-Za-z_0-9]{0,63}$')) { throw 'Invalid device unit' }
    $stem = if ($Entry) { $Entry } else { 'main' }
    $snapshot = Get-AppInventory $SourceDir
    if (!$snapshot.Contains("$stem.trame")) { throw "Missing $stem.trame" }
    Confirm-Installation $Kit $Digest
    $scope = $Private
    $tools = "$Kit/verify"
    $validator = $Validation
    $checker = 'bin/recovery-verify.exe'
    $compiler = 'bin/tramec-native.exe'
    $player = 'bin/player.trame'
    $installed = @{'launch.exe'=(Get-Pin "$tools/launch.exe")}
    $pins = @{}
    Copy-ExportTools @($compiler,$player,$checker)
    foreach ($sub in 'app','inputs','products','replays') { New-PrivateDirectory "$scope/$sub" }
    foreach ($file in $snapshot.Keys) { Copy-Bound "$SourceDir/$file" "$scope/app/$file" $snapshot[$file] }
    Confirm-AppInputs "$scope/app" $snapshot
    $target = if ($Gpu) { 'device/1' } else { 'surface/1' }
    $descriptor = ''
    $options = @()
    if ($Entry) {
        $descriptor = 'inputs/device.trc'
        Write-Record "$scope/$descriptor" "!1 (format trame.device/1 unit $Entry)"
        $options = @('--unit',$Entry)
    }
    if ($Training.Count) {
        $runs = 'inputs/training.trc'
        Write-Record "$scope/$runs" (New-TrainingRecord $Training)
        Test-Program 'training' $target 'app' -Options @('--train',$runs) -Descriptor $runs -Compiler $compiler
        Confirm-Application 'training' -Instrumented
        $descriptor = 'logs/training-train.out'
        $options = @('--tune',$descriptor)
        Confirm-AppInputs "$scope/app" $snapshot
    }
    Test-Program 'candidate' $target 'app' -Options $options -Descriptor $descriptor -Compiler $compiler
    Confirm-Application 'candidate' -Device:$Gpu -Tuned:([bool]$Training.Count)
    Confirm-AppInputs "$scope/app" $snapshot
    Confirm-AppInputs $SourceDir $snapshot
    Confirm-Installation $Kit $Digest
    $exe = 'products/candidate/program.exe'
    $identity = $pins[$exe]
    $stage = $Dest + '.pending'
    Copy-Bound "$scope/$exe" $stage $identity
    [IO.File]::Move($stage,$Dest,$false)
    if ((Get-Pin $Dest) -cne $identity) { throw 'Export identity changed' }
    Write-Record "$scope/logs/export.trc" "!1 (executable '$identity' format trame.export/1 installation '$Digest' target $target)"
    Write-Host "Exported $Dest SHA-256 $identity"
}
if ($MyInvocation.InvocationName -eq '.') { return }
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
if (!$IsWindows -or ![Environment]::Is64BitProcess) { throw 'Windows x64 is required' }
if (!$Evidence -or !$InstallationPin) { throw 'Specify -Evidence NEW_DIRECTORY -InstallationPin SHA256' }
$utf8 = [Text.UTF8Encoding]::new($false,$true)
$Mode = 'Export'
$Session = [guid]::NewGuid().ToString('N')
$kit = [IO.Path]::GetFullPath($PSScriptRoot)
$base = (Get-Location).ProviderPath
if ($Source -or $Target -or $Product) {
    if (!$Source -or !$Target -or !$Product -or $Application -or $OutputFile -or $Device -or $Unit -or $Tune.Count) {
        throw 'Specify -Source PATH -Target PROFILE -Product NEW_PATH for a non-application package or preview'
    }
    $opts = [ordered]@{'--job'=$Job;'--image'=$Image;'--plan'=$Plan;'--module'=$Module}
    Export-CheckedProduct $kit $InstallationPin ([IO.Path]::GetFullPath($Source,$base)) $Target `
        ([IO.Path]::GetFullPath($Product,$base)) ([IO.Path]::GetFullPath($Evidence,$base)) $ShaderValidator $opts
    return
}
if (!$Application -or !$OutputFile -or $Job -or $Image -or $Plan -or $Module) {
    throw 'Specify -Application DIR -OutputFile NEW.exe for application export'
}
# Baseline Windows x64 instructions are used in both portable and default builds.
Export-CheckedApp $kit $InstallationPin ([IO.Path]::GetFullPath($Application,$base)) `
    ([IO.Path]::GetFullPath($OutputFile,$base)) ([IO.Path]::GetFullPath($Evidence,$base)) `
    $Device.IsPresent $Unit $Tune $ShaderValidator
