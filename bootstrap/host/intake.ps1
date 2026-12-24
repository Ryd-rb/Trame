# Freeze, resume and independently rebind signed objective histories.
. (Join-Path $PSScriptRoot 'jobs.ps1')
function Read-HumanObjective([byte[]] $Bytes,[string] $ExcludedText) {
    $o = Read-ServiceRecord $Bytes -Objective
    Assert-RecordFields $o @('format','id','origin','parent','text')
    Assert-ServiceId $o.id
    if ($null -ne $o.parent) { Assert-ServiceId $o.parent }
    if ($o.format -cne 'um.objective/1' -or $o.origin -cne 'human' -or $o.text -isnot [string] -or
        $o.parent -ceq $o.id -or !$o.text.Trim() -or !$ExcludedText.Trim() -or
        $o.text.Trim().Equals($ExcludedText.Trim(),[StringComparison]::Ordinal)) { throw 'Invalid or public objective' }
    $o
}
function Read-Stop([byte[]] $Bytes,$Objective) {
    $stop = Read-ServiceRecord $Bytes -Canonical
    Assert-RecordFields $stop @('objective','status','diagnostics')
    Assert-ServiceValue $stop.objective $Objective 'stop objective'
    if ($stop.status -cnotin 'ask_human','stop','reject','unresolved' -or
        $stop.diagnostics -isnot [array] -or !$stop.diagnostics.Length) { throw 'Missing stop evidence' }
    foreach ($row in $stop.diagnostics) {
        Assert-RecordFields $row @('code','detail','input')
        Assert-ServiceId $row.code
        if ($row.detail -isnot [string] -or !$row.detail.Trim()) { throw 'Missing finding' }
        if ($null -ne $row.input) { Assert-Counter $row.input 0 65535 }
    }
    $stop
}
function Save-RunStop($Vault,$Run,[string] $Status,[object[]] $Diagnostics) {
    $objective = Get-RolePin 'objective' (Read-HostSlot $Vault $Run 'objective')
    $raw = ConvertTo-ServiceRecord @{objective=$objective;status=$Status;diagnostics=$Diagnostics}
    [void](Read-Stop $raw $objective)
    Confirm-HostSlot $Vault $Run 'Coordinator' 'stop' $raw
}
function Save-HumanQuestion($Vault,$Run,[string] $Question,[string[]] $Alternatives,[object] $Witness = $null) {
    if (!$Question.Trim() -or $Alternatives.Count -ne 2 -or !$Alternatives[0].Trim() -or !$Alternatives[1].Trim() -or
        $Alternatives[0].Trim() -ceq $Alternatives[1].Trim()) { throw 'Two distinct interpretations required' }
    $detail = $Question+' Alternatives are '+[char]0x201c+$Alternatives[0]+[char]0x201d+' and '+
        [char]0x201c+$Alternatives[1]+[char]0x201d+'.'
    $k = $null
    if ($null -ne $Witness) {
        Assert-RecordFields $Witness @('input','first','second')
        $k = $Witness.input
        Assert-Counter $k 0 65535
        foreach ($name in 'first','second') {
            if ($Witness[$name] -isnot [array] -or $Witness[$name].Length -ne 3) { throw 'Expected two triples' }
            foreach ($value in $Witness[$name]) { Assert-Counter $value 0 65535 }
        }
        $a = $Witness.first -join ', '
        $b = $Witness.second -join ', '
        if ($a -ceq $b) { throw 'Equal proposed observations' }
        $detail += " For input $k they give [$a] and [$b]."
    }
    Save-RunStop $Vault $Run 'ask_human' @(@{code='intent.ambiguous';detail=$detail;input=$k})
}
function Save-Contradiction($Vault,$Run,$Evidence) {
    $k = $null
    if ($Evidence.Contains('input')) {
        Assert-RecordFields $Evidence @('input','index','first','second')
        $k = $Evidence.input
        Assert-Counter $k 0 65535
        Assert-Counter $Evidence.index 0 2
        foreach ($n in $Evidence.first,$Evidence.second) { Assert-Counter $n 0 65535 }
        if ($Evidence.first -eq $Evidence.second) { throw 'No contradictory output' }
        $detail = "At input $k, output $($Evidence.index) cannot equal both $($Evidence.first) and $($Evidence.second)."
    } else {
        Assert-RecordFields $Evidence @('exclusiveLower','inclusiveUpper')
        $a = $Evidence.exclusiveLower
        $b = $Evidence.inclusiveUpper
        foreach ($n in $a,$b) { if ($n -isnot [int] -and $n -isnot [long]) { throw 'Signed component required' } }
        if ($a -lt $b) { throw 'Nonempty integer interval' }
        $detail = "Every integer x > $a is greater than $b, contradicting x <= $b."
    }
    Save-RunStop $Vault $Run 'stop' @(@{code='intent.contradiction';detail=$detail;input=$k})
}
function Get-IntakeSlot([string] $Id) {
    Assert-ServiceId $Id
    'objective.'+(Get-ServiceHash $recordUtf8.GetBytes($Id))
}
function Assert-Attestation($Roots,[byte[]] $Message,[object] $Signature) {
    $signatureBytes = ConvertTo-ProtocolBytes $Signature 64
    if ($Roots.verifier -isnot [Trame.Storage.DetachedVerifier] -or $Roots.public -isnot [byte[]] -or
        !$Roots.verifier.Verify($Roots.public,$Message,$signatureBytes)) { throw 'Unverified signature' }
}
function Read-SignedContext($Identity,[Collections.IDictionary] $Objects,$Intake) {
    $refs = Read-ServiceRecord $Objects['history'] -Canonical
    $log = Read-ServiceRecord $Objects['intake-log'] -Canonical
    if ($refs -isnot [array] -or $log -isnot [array] -or !$refs.Length -or $refs.Length -ne $log.Length -or
        $Identity.mode -cnotin 'ordinary','trial' -or $Intake.registry.Mode -ne 'Ordinary') { throw 'Incomplete human history' }
    $ids = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
    $runs = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
    $questions = New-ObjectTable
    $entries = [Collections.Generic.List[object]]::new()
    $parent = $null
    $eventRef = $null
    $baseline = $null
    for ($i=0; $i -lt $refs.Length; ++$i) {
        $tail = $i+1 -eq $refs.Length
        $name = if ($tail) { 'objective' } else { "objective.$i" }
        $raw = $Objects[$name]
        Assert-RolePin $refs[$i] $name $raw
        $o = Read-HumanObjective $raw $Intake.excludedText
        if (!$ids.Add($o.id)) { throw 'Repeated objective' }
        Assert-ServiceValue $o.parent $parent 'objective parent'
        $row = $log[$i]
        Assert-RecordFields $row @('event','signature')
        $e = $row.event
        Assert-RecordFields $e @('format','actor','run','mode','epoch','objective','revision','parent','question','retains','supersedes')
        Assert-ServiceId $e.run
        Assert-ServiceId $e.actor
        Assert-Counter $e.epoch 1
        Assert-Counter $e.revision 1
        if ($e.format -cne 'trame.human-event/1' -or $e.actor -cne $Intake.actor -or !$runs.Add($e.run) -or
            $e.run -ceq $Intake.registry.Id -or $e.mode -cne $Identity.mode -or $e.revision -ne $i+1 -or
            ($tail -and ($e.run -cne $Identity.run -or $e.epoch -ne $Identity.epoch))) { throw 'Wrong human event scope' }
        Assert-RolePin $e.objective 'objective' $raw
        Assert-ServiceValue $e.parent $eventRef 'signed history link'
        Assert-Attestation $Intake (ConvertTo-ServiceRecord $e) $row.signature
        $slot = Get-IntakeSlot $o.id
        if ($Intake.Contains('snapshot')) {
            if ($Intake.snapshot -isnot [Trame.Storage.Snapshot]) { throw 'No authenticated registry view' }
            $entry = $Intake.snapshot.Get($slot)
        } else {
            $registered = $Intake.vault.Binding($Intake.registry,$slot)
            $entry = $Intake.vault.Copy($Intake.registry,@($registered)).Get($slot)
        }
        $signed = ConvertTo-ServiceRecord $row
        if ($entry.Role -ne 'Intake' -or ![Linq.Enumerable]::SequenceEqual[byte]($entry.Read(),$signed)) {
            throw 'Different registry entry'
        }
        if (!$i) {
            if ($null -ne $e.question -or $null -ne $e.retains -or $null -ne $e.supersedes) { throw 'Invalid root event' }
        } elseif ($null -ne $e.question -and $null -eq $e.supersedes) {
            $q = "clarification.$i"
            Assert-RolePin $e.question 'stop' $Objects[$q]
            $stop = Read-Stop $Objects[$q] $log[$i-1].event.objective
            if ($stop.status -cne 'ask_human') { throw 'Clarification without a question' }
            $questions.Add($q,(Get-RolePin $q $Objects[$q]))
            if ($null -ne $e.retains) {
                Assert-ServicePin $e.retains
                if ($e.retains.name -cne 'contract' -or !$e.retains.bytes) { throw 'Wrong retained role' }
            }
            $baseline = $e.retains
        } elseif ($null -ne $e.supersedes -and $null -eq $e.question -and $null -eq $e.retains) {
            Assert-ServicePin $e.supersedes
            if ($e.supersedes.name -cne 'contract' -or !$e.supersedes.bytes -or
                $o.text.Trim().Equals($entries[$i-1].text.Trim(),[StringComparison]::Ordinal)) { throw 'Invalid supersession' }
            $baseline = $e.supersedes
        } else { throw 'Ambiguous event type' }
        $parent = $o.id
        $eventRef = Get-RolePin 'event' $signed
        $entries.Add($o)
    }
    foreach ($name in $Objects.psbase.Keys) {
        if ($name.StartsWith('clarification.') -and !$questions.Contains($name)) { throw 'Unsigned question' }
    }
    @{refs=$refs;log=$log;entries=$entries.ToArray();questions=$questions;baseline=$baseline;
      superseded=($null -ne $log[-1].event.supersedes);instruction=$entries[$entries.Count-1];documents=$Objects}
}
function Get-IntakeIdentity($Run) {
    @{run=$Run.Id;destination=$Run.Destination;mode=$Run.Mode.ToString().ToLowerInvariant();epoch=[int]$Run.Epoch}
}
function Get-AuthenticatedContext($Vault,$Run,$Intake) {
    $source = New-ObjectTable
    foreach ($slot in 'history','intake-log') { $source.Add($slot,(Read-HostSlot $Vault $Run $slot)) }
    $chain = Read-ServiceRecord $source['history'] -Canonical
    for ($i=0; $i -lt $chain.Length; ++$i) {
        $name = if ($i -eq $chain.Length-1) { 'objective' } else { "objective.$i" }
        $source.Add($name,(Read-HostSlot $Vault $Run $name))
        if ($i -and $Vault.Optional($Run,"clarification.$i")) {
            $source.Add("clarification.$i",(Read-HostSlot $Vault $Run "clarification.$i"))
        }
    }
    Read-SignedContext (Get-IntakeIdentity $Run) $source $Intake
}

function New-IntakeMessage($Vault,$Run,$Intake,[byte[]] $Objective,$Previous = $null,[switch] $Supersede) {
    $id = Get-IntakeIdentity $Run
    Assert-ServiceId $Intake.actor
    if ($id.mode -cnotin 'ordinary','trial' -or $id.run -ceq $Intake.registry.Id -or $id.epoch -lt 1 -or
        $Vault.Status($Run) -ne 'Open' -or $Intake.registry.Mode -ne 'Ordinary') { throw 'Invalid intake boundary' }
    $o = Read-HumanObjective $Objective $Intake.excludedText
    $row = @{
        format='trame.human-event/1';actor=$Intake.actor;run=$id.run;mode=$id.mode;epoch=$id.epoch
        objective=(Get-RolePin 'objective' $Objective);revision=1;parent=$null;question=$null;retains=$null;supersedes=$null
    }
    $origin = $null
    $query = $null
    if ($null -ne $Previous) {
        $origin = Get-AuthenticatedContext $Vault $Previous $Intake
        if ($Previous.Mode -ne $Run.Mode -or $origin.instruction.id -cne $o.parent -or
            $id.run -cin $origin.log.event.run -or $o.id -cin $origin.entries.id) { throw 'Wrong objective ancestry' }
        $row.revision = $origin.refs.Length+1
        $row.parent = Get-RolePin 'event' (ConvertTo-ServiceRecord $origin.log[-1])
        $pending = $null
        if ($Vault.Optional($Previous,'stop')) {
            $query = Read-HostSlot $Vault $Previous 'stop'
            $pending = Read-Stop $query $origin.log[-1].event.objective
        }
        $prior = $null
        if ($Vault.Optional($Previous,'contract')) {
            $prior = Read-HostSlot $Vault $Previous 'contract'
            $terms = Read-ServiceRecord $prior
            if ($terms.objective -cne $origin.instruction.id -or $terms.revision -ne $origin.refs.Length) { throw 'Wrong prior contract' }
        }
        if ($Supersede) {
            if (!$prior -or ($null -ne $pending -and $pending.status -ceq 'ask_human') -or
                $o.text.Trim().Equals($origin.instruction.text.Trim(),[StringComparison]::Ordinal)) { throw 'Supersession denied' }
            $row.supersedes = Get-RolePin 'contract' $prior
            $query = $null
        } else {
            if ($null -eq $pending -or $pending.status -cne 'ask_human') { throw 'Expected pending human question' }
            $row.question = Get-RolePin 'stop' $query
            if ($null -ne $prior) { $row.retains = Get-RolePin 'contract' $prior }
            else { $row.retains = $origin.log[-1].event.retains }
        }
    } elseif ($null -ne $o.parent -or $Supersede) { throw 'Expected root objective' }
    @{message=(ConvertTo-ServiceRecord $row);event=$row;prior=$origin;question=$query;name=$o.id}
}
function Save-SignedObjective($Vault,$Run,$Intake,[byte[]] $Objective,[byte[]] $Signature,
                              $Previous = $null,[switch] $Supersede) {
    $proposal = New-IntakeMessage $Vault $Run $Intake $Objective $Previous -Supersede:$Supersede
    Assert-Attestation $Intake $proposal.message $Signature
    $signed = @{event=$proposal.event;signature=$Signature}
    $list = [Collections.Generic.List[object]]::new()
    $events = [Collections.Generic.List[object]]::new()
    $objects = New-ObjectTable
    if ($null -ne $proposal.prior) {
        $prev = $proposal.prior
        for ($i=0; $i -lt $prev.refs.Length; ++$i) {
            $name = "objective.$i"
            $bytes = $prev.documents[$prev.refs[$i].name]
            $list.Add((Get-RolePin $name $bytes))
            $events.Add($prev.log[$i])
            $objects.Add($name,$bytes)
        }
        foreach ($name in $prev.questions.Keys) { $objects.Add($name,$prev.documents[$name]) }
        if ($null -ne $proposal.question) { $objects.Add("clarification.$($prev.refs.Length)",$proposal.question) }
    }
    $list.Add($proposal.event.objective)
    $events.Add($signed)
    $objects.Add('objective',$Objective)
    $chain = ConvertTo-ServiceRecord $list
    $log = ConvertTo-ServiceRecord $events
    Confirm-HostSlot $Intake.vault $Intake.registry 'Intake' (Get-IntakeSlot $proposal.name) (ConvertTo-ServiceRecord $signed)
    foreach ($name in $objects.Keys) { Confirm-HostSlot $Vault $Run 'Intake' $name $objects[$name] }
    Confirm-HostSlot $Vault $Run 'Intake' 'history' $chain
    Confirm-HostSlot $Vault $Run 'Intake' 'intake-log' $log
    Get-AuthenticatedContext $Vault $Run $Intake
}
function Confirm-ContractHistory($History,[byte[]] $Contract,[byte[]] $Prior,[scriptblock] $Compare) {
    $new = Read-ServiceRecord $Contract
    if ($new.objective -cne $History.instruction.id -or $new.revision -ne $History.refs.Length) { throw 'Different contract head' }
    if ($null -eq $History.baseline) {
        if ($null -ne $Prior) { throw 'Unexpected prior contract' }
        return
    }
    Assert-RolePin $History.baseline 'contract' $Prior
    $old = Read-ServiceRecord $Prior
    Assert-Counter $old.revision 1
    if ($old.revision -ge $new.revision -or $History.entries[$old.revision-1].id -cne $old.objective) {
        throw 'Prior contract ancestry'
    }
    if (!$History.superseded) {
        if ($new.maxTicks -gt $old.maxTicks) { throw 'Clarification enlarged the deadline' }
        # The comparator binds objective, revision and deadline as well
        # as results. First validate those three fields above, then ask
        # it to compare the original old terms on the new exact scope.
        $old.objective = $new.objective
        $old.revision = $new.revision
        $old.maxTicks = $new.maxTicks
        $left = ConvertTo-ServiceRecord $old
        $result = & $Compare $left $Contract
        Assert-PairAgreement $result $left $Contract
    }
}
function Assert-PairAgreement($Result,[byte[]] $Author,[byte[]] $Critic) {
    if ($Result.detail -isnot [string] -or !$Result.detail.Trim()) { throw 'Missing comparison detail' }
    Assert-ServiceValue $Result @{
        format='trame.pair/1';status='agreement';author=(Get-ServiceHash $Author);critic=(Get-ServiceHash $Critic)
        checked=65536;code='alignment.equal';detail=$Result.detail;input=$null
    } 'independent pair'
}
