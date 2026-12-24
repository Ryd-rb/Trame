# Rebuild role-local prompts and transcripts only from immutable grants.
. (Join-Path $PSScriptRoot 'intake.ps1')
$claimFields = @('/input','/effects','/maxTicks','/outputs/0','/outputs/1','/outputs/2')
$authorClaims = @('domain','effects','ticks','outputs.0','outputs.1','outputs.2')
function New-ReadingPrompt($Job,$History,[byte[]] $Semantics,$Model,[byte[]] $Templates) {
    $actor = $Job.role
    if ($actor -cnotin 'author','critic' -or $Job.profile -cne 'um16') { throw 'Unexpected reading role' }
    $ports = Get-JobBindings $Job.inputs $jobInputs[$actor]
    Assert-RolePin $ports.objective 'objective' $History.documents['objective']
    Assert-RolePin $ports.history 'history' $History.documents['history']
    Assert-RolePin $ports.semantics 'semantics' $Semantics
    $prompt = (Read-ServiceRecord $Templates -Canonical)[$actor]
    $prompt.Add('job',$Job)
    $prompt.Add('semantics',$recordUtf8.GetString($Semantics))
    $questions = @(foreach ($name in Get-OrdinalNames $History.questions) {
        $raw = $History.documents[$name]
        $ref = $History.questions[$name]
        Assert-RolePin $ref $name $raw
        if ($actor -ceq 'author') { @{reference=$ref;utf8=$recordUtf8.GetString($raw)} }
        else { @{reference=$ref;content=(Read-ServiceRecord $raw)} }
    })
    $prompt.Add('questions',$questions)
    if ($actor -ceq 'author') {
        Assert-RecordFields $Model @('model','version','sampling','lineage')
        $prompt.Add('model',$Model)
        $prompt.Add('history',$recordUtf8.GetString($History.documents.history))
        $prompt.Add('objectives',@(foreach ($ref in $History.refs) {
            $recordUtf8.GetString($History.documents[$ref.name])
        }))
    } else {
        Assert-RecordFields $Model @('model','family','sampling','prompt_revision')
        $prompt.Add('modelProfile',$Model)
        $prompt.Add('history',@(for ($i=0; $i -lt $History.refs.Length; ++$i) {
            @{reference=$History.refs[$i];objective=$History.entries[$i]}
        }))
    }
    foreach ($value in $Model.psbase.Values) { if ($value -isnot [string] -or !$value.Trim()) { throw 'Missing model evidence' } }
    ConvertTo-ServiceRecord $prompt
}
function Get-ClauseMask([string] $Role,[object] $Claims) {
    if ($Claims -isnot [array] -or !$Claims.Length) { throw 'Empty claims' }
    $bits = 0
    foreach ($item in $Claims) {
        if ($item -isnot [string]) { throw 'Nontext claim' }
        if ($Role -ceq 'critic') {
            if ($item -ceq 'profile.um16') { continue }
            if ($item -ceq '/outputs') { $bits = $bits -bor 56; continue }
            $at = [Array]::IndexOf($claimFields,$item)
        } else { $at = [Array]::IndexOf($authorClaims,$item) }
        if ($at -lt 0) { throw 'Unresolved clause claim' }
        $bits = $bits -bor (1 -shl $at)
    }
    $bits
}
function Read-ClauseRows([string] $Role,[string] $Text,[object] $Entry,$Reference) {
    Assert-RecordFields $Entry @('objective','clauses')
    Assert-ServiceValue $Entry.objective $Reference 'clause subject'
    if ($Entry.clauses -isnot [array] -or !$Entry.clauses.Count) { throw 'Empty clause map' }
    $bytes = $recordUtf8.GetBytes($Text)
    $last = 0
    foreach ($clause in $Entry.clauses) {
        Assert-RecordFields $clause @('start','end','claims')
        Assert-Counter $clause.start $last $bytes.Length
        Assert-Counter $clause.end ($clause.start+1) $bytes.Length
        $start = [int]$clause.start
        $end = [int]$clause.end
        if ($recordUtf8.GetString($bytes,$last,$start-$last).Trim()) { throw 'Missing objective text' }
        [void]$recordUtf8.GetString($bytes,$start,$end-$start)
        $mask = Get-ClauseMask $Role $clause.claims
        @{start=$start;end=$end;mask=$mask;seen=0}
        $last = $end
    }
    if ($recordUtf8.GetString($bytes,$last,$bytes.Length-$last).Trim()) { throw 'Unmapped final words' }
}
function Get-GroundedClauses($History,$Author,$Critic,[int] $Ticks) {
    $seen = 0
    $ceiling = $null
    if ($Author.Length -ne $History.refs.Length -or $Critic.Length -ne $Author.Length) { throw 'Incomplete mapping' }
    for ($i=0; $i -lt $History.refs.Length; ++$i) {
        $text = $History.entries[$i].text
        $bytes = $recordUtf8.GetBytes($text)
        $a = @(Read-ClauseRows 'author' $text $Author[$i] $History.refs[$i])
        $b = @(Read-ClauseRows 'critic' $text $Critic[$i] $History.refs[$i])
        if (!$History.questions.Contains("clarification.$i")) { $seen = 0; $ceiling = $null }
        $j = 0
        $k = 0
        while ($j -lt $a.Length -and $k -lt $b.Length) {
            $x = $a[$j]
            $y = $b[$k]
            $start = [Math]::Max($x.start,$y.start)
            $end = [Math]::Min($x.end,$y.end)
            if ($start -lt $end -and $recordUtf8.GetString($bytes,$start,$end-$start).Trim()) {
                $both = $x.mask -band $y.mask
                $x.seen = $x.seen -bor $both
                $y.seen = $y.seen -bor $both
                $seen = $seen -bor $both
            }
            if ($x.end -le $y.end) { ++$j }
            if ($y.end -le $x.end) { ++$k }
        }
        foreach ($row in $a+$b) { if ($row.seen -ne $row.mask) { throw 'Unresolved clause correspondence' } }
        $sentence = $text.Trim().TrimEnd('.').ToLowerInvariant()
        if ($sentence -cmatch '(?s)^(.*finish|.*return.*) within (0|[1-9][0-9]?) logical ticks?$') {
            $n = [int]$Matches[2]
            if ($n -le 64 -and ($null -eq $ceiling -or $n -lt $ceiling)) { $ceiling = $n }
        }
    }
    if (($seen -band 56) -ne 56 -or ($Ticks -ne 64 -and !($seen -band 4))) { throw 'Unresolved outputs or deadline' }
    if ($null -ne $ceiling -and $ceiling -ne $Ticks) { throw 'Different human deadline' }
    foreach ($row in $a) {
        $claims = @(for ($i=0; $i -lt 6; ++$i) { if ($row.mask -band (1 -shl $i)) { $claimFields[$i] } })
        @{start=$row.start;end=$row.end;claims=$claims}
    }
}
function Get-ChallengeTests([object] $Challenges,[int] $Ticks) {
    if ($Challenges -isnot [array] -or !$Challenges.Length) { throw 'Missing critical evidence' }
    $tests = @(foreach ($case in $Challenges) {
        Assert-RecordFields $case @('actor','claim','method','witness','finding')
        foreach ($value in $case.psbase.Values) { if ($value -isnot [string] -or !$value.Trim()) { throw 'Empty challenge field' } }
        if ($case.actor -cne 'critic' -or $case.claim -cnotin '/outputs','/maxTicks' -or
            $case.method -cne 'expectation') { throw 'Unknown challenge' }
        $sample = Read-ServiceRecord $recordUtf8.GetBytes($case.witness)
        Assert-RecordFields $sample @('k','outputs','maxTicks')
        Assert-Counter $sample.k 0 65535
        Assert-Counter $sample.maxTicks 1 64
        if ($sample.maxTicks -ne $Ticks -or $sample.outputs -isnot [array] -or $sample.outputs.Length -ne 3) { throw 'Challenge shape' }
        foreach ($v in $sample.outputs) { Assert-Counter $v 0 65535 }
        @{input=$sample.k;expected=$sample.outputs}
    })
    ConvertTo-ServiceRecord $tests
}
function New-LocalReply($Job,[string] $State,[Collections.IDictionary] $Values,[object[]] $Diagnostics = @()) {
    $data = [Collections.Generic.List[object]]::new()
    $out = @(foreach ($port in $Values.psbase.Keys) {
        $slot = $jobSlots[$Job.role][$port]
        $raw = $Values[$port]
        $data.Add(@{port=$port;bytes=$raw})
        @{port=$port;value=(Get-RolePin $slot $raw)}
    })
    $answer = @{format='trame.reply/1';run=$Job.run;job=$Job.job;attempt=$Job.attempt;state=$State
        outputs=$out;diagnostics=$Diagnostics}
    @{reply_frame=(ConvertTo-Frame $answer);artifacts=$data.ToArray()}
}

function ConvertFrom-Reading($Job,$History,[byte[]] $Bytes,[scriptblock] $ContractAudit) {
    $actor = $Job.role
    $data = Read-ServiceRecord $Bytes
    $fields = @('format','state','contract','clauses','diagnostics')
    if ($actor -ceq 'author') {
        Assert-RecordFields $data ($fields+@('ambiguity','conflict'))
        if ($data.format -cne 'trame.author-completion/1') { throw 'Author protocol' }
    } elseif ($actor -ceq 'critic') {
        Assert-RecordFields $data ($fields+'challenges')
        if ($data.format -cne 'trame.critic-response/1' -or $data.challenges -isnot [array]) { throw 'Critic protocol' }
    } else { throw 'Unsupported reading role' }
    if ($data.diagnostics -isnot [array] -or $data.clauses -isnot [array] -or
        $data.state -cnotin 'proposed','question','conflict','unsupported','failure') { throw 'Reading shape' }
    $values = [ordered]@{}
    $diagnostics = $data.diagnostics
    if ($data.state -ceq 'proposed') {
        if ($diagnostics.Count -or $data.clauses.Count -ne $History.refs.Length -or
            ($actor -ceq 'author' -and ($null -ne $data.ambiguity -or $null -ne $data.conflict))) { throw 'Incomplete claim' }
        $contract = $data.contract
        Assert-RecordFields $contract @('format','profile','input','outputs','effects','maxTicks','objective','revision')
        Assert-Counter $contract.revision 1
        Assert-Counter $contract.maxTicks 1 64
        if ($contract.objective -cne $History.instruction.id -or $contract.revision -ne $History.refs.Length) { throw 'Different objective' }
        for ($i=0; $i -lt $data.clauses.Length; ++$i) {
            $null = Read-ClauseRows $actor $History.entries[$i].text $data.clauses[$i] $History.refs[$i]
        }
        $values.contract = ConvertTo-ServiceRecord $contract
        $values.clauses = ConvertTo-ServiceRecord $data.clauses
        $examples = $null
        if ($actor -ceq 'critic') {
            $examples = Get-ChallengeTests $data.challenges $contract.maxTicks
            $values.challenges = ConvertTo-ServiceRecord $data.challenges
        }
        $confirmed = & $ContractAudit $actor $values.contract $examples
        if ($confirmed -isnot [bool] -or !$confirmed) { throw 'Unresolved contract coverage' }
    } else {
        if ($null -ne $data.contract -or $data.clauses.Count -or !$diagnostics.Count -or
            ($actor -ceq 'critic' -and $data.challenges.Count)) { throw 'Partial completion' }
        foreach ($finding in $diagnostics) {
            Assert-RecordFields $finding @('code','detail','input','witness')
            Assert-ServiceId $finding.code
            if ($finding.detail -isnot [string] -or !$finding.detail.Length) { throw 'Empty diagnostic' }
            if ($null -ne $finding.input) { Assert-Counter $finding.input 0 65535 }
            if ($null -ne $finding.witness) {
                Assert-ServicePin $finding.witness
                $ref = $finding.witness.name
                if ($History.documents.Contains($ref) -and ($ref -cmatch '^objective(\.|$)' -or $History.questions.Contains($ref))) {
                    Assert-RolePin $finding.witness $ref $History.documents[$ref]
                } elseif ($actor -ceq 'author') {
                    $match = @($Job.inputs | Where-Object { $_.value.name -ceq $ref })
                    if ($match.Count -ne 1) { throw 'Finding witness beyond grant' }
                    Assert-ServiceValue $match[0].value $finding.witness 'finding witness'
                } else { throw 'Finding witness beyond grant' }
            }
        }
        if ($actor -ceq 'author') {
            if ($data.state -ceq 'question' -and $null -eq $data.conflict) {
                $ask = $data.ambiguity
                Assert-RecordFields $ask @('question','readings')
                if ($ask.readings -isnot [array] -or $ask.readings.Length -ne 2 -or
                    $ask.readings[0].Trim() -ceq $ask.readings[1].Trim() -or !$ask.question.Trim() -or
                    !$ask.readings[0].Trim() -or !$ask.readings[1].Trim()) { throw 'Invalid ambiguity' }
                $diagnostics += @{code='intent.ambiguous';detail=($ask.question+' Alternatives: '+($ask.readings -join ' / '));input=$null;witness=$null}
            } elseif ($data.state -ceq 'conflict' -and $null -eq $data.ambiguity) {
                $proof = $data.conflict
                Assert-RecordFields $proof @('exclusiveLower','inclusiveUpper')
                foreach ($word in $proof.psbase.Values) {
                    if ($word -isnot [string] -or $word -cnotmatch '\A(0|-?[1-9][0-9]*)\z') { throw 'Noncanonical interval' }
                }
                $a = [long]::Parse($proof.exclusiveLower,[Globalization.CultureInfo]::InvariantCulture)
                $b = [long]::Parse($proof.inclusiveUpper,[Globalization.CultureInfo]::InvariantCulture)
                if ($a -lt $b -or $History.refs.Length -ne 1 -or $History.instruction.text -cne "Require integer x > $a and x <= $b.") {
                    throw 'Unproved conflict'
                }
                $diagnostics += @{code='intent.contradiction';detail="For every integer x, x > $a implies x > $b, contradicting x <= $b.";input=$null;witness=$null}
            } elseif ($null -ne $data.ambiguity -or $null -ne $data.conflict -or $data.state -cin 'question','conflict') {
                throw 'Missing or extraneous semantic finding'
            }
        }
    }
    New-LocalReply $Job $data.state $values $diagnostics
}
function Assert-IsolatedReadings($Isolation,[string] $Service) {
    Assert-RecordFields $Isolation @('author','critic','probeId','authorReadCritic','criticReadAuthor','accessedHoldout',
        'sharedContext','sealedBeforeComparison','supervisionComplete')
    Assert-ServiceId $Service
    Assert-ServiceId $Isolation.probeId
    foreach ($role in $Isolation.author,$Isolation.critic) {
        Assert-RecordFields $role @('actor','session','isolationDomain')
        foreach ($field in $role.psbase.Values) { Assert-ServiceId $field }
        if ($role.actor -ceq $Service) { throw 'Meaning reviewer overlap' }
    }
    foreach ($field in 'actor','session','isolationDomain') {
        if ($Isolation.author[$field] -ceq $Isolation.critic[$field]) { throw 'Reading roles overlap' }
    }
    foreach ($field in 'authorReadCritic','criticReadAuthor','accessedHoldout','sharedContext','sealedBeforeComparison','supervisionComplete') {
        if ($Isolation[$field] -isnot [bool] -or $Isolation[$field] -ne ($field -cin 'sealedBeforeComparison','supervisionComplete')) {
            throw 'Contaminated or incomplete review'
        }
    }
}
function Get-MeaningStatement($Identity,$History,$Documents,$Log,$Roots,$Report) {
    Assert-RecordFields $Report @('isolation','authorModel','criticModel','decision')
    Assert-IsolatedReadings $Report.isolation $Roots.actor
    Assert-RolePin $Roots.policy 'policy' $Documents.policy
    Assert-RolePin $Roots.semantics 'semantics' $Log.semantics
    if ($Roots.semantics.sha256 -cne 'c5f23ae1af1cf62b3ecebf24a82bfbcdeca3d27405f99091a69eedbae0ce7ca5') {
        throw 'Unexpected formalizer semantics'
    }
    $roles = @($History.refs | ForEach-Object { $_.name }) + @($History.questions.Keys) + @(
        'history','semantics','author-reply','critic-reply')
    foreach ($optional in 'translation','author-clauses','independent','critic-clauses','challenge-log') {
        if ($Log.Contains($optional) -or $Documents.Contains($optional)) { $roles += $optional }
    }
    [Array]::Sort($roles,[StringComparer]::Ordinal)
    $given = @(foreach ($name in $roles) {
        if ($Documents.Contains($name)) { Get-RolePin $name $Documents[$name] }
        elseif ($Log.Contains($name)) { Get-RolePin $name $Log[$name] }
        else { throw "Missing review input $name" }
    })
    $transcripts = @(foreach ($actor in 'author','critic') {
        foreach ($kind in 'request','prompt','completion') {
            $slot = "job.$actor.$kind"
            if (!$Log.Contains($slot)) { throw "Missing role transcript $slot" }
            Get-RolePin $slot $Log[$slot]
        }
    })
    @{format='trame.meaning-attestation/1';service=$Roots.actor;run=$Identity.run;destination=$Identity.destination
      trial=($Identity.mode -ceq 'trial');epoch=$Identity.epoch;checker=$Roots.pair
      policy=$Roots.policy;intake=(Get-RolePin 'intake-log' $Documents['intake-log'])
      inputs=$given;transcripts=$transcripts;report=$Report}
}
function Get-ReviewedAgreement($Identity,$History,$Documents,$Log,$Roots,$Policy,$Report,[byte[]] $Signature,
                               [scriptblock] $Compare,[scriptblock] $Audit) {
    $statement = Get-MeaningStatement $Identity $History $Documents $Log $Roots $Report
    Assert-Attestation $Roots (ConvertTo-ServiceRecord $statement) $Signature
    $decision = $Report.decision
    if ($decision.kind -cne 'grounded') { throw 'Protected reviewer has not grounded both readings' }
    Assert-RecordFields $decision @('kind','rationale','assumptions')
    if ($decision.rationale -isnot [string] -or !$decision.rationale.Trim() -or $decision.assumptions -isnot [array] -or
        $decision.assumptions.Count) { throw 'Unresolved assumptions' }
    $jobs = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
    foreach ($actor in 'author','critic') {
        $frame = $Log["job.$actor.request"]
        $job = Read-JobRequest $frame $Policy
        if ($job.role -cne $actor -or !$jobs.Add($job.job) -or $job.attempt -ne 1) { throw 'Different reading charge' }
        $prompt = New-ReadingPrompt $job $History $Log.semantics $Report[$actor+'Model'] $Roots.templates
        if (![Linq.Enumerable]::SequenceEqual[byte]($Log["job.$actor.prompt"],$prompt)) { throw 'Different sealed prompt' }
        $proposal = ConvertFrom-Reading $job $History $Log["job.$actor.completion"] $Audit
        $reply = Read-Frame $proposal.reply_frame
        if ($reply.state -cne 'proposed' -or ![Linq.Enumerable]::SequenceEqual[byte]($Log["$actor-reply"],$proposal.reply_frame)) {
            throw 'Formalizer decision differs or blocks selection'
        }
        foreach ($output in $proposal.artifacts) {
            $slot = $jobSlots[$actor][$output.port]
            if (![Linq.Enumerable]::SequenceEqual[byte]($Log[$slot],$output.bytes)) { throw "Changed $slot" }
        }
    }
    $author = $Log.translation
    $critic = $Log.independent
    Confirm-ContractHistory $History $author $Log['job.prior-contract'] $Compare
    $pair = & $Compare $author $critic
    Assert-PairAgreement $pair $author $critic
    $selected = Read-ServiceRecord $author -Canonical
    $mapped = @(Get-GroundedClauses $History (Read-ServiceRecord $Log['author-clauses'] -Canonical) (
        Read-ServiceRecord $Log['critic-clauses'] -Canonical) $selected.maxTicks)
    $review = ConvertTo-ServiceRecord @{
        format='um.review/1';objective=$History.refs[-1];contract=(Get-RolePin 'contract' $author)
        independent=(Get-RolePin 'independent' $critic);clauseMap=$mapped;identity=$Roots.actor
        challengeLog=(Get-RolePin 'challenge-log' $Log['challenge-log']);outcome='aligned'
    }
    $seal = ConvertTo-ServiceRecord @{format='trame.alignment/1';statement=$statement;signature=$Signature;
        comparison=$pair;contract=(Get-RolePin 'contract' $author);review=(Get-RolePin 'review' $review)}
    @{alignment=$seal;contract=$author;review=$review}
}

function Save-ReviewedDecision($Vault,$Run,$History,$Roots,$Policy,$Report,[byte[]] $Signature,
                               [scriptblock] $Compare,[scriptblock] $Audit) {
    $identity = Get-IntakeIdentity $Run
    $documents = New-ObjectTable
    foreach ($name in $History.documents.psbase.Keys) { $documents[$name] = $History.documents[$name] }
    $documents.policy = Read-HostSlot $Vault $Run 'policy'
    $log = New-ObjectTable
    foreach ($slot in 'job.author.request','job.author.prompt','job.author.completion','job.critic.request',
        'job.critic.prompt','job.critic.completion','semantics','author-reply','critic-reply','translation',
        'author-clauses','independent','critic-clauses','challenge-log','job.prior-contract') {
        if ($Vault.Optional($Run,$slot)) { $log.Add($slot,(Read-HostSlot $Vault $Run $slot)) }
    }
    $statement = Get-MeaningStatement $identity $History $documents $log $Roots $Report
    Assert-Attestation $Roots (ConvertTo-ServiceRecord $statement) $Signature
    $decision = $Report.decision
    if ($decision.kind -ceq 'question') {
        Assert-RecordFields $decision @('kind','words','question','alternatives','example')
        if ($decision.words -isnot [string] -or !$decision.words.Trim() -or $decision.question -isnot [string] -or
            !$decision.question.Trim() -or $decision.example -isnot [string] -or $decision.alternatives -isnot [array] -or
            $decision.alternatives.Count -ne 2 -or $decision.alternatives[0] -isnot [string] -or
            $decision.alternatives[1] -isnot [string]) { throw 'Malformed review question' }
        $quoted = $false
        foreach ($entry in $History.entries) {
            if ($entry.text.Contains($decision.words,[StringComparison]::Ordinal)) { $quoted = $true }
        }
        if (!$quoted) { throw 'Unbound review question' }
        $text = [string][char]0x201c+$decision.words+[char]0x201d+' '+$decision.question+' '+$decision.example
        Save-HumanQuestion $Vault $Run $text $decision.alternatives
        return
    }
    if ($decision.kind -ceq 'open') {
        Assert-RecordFields $decision @('kind','goal')
        Save-RunStop $Vault $Run 'unresolved' @(@{code='intent.disputed';detail=$decision.goal;input=$null})
        return
    }
    if ($decision.kind -ceq 'defect') {
        Assert-RecordFields $decision @('kind','detail')
        Save-RunStop $Vault $Run 'reject' @(@{code='intent.defect';detail=$decision.detail;input=$null})
        return
    }
    $answer = Get-ReviewedAgreement $identity $History $documents $log $Roots $Policy $Report $Signature $Compare $Audit
    foreach ($slot in 'contract','review','alignment') { Confirm-HostSlot $Vault $Run 'Alignment' $slot $answer[$slot] }
}
