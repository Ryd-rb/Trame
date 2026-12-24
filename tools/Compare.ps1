#requires -Version 7.5
# Paired numerical comparison from chapter 8. The measurements, family and
# provenance must be qualified separately before interpreting the result.
[CmdletBinding(DefaultParameterSetName='File')]
param([Parameter(Mandatory,Position=0,ParameterSetName='File')][string] $File,
      [Parameter(Mandatory,ParameterSetName='Controls')][switch] $SelfTest)
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

function Read-PairObject([Text.Json.JsonElement] $Element,[string[]] $Names) {
    if ($Element.ValueKind -ne [Text.Json.JsonValueKind]::Object) { throw 'Expected an object' }
    $values = [Collections.Generic.Dictionary[string,Text.Json.JsonElement]]::new([StringComparer]::Ordinal)
    foreach ($property in $Element.EnumerateObject()) {
        if (!$values.TryAdd($property.Name,$property.Value)) { throw "Duplicate field $($property.Name)" }
        if ($property.Name -cnotin $Names) { throw "Unexpected field $($property.Name)" }
    }
    foreach ($name in $Names) {
        if (!$values.ContainsKey($name)) { throw "Missing field $name" }
    }
    $values
}
function Get-SignNumerator([int] $Wins) {
    $term = [bigint]1
    $sum = [bigint]0
    for ($k=0; $k -le 40; ++$k) {
        if ($k -ge $Wins) { $sum += $term }
        $term = [bigint]::Divide($term*(40-$k),$k+1)
    }
    $sum
}
function Get-PairComparison([string] $Text) {
    $data = [Text.Json.JsonDocument]::Parse($Text,[Text.Json.JsonDocumentOptions]::new())
    try {
        $root = Read-PairObject $data.RootElement @('cell','familyCells','pairs')
        if ($root.cell.ValueKind -ne [Text.Json.JsonValueKind]::String) { throw 'Expected cell name' }
        $family = $root.familyCells.GetDouble()
        if (!($family -ge 1 -and $family -le 9007199254740991 -and $family -eq [math]::Truncate($family))) {
            throw 'Invalid comparison family size'
        }
        if ($root.pairs.GetArrayLength() -ne 40) { throw 'Expected exactly 40 pairs' }
        $ratios = @([double[]]::new(40),[double[]]::new(40),[double[]]::new(40))
        $wins = @(0,0,0)
        $ab = $i = 0
        foreach ($pair in $root.pairs.EnumerateArray()) {
            $row = Read-PairObject $pair @('order','a','b','ua','ub')
            $order = $row.order.GetString()
            if ($order -ceq 'AB') { ++$ab } elseif ($order -cne 'BA') { throw "Bad order at pair $i" }
            $values = @{}
            foreach ($key in 'a','b','ua','ub') {
                if ($row[$key].GetArrayLength() -ne 3) { throw "Invalid $key at pair $i" }
                $values[$key] = @(foreach ($number in $row[$key].EnumerateArray()) {
                    $v = $number.GetDouble()
                    if (![double]::IsFinite($v)) { throw "Nonfinite $key at pair $i" }
                    $v
                })
            }
            for ($j=0; $j -lt 3; ++$j) {
                foreach ($side in 'a','b') {
                    $x = $values[$side][$j]
                    $u = $values['u'+$side][$j]
                    if ($x -le 0 -or $u -lt 0 -or $u -ge $x) { throw "Invalid interval at pair $i" }
                    if ($j -eq 2 -and ($x -gt 9007199254740991 -or $x -ne [math]::Truncate($x))) {
                        throw "Invalid byte count at pair $i"
                    }
                }
                $ratio = $values.b[$j] / $values.a[$j]
                if (![double]::IsFinite($ratio) -or $ratio -le 0) { throw "Unrepresentable ratio at pair $i" }
                $ratios[$j][$i] = $ratio
                if ($values.b[$j]+$values.ub[$j] -lt $values.a[$j]-$values.ua[$j]) { ++$wins[$j] }
            }
            ++$i
        }
        if ($ab -ne 20) { throw 'Unbalanced comparison order' }
        $metrics = [ordered]@{}
        $decision = 'three_way_win'
        $names = 'elapsed_ns','joules','peak_bytes'
        $denominator = [bigint]1099511627776
        for ($j=0; $j -lt 3; ++$j) {
            $column = $ratios[$j]
            [array]::Sort($column)
            $median = $column[19] + ($column[20] - $column[19])/2.0
            $tail = Get-SignNumerator $wins[$j]
            $pass = $median -lt 1 -and $tail*60*([bigint]$family) -le $denominator
            if (!$pass) { $decision = 'not_demonstrated' }
            $metrics[$names[$j]] = [ordered]@{
                median_ratio=$median;wins=$wins[$j];p_value=([double]$tail/[double]$denominator)
                threshold=(0.05/(3*$family));pass=$pass
            }
        }
        [ordered]@{cell=$root.cell.GetString();familyCells=[long]$family;pairs=40;metrics=$metrics;verdict=$decision
            scope='Arithmetic only. Does not verify provenance, workload equivalence, independence, instrumentation or the declared family size.'}
    } finally { $data.Dispose() }
}

function New-ComparisonSample {
    @{cell='synthetic';familyCells=1;pairs=@(for ($i=0; $i -lt 40; ++$i) {
        @{order=('AB','BA')[$i%2];a=@(10,4,100);b=@(5,2,50);ua=@(0,0,0);ub=@(0,0,0)}
    })}
}
function Get-SampleResult($Sample) {
    Get-PairComparison (ConvertTo-Json -InputObject $Sample -Depth 10 -Compress)
}
function Test-ComparisonArithmetic {
    $win = Get-SampleResult (New-ComparisonSample)
    if ($win.verdict -cne 'three_way_win') { throw 'Uniform win' }
    foreach ($metric in $win.metrics.Values) {
        if ($metric.median_ratio -ne 0.5 -or $metric.wins -ne 40 -or $metric.p_value -ne [math]::Pow(2,-40)) {
            throw 'Wrong paired arithmetic'
        }
    }
    $tie = New-ComparisonSample
    $trade = New-ComparisonSample
    $touch = New-ComparisonSample
    $even = New-ComparisonSample
    $family = New-ComparisonSample
    for ($i=0; $i -lt 40; ++$i) {
        $tie.pairs[$i].b = $tie.pairs[$i].a
        $trade.pairs[$i].b[2] = 110
        $touch.pairs[$i].ua[0] = 3
        $touch.pairs[$i].ub[0] = 2
        if ($i -ge 20) { $even.pairs[$i].b[0] = 9 }
        if ($i -ge 28) { $family.pairs[$i].b = $family.pairs[$i].a }
    }
    $a = Get-SampleResult $tie
    $b = Get-SampleResult $trade
    $c = Get-SampleResult $touch
    if ($a.verdict -cne 'not_demonstrated' -or $a.metrics.joules.p_value -ne 1 -or
        $b.verdict -cne 'not_demonstrated' -or !$b.metrics.elapsed_ns.pass -or
        $c.verdict -cne 'not_demonstrated' -or $c.metrics.elapsed_ns.wins -or
        (Get-SampleResult $even).metrics.elapsed_ns.median_ratio -ne 0.7 -or
        (Get-SampleResult $family).verdict -cne 'three_way_win') { throw 'Intervals or tradeoffs' }
    $family.familyCells = 3
    if ((Get-SampleResult $family).verdict -cne 'not_demonstrated') { throw 'Family adjustment' }
    $changes = @(
        { $x.pairs = $x.pairs[1..39] },{ $x.pairs += $x.pairs[0] },{ $x.familyCells = 0 },
        { $x.pairs[1].order = 'AB' },{ $x.pairs[0].order = 'XX' },{ $x.pairs[1].a[0] = 0 },
        { $x.pairs[0].a[2] = 2.5 },{ $x.pairs[1].b[0] = [double]::PositiveInfinity },
        { $x.pairs[2].ua[0] = -1 },{ $x.pairs[0].ub[1] = 2 },{ $x.pairs[0].a[0] = [double]::Epsilon },
        { $x.extra = 1 },{ $x.pairs[3].Remove('b') },{ $x.pairs[0].ua = @(0,0) },
        { $x.familyCells = 9007199254740992 },{ $x.pairs[0].a[0] = '10' }
    )
    foreach ($change in $changes) {
        $x = New-ComparisonSample
        & $change
        try { $null = Get-SampleResult $x } catch { continue }
        throw "Accepted malformed comparison $change"
    }
    $sample = ConvertTo-Json -InputObject (New-ComparisonSample) -Depth 10 -Compress
    foreach ($duplicate in '"cell":"other",','"\u0063ell":"other",') {
        try { $null = Get-PairComparison ($sample.Insert(1,$duplicate)) } catch { continue }
        throw 'Accepted duplicate property'
    }
}
if ($SelfTest) {
    Test-ComparisonArithmetic
    Write-Host 'Synthetic paired arithmetic passed. No measurements taken.'
} else {
    $text = [IO.File]::ReadAllText((Resolve-Path -LiteralPath $File).ProviderPath,[Text.UTF8Encoding]::new($false,$true))
    Get-PairComparison $text | ConvertTo-Json -Depth 10
}
