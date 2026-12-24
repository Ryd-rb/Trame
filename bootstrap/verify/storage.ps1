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
