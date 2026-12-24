# Storage authority tests run only against a fresh database and temporary
# random key. No trust roots or operational installations enter this suite.
function Assert-Denied([string] $Label,[scriptblock] $Operation,[string] $Pattern = '.') {
    try { $null = & $Operation } catch {
        if ($_.Exception.ToString() -notmatch $Pattern) { throw }
        return
    }
    throw "Accepted negative case $Label"
}
function Test-Vault {
    $location = Join-Path $batch 'vault-tests'
    New-PrivateDirectory $location
    $path = Join-Path $location 'vault.db'
    $key = [Security.Cryptography.RandomNumberGenerator]::GetBytes(32)
    $db = [Trame.Storage.Vault]::Create($path,$key)
    try {
        Assert-Denied 'duplicate store' { [Trame.Storage.Vault]::Create($path,$key) }
        Assert-Denied 'wrong key' { [Trame.Storage.Vault]::Open($path,[byte[]]::new(32)) } 'mismatch'
        Assert-Denied 'path-shaped name' { $db.Reserve('../escape','desk','Ordinary',1) } 'identifier'
        $run = $db.Reserve('task','desk','Ordinary',17)
        Assert-Denied 'same destination' { $db.Reserve('other','desk','Ordinary',17) } 'transaction failed'
        Assert-Denied 'same run' { $db.Reserve('task','other','Ordinary',17) } 'transaction failed'
        $example = $db.Reserve('sample','demo','Example',18)
        Assert-Denied 'example publisher' { $db.Grant($example,'Publisher',@(),@('manifest')) }
        Assert-Denied 'ordinary scoring' { $db.Grant($run,'Scorer',@(),@('trial')) }
        Assert-Denied 'unknown producer' { $db.Grant($run,'Intake',@(),@('critic-clauses')) }
        Assert-Denied 'duplicate output' { $db.Grant($run,'Intake',@(),@('objective','objective')) }
        $grant = $db.Grant($run,'Intake',@(),@('objective','history','objective.0','objective.00','clarification.1','clarification.0','intake-log'))
        $raw = $recordUtf8.GetBytes('only the private test object')
        $objective = $grant.Put('objective',$raw)
        $raw[0] = 0
        $log = $grant.Put('intake-log',[byte[]]::new(0))
        $first = $grant.Put('objective.0',[byte[]]@(1))
        $question = $grant.Put('clarification.1',[byte[]]@(1))
        $badFirst = $grant.Put('objective.00',[byte[]]@(2))
        $badQuestion = $grant.Put('clarification.0',[byte[]]@(2))
        Assert-Denied 'same slot' { $grant.Put('objective',$raw) } 'transaction failed'
        Assert-Denied 'widened grant' { $grant.Put('provenance',$raw) }
        Assert-Denied 'missing read permission' { $grant.Read($objective) }
        Assert-Denied 'duplicate input' { $db.Grant($run,'Critic',@($objective,$objective),@()) }
        $reader = $db.Grant($run,'Author',@($objective,$first,$question),@('translation'))
        $copy = $reader.Read($objective)
        if ($recordUtf8.GetString($copy) -cne 'only the private test object') { throw 'Input buffer alias' }
        $copy[0] = 0
        if ($reader.Read($objective)[0] -eq 0) { throw 'Output buffer alias' }
        $draft = $reader.Put('translation',$raw)
        foreach ($role in 'Critic','Builder','Author','Challenger') {
            foreach ($refused in $badFirst,$badQuestion,$log,$draft) {
                Assert-Denied 'sibling or control-plane disclosure' { $db.Grant($run,$role,@($refused),@()) }
            }
        }
        Assert-Denied 'builder objective' { $db.Grant($run,'Builder',@($objective),@()) }
        Assert-Denied 'changed pin' { $reader.Read([Trame.Storage.Pin]::Of('objective',$raw)) }
        Assert-Denied 'incomplete prepare' { $db.Prepare($run,@($objective)) }
        $stale = $db.Grant($run,'Coordinator',@(),@('job.stale'))
        $inputs = [Collections.Generic.List[Trame.Storage.Pin]]::new()
        $inputs.Add($objective)
        $roles = [ordered]@{
            Intake=@('history','provenance');Alignment=@('contract','review');Critic=@('independent')
            Coordinator=@('request','policy');Encoder=@('binary');Checker=@('verdict')
            Replay=@('replay');Publisher=@('admission','manifest')
        }
        foreach ($role in $roles.Keys) {
            $writer = $db.Grant($run,$role,@(),$roles[$role])
            foreach ($name in $roles[$role]) { $inputs.Add($writer.Put($name,$recordUtf8.GetBytes("private-$name"))) }
        }
        $trial = $db.Reserve('blind','trial-output','Trial',6)
        $score = $db.Grant($trial,'Scorer',@(),@('trial')).Put('trial',[byte[]]@(1))
        Assert-Denied 'score returned to coordinator' { $db.Grant($trial,'Coordinator',@($score),@()) }
        $db.Cancel($trial)
        Assert-Denied 'cancelled writer' { $db.Grant($trial,'Intake',@(),@('objective')).Put('objective',$raw) }
        $ticket = $db.Prepare($run,$inputs.ToArray())
        Assert-Denied 'retained grant after prepare' { $stale.Put('job.stale',$raw) }
        if ($null -ne $db.Recover($ticket) -or $null -ne $db.Installed('desk')) { throw 'Private selection visible' }
        Assert-Denied 'stale epoch' { $db.Commit($ticket,16,{ param($view) $true }) }
        Assert-Denied 'negative gate' { $db.Commit($ticket,17,{ param($view) $false }) }
        Assert-Denied 'exception in gate' { $db.Commit($ticket,17,{ param($view) throw 'interrupted decision' }) }
        if ($null -ne $db.Installed('desk')) { throw 'Rejected gate visible' }
    } finally { $db.Dispose() }
    $db = [Trame.Storage.Vault]::Open($path,$key)
    try {
        $restored = $db.Resume('task')
        if (!$ticket.Equals($db.Prepared($restored))) { throw 'Different prepared ticket on restart' }
        $db.Commit($ticket,17,{
            param($view)
            $view.Ticket.Equals($ticket) -and $view.Objects.Pins.Length -eq $inputs.Count -and
                $view.Objects.Get('objective').Pin.Equals($objective)
        })
        if (!$db.Installed('desk').Ticket.Equals($ticket) -or !$db.Recover($ticket).Ticket.Equals($ticket)) {
            throw 'Lost commit acknowledgement'
        }
        Assert-Denied 'duplicate commit' { $db.Commit($ticket,17,{ param($view) $true }) }
        $db.Cancel($restored)
        $db.Cancel($restored)
        if ($null -ne $db.Installed('desk') -or $db.Status($restored) -ne 'Withdrawn') { throw 'Withdrawal failed' }
        Assert-Denied 'withdrawn selection' { $db.Recover($ticket) }
        $race = $db.Reserve('race','race-output','Ordinary',1)
        $other = [Trame.Storage.Vault]::Open($path,$key)
        try {
            $one = $db.Grant($race,'Builder',@(),@('source'))
            $two = $other.Grant($other.Resume('race'),'Builder',@(),@('source'))
            $jobs = @(foreach ($sessionWriter in $one,$two) {
                Start-ThreadJob -ArgumentList @($sessionWriter) -ScriptBlock {
                    param($writer)
                    try { $null = $writer.Put('source',[byte[]]@(8)); 'inserted' } catch {
                        if ($_.Exception.ToString() -notmatch 'transaction failed 19') { throw }
                        'occupied'
                    }
                }
            })
            try {
                $results = @(Receive-Job -Job $jobs -Wait -ErrorAction Stop)
                if (($results | Sort-Object) -join ',' -cne 'inserted,occupied') { throw 'Conflicting writers' }
            } finally { Remove-Job -Job $jobs -Force }
        } finally { $other.Dispose() }
    } finally { $db.Dispose() }
    # Corrupt only the uniquely named private synthetic payload in a copy.
    $stored = [IO.File]::ReadAllBytes($path)
    $rawText = [Text.Encoding]::Latin1.GetString($stored)
    $at = $rawText.IndexOf('only the private test object',[StringComparison]::Ordinal)
    if ($at -lt 0) { throw 'Could not locate private tamper subject' }
    $stored[$at] = $stored[$at] -bxor 1
    $bad = Join-Path $location 'tampered.db'
    Write-PrivateBytes $bad $stored
    $copy = [Trame.Storage.Vault]::Open($bad,$key)
    try { Assert-Denied 'tampered payload' { $copy.Binding($copy.Resume('task'),'objective') } 'mismatch' }
    finally { $copy.Dispose(); [Array]::Clear($key) }
}

function Test-DetachedVerification {
    # RFC 8032, section 7.1, test 1. Public verification data only.
    $key = [Convert]::FromHexString('d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a')
    $proof = [Convert]::FromHexString('e5564300c360ac729086e2cc806e828a84877f1eb8e5d974d873e065224901555fb8821590a33bacc61e39701cf9b46bd25bf5f0595bbe24655141438e7a100b')
    $configuration = Get-Content -LiteralPath "$batch/build.json" -Raw | ConvertFrom-Json -AsHashtable
    $verifier = [Trame.Storage.DetachedVerifier]::Install($configuration.signatureLibrary,$configuration.signatureHash)
    if (!$verifier.Verify($key,[byte[]]::new(0),$proof) -or $verifier.Verify($key,[byte[]]@(1),$proof) -or
        $verifier.Verify($key,[byte[]]::new(0),[byte[]]::new(63))) { throw 'Signature verification binding' }
    Assert-Denied 'changed installer binding' {
        [Trame.Storage.DetachedVerifier]::Install($configuration.signatureLibrary,('0'*64))
    }
}

function Test-HostCommands {
    $request = ConvertTo-ServiceRecord @{format='trame.invoke/1';nonce='private-call'}
    $failure = {
        param($op)
        New-HostFailure 'trial-case' 5 'review.missing' 'Private exercise, no authority.'
    }
    foreach ($row in @(@('explain','trial-case'),@('run','C:\sealed',65535),@('replay','C:\sealed'),
        @('build','X','--out','Z','--source','Y','--profile','UM16'),
        @('build','X','--target','web','--out','Z'),@('build','X','--target','web-um16','--out','Z'),
        @('build','X','--out','Z','--profile','UM-S','--target','windows-x64'),
        @('analyze','trial-case','--scope','S','--out','Z'))) {
        $answer = Invoke-HostService $row $request $failure
        $result = Read-ServiceRecord $answer.bytes -Canonical
        if ($answer.exit -ne 5 -or $result.format -cne 'trame.host-result/1' -or
            $result.nonce -cne 'private-call' -or $result.outcome.run -cne 'trial-case') { throw 'Wrong invocation response' }
    }
    foreach ($invalid in @(@('run','x','01'),@('run','x','65536'),@('run','x','-1'),@('run','-x','1'),
        @('build','x','--out','o','--out','p','--profile','UM16'),
        @('build','x','--profile','UM16','--target','web','--out','o'),@('build','x','--out','y'),
        @('analyze','x','--out','d'),@('explain','Wrong'),@('check','x'))) {
        Assert-Denied 'invalid invocation' { Read-HostCommand $invalid }
    }
    Assert-Denied 'wrong request run' { Invoke-HostService @('explain','different') $request $failure } 'identity'
    Assert-Denied 'surplus envelope' { Invoke-HostService @('explain','test') ([byte[]]($request+120)) $failure } 'Trailing'
    Assert-Denied 'huge request' { Invoke-HostService @('explain','test') ([byte[]]::new(1025)) $failure } 'Oversized'
    $sample = [byte[]]@(0,0,9,0,0,1,1,0,1,0,4, 1,0,12,0,0,0,255,255,1,0,4)
    Assert-ServiceValue (Get-VerifiedObservation $sample 1) @{ticks=1;result=@(12,0,65535)} 'run result'
    $sample[8]=2
    Assert-Denied 'mismatched path' { Get-VerifiedObservation $sample 1 } 'Missing verified input'
    $plan = @{fixed=(Get-RolePin 'source' $sample);allowPartition=$false;allowPrompt=$false;verificationReserved=$true}
    if ((Get-BuilderMethod $plan 'ordinary' 1) -cne 'fixed') { throw 'Missing fixed method' }
    Assert-Denied 'trial source injection' { Get-BuilderMethod $plan 'trial' 1 } 'fixed'
    Assert-Denied 'fixed retry' { Get-BuilderMethod $plan 'ordinary' 2 } 'exhausted'
    $plan.fixed = $null
    $plan.allowPartition = $true
    $plan.allowPrompt = $true
    $selected = @(foreach ($n in 1,2,3) { Get-BuilderMethod $plan 'trial' $n })
    if (($selected -join ',') -cne 'direct,partition,prompt') { throw 'Unexpected search order' }
    $roster = @(foreach ($name in 'intake','meaning','challenger','checker','replay','publisher','scorer') {
        # Byte patterns for configuration validation only. No signing material.
        $key = [byte[]]::new(32)
        $key[0] = [byte]$name[0]
        $key[1] = [byte]$name.Length
        @{role=$name;actor="actor-$name";public=$key}
    })
    $roots = @{format='trame.authorities/1';domain='development';workers=@('worker');principals=$roster}
    $configuration = ConvertTo-ServiceRecord $roots
    $gate = @{identity=(Get-RolePin 'authorities' $configuration);configuration=$configuration;domain='development';verifier=$null}
    $parsed = Get-PublicationAuthorities $gate
    if ($parsed.roles.Count -ne 7 -or $parsed.required.Count -ne 6) { throw 'Unexpected authority roles' }
    $gate.domain = 'operational'
    Assert-Denied 'wrong authority domain' { Get-PublicationAuthorities $gate } 'authority scope'
    $gate.domain = 'development'
    $roots.workers = @('actor-meaning')
    $gate.configuration = ConvertTo-ServiceRecord $roots
    $gate.identity = Get-RolePin 'authorities' $gate.configuration
    Assert-Denied 'worker is approver' { Get-PublicationAuthorities $gate } 'Overlapping'
    $roots.workers = @('worker')
    $roster[4].public = $roster[2].public
    $gate.configuration = ConvertTo-ServiceRecord $roots
    $gate.identity = Get-RolePin 'authorities' $gate.configuration
    Assert-Denied 'credential collision' { Get-PublicationAuthorities $gate } 'Overlapping'
}
function Test-ScoringBoundary {
    $secret = [Security.Cryptography.RandomNumberGenerator]::GetBytes(32)
    $v = [Trame.Storage.Vault]::Create("$scope/score-controls.db",$secret)
    try {
        foreach ($kind in 'receipt','withheld','control','repeat','throw') {
            $r = $v.Reserve("trial-$kind","target-$kind",'Trial',5)
            $objects = New-ObjectTable
            foreach ($slot in @('request','verdict','binary','replay','policy','objective')+@($machineSteps | ForEach-Object { "$_-stream" })) {
                $objects[$slot] = $recordUtf8.GetBytes("private-fixture-$slot")
            }
            $a = @{run=$r.Id;mode='trial';request=(Get-RolePin 'request' $objects.request)
                verdict=(Get-RolePin 'verdict' $objects.verdict);subject=(Get-RolePin 'binary' $objects.binary)}
            $case = @{admission=$a;objects=$objects}
            $calls = @{score=0;sink=0}
            $evaluate = {
                param($view)
                ++$calls.score
                if ($view.Pins.Length -ne 11) { throw 'Leaked scorer input' }
                if ($kind -ceq 'throw') { throw 'deliberately withheld' }
                $answer = @{format='trame.trial/1';run=$r.Id;request=$a.request;verdict=$a.verdict;subject=$a.subject
                    agreed=$true;isolated=$true;inputs=65536;scoreCommitment=('a'*64)
                    ambiguity=@{commitment=('b'*64);disposition='ask_human';synthesized=$false;published=$false}
                    contradiction=@{commitment=('c'*64);disposition='stop';synthesized=$false;published=$false}}
                if ($kind -ceq 'control') { $answer.ambiguity.synthesized=$true }
                if ($kind -ceq 'repeat') { $answer.ambiguity.commitment=$answer.contradiction.commitment }
                $answer
            }
            $sink = { param($raw) ++$calls.sink; $kind -cne 'withheld' }
            if ($kind -ceq 'receipt') {
                Invoke-PrivateScore $v $r $case $evaluate $sink
                [void](Read-TrialReceipt $v $r $a)
                if ($v.Status($r) -ne 'Open' -or $calls.sink -ne 1) { throw 'Missing private receipt' }
            } else {
                Assert-Denied 'scoring refusal' { Invoke-PrivateScore $v $r $case $evaluate $sink } 'Private trial quarantined'
                if ($v.Status($r) -ne 'Cancelled' -or $v.Optional($r,'trial')) { throw 'Failed score still available' }
            }
            Assert-Denied 'repeat scoring request' { Invoke-PrivateScore $v $r $case $evaluate $sink } 'scoring unavailable'
            if ($calls.score -ne 1 -or $v.Installed($r.Destination)) { throw 'Repeated or published scoring attempt' }
            Assert-Denied 'charge after score' { Set-HostSlot $v $r 'Coordinator' 'attempt.jobs.1' $objects.request }
        }
    } finally { $v.Dispose(); [Array]::Clear($secret) }
}

function Test-PrivateTransitions {
    # Use ordinary private rows and opaque values in an isolated store.
    # This exercises storage visibility and never calls protected publication.
    $path = "$batch/visibility.db"
    $key = [Security.Cryptography.RandomNumberGenerator]::GetBytes(32)
    $store = [Trame.Storage.Vault]::Create($path,$key)
    try {
        $phases = [ordered]@{
            Intake=@('objective','history','provenance');Alignment=@('contract','review')
            Critic=@('independent');Coordinator=@('request','policy');Encoder=@('binary')
            Checker=@('verdict');Replay=@('replay');Scorer=@('trial');Publisher=@('admission','manifest')
        }
        Assert-Denied 'uppercase run' { $store.Reserve('sample-Ordinary-0','private-ordinary-0','Ordinary',7) } 'identifier'
        foreach ($modeName in 'Ordinary','Trial') {
            $id = $modeName.ToLowerInvariant()
            $roles = @($phases.Keys | Where-Object { $modeName -eq 'Trial' -or $_ -ne 'Scorer' })
            foreach ($stop in 0..($roles.Count+1)) {
                $destination = "private-$id-$stop"
                $run = $store.Reserve("sample-$id-$stop",$destination,$modeName,7)
                $pins = [Collections.Generic.List[Trame.Storage.Pin]]::new()
                $entered = 0
                foreach ($role in $roles) {
                    Assert-Denied 'missing contributor' { $store.Prepare($run,$pins.ToArray()) }
                    Assert-Denied 'no frozen selection' { $store.Prepared($run) }
                    if ($store.Installed($destination)) { throw 'Private row became visible' }
                    if ($entered -eq $stop) { break }
                    $grant = $store.Grant($run,$role,@(),$phases[$role])
                    foreach ($slot in $phases[$role]) {
                        $pins.Add($grant.Put($slot,$utf8.GetBytes("private-$slot")))
                    }
                    ++$entered
                }
                if ($stop -lt $roles.Count) {
                    $store.Cancel($run)
                    Assert-Denied 'cancelled selection' { $store.Prepare($run,$pins.ToArray()) }
                    if ($store.Installed($destination)) { throw 'Cancelled row became visible' }
                    continue
                }
                foreach ($omit in $pins) {
                    $partial = @($pins | Where-Object { $_.Name -cne $omit.Name })
                    Assert-Denied "missing $($omit.Name)" { $store.Prepare($run,$partial) }
                }
                $ticket = $store.Prepare($run,$pins.ToArray())
                if ($store.Recover($ticket) -or $store.Installed($destination)) { throw 'Prepared selection visible' }
                if ($stop -eq $roles.Count) {
                    $store.Cancel($run)
                    Assert-Denied 'recovery after cancellation' { $store.Recover($ticket) }
                    Assert-Denied 'late commit' { $store.Commit($ticket,7,{ $true }) }
                    continue
                }
                $altered = [Trame.Storage.Pin]::Of('manifest',$utf8.GetBytes('changed after check'))
                $forged = [Trame.Storage.Ticket]::new($run,$altered,$ticket.Seal)
                Assert-Denied 'replacement after preparation' { $store.Commit($forged,7,{ $true }) }
                Assert-Denied 'unrelated acknowledgement' { $store.Recover($forged) }
                Assert-Denied 'refused gate' { $store.Commit($ticket,7,{ $false }) }
                $store.Commit($ticket,7,{param($view) $view.Ticket.Equals($ticket)})
                $store.Dispose()
                $store = [Trame.Storage.Vault]::Open($path,$key)
                if (!$store.Recover($ticket).Ticket.Equals($ticket) -or
                    !$store.Installed($destination).Ticket.Equals($ticket)) { throw 'Lost acknowledged publication' }
                Assert-Denied 'second commit' { $store.Commit($ticket,7,{ $true }) }
                Assert-Denied 'recovery conflict' { $store.Recover($forged) }
                $store.Cancel($run)
                if ($store.Installed($destination) -or $store.Status($run) -ne 'Withdrawn') { throw 'Withdrawal failed' }
            }
        }
    } finally { $store.Dispose(); [Array]::Clear($key) }
}
