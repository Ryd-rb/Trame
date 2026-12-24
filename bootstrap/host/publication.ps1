# This boundary belongs to the protected publisher. The caller must hold
# the current policy and registry lease for the complete operation.
. (Join-Path $PSScriptRoot 'evidence.ps1')

function Assert-PrivateTrial([byte[]] $Bytes,$Admission) {
    $outcome = Read-ServiceRecord $Bytes -Canonical
    $seen = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
    foreach ($value in $outcome.scoreCommitment,$outcome.ambiguity.commitment,$outcome.contradiction.commitment) {
        if ($value -isnot [string] -or $value -cnotmatch '\A[0-9a-f]{64}\z' -or !$seen.Add($value)) {
            throw 'Invalid or reused commitment'
        }
    }
    Assert-ServiceValue $outcome @{
        format='trame.trial/1';run=$Admission.run;request=$Admission.request;verdict=$Admission.verdict;subject=$Admission.subject
        isolated=$true;scoreCommitment=$outcome.scoreCommitment;inputs=65536;agreed=$true
        ambiguity=@{commitment=$outcome.ambiguity.commitment;disposition='ask_human';synthesized=$false;published=$false}
        contradiction=@{commitment=$outcome.contradiction.commitment;disposition='stop';synthesized=$false;published=$false}
    } 'private disposition'
}
function Get-PublicationRole([string] $Name) {
    switch -CaseSensitive ($Name) {
        { $_ -cin 'objective','history','intake-log','provenance' -or $_ -cmatch '^objective\.[0-9]+$' } { return 'Intake' }
        { $_ -cin 'independent','challenge-log' } { return 'Critic' }
        { $_ -cin 'contract','review','alignment' } { return 'Alignment' }
        'source' { return 'Builder' }
        { $_ -cin 'preopt','postopt','target','binary' } { return 'Encoder' }
        { $_ -cin 'challenge-results','challenger-reply' } { return 'Challenger' }
        { $_ -ceq 'verdict' -or $_.EndsWith('-stream',[StringComparison]::Ordinal) } { return 'Checker' }
        'replay' { return 'Replay' }
        'trial' { return 'Scorer' }
        { $_ -cin 'admission','manifest' } { return 'Publisher' }
        default { return 'Coordinator' }
    }
}
function Set-PublicationRole($Vault,$Run,[string] $Name,[byte[]] $Raw) {
    $owner = Get-PublicationRole $Name
    $slot = if ($Name -ceq 'model') { 'job.machine-model' } else { $Name }
    if ($Name -ceq 'trial' -and !$Vault.Optional($Run,'trial')) { throw 'No original scorer receipt' }
    Confirm-HostSlot $Vault $Run $owner $slot $Raw
    $Vault.Binding($Run,$slot)
}
function Invoke-PrivateScore($Vault,$Run,$Draft,[scriptblock] $Evaluator,[scriptblock] $PrivateSink) {
    $a = $Draft.admission
    if ($Run.Mode -ne 'Trial' -or $a.mode -cne 'trial' -or $Vault.Status($Run) -ne 'Open' -or
        $a.run -cne $Run.Id -or $Vault.Optional($Run,'stop') -or $Vault.Optional($Run,'job.unresolved') -or
        $Vault.Optional($Run,'job.scoring') -or $Vault.Optional($Run,'trial')) { throw 'Private scoring unavailable' }
    $ports = @('request','verdict','binary','replay','policy','objective')+@($machineSteps | ForEach-Object { "$_-stream" })
    $grants = @(foreach ($name in $ports) { Set-PublicationRole $Vault $Run $name $Draft.objects[$name] })
    $grant = $Vault.Grant($Run,'Scorer',$grants,@('trial'))
    $snapshot = $grant.Snapshot()
    Set-HostSlot $Vault $Run 'Coordinator' 'job.scoring' (ConvertTo-ServiceRecord $a.request)
    try {
        $decision = & $Evaluator $snapshot
        $bytes = ConvertTo-ServiceRecord $decision
        $stored = & $PrivateSink $bytes.Clone()
        if ($stored -isnot [bool] -or !$stored) { throw 'Missing private receipt' }
        Assert-PrivateTrial $bytes $a
        [void]$grant.Put('trial',$bytes)
    } catch {
        $Vault.Cancel($Run)
        throw 'Private trial quarantined'
    }
}
function Read-TrialReceipt($Vault,$Run,$Admission) {
    if ($Run.Mode -eq 'Trial') {
        Confirm-ExistingRole $Vault $Run 'Coordinator' 'job.scoring' (ConvertTo-ServiceRecord $Admission.request)
        $raw = Read-HostSlot $Vault $Run 'trial'
        Confirm-ExistingRole $Vault $Run 'Scorer' 'trial' $raw
        Assert-PrivateTrial $raw $Admission
        return ,$raw
    }
    if ($Vault.Optional($Run,'job.scoring')) { throw 'Unexpected scoring context' }
}
function Confirm-ExistingRole($Vault,$Run,[string] $Role,[string] $Name,[byte[]] $Raw) {
    $r = $Vault.Binding($Run,$Name)
    $v = $Vault.Copy($Run,@($r)).Get($Name)
    if ($v.Role.ToString() -cne $Role) { throw 'Wrong producer' }
    Assert-IdenticalBytes $v.Read() $Raw $Name
}
function Get-PublicationAuthorities($Gate) {
    Assert-RolePin $Gate.identity 'authorities' $Gate.configuration
    $roots = Read-ServiceRecord $Gate.configuration
    Assert-RecordFields $roots @('format','domain','principals','workers')
    if ($Gate.domain -cnotin 'development','operational' -or $roots.format -cne 'trame.authorities/1' -or
        $roots.domain -cne $Gate.domain -or $roots.workers -isnot [array] -or !$roots.workers.Count -or
        $roots.principals -isnot [array]) { throw 'Invalid authority scope' }
    $actors = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
    $credentials = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
    $roles = New-ObjectTable
    foreach ($actor in $roots.workers) {
        Assert-ServiceId $actor
        if (!$actors.Add($actor)) { throw 'Repeated worker' }
    }
    $required = @('intake','meaning','challenger','checker','replay','publisher')
    foreach ($principal in $roots.principals) {
        Assert-RecordFields $principal @('role','actor','public')
        Assert-ServiceId $principal.actor
        Assert-ServiceId $principal.role
        $key = ConvertTo-ProtocolBytes $principal.public 32
        if ($principal.role -cnotin ($required+'scorer') -or !$actors.Add($principal.actor) -or
            [Linq.Enumerable]::SequenceEqual[byte]($key,[byte[]]::new(32)) -or
            !$credentials.Add([Convert]::ToHexString($key))) { throw 'Overlapping principal or credential' }
        $roles.Add($principal.role,@{actor=$principal.actor;public=$key;verifier=$Gate.verifier})
    }
    foreach ($role in $required) { if (!$roles.Contains($role)) { throw 'Incomplete approval roster' } }
    @{roles=$roles;required=$required}
}
function Confirm-PublicationGate($Gate,$Subject,[byte[]] $Trial) {
    $head = $Subject.head
    if ($null -eq $Gate.current -or $null -eq $Gate.approvals) { throw 'Current head and approvals required' }
    Assert-ServiceValue $Gate.current $head 'current authoritative head'
    Assert-RecordFields $head @('run','destination','epoch','mode','revision','objective','history','contract',
        'policy','model','tools','checker','environment')
    foreach ($name in $head.run,$head.destination) { Assert-ServiceId $name }
    Assert-Counter $head.epoch 1
    Assert-Counter $head.revision 1
    Assert-RecordFields $Subject @('head','request','verdict','subject','provenance','replay','trial','admission','manifest')
    foreach ($name in 'objective','history','contract','policy','model','tools','checker','environment',
                    'request','verdict','subject','provenance','replay','admission','manifest') {
        $ref = if ($head.Contains($name)) { $head[$name] } else { $Subject[$name] }
        $role = if ($name -ceq 'subject') { 'binary' } else { $name }
        Assert-ServicePin $ref
        if (!$ref.bytes -or $ref.name -cne $role) { throw 'Unexpected approval binding' }
    }
    $roots = Get-PublicationAuthorities $Gate
    $approvals = Read-ServiceRecord $Gate.approvals
    Assert-RecordFields $approvals @('format','subject','signatures')
    if ($approvals.format -cne 'trame.approvals/1' -or $approvals.signatures -isnot [array]) { throw 'Approval format' }
    Assert-ServiceValue $approvals.subject $Subject 'signed subject'
    if ($head.mode -ceq 'trial') {
        Assert-RolePin $Subject.trial 'trial' $Trial
        Assert-PrivateTrial $Trial @{run=$head.run;request=$Subject.request;verdict=$Subject.verdict;subject=$Subject.subject}
        $roots.required += 'scorer'
    } elseif ($head.mode -cne 'ordinary' -or $null -ne $Trial -or $null -ne $Subject.trial) { throw 'Trial mode mismatch' }
    $pending = [Collections.Generic.HashSet[string]]::new([string[]]$roots.required,[StringComparer]::Ordinal)
    foreach ($item in $approvals.signatures) {
        Assert-RecordFields $item @('role','actor','signature')
        Assert-ServiceId $item.actor
        Assert-ServiceId $item.role
        if (!$pending.Remove($item.role) -or !$roots.roles.Contains($item.role)) { throw 'Repeated or absent signer' }
        $principal = $roots.roles[$item.role]
        if ($principal.actor -cne $item.actor) { throw 'Actor substitution' }
        $message = ConvertTo-ServiceRecord @{format='trame.approval/1';domain=$Gate.domain;authorities=$Gate.identity
            role=$item.role;actor=$item.actor;subject=$Subject}
        Assert-Attestation $principal $message $item.signature
    }
    if ($pending.Count) { throw 'Missing independent approval' }
}

function New-ReviewLabel {
    'p'+[guid]::NewGuid().ToString('N')
}
function Get-TechnicalReissue($Identity,$Services,[scriptblock] $Lookup) {
    $values = New-ObjectTable
    foreach ($name in @('objective','history','intake-log','alignment','contract','independent','review','challenge-log',
            'test-plan','source','semantics','tests','regressions') + $verificationRoles) {
        if ($name -ceq 'model') { $values.Add($name,$Services.machine); continue }
        $bytes = & $Lookup $name
        if ($bytes -isnot [byte[]]) { throw "Missing subject $name" }
        $values.Add($name,$bytes)
    }
    foreach ($name in $verificationRoles) { Assert-RolePin $Services.bindings[$name] $name $values[$name] }
    $program = $Services.compiler
    foreach ($pair in @(@('compiler',$program),@('runner',$program),@('checker','bin/trame-inventory.exe'),
                        @('job.adversary','bin/trame-adversary.exe'))) {
        if (!$pins.ContainsKey($pair[1]) -or $pins[$pair[1]] -cne $Services.bindings[$pair[0]].sha256) {
            throw 'Unexpected execution tool'
        }
    }
    if ($Services.meaning.pair -cne $pins['bin/trame-pair.exe']) { throw 'Unexpected comparison service' }
    $chain = Read-ServiceRecord $values.history -Canonical
    if ($chain -isnot [array] -or !$chain.Length) { throw 'Missing history' }
    for ($i=0; $i -lt $chain.Length-1; ++$i) {
        $slot = "objective.$i"
        $values.Add($slot,(& $Lookup $slot))
        $slot = "clarification.$($i+1)"
        $question = & $Lookup $slot
        if ($null -ne $question) { $values.Add($slot,$question) }
    }
    $history = Read-SignedContext $Identity $values $Services.intake
    $seal = Read-ServiceRecord $values.alignment -Canonical
    $compileProgram = { param($method,$contractBytes) Invoke-HostCompiler (New-ReviewLabel) $program $method $contractBytes }
    $paid = Get-GenerationLog $Identity $history $Services.jobs $values $Lookup $compileProgram
    $pairReview = {
        param($first,$second)
        Read-ServiceRecord (Invoke-SubjectFrame (New-ReviewLabel) 'pair' @($first,$second) 0) -Canonical
    }
    $auditTerms = {
        param($who,$contractBytes,$examples)
        $response = Invoke-HostCompiler (New-ReviewLabel) $program 'audit' $contractBytes $null $examples
        $response.state -ceq 'proposed'
    }
    $signature = ConvertTo-ProtocolBytes $seal.signature 64
    $aligned = Get-ReviewedAgreement $Identity $history $values $paid.log $Services.meaning $Services.jobs $seal.statement.report $signature $pairReview $auditTerms
    foreach ($name in 'alignment','contract','review') { Assert-IdenticalBytes $aligned[$name] $values[$name] $name }
    $context = @{run=$Identity.run;destination=$Identity.destination;mode=$Identity.mode;epoch=$Identity.epoch
        selected=$paid.selected;revision=$chain.Length;fixed=$paid.fixed}
    $fresh = Invoke-TechnicalObservation (New-ReviewLabel) $program $Identity.run $values
    New-TechnicalProposal $context $values $paid.log $Services.bindings $fresh
}
function Get-PrivateProposal($Vault,$Run,$Services) {
    if ($Vault.Status($Run) -ne 'Open' -or $Vault.Optional($Run,'stop') -or $Vault.Optional($Run,'job.unresolved') -or
        $Vault.Optional($Run,'job.scoring')) { throw 'Private generation unavailable' }
    $ledger = $Vault
    $reservation = $Run
    $lookup = { param($slot) Read-OptionalSlot $ledger $reservation $slot }
    Get-TechnicalReissue (Get-IntakeIdentity $Run) $Services $lookup
}
function Assert-PublicationSubject($Bundle,$Services,$Gate) {
    $trial = $Bundle.roles['trial']
    Confirm-PublicationGate $Gate $Bundle.subject $trial
    $label = New-ReviewLabel
    $directory = "products/$label"
    Export-TechnicalPackage $Bundle "$scope/$directory"
    Invoke-TechnicalInspection $label $Bundle $directory
    # The separately built verifier must consume the complete directory
    # and protected current state in the same verification operation.
    if ($Services.approval -isnot [Trame.Storage.ApprovalVerifier]) { throw 'Independent verifier unavailable' }
    $status = $Services.approval.Confirm([IO.Path]::GetFullPath("$scope/$directory"),
        [IO.Path]::GetFullPath("$scope/bindings/$label-inspection.trc"),$Gate.domain,
        (ConvertTo-ServiceRecord $Gate.identity),$Gate.configuration,(ConvertTo-ServiceRecord $Gate.current),
        (ConvertTo-ServiceRecord $Bundle.subject),$Gate.approvals,$trial,$Gate.verifier)
    if ($status -ne 0) { throw 'Missing independent approval confirmation' }
}
function Get-PublicationTicket($Vault,$Run,$Services,$Gate) {
    if ($Vault.Status($Run) -ne 'Open' -or $Vault.Optional($Run,'stop') -or $Vault.Optional($Run,'job.unresolved')) {
        throw 'Publication stopped'
    }
    $ledger = $Vault
    $reservation = $Run
    $lookup = { param($slot) Read-OptionalSlot $ledger $reservation $slot }
    $reviewed = Get-TechnicalReissue (Get-IntakeIdentity $Run) $Services $lookup
    $trial = Read-TrialReceipt $Vault $Run $reviewed.admission
    $bundle = Close-TechnicalProposal $reviewed $Services.bindings $trial
    Assert-PublicationSubject $bundle $Services $Gate
    $selected = @(Set-PublicationRole $Vault $Run 'manifest' $bundle.manifest
        foreach ($name in $bundle.roles.Keys) { Set-PublicationRole $Vault $Run $name $bundle.roles[$name] })
    $ticket = $Vault.Prepare($Run,$selected)
    if ($Vault.Optional($Run,'stop') -or $Vault.Optional($Run,'job.unresolved')) { throw 'Stopped before freeze' }
    $ticket
}
function Get-ImmutablePublication($View,$Services,$Gate) {
    if (!$Services.intake.Contains('snapshot')) { throw 'Registry lease must be frozen before replay' }
    $roles = New-ObjectTable
    foreach ($item in $View.Objects.All) {
        $slot = $item.Pin.Name
        $name = if ($slot -ceq 'job.machine-model') { 'model' } else { $slot }
        if ($slot -ceq 'model' -or $item.Role.ToString() -cne (Get-PublicationRole $name)) { throw 'Wrong subject producer' }
        $raw = $item.Read()
        if ($item.Pin.Sha256 -cne (Get-ServiceHash $raw) -or $item.Pin.Bytes -ne $raw.Length) { throw 'Stored binding changed' }
        $roles.Add($name,$raw)
    }
    $identity = Get-IntakeIdentity $View.Ticket.Run
    $generation = Read-ServiceRecord $roles['generation-log'] -Canonical
    $audit = New-ObjectTable
    $ordinal = 0
    foreach ($row in $generation.actor_log) {
        ++$ordinal
        $slot = "job.audit.$ordinal"
        Assert-ServiceId $row.slot
        Assert-RolePin $row.document $slot $roles[$slot]
        $audit.Add($row.slot,$roles[$slot])
        if ($roles.Contains($row.slot) -and $row.slot -cne 'model') {
            Assert-IdenticalBytes $roles[$row.slot] $roles[$slot] 'stored job output'
        }
    }
    $immutableAudit = $audit
    $immutableRoles = $roles
    $lookup = {
        param($slot)
        if ($immutableAudit.Contains($slot)) { return ,$immutableAudit[$slot] }
        if ($slot -cne 'model' -and $immutableRoles.Contains($slot)) { return ,$immutableRoles[$slot] }
    }
    $reviewed = Get-TechnicalReissue $identity $Services $lookup
    $replayed = Close-TechnicalProposal $reviewed $Services.bindings $roles['trial']
    if ($roles.Count -ne $replayed.roles.Count+1) { throw 'Surplus installed roles' }
    foreach ($name in $replayed.roles.Keys) { Assert-IdenticalBytes $roles[$name] $replayed.roles[$name] $name }
    Assert-IdenticalBytes $roles.manifest $replayed.manifest 'installed manifest'
    if ($View.Ticket.Manifest.Sha256 -cne $replayed.subject.manifest.sha256) { throw 'Ticket substitution' }
    Assert-PublicationSubject $replayed $Services $Gate
    $replayed
}
function Complete-Publication($Vault,$Ticket,$Services,$Gate) {
    $run = $Ticket.Run
    if ($Vault.Optional($run,'stop') -or $Vault.Optional($run,'job.unresolved') -or $Gate.current.epoch -ne $run.Epoch) {
        throw 'Unavailable publication authority'
    }
    $prior = $Vault.Recover($Ticket)
    if ($null -ne $prior) { return Get-ImmutablePublication $prior $Services $Gate }
    $verified = @{}
    $check = [Func[Trame.Storage.Installation,bool]]{
        param($view)
        $verified.bundle = Get-ImmutablePublication $view $Services $Gate
        return $true
    }
    $Vault.Commit($Ticket,$Gate.current.epoch,$check)
    $verified.bundle
}
