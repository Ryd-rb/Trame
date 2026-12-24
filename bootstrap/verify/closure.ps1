# Exercise the technical pipeline on public, fabricated messages. Every
# signature is deliberately invalid. No trust root or scorer is installed.
. (Join-Path $PSScriptRoot '../host/evidence.ps1')

function New-SampleReceipt($Limits,$Proposal) {
    @{model=$Limits.model;adapter=$Limits.adapter;usage=$Limits.per_job;complete=$true;request_closed=$true
        reply_eof=$true;exit_success=$true;verification_reserved=$true;proposal=$Proposal}
}
function New-SampleReading($Job,$History) {
    $actor = $Job.role
    $objective = $History.instruction
    $claims = @('domain','effects','outputs.0','outputs.1','outputs.2')
    $outputs = @('k',0,1)
    if ($actor -ceq 'critic') {
        $claims = @('/input','/effects','/outputs')
        $outputs = @(@('add','k',0),0,1)
    }
    $contract = @{format='um.contract/1';profile='UM16';objective=$objective.id;revision=1;input='u16'
        outputs=$outputs;effects=@();maxTicks=64}
    $row = @{start=0;end=$recordUtf8.GetByteCount($objective.text);claims=$claims}
    $response = @{state='proposed';contract=$contract;diagnostics=@()
        clauses=@(@{objective=$History.refs[0];clauses=@($row)})}
    if ($actor -ceq 'author') {
        $response.format='trame.author-completion/1'
        $response.ambiguity=$null
        $response.conflict=$null
    } else {
        $response.format='trame.critic-response/1'
        $response.challenges=@(@{actor='critic';claim='/outputs';method='expectation'
            finding='The zero input retains the final one.';witness='!1 (k 0 maxTicks 64 outputs [0 0 1])'})
    }
    ConvertTo-ServiceRecord $response
}
function Test-PrivateClosure {
    $secret = [Security.Cryptography.RandomNumberGenerator]::GetBytes(32)
    $db = [Trame.Storage.Vault]::Create("$scope/technical.db",$secret)
    try {
        $attempt = $db.Reserve('dev-closure','private-desk','Ordinary',3)
        $sample = Get-IntakeIdentity $attempt
        $subject = New-ObjectTable
        $terms = @{format='um.objective/1';id='dev-fixture';parent=$null;origin='human'
            text='For every unsigned 16-bit k, return the ordered triple k, 0 and 1 without effects.'}
        $subject.objective = ConvertTo-ServiceRecord $terms
        $refs = @((Get-RolePin 'objective' $subject.objective))
        $subject.history = ConvertTo-ServiceRecord $refs
        $event = @{format='trame.human-event/1';actor='test-intake';run=$attempt.Id;mode='ordinary';epoch=3
            objective=$refs[0];revision=1;parent=$null;question=$null;retains=$null;supersedes=$null}
        $invalid = [byte[]]::new(64)
        $subject['intake-log'] = ConvertTo-ServiceRecord @(@{event=$event;signature=$invalid})
        foreach ($name in 'objective','history','intake-log') { Set-HostSlot $db $attempt 'Intake' $name $subject[$name] }
        $history = @{refs=$refs;entries=@($terms);instruction=$terms;documents=$subject
            questions=(New-ObjectTable);baseline=$null;superseded=$false}
        $subject.semantics = [IO.File]::ReadAllBytes("$scope/implementation/profile/um16.trc")
        $subject.policy = $recordUtf8.GetBytes('technical exercise, no authority')
        $subject.environment = $recordUtf8.GetBytes('developer fixture on Windows x64')
        $subject.model = [IO.File]::ReadAllBytes("$batch/archive/model")
        $subject.compiler = [IO.File]::ReadAllBytes("$scope/C3/program.exe")
        $subject.runner = $subject.compiler
        $subject.generator = $subject.compiler
        $subject.checker = [IO.File]::ReadAllBytes("$scope/bin/trame-inventory.exe")
        $subject['job.adversary'] = [IO.File]::ReadAllBytes("$scope/bin/trame-adversary.exe")
        $subject['test-plan'] = Get-MachinePlan
        $subject.constraints = ConvertTo-ServiceRecord @()
        $subject.regressions = ConvertTo-ServiceRecord @(@{input=65535;expected=@(65535,0,1)})
        $bindings = New-ObjectTable
        foreach ($name in $verificationRoles) { $bindings[$name]=Get-RolePin $name $subject[$name] }
        $adapter = $recordUtf8.GetBytes('synthetic readings for replay only')
        Set-HostSlot $db $attempt 'Coordinator' 'model' $adapter
        foreach ($name in 'generator','policy','semantics','test-plan','regressions','constraints') {
            Set-HostSlot $db $attempt 'Coordinator' $name $subject[$name]
        }
        $limits = @{run=$attempt.Id;profile='um16';policy=$bindings.policy;model=(Get-RolePin 'model' $adapter)
            adapter=$bindings.generator;verification=(Get-RolePin 'test-plan' $subject['test-plan'])
            per_job=@{inputTokens=5000;outputTokens=5000;toolCalls=4;wallMs=1800000;memoryMiB=2048}
            total=@{inputTokens=15000;outputTokens=15000;toolCalls=12;wallMs=5400000;memoryMiB=6144}
            max_attempts=3;translation_rounds=1;candidate_proposals=1}
        $templates = [IO.File]::ReadAllBytes("$scope/bootstrap/host/readings.trc")
        $report = @{isolation=@{
            author=@{actor='test-a';session='test-aa';isolationDomain='test-aaa'}
            critic=@{actor='test-b';session='test-bb';isolationDomain='test-bbb'}
            probeId='simulated';authorReadCritic=$false;criticReadAuthor=$false;accessedHoldout=$false
            sharedContext=$false;sealedBeforeComparison=$true;supervisionComplete=$true}
            authorModel=@{model='fixture-a';version='1';sampling='none';lineage='public'}
            criticModel=@{model='fixture-b';family='public';sampling='none';prompt_revision='1'}
            decision=@{kind='grounded';rationale='Fixture for binding the ordered triple.';assumptions=@()}}
        $auditIndex = @{count=0}
        $inspectTerms = {
            param($who,$contract,$tests)
            $auditIndex.count++
            $id = "review-$who-$($auditIndex.count)"
            $result = Invoke-HostCompiler $id 'C3/program.exe' 'audit' $contract $null $tests
            $result.state -ceq 'proposed'
        }
        $sampleSupervisor = {
            param($request,$granted,$promptBytes)
            $task = Read-JobRequest $request $limits
            if ($granted.Count -ne 3 -or !$granted.Contains('semantics')) { throw 'Reading grant' }
            $raw = New-SampleReading $task $history
            $parsed = ConvertFrom-Reading $task $history $raw $inspectTerms
            @{receipt=(New-SampleReceipt $limits $parsed);completion=$raw}
        }
        foreach ($who in 'author','critic') {
            $answer = Invoke-ReadingJob $db $attempt $limits $history $who "sample-$who" $report[$who+'Model'] $templates $sampleSupervisor $inspectTerms
            if ($answer.state -cne 'proposed') { throw 'No technical reading' }
        }
        $log = New-ObjectTable
        foreach ($name in 'job.author.request','job.author.prompt','job.author.completion','job.critic.request',
                'job.critic.prompt','job.critic.completion','translation','author-clauses','independent','critic-clauses',
                'challenge-log','author-reply','critic-reply','semantics') {
            $log.Add($name,(Read-HostSlot $db $attempt $name))
        }
        $subject.independent = $log.independent
        $subject['challenge-log'] = $log['challenge-log']
        $subject.contract = $log.translation
        $reader = @{actor='test-meaning';policy=$bindings.policy;semantics=(Get-RolePin 'semantics' $log.semantics)
            pair=(Get-Pin "$scope/bin/trame-pair.exe");templates=$templates;verifier=$null;public=[byte[]]::new(32)}
        $statement = Get-MeaningStatement $sample $history $subject $log $reader $report
        $pair = Read-ServiceRecord (Invoke-SubjectFrame 'sample' 'pair' @($subject.contract,$subject.independent) 0) -Canonical
        Assert-PairAgreement $pair $subject.contract $subject.independent
        $mapping = @(Get-GroundedClauses $history (Read-ServiceRecord $log['author-clauses']) (Read-ServiceRecord $log['critic-clauses']) 64)
        $subject.review = ConvertTo-ServiceRecord @{format='um.review/1';objective=$refs[0]
            contract=(Get-RolePin 'contract' $subject.contract);independent=(Get-RolePin 'independent' $subject.independent)
            clauseMap=$mapping;identity=$reader.actor;challengeLog=(Get-RolePin 'challenge-log' $subject['challenge-log']);outcome='aligned'}
        $subject.alignment = ConvertTo-ServiceRecord @{format='trame.alignment/1';statement=$statement;signature=$invalid
            comparison=$pair;contract=(Get-RolePin 'contract' $subject.contract);review=(Get-RolePin 'review' $subject.review)}
        Assert-Denied 'no real review' {
            Get-ReviewedAgreement $sample $history $subject $log $reader $limits $report $invalid {} $inspectTerms
        } 'Unverified signature'
        foreach ($name in 'alignment','contract','review') { Set-HostSlot $db $attempt 'Alignment' $name $subject[$name] }

        $plan = @{fixed=$null;allowPartition=$true;allowPrompt=$false;verificationReserved=$true}
        $compiled = @{jobs=0;calls=0}
        $generate = {
            param($method,$contractBytes)
            ++$compiled.calls
            Invoke-HostCompiler "closure-propose-$($compiled.calls)" 'C3/program.exe' $method $contractBytes
        }
        $supervise = {
            param($request,$granted,$method,$data)
            ++$compiled.jobs
            $task = Read-JobRequest $request $limits
            if ($granted.Count -ne 4 -or $granted.Contains('objective') -or $granted.Contains('source')) { throw 'Builder saw prose or source' }
            $proposal = New-BuilderReply $task $granted $plan $method $data $generate
            @{receipt=(New-SampleReceipt $limits $proposal)}
        }
        $assessment = {
            param($contractBytes,$outputs,$regressionRows)
            Invoke-HostAssessment 'closure-assessment' 'C3/program.exe' $contractBytes $outputs $regressionRows
        }
        $currentFixture = { param($who) $who.run -ceq 'dev-closure' -and $who.epoch -eq 3 }
        $decision = Invoke-BuilderSearch $db $attempt $limits $history $plan $null $currentFixture $supervise $generate $assessment
        $db.Dispose()
        $db = [Trame.Storage.Vault]::Open("$scope/technical.db",$secret)
        $attempt = $db.Resume('dev-closure')
        $again = Invoke-BuilderSearch $db $attempt $limits $history $plan $null $currentFixture $supervise $generate $assessment
        Assert-ServiceValue $again $decision 'restart selection'
        if ($compiled.jobs -ne 1 -or $decision.name -cne 'attempt.builder.1') { throw 'Charged job repeated' }
        foreach ($name in 'source','tests','derivations') { $subject[$name] = Read-HostSlot $db $attempt $name }
        $fixtureRun = $attempt
        $read = { param($slot) Read-OptionalSlot $db $fixtureRun $slot }
        $evidence = Get-GenerationLog $sample $history $limits $subject $read $generate
        if ($evidence.selected -ne 1 -or $evidence.fixed) { throw 'Not an autonomous proposal' }
        $sample.selected = $evidence.selected
        $sample.fixed = $evidence.fixed
        $sample.revision = 1
        $observed = Invoke-TechnicalObservation 'closure' 'C3/program.exe' $sample.run $subject
        $proposal = New-TechnicalProposal $sample $subject $evidence.log $bindings $observed
        $result = Close-TechnicalProposal $proposal $bindings $null
        Export-TechnicalPackage $result "$scope/products/closure"
        Invoke-TechnicalInspection 'closure-independent' $result 'products/closure'
        Assert-Denied 'occupied package' { Export-TechnicalPackage $result "$scope/products/closure" } 'Fresh directory'
        Assert-Denied 'trial score in ordinary mode' { Close-TechnicalProposal $proposal $bindings $invalid } 'Unrequested'
        Assert-Denied 'unexpected provider request' { Get-BuilderMethod $plan 'ordinary' 3 } 'exhausted'
        $changed = $limits.Clone()
        $changed.max_attempts = 4
        Assert-Denied 'changed budgets' { Get-GenerationLog $sample $history $changed $subject $read $generate } 'generation limits'
        $altered = $subject.Clone()
        $altered.source = [byte[]]($subject.source+32)
        Assert-Denied 'changed source' { Get-GenerationLog $sample $history $limits $altered $read $generate } 'selected source'
        $removed = {
            param($slot)
            if ($slot -cne 'job.result.2') { Read-OptionalSlot $db $fixtureRun $slot }
        }
        Assert-Denied 'absent charge receipt' { Get-GenerationLog $sample $history $limits $subject $removed $generate } 'Missing generation input'
        $extra = {
            param($slot)
            if ($slot -ceq 'attempt.jobs.4') { $slot = 'attempt.jobs.3' }
            Read-OptionalSlot $db $fixtureRun $slot
        }
        Assert-Denied 'undisclosed later charge' { Get-GenerationLog $sample $history $limits $subject $extra $generate } 'Additional charge'
        $unpaid = {
            param($slot)
            if ($slot -ceq 'job.builder.action.1') { return ,$recordUtf8.GetBytes('continue') }
            Read-OptionalSlot $db $fixtureRun $slot
        }
        Assert-Denied 'superseded selection' { Get-GenerationLog $sample $history $limits $subject $unpaid $generate } 'No ready selection'
        $pinsCopy = Read-ServiceRecord $result.pins
        $pinsCopy.run = 'other-run'
        Write-PrivateBytes "$scope/bindings/closure-invalid.trc" (ConvertTo-ServiceRecord $pinsCopy)
        Start-Stage 'closure-stale' 'bin/trame-closure.exe' @('check','products/closure','bindings/closure-invalid.trc') @(4)
        $sealed = 'bindings/closure-independent-inspection.trc'
        Export-TechnicalPackage $result "$scope/products/closure-corrupt"
        $binary = $result.subject.subject
        $object = "$scope/products/closure-corrupt/objects/$($binary.sha256)"
        $mutated = [IO.File]::ReadAllBytes($object)
        $mutated[5] = $mutated[5] -bxor 1
        [IO.File]::WriteAllBytes($object,$mutated)
        Start-Stage 'closure-corrupt' 'bin/trame-closure.exe' @('check','products/closure-corrupt',$sealed) @(4)
        if ($null -ne $db.Installed($attempt.Destination)) { throw 'Technical exercise gained visibility' }
    } finally { $db.Dispose(); [Array]::Clear($secret) }
}
