# Private host boundary

The service modules implement the protected client boundary in the
[structured Trame host profile](PROFILE.md). Ordinary application compilation
and execution do not load these services.
Only a protected host may install service paths, verifier identities,
vault keys, an authenticated registry or a policy lease. Nothing in this
directory provisions actors, sends prompts, reconfigures a machine or
creates a release service. Use development controls on synthetic data.

## Storage

[vault.trame](vault.trame) uses the system SQLite interface on Windows x64.
The storage API preserves the four strict tables, field lengths, actor
numbers, write-once slots and selection seal of `trame.vault/1`. Its Windows SQLite installation must support strict tables. Calls use a private
[connection](https://www.sqlite.org/c3ref/open.html),
[bound values](https://www.sqlite.org/c3ref/bind_blob.html) and
[full synchronization](https://www.sqlite.org/pragma.html#pragma_synchronous).
A private local directory, database, external random 32-byte key and
outside protection against rollback are host responsibilities.

The storage control leaves a separate synthetic `format.db` for reader
compatibility. It uses public bytes 0 through 31, the maximum u32 epoch,
and fourteen synthetic objects. The selection is prepared, never installed.
Only the test executable creates this vector. Never use its key or contents
in a protected workspace.

Call `v_open` with the fresh flag to create a database exclusively or
without it to authenticate an existing database. `v_reserve` binds a run
and destination once. Use `v_grant` only after actor authentication.
Give the adapter approved byte copies. Keep the vault, workspace, secret,
ticket, privileged callbacks and active session private. `v_prepare`
freezes selected objects. The host retains its exact ticket outside the
package. `v_commit` invokes the installed publication gate on the checked
immutable view inside the transaction. The gate must not reenter the
vault. The caller holds the trusted policy lease throughout the call.
A negative decision rolls back the transaction. `v_recover` handles a lost
acknowledgement. `v_cancel` withdraws visibility and retains evidence.
Every read or execution still requires current authority and replay.

## Technical assembly

`records.trame` binds compact records to typed host fields without
normalizing original subjects. `charges.trame` charges before dispatch,
retains receipts before reply checks and separates worker namespaces.
A trusted supervisor enforces resource limits, isolation, exit and EOF.
There is no default model, network connection or implicit retry.

`evidence.trame` uses the pinned launcher to invoke Trame, pair, inventory,
adversary and closure tools. `package.trame` assembles an in-memory proposal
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
For the developer interoperability control only, `--signature-library`
selects an installed library at Prepare. The default development location
is the Git for Windows distribution's libcrypto DLL. That local binding
has no operational authority. The [public control](controls.trame)
uses [RFC 8032 section 7.1](https://www.rfc-editor.org/rfc/rfc8032#section-7.1).
No DLL is shipped with the compiler.

## Human and model records

`intake.trame` binds ordered human revisions to the authenticated registry,
run, mode, epoch, pending question and contract change. It keeps human
input outside worker grants until authenticated. The separate adapters
in `readings.trame` construct author and critic prompts from the fixed
`readings.trc` templates and admitted inputs. They bind completion bytes,
grounded source spans, challenges, role transcripts and the exact pair
result before verifying an external meaning signature.

The protected host supplies the intake and review keys and the isolated
supervisor. Private exercise fixtures cannot establish human approval,
independent sessions, a live trial or publication authority.

## Charged selection and restart

`search.trame` accepts a trusted supervisor and installed compiler programs.
It reserves each attempt before invoking the supervisor, enforces both
per-job and cumulative limits, and records the exact reply and candidate
assessment. A fixed source requires an ordinary run with no alternative.
Direct and partition proposals are reconstructed by Trame. Prompt attempts
also require the sealed role-local prompt and completion. A selection and
the next reservation contend for the same immutable action slot.

On replay, `s_generation` reconstructs the distinct reading charges,
each proposal and the chosen reply, including failures and their order.
The generation log binds the adapter model separately from the machine
specification in the technical package. A restart cannot replenish the
allowance. Exhaustion retains the outstanding obligation in the vault.
The [private exercise](../verify/closure.trame) uses deliberately invalid
attestations and a disposable database. It cannot confer release authority.

## Protected command service

`commands.trame` exposes the typed `s_protected` entry for an
installed service. It accepts OS arguments, a bounded private invocation
record and a trusted lease. Keep the original argument labels. The service
must independently bind the exact labels to authenticated grants, reserve
the run and freeze the signed intake and policy before calling this entry.
An invocation nonce only correlates the private reply. No client command
selects a service, trust root or worker. The public installation has no
such service. Unsupported target and scope obligations remain unresolved.

`publication.trame` takes the immutable registry snapshot and current head,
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

## Supplying the host

Compile the `service` and `channels` groups in [tools.trc](tools.trc)
with the protected installation's own Trame entry. The `channel_cases`
target lists the dependency groups for that combination. Exclude its
test entry and all development controls. No operational entry or
credential is part of the public distribution. Only the installed
host constructs a lease. Its typed fields use opaque vault handles,
literal labels, role bytes, trusted policy objects and a frozen registry
snapshot. Call `s_protected` with the token vector, original request
bytes and that lease. Its pair holds the exit status and response bytes.

The operator binds each supervising program by absolute executable,
independent SHA-256, dedicated private directory, allowed operations
and deadline using `s_endpoint`. Install separate grants for supervision,
current authority, proposal retention, explanation retention, scoring
and receipt retention. The service never obtains a program, grant or
directory from a worker. The operator owns isolation of the supervisor
and its workers, resource limits, access to the private directory,
protection against replacement and the lifetime of retained material.

Each supervisor receives the operation and a fresh nonce in a new
directory. Read `request` and create `reply` with `s_received` and
`s_send_files` in [channels.trame](channels.trame). Both directories
contain a canonical `bindings.trc` giving format, operation, nonce and
ordered object pins, plus the corresponding raw bytes in `objects`
named by zero-based eight-digit ordinal. Use formats
`trame.private-request/1` and `trame.private-reply/1`. The process
must exit successfully with empty standard output and error. The
caller checks both directories after the job ends.

| Operation | Input | Reply |
|---|---|---|
| `current` | Run identity | Canonical boolean `current` |
| `reading`, `prompt` | Framed request, sealed role inputs and prompt supplement | Canonical receipt and original completion |
| `direct`, `partition`, `fixed` | Framed request and sealed builder inputs, with supplement for fixed source | Canonical receipt |
| `score` | Eleven authorized scorer objects | Private trial record |
| `receipt` | Exact trial bytes | Canonical boolean `retained` |
| `proposal` | Private role bytes plus proposal head and admission | Canonical boolean `retained` |
| `report` | Exact explanation bytes | Canonical report pin in `binding` |

A separate development program, `service_cases`, links the synthetic
responders in [service.trame](../verify/service.trame). Those responders
cannot handle submission, reporting or release. Its invalid signatures
must fail. The independent approval verifier and the publisher must
both check the same complete package and current state.
