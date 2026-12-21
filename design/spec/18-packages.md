# 18. Packages, retries and publication

The unit of approval is a program revision under a named model, input domain and target. The unit of publication is a complete immutable package. An agent work order, test runner or file extension cannot approve either. This chapter specifies the common outer package. Profile-specific request and verdict records retain their own tags and stricter rules.

## Commands and entry points

```sh
tramec build OBJECTIVE --profile UM16 --out DIR
tramec build OBJECTIVE --profile UM16 --target TARGET --out DIR
tramec build OBJECTIVE --profile UM-S --target TARGET --out DIR
tramec build OBJECTIVE --target web-um16 --out DIR
tramec build OBJECTIVE --target web --out DIR
tramec analyze RUN --scope SCOPE --out REPORT
tramec replay PACKAGE
tramec run PACKAGE K
tramec explain RUN
```

These are production interfaces to implement. OBJECTIVE is an intake reference or a local document handed to authenticated intake. The bytes alone cannot imply origin. For a build from a fixed source, also supply `--source SOURCE`. Hold the pinned source immutable and bind the independently reviewed contract to the objective. A pre-supplied solution is ineligible for the autonomous demonstration. With no source the system synthesizes one. A fixed source that cannot be checked produces a diagnostic. Preserve the requested target. Do not silently downgrade an application to a function.

A build has one profile and one concrete target per request. A multi-target claim binds all constituent requests to the same frozen source revision and observation contract. Each is checked independently. The aggregate may be approved only when every required constituent passes and relational obligations close. Report remaining target failures individually. A successful individual release still has only its named scope.

Use chapter 07 exit codes on all commands. Emit a single UTF-8 JSON result record on standard output. Put operational logs on a separate channel. The closed record fields are `format` = `trame.result/1`, `run` ID, `exit` number, `value` and `diagnostics` array of [Findings](17-generation.md). Use a new local invocation ID for invalid input before intake. An unsuccessful command has null value and nonempty diagnostics. On success use an empty diagnostic array. Build returns the package manifest Artifact, replay the recomputed verdict Artifact, run on UM16 an object with `result` triple and `ticks` integer, analyze the report Artifact and explain a scoped report Artifact. Untrusted traces and private outputs remain in the store. A valid run command with a contract-defined application error still succeeds as an invocation. For UM16 parse K as a complete unsigned decimal token with no whitespace, exponent or extra leading zero, in 0..65535. Other profiles require their own checked runner. A missing runner returns unresolved.

## Immutable closure

Use the [transport rules](07-protocol.md). Each package directory has `manifest.json` and `objects/`. Store each uncompressed immutable blob once at `objects/DIGEST` where DIGEST is its lowercase SHA-256. Require regular files, no symbolic links, duplicate paths, unlisted data, alternate payloads, executable discovery by path or self-reference. The manifest is a closed object.

| Field | Type and invariant |
|---|---|
| format | `trame.package/1` |
| run | Immutable run ID from the bound request |
| profile | One of `um16`, `target`, `web-um16`, `web-app`, `specialized` |
| request, verdict, subject | Three Artifact references. Subject is the exact executable or bundle descriptor that the eligible verdict names. |
| policy | Artifact binding the approved model versions, independent roles, disposition and deployment limits |
| admission | Artifact of a protected admission record binding the preceding fields, scope and approvals. No reference back to the manifest. |
| objects | Array of pairs [digest, byte count], unique and strictly ascending by digest. Each count is a nonnegative integer at most 2147483647. |

Resolve each Artifact by its actual role and context. Multiple roles may bind the same bytes. Independently traverse the approved format of every attachment to derive the exact set of object digests and lengths. Check for cycles, missing or surplus objects, conflicting references, extra bytes, unknown roles and unverifiable authorities. Record the manifest identity in a protected publication log outside the package. A self-consistent set of digests establishes byte identity only. Authenticate the admissions, authority policy, model versions and current checker through a separately installed trust configuration. If external authority records are unavailable, a factual inspection may still be useful, but a release replay is unresolved.

The admission record has exactly `format` = `trame.admission/1`, `run`, `profile`, `request`, `verdict`, `subject`, `policy` as above, `provenance` Ref for authenticated intake and independent approvals, `replay` Ref, `mode` either ordinary or trial, and `trial` Ref for a trial or null for ordinary. Authorize the mode only through frozen policy. A trial record includes redacted commitments for the independent score and two stop controls. The answer key stays isolated. A public example has no admission record. Never embed raw credentials or unrelated private data in a package. Where a protected evidence store is required, construct the replay package only inside that authorization boundary. Distribution of a payload alone does not grant portable offline certification.

| Profile | Decoder and subject |
|---|---|
| um16 | [Chapter 07](07-protocol.md) six legacy record types. Require a raw UM16 binary and all applicable stage streams. See the [public negative example](16-m1-exchange.md). |
| target | [Chapter 15](15-lowering.md) subject and target model. A UM-S source also binds [chapter 13](13-systems-format.md), proof problem, derivation and environment. |
| web-um16 and web-app | [Chapter 14](14-web-format.md) request and verdict. Use the bundle Artifact in both cases. A W1 bundle contains the exact single module. The profile tags inside these requests are web-um16/1 and web-app/1 respectively. |
| specialized | The additional composition decision below. Never substitute a private residual worker for the general subject. |

### External data composition

`analyze` consumes the [scope companion](../interfaces/scope.schema.json) and creates a report only. Preserve the [three modes](10-external-inputs.md). A production variant is a fresh request `trame.specialization/1` with exactly these additional bindings beyond its format tag.

- `run` is a new ID. `baseRequest`, `baseVerdict`, `scope`, `composition`, `enforcement`, `model`, `policy`, `maps`, `ledgers`, `subject` and `cost` are Artifact references. Base profiles must be ordinary approved profiles. Resolve the scope run against the base. Verify the base independently. Bind the actual composite, including its launcher, adapters and executable dependencies.
- `mode` is batch or guarded. `routes` is a nonempty ordered array of closed objects with `domain`, `target`, `proof` and `coverage` Artifact references. Derive the reachable input sets from the actual launcher and dispatch. Check that they agree exactly with declared domains. Require complete disjoint routing, effect ordering, correct handoff and a witness for each retained route. Refuse an ordinary worker that can be invoked around enforcement.
- For a batch, require proven closure of the captured sequence, multiplicity, order and private entry path. For a guard, preserve the complete general domain and checked fallback. Rebuild stale captures. If specialization adds no useful variant, keep the direct implementation. The scope companion alone cannot authorize an edit.
- The closed result has `format` = `trame.specialization-verdict/1`, `request` and `checker` Refs, `status` from chapter 07, `diagnostics` Findings, `ledgers` Ref and `released` equal to the exact composed subject only if eligible, otherwise null. Verify a separate proof and concrete coverage for each route. First enable only the finite UM16 composition model. Unsupported effects keep the request unresolved.

## Commit protocol

1. **Reserve.** Allocate a unique private attempt and a new destination. Register the source, objective and revision, challenge mode, intended target and policy under a fixed parent. The builder cannot acquire publication credentials.
2. **Prepare.** In a private directory on the destination volume, seal executable bytes, dependencies, checker inputs and traces. Evaluate all applicable ledgers and replay them independently. A checker verdict is eligible only with complete valid evidence, no diagnostics and the exact subject. The `released` field in such a verdict identifies a proposed subject. No file becomes visible at this step.
3. **Score a trial privately.** Use the protected replay core on the staged proposal. The independent scorer compares it against its withheld expectations. Both mandatory stop controls must pass. A discrepancy invalidates this trial and quarantines the candidate. Give the builder no scoring feedback for repair. An ordinary run never impersonates a trial. The trial flag is immutable.
4. **Admit.** Resolve the approval references, create the admission record and assemble the complete manifest privately. Recheck the closure, roles, current revision, policy and epoch immediately before commit. Durable storage must protect the staged files from concurrent substitution. A cancellation or invalidation before the commit wins. A denied attempt never writes a runnable public file.
5. **Publish locally.** Under an exclusive destination reservation, commit one complete immutable package through an atomic no-replace installation on the same volume or an equivalent transactional store. This installation is the visibility point. Keep a recoverable record of the prepared manifest before installation. If the host cannot provide these semantics, keep the attempt private and report the unsupported host. Existing destinations are never silently replaced.
6. **Recover.** Reconcile a lost acknowledgement by reading the reserved destination and checking its entire manifest against the durable prepared identity. Exactly matching installation recovers the prior result idempotently. No installation permits a fresh final check. A conflicting installation or partial storage error blocks use and prompts diagnosis. A cancellation after visibility is a separate withdrawal event. Keep history and invalidate future use under withdrawn policy.
7. **Replay.** An offline verifier uses its approved local trust roots and the package objects. It recomputes the original checks, reconstructs the scoped decision and checks the admission. It never trusts a bare flag in a manifest. Run only the verified object handle, immutable mapping or exact copy whose identity was checked. Reject time-of-check to time-of-use substitution. Browser delivery applies the same rule to the entire bundle.

[Test the decision model](../tools/test-publication.mjs) with synthetic controls. The model tests eligibility, disagreement, conflicting destinations and interruption recovery. File-system durability and actor isolation require separate production tests.

## Evolving the compiler

Rust is the bootstrap choice for the production compiler and initial independent checker. The Node tools are executable design oracles. They are never dependencies of a certified binary. Keep the candidate compiler outside the trust boundary by independently checking every product. A compiler defect can still prevent progress or select a bad formalization. Verification is always relative to the reviewed contract and trusted model.

Once UM-S supports bounded buffers, parsing, explicit file services, allocation failure and the necessary target runtime, implement a deterministic compiler core in Trame. Begin with the UM16 encoder. Compare the Rust implementation and the new implementation on positive and negative inputs. Use independent proof of refinement or replay per translation. Then rebuild the same frozen Trame compiler source with the bootstrap and with its output. Check each generation against the source, normalize only explicitly irrelevant fields and diagnose every discrepancy. Equal consecutive binaries demonstrate reproducibility for those builds. They cannot establish semantic correctness alone.

Keep a second independently implemented checker and an auditable bootstrap path. A compiler never attests to its own correctness solely by rebuilding itself. Report self-hosting, verification of individual translations, compiler correctness over a defined source class and elimination of bootstrap dependencies as separate results. Nothing in that research path changes the first autonomy milestone.
