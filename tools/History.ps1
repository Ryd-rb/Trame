#requires -Version 7.2
# Immutable inputs for replay. This module never executes an archived file.
[CmdletBinding()]
param(
    [ValidateSet('list','check','restore','reference','export','legacy')]
    [string] $Operation = 'list',
    [string] $Destination,
    [string[]] $Selection,
    [switch] $WithGit
)
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$historyRoot = Split-Path -Parent $PSScriptRoot
$closedRevision = 'c77b70571fe0645120ca7ef65b09e8eef4db9742'
$kitRevision = 'c39c94f01613a0123e180cbe77b0e585de894876'
$legacyRevision = '79a5362874dedf732e85b72ecbc31013fb75aef7'
$historyUtf8 = [Text.UTF8Encoding]::new($false,$true)
$compressedPin = 'c4ae1b063fa61204a4a29579699431175cfa1ed141c10c70abbcfd7d6bbd6bc1'
$closedTarPin = '1b44f1fc9a847506cce6d95f056ecff25b543f83135b97f1f4dc3ffef14ff9b9'
function Get-RecordedHash([byte[]] $Bytes) {
    [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($Bytes)).ToLowerInvariant()
}
function Assert-PlainHistoryPath([string] $Path) {
    $cursor = [IO.Path]::GetFullPath($Path)
    while ($cursor) {
        $attr = [IO.File]::GetAttributes($cursor)
        if ($attr -band [IO.FileAttributes]::ReparsePoint) { throw "Link in history path $cursor" }
        $cursor = [IO.Path]::GetDirectoryName($cursor)
    }
}
function Assert-RecordedName([string] $Name) {
    foreach ($part in $Name.Split('/')) {
        if ($part -cnotmatch '^[A-Za-z0-9._-]+$' -or $part.EndsWith('.') -or
            $part -match '^(\.git|con|prn|aux|nul|com[0-9]|lpt[0-9])(\.|$)') { throw "Unsafe historical name $Name" }
    }
}
function Read-RecordedStream([IO.Stream] $Source,[int] $Limit) {
    $target = [IO.MemoryStream]::new()
    $buf = [byte[]]::new(65536)
    try {
        while (($n = $Source.Read($buf,0,$buf.Length)) -ne 0) {
            if ($n -gt $Limit - $target.Length) { throw 'Historical stream exceeded limit' }
            $target.Write($buf,0,$n)
        }
        return ,$target.ToArray()
    } finally { $target.Dispose() }
}
function Read-RecordedGit([string[]] $Tokens,[int] $Limit = 67108864,[string] $Lines = '') {
    $git = (Get-Command git.exe -CommandType Application | Select-Object -First 1).Source
    $spec = [Diagnostics.ProcessStartInfo]::new($git)
    $spec.UseShellExecute = $false
    $spec.CreateNoWindow = $true
    $spec.WorkingDirectory = $historyRoot
    $spec.Environment['GIT_NO_LAZY_FETCH'] = '1'
    $spec.Environment['GIT_TERMINAL_PROMPT'] = '0'
    $spec.RedirectStandardInput = $true
    $spec.RedirectStandardOutput = $true
    $spec.StandardInputEncoding = $historyUtf8
    $spec.ArgumentList.Add('--no-replace-objects')
    foreach ($token in $Tokens) { $spec.ArgumentList.Add($token) }
    $process = [Diagnostics.Process]::Start($spec)
    try {
        if ($Lines) {
            $pending = $process.StandardInput.WriteAsync($Lines)
        } else { $process.StandardInput.Close() }
        # Supply batch queries
        # asynchronously so that neither redirected pipe can fill.
        if ($Lines) {
            $out = [IO.MemoryStream]::new()
            try {
                $read = $process.StandardOutput.BaseStream.CopyToAsync($out)
                [void]$pending.GetAwaiter().GetResult()
                $process.StandardInput.Close()
                [void]$read.GetAwaiter().GetResult()
                if ($out.Length -gt $Limit) { throw 'Oversized recorded Git response' }
                $bytes = $out.ToArray()
            } finally { $out.Dispose() }
        } else {
            $bytes = Read-RecordedStream $process.StandardOutput.BaseStream $Limit
        }
        $process.WaitForExit()
        if ($process.ExitCode) { throw "Missing or unreadable local Git objects for $($Tokens[0])" }
        return ,$bytes
    } finally {
        if (!$process.HasExited) { $process.Kill(); $process.WaitForExit() }
        $process.Dispose()
    }
}
function Get-RecordedTree([string] $Revision,[string[]] $Paths = @()) {
    if ($Revision -cnotin $kitRevision,$legacyRevision,$closedRevision) { throw 'Unknown historical revision' }
    foreach ($path in $Paths) { Assert-RecordedName $path }
    $entries = $historyUtf8.GetString((Read-RecordedGit (@('ls-tree','-r','-z','--full-tree',$Revision,'--') + $Paths)))
    $oids = [Collections.Generic.List[string]]::new()
    $names = [Collections.Generic.List[string]]::new()
    $seen = [Collections.Generic.HashSet[string]]::new([StringComparer]::OrdinalIgnoreCase)
    foreach ($row in $entries.Split([char]0,[StringSplitOptions]::RemoveEmptyEntries)) {
        if ($row -cnotmatch '^100644 blob ([0-9a-f]{40})\t([A-Za-z0-9._/-]+)$') { throw "Unexpected Git member $row" }
        $name = $Matches[2]
        $oids.Add($Matches[1])
        Assert-RecordedName $name
        if (!$seen.Add($name)) { throw "Duplicate recorded path $name" }
        $names.Add($name)
    }
    if (!$names.Count) { throw 'Empty historical selection' }
    $lines = ($oids -join [char]10) + [char]10
    $bytes = Read-RecordedGit @('cat-file','--batch') 268435456 $lines
    $index = 0
    $result = [Collections.Specialized.OrderedDictionary]::new([StringComparer]::Ordinal)
    for ($i=0; $i -lt $names.Count; ++$i) {
        $end = [Array]::IndexOf($bytes,[byte]10,[int]$index)
        if ($end -le $index -or $end-$index -gt 80) { throw 'Truncated historical header' }
        $line = [Text.Encoding]::ASCII.GetString($bytes,$index,($end-$index))
        if ($line -cnotmatch '^([0-9a-f]{40}) blob ([0-9]+)$' -or $Matches[1] -cne $oids[$i]) {
            throw "Unexpected historical blob $line"
        }
        $n = [int]$Matches[2]
        $index = $end+1
        if ($n -ge $bytes.Length-$index -or $bytes[$index+$n] -ne 10) { throw 'Truncated historical content' }
        $content = [byte[]]::new($n)
        [Array]::Copy($bytes,$index,$content,0,$n)
        $sha = [Security.Cryptography.IncrementalHash]::CreateHash('SHA1')
        try {
            $sha.AppendData($historyUtf8.GetBytes("blob $n"+[char]0))
            $sha.AppendData($content)
            if ([Convert]::ToHexString($sha.GetHashAndReset()).ToLowerInvariant() -cne $oids[$i]) {
                throw "Historical blob identity mismatch $($names[$i])"
            }
        } finally { $sha.Dispose() }
        $result.Add($names[$i],$content)
        $index += $n+1
    }
    if ($index -ne $bytes.Length) { throw 'Extra historical content' }
    $result
}
function Read-HistoricalTar([byte[]] $Bytes) {
    if ($Bytes.Length -ne 221612 -or (Get-RecordedHash $Bytes) -cne $compressedPin) { throw 'Archive identity' }
    $inputBuffer = [IO.MemoryStream]::new($Bytes,$false)
    $reader = [IO.Compression.BrotliStream]::new($inputBuffer,[IO.Compression.CompressionMode]::Decompress)
    try { $tar = Read-RecordedStream $reader 1587200 } finally { $reader.Dispose() }
    if ($tar.Length -ne 1587200 -or (Get-RecordedHash $tar) -cne $closedTarPin) { throw 'Tar identity' }
    $closed = [Collections.Specialized.OrderedDictionary]::new([StringComparer]::Ordinal)
    $seen = [Collections.Generic.HashSet[string]]::new([StringComparer]::OrdinalIgnoreCase)
    $ascii = [Text.Encoding]::ASCII
    $offset = 0
    while ($offset -lt $tar.Length) {
        if ($tar[$offset] -eq 0) {
            for ($i=$offset; $i -lt $tar.Length; ++$i) { if ($tar[$i]) { throw 'Nonzero tar tail' } }
            break
        }
        $name = $ascii.GetString($tar,$offset,100).TrimEnd([char]0)
        $mode = $ascii.GetString($tar,($offset+100),8).TrimEnd([char]0)
        $kind = [char]$tar[$offset+156]
        $length = [Convert]::ToInt32($ascii.GetString($tar,($offset+124),12).Trim([char]0,' '),8)
        $checksum = [Convert]::ToInt32($ascii.GetString($tar,($offset+148),8).Trim([char]0,' '),8)
        if ($ascii.GetString($tar,($offset+257),5) -cne 'ustar' -or $tar[$offset+157] -or $tar[$offset+345]) {
            throw 'Unexpected extended path'
        }
        $sum = 0
        for ($i=0; $i -lt 512; ++$i) {
            if ($i -ge 148 -and $i -lt 156) { $sum += 32 } else { $sum += $tar[$offset+$i] }
        }
        if ($sum -ne $checksum -or $length -gt $tar.Length-$offset-512) { throw 'Tar checksum or length' }
        $content = [byte[]]::new($length)
        [Array]::Copy($tar,($offset+512),$content,0,$length)
        $offset += 512 + 512*[int][Math]::Ceiling($length/512.0)
        if ($kind -ceq 'g') {
            if ($name -cne 'pax_global_header' -or $ascii.GetString($content) -cne ("52 comment=$closedRevision"+[char]10)) {
                throw 'Unbound historical commit'
            }
            continue
        }
        if ($kind -ceq '5' -and !$length) { continue }
        if ($kind -cne '0' -or $mode -cne '0000664' -or !$seen.Add($name) -or
            $name -cnotmatch '^progress/provisional/([a-z0-9-]+/[a-z0-9-]+)/([a-zA-Z0-9._/-]+)$') {
            throw "Invalid historical entry $name"
        }
        $key = $Matches[1]
        $leaf = $Matches[2]
        Assert-RecordedName $leaf
        if (!$closed.Contains($key)) { $closed.Add($key,[hashtable]::new([StringComparer]::Ordinal)) }
        $closed[$key].Add($leaf,$content)
    }
    if ($closed.Count -ne 18 -or $seen.Count -ne 244) { throw 'Incomplete historical archive' }
    foreach ($key in $closed.Keys) {
        $files = $closed[$key]
        $claim = $historyUtf8.GetString($files['claim.json']) | ConvertFrom-Json -AsHashtable
        if ("$($claim.task)/$($claim.attempt)" -cne $key) { throw "Wrong historical claim $key" }
        $events = @($files.Keys | Where-Object { $_ -cne 'claim.json' -and !$_.StartsWith('work/') } | Sort-Object)
        if (!$events.Count) { throw "No historical checkpoints for $key" }
        for ($i=1; $i -le $events.Count; ++$i) {
            $name = 'checkpoint-{0:d4}.json' -f $i
            if ($events[$i-1] -cne $name) { throw "Historical checkpoint gap for $key" }
            $cp = $historyUtf8.GetString($files[$name]) | ConvertFrom-Json -AsHashtable
            if ($cp.owner -cne $claim.owner -or $cp.attempt -cne $claim.attempt -or $cp.task -cne $claim.task -or
                $cp.number -ne $i -or $cp.closed -isnot [bool] -or $cp.closed -ne ($i -eq $events.Count)) {
                throw "Invalid checkpoint $key/$name"
            }
        }
    }
    $closed
}
function Get-RetainedHistory {
    $file = Join-Path $historyRoot 'progress/closed-01.tar.br'
    Assert-PlainHistoryPath $file
    if ([IO.FileInfo]::new($file).Length -ne 221612) { throw 'Archive size' }
    Read-HistoricalTar ([IO.File]::ReadAllBytes($file))
}
function Get-RecordedFiles([string] $Folder) {
    Assert-PlainHistoryPath $Folder
    $entries = [IO.Directory]::GetFileSystemEntries($Folder)
    [Array]::Sort($entries,[StringComparer]::Ordinal)
    foreach ($entry in $entries) {
        $attrs = [IO.File]::GetAttributes($entry)
        if ($attrs -band [IO.FileAttributes]::ReparsePoint) { throw "Link in recorded directory $entry" }
        if ($attrs -band [IO.FileAttributes]::Directory) { Get-RecordedFiles $entry }
        elseif ([IO.File]::Exists($entry)) { $entry }
        else { throw "Unexpected historical entry $entry" }
    }
}
function Confirm-RecordedFiles([string] $Parent,[Collections.IDictionary] $Files,[string] $Prefix = '') {
    $base = if ($Prefix) { Join-Path $Parent $Prefix } else { $Parent }
    $seen = 0
    foreach ($file in Get-RecordedFiles $base) {
        $name = [IO.Path]::GetRelativePath($Parent,$file).Replace('\','/')
        if (!$Files.Contains($name) -or (Get-RecordedHash ([IO.File]::ReadAllBytes($file))) -cne (Get-RecordedHash $Files[$name])) {
            throw "Unexpected or changed original $name"
        }
        ++$seen
    }
    if ($seen -ne $Files.Count) { throw "Incomplete historical materialization $base" }
}
function Confirm-RetainedHistory([Collections.IDictionary] $Entries,[switch] $Git) {
    $paths = [Collections.Generic.List[string]]::new()
    foreach ($key in $Entries.Keys) {
        $path = "progress/provisional/$key"
        $paths.Add($path)
        $dir = Join-Path $historyRoot $path
        if (Test-Path -LiteralPath $dir) { Confirm-RecordedFiles $dir $Entries[$key] }
    }
    if ($Git) {
        $tar = Read-RecordedGit (@('archive','--format=tar',$closedRevision) + $paths.ToArray()) 2000000
        if ((Get-RecordedHash $tar) -cne $closedTarPin) { throw 'Historical Git bytes or modes changed' }
    }
}
function New-ArchiveDestination([string] $Folder) {
    if (!$Folder) { throw 'Supply a new directory outside all Git checkouts' }
    $target = [IO.Path]::GetFullPath($Folder)
    $parent = [IO.Path]::GetDirectoryName($target)
    if (!$parent -or [IO.Path]::GetFileName($target) -cnotmatch '^[A-Za-z0-9_-]+$') { throw 'Use a simple destination name' }
    Assert-PlainHistoryPath $parent
    if (![IO.Directory]::Exists($parent)) { throw 'A real parent directory is required' }
    $ancestor = $parent
    while ($ancestor) {
        if ((Test-Path -LiteralPath (Join-Path $ancestor '.git')) -or $ancestor -eq $historyRoot) {
            throw 'Choose a destination outside every Git checkout'
        }
        $ancestor = [IO.Path]::GetDirectoryName($ancestor)
    }
    if (Test-Path -LiteralPath $target) { throw 'Destination already exists' }
    [void](New-Item -Path $target -ItemType Directory -ErrorAction Stop)
    Assert-PlainHistoryPath $target
    $target
}
function Export-RecordedFiles([string] $Target,[Collections.IDictionary] $Files) {
    foreach ($path in $Files.Keys) {
        Assert-RecordedName $path
        $file = [IO.Path]::GetFullPath($path,$Target)
        if (!$file.StartsWith(($Target+[IO.Path]::DirectorySeparatorChar),[StringComparison]::Ordinal)) {
            throw 'Historical entry outside selected directory'
        }
        $cursor = $Target
        foreach ($part in $path.Split('/')) {
            if ($cursor -eq [IO.Path]::GetDirectoryName($file)) { break }
            $cursor = Join-Path $cursor $part
            if (![IO.Directory]::Exists($cursor)) { [void][IO.Directory]::CreateDirectory($cursor) }
            Assert-PlainHistoryPath $cursor
        }
        $out = [IO.File]::Open($file,'CreateNew','Write','None')
        try { $out.Write($Files[$path],0,$Files[$path].Length); $out.Flush($true) }
        finally { $out.Dispose() }
    }
    Confirm-RecordedFiles $Target $Files
}
function Restore-RetainedHistory([Collections.IDictionary] $Entries,[string] $Folder,[string[]] $Keys) {
    if (!$Keys.Count) { throw 'Select at least one completed reservation' }
    $files = [hashtable]::new([StringComparer]::Ordinal)
    foreach ($key in $Keys) {
        if (!$Entries.Contains($key)) { throw "Unknown historical attempt $key" }
        foreach ($name in $Entries[$key].Keys) {
            $files.Add("progress/provisional/$key/$name",$Entries[$key][$name])
        }
    }
    $target = New-ArchiveDestination $Folder
    Export-RecordedFiles $target $files
    foreach ($key in $Keys) {
        [void][IO.Directory]::CreateDirectory((Join-Path $target "progress/provisional/$key/work"))
    }
}
function Get-ReferenceFiles {
    $refs = Get-RecordedTree $kitRevision @('browser','design')
    foreach ($prefix in 'design','browser') {
        $wanted = [hashtable]::new([StringComparer]::Ordinal)
        foreach ($name in $refs.Keys) {
            if ($name.StartsWith("$prefix/",[StringComparison]::Ordinal)) {
                if ($retainedLayout -and $name -cmatch '\.(m?js|cjs)$') { continue }
                $wanted.Add($name,$refs[$name])
            }
        }
        Confirm-RecordedFiles $historyRoot $wanted $prefix
    }
    $refs
}
function Confirm-RetainedAuthority([byte[]] $Bytes) {
    # Bind the complete record, including key order, encoding and final LF.
    # A permissive decoder could silently coalesce repeated keys.
    $authority = [ordered]@{format='trame.retained/1';reference=$kitRevision;legacy=$legacyRevision;closed=$closedRevision}
    $canonical = $historyUtf8.GetBytes(($authority | ConvertTo-Json -Compress) + [char]10)
    if (![Collections.StructuralComparisons]::StructuralEqualityComparer.Equals($Bytes,$canonical)) { throw 'Unknown historical authority' }
}
function Test-HistoryControls([Collections.IDictionary] $Entries) {
    if ($retainedLayout) {
        $record = [IO.File]::ReadAllText($layoutFile,$historyUtf8)
        foreach ($bad in @($record.Replace($legacyRevision,$closedRevision),
                    $record.Insert(1,'"reference":"other",'),$record.Insert(1,'"extension":0,'),
                    $record.TrimEnd(),([string][char]0xfeff + $record),
                    $record.Replace([string][char]10,([string][char]13+[char]10)))) {
            try { Confirm-RetainedAuthority ($historyUtf8.GetBytes($bad)) }
            catch {
                if ($_.Exception.Message -cne 'Unknown historical authority') { throw }
                continue
            }
            throw 'Altered historical authority accepted'
        }
    }
    $changed = [IO.File]::ReadAllBytes((Join-Path $historyRoot 'progress/closed-01.tar.br'))
    $changed[0] = $changed[0] -bxor 1
    foreach ($bad in @($changed,([byte[]]::new(0)))) {
        try { [void](Read-HistoricalTar $bad) } catch {
            if ($_.Exception.Message -cne 'Archive identity') { throw }
            continue
        }
        throw 'Corrupt archive accepted'
    }
    $key = @($Entries.Keys)[0]
    foreach ($keys in @(@($key),@('unknown/attempt'),@(),@($key,$key))) {
        try { Restore-RetainedHistory $Entries $historyRoot $keys } catch { continue }
        throw 'Unsafe historical restore accepted'
    }
}
$layoutFile = Join-Path $historyRoot 'progress/retirement.json'
$retainedLayout = Test-Path -LiteralPath $layoutFile
if ($retainedLayout) {
    Assert-PlainHistoryPath $layoutFile
    Confirm-RetainedAuthority ([IO.File]::ReadAllBytes($layoutFile))
}
if ($MyInvocation.InvocationName -eq '.') { return }
switch ($Operation) {
    'reference' {
        $all = Get-ReferenceFiles
        [pscustomobject]@{revision=$kitRevision; files=$all.Count}
    }
    'export' {
        $all = Get-ReferenceFiles
        Export-RecordedFiles (New-ArchiveDestination $Destination) $all
    }
    'legacy' {
        $all = Get-RecordedTree $legacyRevision
        Export-RecordedFiles (New-ArchiveDestination $Destination) $all
    }
    default {
        $entries = Get-RetainedHistory
        if ($Operation -eq 'list') {
            foreach ($key in $entries.Keys) { [pscustomobject]@{attempt=$key; files=$entries[$key].Count} }
        } elseif ($Operation -eq 'check') {
            Confirm-RetainedHistory $entries -Git:$WithGit
            Test-HistoryControls $entries
            [pscustomobject]@{attempts=$entries.Count; files=244; bytes=221612; revision=$closedRevision}
        } else { Restore-RetainedHistory $entries $Destination $Selection }
    }
}
