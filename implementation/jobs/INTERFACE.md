# trame-jobs 0.1.0

Shared integration crate for chapter 17, independent of the session task graph.
Owner: sol-jobs. Compact migration contributor: sol-compact-jobs. Migration base:
`c380bec927b1f99f474cad9d7134ef336faf7b9b`. Dependencies are the production Rust
`trame-wire` and `trame-platform` 0.1.0 APIs, reopened for successor review.
The successor transport is governed by `progress/0001-compact.md`.
No JavaScript oracle imports.

`parse_job(frame)` and `parse_reply(frame, job)` retain the entire original frame
in `Parsed<T>`, including the prefix, compact header, escapes and legal whitespace.
Each frame has one unsigned little-endian u32 length, at most 4 MiB inclusive of
UTF-8 compact transport 1, and no bytes after the payload. The wire attachment parser supplies duplicate-key, scalar, numeric,
depth and UTF-8 checks. Jobs, budgets, references, bindings, replies and findings
are closed records. Nullable finding fields are required even when null. All
counter ranges, exact port inventories, identity matches and state dispositions
are checked. Binding array order is retained; fields need not be reordered.
Typed decoding must round-trip to the original parsed compact Value exactly. This
enforces objects at every record node, rejects Serde's positional-array form,
and rejects all omitted fields including nullable ones, without imposing key order.
The payload starts with exact `!1 ` and contains one named record. JSON and
unknown transport versions are rejected without importer, detection switch, repair
or fallback. `Error::Compact(compact::Error)` replaces `Error::Json`.
Consumers must regenerate references and approval identities for the changed bytes.

`SealedContext::new(job, snapshot, questions)` selects and copies only the exact
named job inputs. `input(port)` and `reference(port)` expose those named ports.
`related(reference)` resolves only verified history ancestors and authenticated
question references selected while sealing. `questions()` enumerates the latter.
History bytes and each objective's bytes are checked with the wire history and
objective APIs, including the exact current head. Supplemental snapshot entries
are never exposed. The trusted intake service must first authenticate the signed
history and supply its complete question references; this crate does not possess
the intake signature authority or invent that authentication. A raw Snapshot is
not proof that an objective was authenticated or its semantics aligned.
The supplied questions must exactly match all canonical, ancestry-scoped,
Intake-produced clarification references present in that authenticated workspace
snapshot. Omitting a question from the supplied list is rejected. The host must
provide the complete intake workspace snapshot rather than prefilter its grant.

`ModelAdapter::generate(job, context)` returns `Proposal { reply_frame,
artifacts: Vec<Output { port, bytes }> }`. It receives no store handle, path,
resolver, credentials, output namespace or mutable grant. A proposed reply must
bind every output to exactly one supplied byte vector with the matching digest
and count. Non-proposed replies must supply no output bytes and must have findings;
their witnesses must resolve in the sealed context. Findings do not establish
ambiguity, contradiction, impossibility, correctness or release authority.
An external protected evaluator must establish those claims.

The role-local port mapping is fixed:

| Role | Input rename | Output ports to platform slots | Reply slot |
| --- | --- | --- | --- |
| author | identity | contract → translation; clauses → author-clauses | author-reply |
| critic | identity | contract → independent; clauses → critic-clauses; challenges → challenge-log | critic-reply |
| builder | identity | program → source; derivations → derivations; tests → tests | builder-reply |
| challenger | candidate → source | challenges → challenge-results; tests → challenge-tests | challenger-reply |
| optimizer | unsupported by current platform capabilities | fail closed | fail closed |

Optimizer Job/Reply framing is recognized per chapter 17, but no optimizer store
capability exists in the accepted platform. This crate refuses optimizer dispatch
instead of granting a broader coordinator role or inventing output slots.

`Coordinator::open(accounting_run, Policy)` verifies the approved policy artifact's
bytes and coordinator provenance, then pins the full installed configuration in
the immutable `job.policy` slot. `Policy` pins model, adapter, verification-plan
identities, profile, finite attempt limits, per-job ceilings and aggregate budgets.
The caller supplies approved configuration, never a worker's purported policy.
The initial recommended translation/candidate settings are two/eight. Explicit
approved finite settings may differ. Attempt numbers start at one and increase
per role; builder and optimizer proposals share the candidate ceiling.

`dispatch(parsed_job, context, fresh_output_run, supervisor, adapter)` reserves
an authenticated immutable `attempt.jobs.N` slot with the exact original Job frame
before invoking the supervisor. The slot is both the fresh job identity reservation
and the full allocation charge. Every dispatch replays prior slots from durable
platform storage. Racing reservations have one winner; losers cannot dispatch.
Malformed replies, missing EOF, worker failures and crashes never refund an
allocation. Restart cannot reset attempts or budgets. Aggregate resource charging
conservatively sums every allocation, including memory allocations, rather than
refunding unused capacity. Zero tools/tokens prohibit their use. Zero wall time or
memory prohibits worker launch. Pre-dispatch configuration errors do not launch or
charge a worker.

The output Run must be freshly reserved by the trusted host, have ID `Job.job`,
and be distinct from the accounting run `Job.run`. Every role output/reply slot
must be absent. Workers never receive this Run. All bytes and mappings are checked
before output writes. Consumers must withhold the namespace until the final reply
slot is present. A storage failure can leave incomplete output slots; it cannot
create an `AcceptedReply`. Such a namespace is never reused.

The original reply frame and supplied output bytes, usage and supervision status
are retained in `job.result.N` before validation, including malformed answers.
Interrupted attempts can have a charge and no result and remain spent. Coordinator
slots are private storage objects, not chapter 17 wire records. The installed `job.policy`, receipt and supervisor-error
`job.result.N` records use canonical compact transport 1. Captured reply frame
byte arrays retain every original byte. A supervisor error
is retained as a compact error record. Host supervisors must retain any captured partial
stream/failure evidence separately if they cannot return a complete `Receipt`.

Successful dispatch returns an opaque, privately constructed `AcceptedReply`.
`reply()` provides its immutable parsed reply. The trusted coordinator selects
the winning attempt and supplies its final destination Workspace to consuming
`commit_to(workspace)`. Only the validated output bytes are copied, followed by
the exact original reply frame as the final seal. Diagnostic replies also commit
their reply seal. Destination grants enforce the final role and slot names. The
host must grant this promotion Workspace only for its selected attempt and keep
both it and the opaque result out of model code. This crate performs framing and
capability checks; downstream components still validate contract/program content.

## Required trusted host supervision

This crate implements a coordinator and durable ledger, not an operating-system
sandbox or a provider billing meter. No production Supervisor is bundled. Before
using an actual provider, the host must install and review a trusted Supervisor
that runs generation in a fresh restricted process/service per sealed job. An
in-process adapter implementation alone has ordinary process ambient authority
and does not meet isolation or blind-session requirements.

The supervisor must independently enforce hard wall deadlines including reply EOF,
close the request stream after one frame, limit record size before allocation,
reject extra replies/log bytes on the reply stream, kill and reap workers on
failure, prevent ambient file/network access and capability minting, meter input
and output tokens, count every attempted tool call including failures, enforce
peak memory across the process tree/service, and reserve the complete verification
budget before acceptance. Model identity, tool allowlists, prompt/settings/seeds,
provider relay and credential separation must match the pinned policy. Logs use a
separate retained channel. Credentials never enter model contexts or artifacts.

`Receipt` is a trusted host attestation, never a provider/model claim. `complete`
must be false if any resource enforcement or meter is absent or uncertain. The
coordinator requires complete supervision, closed request, EOF, successful process
exit, verification reservation, exact model/adapter identities and all five usage
values within allocation. It also checks local elapsed time using full Duration
precision, with no truncation to integer milliseconds. The trait cannot
interrupt an untrusted blocking function by itself; that guarantee belongs to the
separate trusted supervisor. Failures withhold AcceptedReply and final promotion.

No live model invocation, authenticated unseen trial, independent blind review,
publication, physical performance measurement or release claim is made here.

## Validation

Rust/Cargo 1.98.1 on Windows, with `CARGO_BUILD_JOBS=3`. The 19 integration tests and one deadline unit test cover positive framing and
role/state handling, exact retained bytes, closed transport and Unicode failures,
port/ref tampering, no ambient context, ancestry/question resolution, opaque
promotion, incomplete supervision, memory/tool/EOF failures, zero resources,
authenticated SQLite reopen, interrupted charges, budget nonreset and competing
reservations. No image tests or actual provider calls are used.
They also reject positional arrays at every Job/Reply record node, omitted
nullable fields, an omitted granted question, and a one-nanosecond deadline overrun.
Compact regressions exercise every truncated Job/Reply prefix; accept an exact
4 MiB valid payload while rejecting 4 MiB + 1; reject nested decoded duplicate
keys, invalid UTF-8/scalars/escapes, malformed numbers, unknown headers, comments,
commas, trailing data and historical syntax; and verify exact alternate spelling
retention in charges, replies and compact audit records. Supervisor errors retain
a compact audit record and never refund the durable charge.

```
cargo fmt --manifest-path implementation/jobs/Cargo.toml -- --check
cargo test --locked --offline --manifest-path implementation/jobs/Cargo.toml --target-dir .trame-build/jobs
cargo test --locked --offline --release --manifest-path implementation/jobs/Cargo.toml --target-dir .trame-build/jobs
cargo clippy --locked --offline --manifest-path implementation/jobs/Cargo.toml --target-dir .trame-build/jobs --all-targets -- -D warnings
```

The lead owns integration, independent review, final retention/cleanup, commits
and session graph changes. Build outputs remain in the explicitly assigned
`.trame-build/jobs` directory for the lead's retention process.
