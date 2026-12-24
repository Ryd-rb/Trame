#requires -Version 7.5
# Schema adapter for trusted services. All compiler inputs keep their
# original bytes. Only machine records and signatures require canonical form.
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$recordUtf8 = [Text.UTF8Encoding]::new($false,$true)
$recordBare = [regex]'\A[A-Za-z_.$/@][A-Za-z0-9_.$/@:+-]*\z'
$recordToken = [regex]"\G(?:[\[\]()~+-]|[A-Za-z_\x24./@][A-Za-z0-9_\x24./@:+-]*|0|[1-9][0-9]{0,19}|'(?>[^'\\\x00-\x1f\x7f]+|\\(?:[\\'ntr]|u\{[0-9a-fA-F]{1,6}\}))*')"
$recordGap = [regex]'\G[ \t\r\n]*'
$recordSlashes = [regex]"\\(?:[\\'ntr]|u\{[0-9a-fA-F]{1,6}\})"
$recordControls = [regex]"[\x00-\x1f\x7f\\']"

function Get-ServiceHash([byte[]] $Bytes) {
    [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($Bytes)).ToLowerInvariant()
}
function Assert-ServiceId([object] $Name) {
    if ($Name -isnot [string] -or $Name -cnotmatch '\A[a-z0-9][a-z0-9._-]{0,95}\z') { throw 'Malformed role identifier' }
}
function Assert-RecordFields([object] $Value,[string[]] $Names) {
    if ($Value -isnot [Collections.IDictionary] -or $Value.psbase.Count -ne $Names.Count) { throw "Expected fields $Names" }
    foreach ($key in $Names) { if (!$Value.Contains($key)) { throw "Missing field $key" } }
}
function Get-RolePin([string] $Name,[byte[]] $Bytes) {
    Assert-ServiceId $Name
    [ordered]@{bytes=$Bytes.Length;name=$Name;sha256=(Get-ServiceHash $Bytes)}
}
function Assert-RolePin([object] $Reference,[string] $Name,[byte[]] $Bytes) {
    Assert-RecordFields $Reference @('bytes','name','sha256')
    Assert-ServiceId $Name
    if ($Reference.name -isnot [string] -or $Reference.name -cne $Name -or
        ($Reference.bytes -isnot [uint64] -and $Reference.bytes -isnot [int]) -or $Reference.bytes -ne $Bytes.Length -or
        $Reference.sha256 -isnot [string] -or $Reference.sha256 -cne (Get-ServiceHash $Bytes)) { throw "Stale subject $Name" }
}
function ConvertTo-ServiceString([string] $Text) {
    if ($recordBare.IsMatch($Text)) { return $Text }
    $body = $recordControls.Replace($Text,[Text.RegularExpressions.MatchEvaluator]{
        param($item)
        switch ([int][char]$item.Value) {
            39 { return "\'" }
            92 { return '\\' }
            10 { return '\n' }
            13 { return '\r' }
            9 { return '\t' }
            default { return '\u{' + ([int][char]$item.Value).ToString('x') + '}' }
        }
    })
    "'" + $body + "'"
}
function Get-OrdinalNames([Collections.IDictionary] $Table) {
    # Hex preserves unsigned byte order. UTF-16 ordinal order alone would
    # place supplementary scalars before some three-byte UTF-8 keys.
    $sorted = [Collections.Generic.SortedDictionary[string,string]]::new([StringComparer]::Ordinal)
    foreach ($name in $Table.psbase.Keys) {
        if ($name -isnot [string]) { throw 'Expected a named field' }
        $sorted.Add([Convert]::ToHexString($recordUtf8.GetBytes($name)),$name)
    }
    foreach ($name in $sorted.Values) { $name }
}
function Add-ServiceValue([Text.StringBuilder] $Sink,[object] $Value,[int] $Level) {
    if ($Sink.Length -gt 4194304) { throw 'Record limit' }
    if ($null -eq $Value) { [void]$Sink.Append('~'); return }
    if ($Value -is [string]) { [void]$Sink.Append((ConvertTo-ServiceString $Value)); return }
    if ($Value -is [bool]) {
        if ($Value) { [void]$Sink.Append('+') } else { [void]$Sink.Append('-') }
        return
    }
    if ($Value -is [byte] -or $Value -is [int] -or $Value -is [long] -or $Value -is [uint64] -or
        $Value -is [uint16] -or $Value -is [uint32]) {
        [void]$Sink.Append(([uint64]$Value).ToString([Globalization.CultureInfo]::InvariantCulture))
        return
    }
    if ($Level -ge 128) { throw 'Record depth' }
    $gap = ''
    if ($Value -is [Collections.IDictionary]) {
        [void]$Sink.Append('(')
        foreach ($name in Get-OrdinalNames $Value) {
            [void]$Sink.Append($gap).Append((ConvertTo-ServiceString $name)).Append(' ')
            Add-ServiceValue $Sink $Value[$name] ($Level+1)
            $gap = ' '
        }
        [void]$Sink.Append(')')
    } elseif ($Value -is [array] -or $Value -is [Collections.IList]) {
        [void]$Sink.Append('[')
        foreach ($member in $Value) {
            [void]$Sink.Append($gap)
            Add-ServiceValue $Sink $member ($Level+1)
            $gap = ' '
        }
        [void]$Sink.Append(']')
    } else { throw 'Unsupported protocol type' }
}
function ConvertTo-ServiceRecord([object] $Value) {
    $sink = [Text.StringBuilder]::new('!1 ')
    Add-ServiceValue $sink $Value 0
    $raw = $recordUtf8.GetBytes($sink.ToString())
    if ($raw.Length -gt 4194304) { throw 'Record limit' }
    return ,$raw
}
function Read-ServiceValue([string] $Text,[ref] $Cursor,[int] $Level) {
    $m = $recordToken.Match($Text,$Cursor.Value)
    if (!$m.Success) { throw "Expected compact value at $($Cursor.Value)" }
    $Cursor.Value += $m.Length
    $token = $m.Value
    switch -CaseSensitive ($token[0]) {
        "'" {
            return $recordSlashes.Replace($token.Substring(1,$token.Length-2),[Text.RegularExpressions.MatchEvaluator]{
                param($item)
                switch -CaseSensitive ($item.Value[1]) {
                    'n' { return [string][char]10 }
                    'r' { return [string][char]13 }
                    't' { return [string][char]9 }
                    'u' { return [char]::ConvertFromUtf32([Convert]::ToInt32($item.Value.Substring(3,$item.Length-4),16)) }
                    default { return [string]$item.Value[1] }
                }
            })
        }
        '+' { return $true }
        '-' { return $false }
        '~' { return $null }
        '(' { $map = $true; $close = ')' }
        '[' { $map = $false; $close = ']' }
        ')' { throw 'Unexpected record close' }
        ']' { throw 'Unexpected sequence close' }
        default {
            if ([char]::IsAsciiDigit($token[0])) { return [uint64]::Parse($token,[Globalization.CultureInfo]::InvariantCulture) }
            return $token
        }
    }
    if ($Level -ge 128) { throw 'Record depth' }
    if ($map) { $fields = [Collections.Specialized.OrderedDictionary]::new([StringComparer]::Ordinal) }
    else { $list = [Collections.Generic.List[object]]::new() }
    $first = $true
    while ($true) {
        $gap = $recordGap.Match($Text,$Cursor.Value).Length
        $Cursor.Value += $gap
        if ($Cursor.Value -ge $Text.Length) { throw 'Truncated container' }
        if ($Text[$Cursor.Value] -ceq $close) { ++$Cursor.Value; break }
        if (!$first -and !$gap) { throw 'Missing separator' }
        $first = $false
        $key = Read-ServiceValue $Text $Cursor ($Level+1)
        if ($map) {
            if ($key -isnot [string] -or $fields.Contains($key)) { throw 'Duplicate or non-text key' }
            $gap = $recordGap.Match($Text,$Cursor.Value).Length
            if (!$gap) { throw 'Missing field separator' }
            $Cursor.Value += $gap
            $child = Read-ServiceValue $Text $Cursor ($Level+1)
            $fields.Add($key,$child)
        } else { $list.Add($key) }
    }
    if ($map) { return $fields }
    return ,$list.ToArray()
}
function Read-ServiceRecord([byte[]] $Bytes,[switch] $Canonical,[switch] $Objective) {
    if ($Bytes.Length -gt 4194304 -or ($Objective -and $Bytes.Length -gt 1048576)) { throw 'Record limit' }
    $text = $recordUtf8.GetString($Bytes)
    if (!$text.StartsWith('!1 ',[StringComparison]::Ordinal)) { throw 'Expected compact transport 1' }
    $at = 3 + $recordGap.Match($text,3).Length
    $value = Read-ServiceValue $text ([ref]$at) 0
    if ($at + $recordGap.Match($text,$at).Length -ne $text.Length) { throw 'Trailing record data' }
    if ($Canonical -and !$text.Equals($recordUtf8.GetString((ConvertTo-ServiceRecord $value)),[StringComparison]::Ordinal)) {
        throw 'Noncanonical service record'
    }
    return ,$value
}
function Assert-ServiceValue([object] $Actual,[object] $Required,[string] $Label) {
    if (!$recordUtf8.GetString((ConvertTo-ServiceRecord $Actual)).Equals(
            $recordUtf8.GetString((ConvertTo-ServiceRecord $Required)),[StringComparison]::Ordinal)) { throw "Different $Label" }
}
