# Public, unscored reproduction of the two frozen reading transcripts.
# The shared model lineage is deliberate. No provider is contacted.
. (Join-Path $PSScriptRoot '../host/readings.ps1')
function New-ExampleReading([ValidateSet('author','critic')] [string] $Actor,[byte[]] $Templates) {
    $text = 'For every unsigned 16-bit integer k, return the ordered triple (k + 19, 172 - k, 0) if k is less than 173, and (0, 0, 2) otherwise. Use no external effects. Finish within 14 logical ticks.'
    $semantics = 'UM16 compact transport 1. A Contract is a named record (format um.contract/1 profile UM16 objective ID revision N input u16 outputs [E E E] effects [] maxTicks T). Use the exact current objective ID, history length N and integer deadline T in 1..64. Each E is k, a literal 0..65535, [add E E], [sub E E], [mul E E] or [if P E E]. P is [lt E E], [le E E] or [eq E E]. Mathematical integers, no wrapping, lazy conditionals. Every final value fits u16 for all k=0..65535. No external effects. Ticks include return. Clause offsets are zero-based half-open UTF-8 byte ranges in the decoded text. Profile defaults apply only where the objective is silent.'
    $terms = @{format='um.objective/1';id='dev-triple-compact';parent=$null;origin='example';text=$text}
    $objects = @{objective=(ConvertTo-ServiceRecord $terms);semantics=$recordUtf8.GetBytes($semantics)}
    $refs = @((Get-RolePin 'objective' $objects.objective))
    $objects.history = ConvertTo-ServiceRecord $refs
    $history = @{refs=$refs;entries=@($terms);instruction=$terms;documents=$objects;questions=(New-ObjectTable)}
    $ports = @(foreach ($name in $jobInputs[$Actor]) { @{port=$name;value=(Get-RolePin $name $objects[$name])} })
    $policy = $recordUtf8.GetBytes('public-development-only, gpt-6.1-sol, separate high-effort sessions, no publication')
    $job = @{format='trame.job/1';run='dev-pair-compact-1';job="dev-$Actor";role=$Actor;attempt=1;profile='um16'
        inputs=$ports;policy=(Get-RolePin 'policy' $policy)
        limit=@{inputTokens=32768;outputTokens=8192;toolCalls=2;wallMs=180000;memoryMiB=4096}}
    $model = @{model='gpt-6.1-sol';sampling='high effort, host defaults'}
    $lineage = 'shared Codex family, separate development contexts'
    if ($Actor -ceq 'author') { $model.lineage=$lineage; $model.version=$model.model }
    else { $model.family=$lineage; $model.prompt_revision='critic-prompt-1' }
    $prompt = New-ReadingPrompt $job $history $objects.semantics $model $Templates
    @{job=$job;history=$history;prompt=$prompt}
}
function Read-ExampleCompletion($Case,[byte[]] $Prompt,[byte[]] $Completion,[scriptblock] $Audit) {
    if (![Linq.Enumerable]::SequenceEqual[byte]($Case.prompt,$Prompt)) { throw 'Different example prompt' }
    $result = ConvertFrom-Reading $Case.job $Case.history $Completion $Audit
    $frame = Read-Frame $result.reply_frame
    if ($frame.state -cne 'proposed' -or $frame.job -cne $Case.job.job -or $frame.run -cne $Case.job.run -or
        $frame.attempt -ne 1 -or $frame.diagnostics.Count) { throw 'Missing development proposal' }
    $slots = $jobSlots[$Case.job.role]
    $bindings = Get-JobBindings $frame.outputs @($slots.Keys)
    $values = New-ObjectTable
    foreach ($artifact in $result.artifacts) {
        $key = $artifact.port
        Assert-RolePin $bindings[$key] $slots[$key] $artifact.bytes
        $values.Add($key,$artifact.bytes)
    }
    if ($values.Count -ne $slots.Count) { throw 'Incomplete example' }
    $values
}
function Test-ReadingExample {
    $base = "$scope/implementation/formalizer-demo/development"
    $templates = [IO.File]::ReadAllBytes("$scope/bootstrap/host/readings.trc")
    $data = New-ObjectTable
    $answers = New-ObjectTable
    $cases = New-ObjectTable
    $audit = {
        param($who,$contract,$tests)
        $file = "inputs/demo-$who.trc"
        Write-PrivateBytes "$scope/$file" $contract
        $prefix = @('audit-contract',$file)
        Start-Stage "demo-$who" $exchangeCompiler $prefix
        $rows = Read-ServiceRecord ([IO.File]::ReadAllBytes("$scope/logs/demo-$who.out")) -Canonical
        if (($rows.input -join ',') -cne '0,1,173,65535') { throw 'First conditional witnesses' }
        if ($who -ceq 'critic') {
            Write-PrivateBytes "$scope/inputs/demo-claims.trc" $tests
            Start-Stage 'demo-claims' $exchangeCompiler ($prefix+@('--tests','inputs/demo-claims.trc'))
            if ([IO.File]::ReadAllText("$scope/logs/demo-claims.out") -cne '!1 +') { throw 'Incomplete challenge coverage' }
        }
        $true
    }
    foreach ($actor in 'author','critic') {
        $sample = New-ExampleReading $actor $templates
        $cases.Add($actor,$sample)
        $prompt = [IO.File]::ReadAllBytes("$base/$actor/prompt.trc")
        $submitted = [IO.File]::ReadAllBytes("$base/$actor/completion.trc")
        $answers.Add($actor,$submitted)
        $data.Add($actor,(Read-ExampleCompletion $sample $prompt $submitted $audit))
        Assert-Denied 'stale example prompt' {
            Read-ExampleCompletion $sample ([byte[]]($prompt + 32)) $submitted $audit
        } 'Different example prompt'
    }
    $author = $data.author.contract
    $critic = $data.critic.contract
    $pair = Invoke-SubjectFrame 'demo' 'pair' @($author,$critic) 0
    Assert-PairAgreement (Read-ServiceRecord $pair -Canonical) $author $critic
    $map = @(Get-GroundedClauses $cases.author.history (Read-ServiceRecord $data.author.clauses) (Read-ServiceRecord $data.critic.clauses) 14)
    if ($map.Length -ne 4) { throw 'Unexpected example mapping' }
    Start-Stage 'demo-rows' $exchangeCompiler @('audit-contract','inputs/demo-author.trc','--rows')
    # Preserve the original separate regression for this one synthetic input.
    $oracle = [Text.StringBuilder]::new('!1 [')
    for ($k=0; $k -lt 65536; ++$k) {
        if ($k) { [void]$oracle.Append(' ') }
        if ($k -lt 173) { [void]$oracle.Append("[$($k+19) $(172-$k) 0]") }
        else { [void]$oracle.Append('[0 0 2]') }
    }
    [void]$oracle.Append(']')
    if (!$oracle.ToString().Equals([IO.File]::ReadAllText("$scope/logs/demo-rows.out"),[StringComparison]::Ordinal)) {
        throw 'Public triple mismatch'
    }
    foreach ($actor in 'author','critic') {
        $other = if ($actor -ceq 'author') { 'critic' } else { 'author' }
        Assert-Denied 'swapped completion' { ConvertFrom-Reading $cases[$actor].job $cases[$actor].history $answers[$other] $audit } 'fields'
    }
    $changed = Read-ServiceRecord $answers.author
    $changed.contract.maxTicks = 15
    [void](Invoke-SubjectFrame 'demo-time' 'pair' @((ConvertTo-ServiceRecord $changed.contract),$critic) 4)
    $bad = Read-ServiceRecord $answers.critic
    $bad.challenges = @()
    Assert-Denied 'missing challenges' {
        ConvertFrom-Reading $cases.critic.job $cases.critic.history (ConvertTo-ServiceRecord $bad) $audit
    } 'Missing critical evidence'
    $tests = Read-ServiceRecord ([IO.File]::ReadAllBytes("$scope/inputs/demo-claims.trc"))
    $incomplete = @($tests | Where-Object { $_.input -lt 173 })
    Write-PrivateBytes "$scope/inputs/demo-incomplete.trc" (ConvertTo-ServiceRecord $incomplete)
    Confirm-SynthesisError 'missing-arm' @('audit-contract','inputs/demo-critic.trc','--tests','inputs/demo-incomplete.trc') 4 248
    $cold = New-ContractCase 'demo-cold' '[if [le k 65535] k 0] 0 0'
    Confirm-SynthesisError 'dead-claim' @('audit-contract',$cold) 5 247
    $report = ConvertTo-ServiceRecord @{format='trame.development-pair/1';author=(Get-RolePin 'author' $author)
        critic=(Get-RolePin 'critic' $critic);inputs=65536;maxTicks=14;agreement=$true;sharedModelLineage=$true;trial=$false;released=$null}
    Write-PrivateBytes "$scope/development-pair.trc" $report
}
