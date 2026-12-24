# Private host boundary

These modules are the service side of the protected client. No module
here is linked to a Trame program or required by the local compiler.
Only a protected host may install service paths, verifier identities,
vault keys, an authenticated registry or a policy lease. Nothing in this
directory provisions actors, sends prompts, reconfigures a machine or
creates a release service. Use development controls on synthetic data.

## Storage

The host loads its reviewed `Vault.cs` assembly on Windows x64 with
PowerShell 7.5. The [development verifier](../../tools/Verify-SelfHost.ps1)
builds it separately in Prepare and checks its SHA-256 on load. The
storage API preserves the four strict tables, field lengths, actor
numbers, write-once slots and selection seal of `trame.vault/1`. Its
[Windows SQLite](https://learn.microsoft.com/en-us/dotnet/standard/data/sqlite/custom-versions)
installation must support strict tables. Host inputs include the system
SQLite library, PowerShell and .NET. Calls use a private [connection](https://www.sqlite.org/c3ref/open.html),
[bound values](https://www.sqlite.org/c3ref/bind_blob.html) and
[full synchronization](https://www.sqlite.org/pragma.html#pragma_synchronous).
A private local directory, database, external random 32-byte key and
outside protection against rollback are host responsibilities.

`Vault.Create` exclusively creates the file. `Open` authenticates it.
`Reserve` binds a run and destination once. Use `Grant` only after actor
authentication. Give an adapter approved byte copies, never the vault,
workspace, secret, ticket, privileged callback or an in-process session.
`Prepare` freezes selected objects. The host retains its exact ticket
outside the package. `Commit` invokes the installed publication gate on
the checked immutable view inside the transaction. It must not reenter
the vault. The caller holds the trusted policy lease throughout the call.
A negative decision rolls back the transaction. `Recover` handles a lost
acknowledgement. `Cancel` withdraws visibility and retains evidence.
Every read or execution still requires current authority and replay.

## Technical assembly

`records.ps1` binds compact records to typed host fields without
normalizing original subjects. `jobs.ps1` charges before dispatch,
retains receipts before reply checks and separates worker namespaces.
A trusted supervisor enforces resource limits, isolation, exit and EOF.
There is no default model, network connection or implicit retry.

`evidence.ps1` uses the pinned launcher to invoke Trame, pair, inventory,
adversary and closure tools. `package.ps1` assembles an in-memory proposal
and a private content-addressed transport. Technical inspection always
leaves the release field null. Human provenance, full charged history,
protected trial outcome where required and all current approvals must
be authenticated separately before any publication decision.

## Detached verification

The trusted host supplies an absolute path and an independently installed
SHA-256 for its OpenSSL 3 library. The adapter verifies Ed25519 signatures
with the [one-shot EVP API](https://docs.openssl.org/3.5/man7/EVP_SIGNATURE-ED25519/)
in a separate library context. It has no signing interface. No package
or run record selects that library or a trust root. The environment
must protect the loaded library, its dependencies and their directories.
For the developer interoperability control only, `-SignatureLibrary`
selects an installed library at Prepare. The default development location
is the Git for Windows distribution's libcrypto DLL. That local binding
has no operational authority. The [public control](../verify/storage.ps1)
uses [RFC 8032 section 7.1](https://www.rfc-editor.org/rfc/rfc8032#section-7.1).
No DLL is shipped with the compiler.

## Human and model records

`intake.ps1` binds ordered human revisions to the authenticated registry,
run, mode, epoch, pending question and contract change. It keeps human
input outside worker grants until authenticated. The separate adapters
in `readings.ps1` construct author and critic prompts from the fixed
`readings.trc` templates and admitted inputs. They bind completion bytes,
grounded source spans, challenges, role transcripts and the exact pair
result before verifying an external meaning signature.

The protected host supplies the intake and review keys and the isolated
supervisor. Private exercise fixtures cannot establish human approval,
independent sessions, a live trial or publication authority.

## Charged selection and restart

`search.ps1` accepts a trusted supervisor and installed compiler callbacks.
It reserves each attempt before invoking the supervisor, enforces both
per-job and cumulative limits, and records the exact reply and candidate
assessment. A fixed source requires an ordinary run with no alternative.
Direct and partition proposals are reconstructed by Trame. Prompt attempts
also require the sealed role-local prompt and completion. A selection and
the next reservation contend for the same immutable action slot.

On replay, `Get-GenerationLog` reconstructs the distinct reading charges,
each proposal and the chosen reply, including failures and their order.
The generation log binds the adapter model separately from the machine
specification in the technical package. A restart cannot replenish the
allowance. Exhaustion retains the outstanding obligation in the vault.
The [private exercise](../verify/closure.ps1) uses deliberately invalid
attestations and a disposable database. It cannot confer release authority.

## Protected command service

`commands.ps1` exposes the typed `Invoke-ProtectedOperation` entry for an
installed service. It accepts OS arguments, a bounded private invocation
record and a trusted lease. Keep the original argument labels. The service
must independently bind the exact labels to authenticated grants, reserve
the run and freeze the signed intake and policy before calling this entry.
An invocation nonce only correlates the private reply. No client command
selects a service, trust root or worker. The public installation has no
such service. Unsupported target and scope obligations remain unresolved.

`publication.ps1` takes the immutable registry snapshot and current head,
verified authority configuration and external signatures from the lease.
Every claimed approval must cover that exact subject and authority domain.
The host also requires a fresh independent approval check. Keep these
trust roots and the active installation pinned across the visibility
transaction. The protected reader repeats replay and current approval
validation for every read. A run response uses the row just executed by
the binary replay and independently compared on the entire domain.
Explanations retain the report in the host and return its identity only.

A private trial reserves one scoring attempt before contacting the isolated
evaluator. The separate evidence sink retains the receipt before it can
be admitted. Generation closes permanently at reservation. Any error
quarantines the trial. A lost acknowledgement permits publication recovery
only, using the existing immutable selection and original private receipt.
The host boundary contains no operational lease, signer, scoring service
or hidden inputs. All storage and scoring exercises use disposable data.
