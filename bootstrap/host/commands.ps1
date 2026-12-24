# Entry points for a separately installed protected host. Arguments are
# original OS labels, never opened or resolved from untrusted service data.
. (Join-Path $PSScriptRoot 'publication.ps1')

function Read-CommandLabel([string] $Label) {
    if (!$Label.Length -or $Label[0] -ceq '-' -or $Label.Contains([char]0)) { throw 'Expected a path' }
    $Label
}
function Read-HostCommand([string[]] $Tokens) {
    if ($Tokens.Count -lt 2 -or $Tokens.Count -gt 10) { throw 'Argument count' }
    $verb = $Tokens[0]
    $op = @{command=$verb}
    if ($verb -cin 'explain','analyze') {
        Assert-ServiceId $Tokens[1]
        $op.run = $Tokens[1]
    } elseif ($verb -ceq 'build') { $op.objective = Read-CommandLabel $Tokens[1] }
    elseif ($verb -cin 'run','replay') { $op.package = Read-CommandLabel $Tokens[1] }
    else { throw 'Unsupported command' }
    if ($verb -cin 'explain','replay') {
        if ($Tokens.Length -ne 2) { throw 'Unexpected operand' }
        return $op
    }
    if ($verb -ceq 'run') {
        if ($Tokens.Length -ne 3 -or $Tokens[2] -cnotmatch '\A(0|[1-9][0-9]{0,4})\z' -or
            [int]$Tokens[2] -gt 65535) { throw 'Expected a u16 input' }
        $op.k = [int]$Tokens[2]
        return $op
    }
    if ($Tokens.Length%2) { throw 'Incomplete command option' }
    for ($i=2; $i -lt $Tokens.Length; $i+=2) {
        $key = $Tokens[$i]
        $text = $Tokens[$i+1]
        if ($key -ceq '--out') { $op.Add('out',(Read-CommandLabel $text)) }
        elseif ($verb -ceq 'build' -and $key -ceq '--source') { $op.Add('source',(Read-CommandLabel $text)) }
        elseif ($verb -ceq 'analyze' -and $key -ceq '--scope') { $op.Add('scope',(Read-CommandLabel $text)) }
        elseif ($verb -ceq 'build' -and $key -ceq '--profile') { $op.Add('profile',$text) }
        elseif ($verb -ceq 'build' -and $key -ceq '--target') { Assert-ServiceId $text; $op.Add('target',$text) }
        else { throw 'Unexpected command option' }
    }
    if (!$op.Contains('out')) { throw 'Missing output path' }
    if ($verb -ceq 'analyze') {
        if (!$op.Contains('scope')) { throw 'Missing analysis scope' }
        return $op
    }
    $selection = $op['profile']
    $target = $op['target']
    if ($target -ceq 'web-um16' -and ($null -eq $selection -or $selection -ceq 'UM16')) { $op.selection='web-um16' }
    elseif ($target -ceq 'web' -and ($null -eq $selection -or $selection -ceq 'UM-S')) { $op.selection='web' }
    elseif ($target -cin 'web','web-um16') { throw 'Incompatible profile and target' }
    elseif ($selection -ceq 'UM16') { $op.selection = if ($null -eq $target) { 'um16' } else { 'um16-target' } }
    elseif ($selection -ceq 'UM-S' -and $null -ne $target) { $op.selection='systems' }
    elseif ($null -eq $selection -or $selection -ceq 'UM-S') { throw 'Missing profile or target' }
    else { throw 'Unresolved profile' }
    $op
}
function New-HostFailure([string] $Id,[int] $Status,[string] $Code,[string] $Detail) {
    @{format='trame.result/1';run=$Id;exit=$Status;value=$null
      diagnostics=@(@{code=$Code;detail=$Detail;input=$null;witness=$null})}
}
function Read-HostStop($Vault,$Run) {
    $objective = Get-RolePin 'objective' (Read-HostSlot $Vault $Run 'objective')
    $stop = Read-Stop (Read-HostSlot $Vault $Run 'stop') $objective
    $exits = @{ask_human=2;stop=3;reject=4;unresolved=5}
    $findings = @(foreach ($row in $stop.diagnostics) {
        @{code=$row.code;detail=$row.detail;input=$row.input;witness=$null}
    })
    @{format='trame.result/1';run=$Run.Id;exit=$exits[$stop.status];value=$null;diagnostics=$findings}
}
function Confirm-HostOutcome($Operation,$Result) {
    Assert-RecordFields $Result @('format','run','exit','value','diagnostics')
    Assert-ServiceId $Result.run
    Assert-Counter $Result.exit 0 6
    if ($Result.format -cne 'trame.result/1' -or $Result.diagnostics -isnot [array] -or
        ($Operation.Contains('run') -and $Operation.run -cne $Result.run)) { throw 'Wrong result identity' }
    if ($Result.exit) {
        if ($Result.exit -eq 1 -or $null -ne $Result.value -or !$Result.diagnostics.Count) { throw 'Invalid failure' }
        foreach ($d in $Result.diagnostics) {
            Assert-RecordFields $d @('code','detail','input','witness')
            Assert-ServiceId $d.code
            if ($d.detail -isnot [string] -or !$d.detail.Trim()) { throw 'Missing diagnostic detail' }
            if ($null -ne $d.input) { Assert-Counter $d.input 0 65535 }
            if ($null -ne $d.witness) { Assert-ServicePin $d.witness }
        }
        return
    }
    if ($Result.diagnostics.Count) { throw 'Diagnostics on success' }
    $value = $Result.value
    if ($Operation.command -ceq 'run') {
        Assert-RecordFields $value @('result','ticks')
        Assert-Counter $value.ticks 1 64
        if ($value.result -isnot [array] -or $value.result.Length -ne 3) { throw 'Wrong result shape' }
        foreach ($member in $value.result) { Assert-Counter $member 0 65535 }
    } else {
        $names = @{build='manifest';replay='verdict';explain='report';analyze='report'}
        Assert-ServicePin $value
        if ($value.name -cne $names[$Operation.command]) { throw 'Wrong outcome binding' }
    }
}
function Invoke-HostService([string[]] $Tokens,[byte[]] $Bytes,[scriptblock] $Handler) {
    if ($Bytes.Length -gt 1024) { throw 'Oversized invocation' }
    $message = Read-ServiceRecord $Bytes
    Assert-RecordFields $message @('format','nonce')
    Assert-ServiceId $message.nonce
    if ($message.format -cne 'trame.invoke/1') { throw 'Invocation format' }
    $op = Read-HostCommand $Tokens
    $outcome = & $Handler $op
    Confirm-HostOutcome $op $outcome
    $raw = ConvertTo-ServiceRecord @{format='trame.host-result/1';nonce=$message.nonce;outcome=$outcome}
    @{exit=$outcome.exit;bytes=$raw}
}
function Get-VerifiedObservation([byte[]] $Stream,[int] $K) {
    Assert-Counter $K 0 65535
    $at = 0
    for ($k0=0; $k0 -le $K; ++$k0) {
        if ($at+9 -gt $Stream.Length -or [BitConverter]::ToUInt16($Stream,$at) -ne $k0) { throw 'Missing verified input' }
        $cost = [int]$Stream[$at+8]
        if ($cost -lt 1 -or $cost -gt 64 -or $at+9+2*$cost -gt $Stream.Length) { throw 'Incomplete path' }
        if ($k0 -eq $K) {
            $values = @(foreach ($offset in 2,4,6) { [int][BitConverter]::ToUInt16($Stream,$at+$offset) })
            return @{ticks=$cost;result=$values}
        }
        $at += 9+2*$cost
    }
}
function Invoke-ProtectedRead($Command,$Lease) {
    $id = $Lease.gate.current.run
    if ($Command.Contains('run') -and $Command.run -cne $id) { throw 'Wrong requested run' }
    if ($Command.command -ceq 'analyze') {
        return New-HostFailure $id 5 'command.unresolved' 'A verified scope report is required for analysis.'
    }
    if ($Command.command -cnotin 'explain','run','replay' -or ($Command.command -cne 'explain' -and
        !$Command.package.Equals($Lease.label,[StringComparison]::Ordinal))) { throw 'Outside read grant' }
    $view = $Lease.vault.Installed($Lease.gate.current.destination)
    if (!$view) { return New-HostFailure $id 5 'review.missing' 'A current approved installation is required.' }
    $bundle = Get-ImmutablePublication $view $Lease.services $Lease.gate
    $subject = $bundle.subject
    $value = $subject.verdict
    if ($Command.command -ceq 'run') {
        # The fresh gate executed and independently compared the exact
        # binary over the full domain. Select its just-replayed row.
        $value = Get-VerifiedObservation $bundle.roles['binary-stream'] $Command.k
    } elseif ($Command.command -ceq 'explain') {
        $report = ConvertTo-ServiceRecord @{
            format='trame.explanation/1';run=$id;profile='um16';scope='all u16 inputs under UM16/1';inputs=65536
            request=$subject.request;verdict=$subject.verdict;binary=$subject.subject;model=$subject.head.model
            evidence=(Get-RolePin 'evidence' $bundle.roles.evidence)
            costs=@{programBytes=$subject.subject.bytes;logicalTicks='per input in binary-stream'
                trace=(Get-RolePin 'binary-stream' $bundle.roles['binary-stream'])}
            unresolved=@('physical time, energy and peak memory are outside this model');witnesses=@()
        }
        $value = Get-RolePin 'report' $report
        $store = $Lease.storeReport
        $saved = & $store $report
        Assert-ServiceValue $saved $value 'stored report'
    }
    @{format='trame.result/1';run=$id;exit=0;value=$value;diagnostics=@()}
}

function Invoke-ProtectedBuild($Command,$Lease) {
    $run = $Lease.reservation
    $vault = $Lease.vault
    $services = $Lease.services
    if ($Command.command -cne 'build' -or !$Command.objective.Equals($Lease.objective.label,[StringComparison]::Ordinal) -or
        !$Command.out.Equals($Lease.output,[StringComparison]::Ordinal) -or
        $Command.Contains('source') -ne ($null -ne $Lease.source)) { throw 'Different build grant' }
    $fixed = $null
    if ($Command.Contains('source')) {
        if (!$Command.source.Equals($Lease.source.label,[StringComparison]::Ordinal)) { throw 'Different fixed source label' }
        $fixed = $Lease.source.bytes
    }
    if ($Command.selection -cne 'um16') {
        return New-HostFailure $run.Id 5 'command.unresolved' 'Requested target requires its own approved profile.'
    }
    $history = Get-AuthenticatedContext $vault $run $services.intake
    Assert-IdenticalBytes $history.documents.objective $Lease.objective.bytes 'authorized objective'
    if ($vault.Optional($run,'stop')) { return Read-HostStop $vault $run }
    if ($vault.Optional($run,'job.scoring')) {
        return New-HostFailure $run.Id 5 'command.unresolved' 'Generation permanently closed.'
    }
    $modeNow = $vault.Status($run)
    if ($modeNow -eq 'Open') {
        $program = $services.compiler
        $compileProgram = { param($method,$contractBytes) Invoke-HostCompiler (New-ReviewLabel) $program $method $contractBytes }
        $assessProgram = {
            param($contractBytes,$outputs,$rows)
            Invoke-HostAssessment (New-ReviewLabel) $program $contractBytes $outputs $rows
        }
        try {
            [void](Invoke-BuilderSearch $vault $run $services.jobs $history $Lease.plan $fixed $Lease.ensureCurrent $Lease.supervisor $compileProgram $assessProgram)
        } catch {
            if ($vault.Optional($run,'job.unresolved')) {
                return New-HostFailure $run.Id 5 'proof.open' 'The approved job budget is exhausted. A new approved run is required.'
            }
            throw
        }
        $draft = Get-PrivateProposal $vault $run $services
        $submit = $Lease.submitPrivate
        $retained = & $submit $draft
        if ($retained -isnot [bool] -or !$retained) { throw 'Private proposal not retained' }
        # The builder does not learn a trial result. A separate protected
        # publisher owns any scoring, approval and recovery operation.
        if ($run.Mode -eq 'Trial') {
            return New-HostFailure $run.Id 5 'command.unresolved' 'Generation permanently closed.'
        }
        if ($null -eq $Lease.gate -or $null -eq $Lease.gate.approvals -or $null -eq $Lease.gate.current) {
            return New-HostFailure $run.Id 5 'review.missing' 'Current approvals for this exact subject are required.'
        }
        $ticket = Get-PublicationTicket $vault $run $services $Lease.gate
    } elseif ($modeNow -in 'Prepared','Installed') {
        if ($run.Mode -ne 'Ordinary') { throw 'Wrong publisher recovery channel' }
        $ticket = $vault.Prepared($run)
    } else { throw 'Unavailable publication' }
    $bundle = Complete-Publication $vault $ticket $services $Lease.gate
    @{format='trame.result/1';run=$run.Id;exit=0;value=$bundle.subject.manifest;diagnostics=@()}
}
function Invoke-ProtectedOperation([string[]] $Tokens,[byte[]] $Request,$Lease) {
    $execute = {
        param($operation)
        if ($operation.command -ceq 'build') { return Invoke-ProtectedBuild $operation $Lease }
        Invoke-ProtectedRead $operation $Lease
    }
    Invoke-HostService $Tokens $Request $execute
}
