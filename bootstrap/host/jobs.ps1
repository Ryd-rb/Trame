# Trusted-service entry points. Load the reviewed Vault assembly before
# sourcing this file. A callback is always an installed supervisor, never
# the untrusted generator. It must enforce the grant outside this process.
. (Join-Path $PSScriptRoot 'package.ps1')
$jobMeters = @('inputTokens','outputTokens','toolCalls','wallMs','memoryMiB')
$jobInputs = @{
    author=@('objective','history','semantics')
    critic=@('objective','history','semantics')
    builder=@('contract','semantics','constraints','regressions')
    challenger=@('objective','history','contract','candidate','evidence','semantics')
    optimizer=@('program','contract','constraints','model','regressions')
}
$jobSlots = @{
    author=[ordered]@{contract='translation';clauses='author-clauses'}
    critic=[ordered]@{contract='independent';clauses='critic-clauses';challenges='challenge-log'}
    builder=[ordered]@{program='source';derivations='derivations';tests='tests'}
    challenger=[ordered]@{challenges='challenge-results';tests='challenge-tests'}
    optimizer=[ordered]@{program='program';map='map';cost='cost'}
}
function Assert-Counter([object] $Value,[int] $Floor = 0,[int] $Maximum = 2147483647) {
    if (($Value -isnot [uint64] -and $Value -isnot [int] -and $Value -isnot [byte]) -or
        $Value -lt $Floor -or $Value -gt $Maximum) { throw 'Counter range or type' }
}
function Assert-ServicePin([object] $Pin) {
    Assert-RecordFields $Pin @('name','bytes','sha256')
    Assert-ServiceId $Pin.name
    Assert-Counter $Pin.bytes
    if ($Pin.sha256 -isnot [string] -or $Pin.sha256 -cnotmatch '\A[0-9a-f]{64}\z') { throw 'Invalid digest' }
}
function Read-HostSlot($Vault,$Run,[string] $Slot) {
    $pin = $Vault.Binding($Run,$Slot)
    return ,$Vault.Copy($Run,@($pin)).Get($Slot).Read()
}
function Set-HostSlot($Vault,$Run,[string] $Role,[string] $Slot,[byte[]] $Bytes) {
    $grant = $Vault.Grant($Run,$Role,@(),@($Slot))
    [void]$grant.Put($Slot,$Bytes)
}
function Confirm-HostSlot($Vault,$Run,[string] $Role,[string] $Slot,[byte[]] $Bytes) {
    if (!$Vault.Optional($Run,$Slot)) { Set-HostSlot $Vault $Run $Role $Slot $Bytes }
    $pin = $Vault.Binding($Run,$Slot)
    $snapshot = $Vault.Copy($Run,@($pin))
    if ($snapshot.Get($Slot).Role.ToString() -ine $Role -or
        ![Linq.Enumerable]::SequenceEqual[byte]($Bytes,$snapshot.Get($Slot).Read())) { throw "Different retained slot $Slot" }
}
function ConvertTo-Frame([object] $Record) {
    $data = ConvertTo-ServiceRecord $Record
    return ,([byte[]]([BitConverter]::GetBytes([uint32]$data.Length)+$data))
}
function Read-Frame([byte[]] $Frame) {
    if ($Frame.Length -lt 4 -or $Frame.Length -gt 4194308 -or [BitConverter]::ToUInt32($Frame,0) -ne $Frame.Length-4) {
        throw 'Missing or trailing frame bytes'
    }
    $payload = [byte[]]::new($Frame.Length-4)
    [Array]::Copy($Frame,4,$payload,0,$payload.Length)
    Read-ServiceRecord $payload
}
function ConvertTo-ProtocolBytes([object] $Values,[int] $Length = -1) {
    if ($Values -isnot [array] -or ($Length -ge 0 -and $Values.Length -ne $Length)) { throw 'Expected a byte sequence' }
    if ($Values -is [byte[]]) { return ,$Values.Clone() }
    foreach ($n in $Values) {
        if (($n -isnot [uint64] -and $n -isnot [int] -and $n -isnot [byte]) -or $n -lt 0 -or $n -gt 255) {
            throw 'Invalid byte value'
        }
    }
    return ,([byte[]]$Values)
}
function Assert-Budget([object] $Budget,[object] $Ceiling = $null) {
    Assert-RecordFields $Budget $jobMeters
    foreach ($metric in $jobMeters) {
        Assert-Counter $Budget[$metric]
        if ($null -ne $Ceiling -and $Budget[$metric] -gt $Ceiling[$metric]) { throw "Budget exceeded $metric" }
    }
}
function Assert-JobPolicy($Policy) {
    Assert-RecordFields $Policy @('run','profile','policy','model','adapter','verification','per_job','total',
        'max_attempts','translation_rounds','candidate_proposals')
    Assert-ServiceId $Policy.run
    Assert-ServiceId $Policy.profile
    foreach ($pin in $Policy.policy,$Policy.model,$Policy.adapter,$Policy.verification) { Assert-ServicePin $pin }
    foreach ($cap in $Policy.max_attempts,$Policy.translation_rounds,$Policy.candidate_proposals) { Assert-Counter $cap 1 }
    Assert-Budget $Policy.per_job
    Assert-Budget $Policy.total
}
function Get-JobBindings([object] $Bindings,[string[]] $Names) {
    if ($Bindings -isnot [array] -or $Bindings.Length -ne $Names.Length) { throw 'Wrong port count' }
    $map = New-ObjectTable
    foreach ($row in $Bindings) {
        Assert-RecordFields $row @('port','value')
        Assert-ServiceId $row.port
        if ($row.port -cnotin $Names) { throw 'Unexpected port' }
        Assert-ServicePin $row.value
        $map.Add($row.port,$row.value)
    }
    $map
}
function Read-JobRequest([byte[]] $Frame,$Policy) {
    $job = Read-Frame $Frame
    Assert-RecordFields $job @('format','run','job','role','attempt','profile','policy','inputs','limit')
    foreach ($id in $job.job,$job.run,$job.profile,$job.role) { Assert-ServiceId $id }
    if ($job.format -cne 'trame.job/1' -or $job.role -cnotin $jobInputs.Keys -or
        $job.run -cne $Policy.run -or $job.job -ceq $job.run -or $job.profile -cne $Policy.profile) { throw 'Unapproved job' }
    Assert-ServiceValue $job.policy $Policy.policy 'job policy'
    Assert-Counter $job.attempt 1
    Assert-Budget $job.limit $Policy.per_job
    if (!$job.limit.wallMs -or !$job.limit.memoryMiB) { throw 'No dispatch budget' }
    $refs = Get-JobBindings $job.inputs $jobInputs[$job.role]
    foreach ($port in $refs.Keys) {
        $name = $port
        if ($job.role -ceq 'challenger' -and $port -ceq 'candidate') { $name = 'source' }
        if ($refs[$port].name -cne $name) { throw 'Wrong input identity' }
    }
    $job
}
function New-JobCounter($Policy) {
    Assert-JobPolicy $Policy
    $left = New-ObjectTable
    foreach ($key in $jobMeters) { $left[$key] = [long]$Policy.total[$key] }
    @{ids=[Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
      counts=@{author=0;critic=0;builder=0;challenger=0;optimizer=0};remaining=$left;policy=$Policy}
}
function Add-JobCharge($Counter,[byte[]] $Frame) {
    $policy = $Counter.policy
    $job = Read-JobRequest $Frame $policy
    if (!$Counter.ids.Add($job.job) -or $Counter.ids.Count -gt $policy.max_attempts) { throw 'Job reused or exhausted' }
    ++$Counter.counts[$job.role]
    if ($Counter.counts[$job.role] -ne $job.attempt -or
        ($job.role -cin 'author','critic' -and $job.attempt -gt $policy.translation_rounds) -or
        $Counter.counts.builder+$Counter.counts.optimizer -gt $policy.candidate_proposals) { throw 'Role attempt limit' }
    foreach ($meter in $jobMeters) {
        $Counter.remaining[$meter] -= [long]$job.limit[$meter]
        if ($Counter.remaining[$meter] -lt 0) { throw 'Aggregate budget exceeded' }
    }
    $job
}
function New-SealedInput($Vault,$Run,$Job,[Collections.IDictionary] $Questions) {
    if ($Job.role -ceq 'optimizer') { throw 'Optimizer has no vault grant' }
    $refs = New-ObjectTable
    foreach ($binding in $Job.inputs) { $refs.Add($binding.value.name,$binding.value) }
    if ($refs.Contains('history')) {
        $history = Read-HostSlot $Vault $Run 'history'
        Assert-RolePin $refs.history 'history' $history
        $chain = Read-ServiceRecord $history -Canonical
        if ($chain -isnot [array] -or !$chain.Length) { throw 'Empty history' }
        for ($i=0; $i -lt $chain.Length; ++$i) {
            $r = $chain[$i]
            Assert-ServicePin $r
            if ($i -eq $chain.Length-1) { Assert-ServiceValue $r $refs.objective 'history head' }
            elseif ($r.name -ceq "objective.$i") { $refs.Add($r.name,$r) }
            else { throw 'Malformed history ordering' }
            if ($i) {
                $name = "clarification.$i"
                if ($null -ne $Vault.Optional($Run,$name)) {
                    if (!$Questions.Contains($name)) { throw 'Missing authenticated question' }
                    $refs.Add($name,$Questions[$name])
                }
            }
        }
        foreach ($name in $Questions.psbase.Keys) {
            if (!$name.StartsWith('clarification.') -or !$refs.Contains($name)) { throw 'Surplus question' }
        }
    } elseif ($Questions.psbase.Count) { throw 'No question grant' }
    $pins = @(foreach ($name in $refs.Keys) { $Vault.Binding($Run,$name) })
    $view = $Vault.Grant($Run,$Job.role,$pins,@()).Snapshot()
    $copy = New-ObjectTable
    foreach ($entry in $view.All) {
        $raw = $entry.Read()
        $name = $entry.Pin.Name
        Assert-RolePin $refs[$name] $name $raw
        $copy.Add($name,$raw)
    }
    $copy
}

function Read-JobReceipt($Policy,$Job,[byte[]] $Bytes,[Collections.IDictionary] $Inputs) {
    $record = Read-ServiceRecord $Bytes -Canonical
    Assert-RecordFields $record @('model','adapter','usage','complete','request_closed','reply_eof','exit_success',
        'verification_reserved','proposal')
    Assert-ServiceValue $record.model $Policy.model 'model identity'
    Assert-ServiceValue $record.adapter $Policy.adapter 'adapter identity'
    Assert-Budget $record.usage $Job.limit
    foreach ($flag in 'complete','request_closed','reply_eof','exit_success','verification_reserved') {
        if ($record[$flag] -isnot [bool] -or !$record[$flag]) { throw "Incomplete supervision $flag" }
    }
    $proposal = $record.proposal
    Assert-RecordFields $proposal @('reply_frame','artifacts')
    $raw = ConvertTo-ProtocolBytes $proposal.reply_frame
    $reply = Read-Frame $raw
    Assert-RecordFields $reply @('format','run','job','attempt','state','outputs','diagnostics')
    Assert-Counter $reply.attempt 1
    Assert-ServiceId $reply.run
    Assert-ServiceId $reply.job
    Assert-ServiceId $reply.state
    if ($reply.format -cne 'trame.reply/1' -or $reply.run -cne $Job.run -or $reply.job -cne $Job.job -or
        $reply.attempt -ne $Job.attempt -or $reply.outputs -isnot [array] -or $reply.diagnostics -isnot [array] -or
        $proposal.artifacts -isnot [array]) { throw 'Reply identity' }
    $results = New-ObjectTable
    if ($reply.state -ceq 'proposed') {
        $allowed = $jobSlots[$Job.role]
        if ($reply.diagnostics.Length -or $proposal.artifacts.Count -ne $allowed.Count) { throw 'Incomplete proposal' }
        $refs = Get-JobBindings $reply.outputs @($allowed.Keys)
        foreach ($output in $proposal.artifacts) {
            Assert-RecordFields $output @('port','bytes')
            Assert-ServiceId $output.port
            if ($output.port -cnotin $allowed.Keys) { throw 'Unknown output' }
            $name = $allowed[$output.port]
            $data = ConvertTo-ProtocolBytes $output.bytes
            Assert-RolePin $refs[$output.port] $name $data
            $results.Add($name,$data)
        }
    } else {
        if ($reply.state -cnotin 'question','conflict','unsupported','failure' -or !$reply.diagnostics.Count -or
            $reply.outputs.Count -or $proposal.artifacts.Count) { throw 'Invalid finding disposition' }
        foreach ($finding in $reply.diagnostics) {
            Assert-RecordFields $finding @('code','detail','input','witness')
            Assert-ServiceId $finding.code
            if ($finding.detail -isnot [string] -or !$finding.detail.Length) { throw 'Empty diagnostic' }
            if ($null -ne $finding.input) { Assert-Counter $finding.input 0 65535 }
            if ($null -ne $finding.witness) {
                Assert-ServicePin $finding.witness
                $name = $finding.witness.name
                if (!$Inputs.Contains($name)) { throw 'Ungranted witness' }
                Assert-RolePin $finding.witness $name $Inputs[$name]
            }
        }
    }
    @{role=$Job.role;job=$Job.job;attempt=$Job.attempt;reply=$reply;raw=$raw;outputs=$results}
}
function Save-JobReply($Vault,$Run,$Accepted) {
    $replySlot = $Accepted.role+'-reply'
    $grant = $Vault.Grant($Run,$Accepted.role,@(),(@($Accepted.outputs.Keys)+$replySlot))
    foreach ($key in $Accepted.outputs.Keys) { [void]$grant.Put($key,$Accepted.outputs[$key]) }
    [void]$grant.Put($replySlot,$Accepted.raw)
}
function Invoke-ReservedJob($Vault,$Run,$Policy,[byte[]] $Frame,[Collections.IDictionary] $Questions,[scriptblock] $Supervisor) {
    if (!$Supervisor -or $Run.Id -cne $Policy.run -or $Vault.Status($Run) -ne 'Open') { throw 'Unavailable job context' }
    foreach ($guard in 'stop','job.unresolved','job.builder.selection','job.scoring') {
        if ($Vault.Optional($Run,$guard)) { throw 'Generation has ended' }
    }
    $counter = New-JobCounter $Policy
    Assert-RolePin $Policy.policy 'policy' (Read-HostSlot $Vault $Run 'policy')
    Confirm-HostSlot $Vault $Run 'Coordinator' 'job.policy' (ConvertTo-ServiceRecord $Policy)
    $n = 1
    while ($n -le $Policy.max_attempts -and $Vault.Optional($Run,"attempt.jobs.$n")) {
        $earlier = Read-HostSlot $Vault $Run "attempt.jobs.$n"
        [void](Add-JobCharge $counter $earlier)
        ++$n
    }
    $job = Add-JobCharge $counter $Frame
    $sealed = New-SealedInput $Vault $Run $job $Questions
    $outcome = $Vault.Reserve($job.job,$job.job,$Run.Mode,$Run.Epoch)
    # This one write wins the attempt. Lost acknowledgements cannot
    # refund a charge. An interrupted attempt remains visible on restart.
    Set-HostSlot $Vault $Run 'Coordinator' "attempt.jobs.$n" $Frame
    $start = [Diagnostics.Stopwatch]::StartNew()
    $copy = New-ObjectTable
    foreach ($key in $sealed.Keys) { $copy.Add($key,$sealed[$key].Clone()) }
    try {
        $receipt = & $Supervisor $Frame.Clone() $copy
        $body = ConvertTo-ServiceRecord $receipt
    } catch {
        $report = ConvertTo-ServiceRecord @{error='Supervision failed'}
        Set-HostSlot $Vault $Run 'Coordinator' "job.result.$n" $report
        throw
    }
    Set-HostSlot $Vault $Run 'Coordinator' "job.result.$n" $body
    if ($start.Elapsed -gt [TimeSpan]::FromMilliseconds($job.limit.wallMs)) { throw 'Expired job' }
    $result = Read-JobReceipt $Policy $job $body $sealed
    Save-JobReply $Vault $outcome $result
    $result
}
