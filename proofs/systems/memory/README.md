# Independent guarded-store obligation checker (development)

The checker was developed separately from the proof producer, without
its implementation or expected verdicts. Shared infrastructure and a shared
checkout mean this is not protected review, acceptance or release authority.

```text
systems_memory generate SOURCE CONTRACT PRODUCT OUTDIR JOB
systems_memory check SOURCE CONTRACT PRODUCT OUTDIR JOB DERIVATION
systems_memory controls
```

SOURCE is the exact authoritative standalone `!s1` original. The initial
profile accepts one acyclic pure-scalar/pointer/store function Buffer.put with
signature `[ptr u64 u8] -> [u16]`, bound to put_contract. It independently
interprets actual instructions, literals, bindings and edges, not a source hash
or template. Extra/cold functions, imports, loads, services, lifecycle effects,
recursive calls and loops refuse instead of disappearing from coverage.

CONTRACT is the existing **unchanged** compact public normative binding:
`progress/provisional/systems-ir/typed-02/work/fixtures/contract.trc`, exactly
351 bytes, SHA-256
`b8899b0d22a36c7a05cc2cde463f37915c0872cfccfc95aaf571d926e6d2da65`.
The caller selects its actual path; no cwd-relative repository input is read.
The registered trame.put-contract/1 admits every live initialized exclusively
granted 2048-byte buffer at offset zero, every u64 index and u8 byte. Below
2048: one byte store at i of x at tick5, return0 at tick6. Otherwise: no store,
return1 at tick3. The grant and all other state must be preserved.

JOB is mandatory in both modes. It is the authoritative regular trame.run/1
with exactly nine fields (no faults): format,args,objects,contracts,channels,
services,ports,schedule,fuel. Args are `[[0 1] [i 0] [x 0]]`. One ordinary,
alignment1 initial object supplies exactly2048 bytes and2048 marks all01.
One put_contract row binds the exact external CONTRACT identity/authority,
ptr/u64/u8→u16 signature, write-only effect mask2, empty TAKE/GIVE/ports.
Channels/services/ports/schedule are empty; fuel is6. No private flags,
implicit grant, invented region, dead/unknown object, partial root policy,
uninitialized byte or stale binding is accepted.

The stock run/1 root rule explicitly transfers full shares from the initial
external owner to the root frame despite empty TAKE/GIVE, then restores them
on return. Caller validation reconstructs these premises independently from
the actual job. The chosen i/x are **not** used to shrink the universal proof
domain. Concrete selected-job evidence and universal contract obligations are
separate.

PRODUCT is the complete systems/1 package (ten members plus manifest) built
with that exact JOB. Independent stock r_source_bound uses target systems/1,
original SOURCE, PRODUCT and explicit JOB. Every package member/manifest is
retained and identity/byte-revalidated. No candidate code is executed.
Explicit PRODUCT `-` means source-only under the validated caller/job contract,
with no packaged-target claim. A checked systems/1 representation/job is not a
native PE/application or physical-platform qualification.

## Artifacts and response

New OUTDIR contains exactly goals.trc, scope.trc and problem.trc. Generate
writes/readbacks all three. Check reconstructs from authoritative originals,
compares the complete exact inventory, requires safety/nonvacuity closure,
then calls unchanged stock r_verify_derivation and the installed profile's
duplicate-sequent guard (16384 nodes,8MiB canonical pool). Problem order binds SOURCE, CONTRACT, actual os_self
checker executable, JOB, installed memory semantics, generated scope, all
optional exact product members, and goals last; never derivation/verdict.
The immutable runtime Artifact record is reused without skipping fresh actual
image binding or any final exact byte/identity revalidation.

Normal stdout (one compact record):

```text
!1 (format trame.memory-result/1 operation generate status OPEN
 scope source-only released ~ problem ARTIFACT goals ARTIFACT
 scopeRecord ARTIFACT source ARTIFACT contract ARTIFACT checker ARTIFACT
 job ARTIFACT derivation ~)
```

Check success uses status CHECKED and exact derivation Artifact. Package scope
is systems/1. Artifact roles: problem/goals/scope/source/contract/checker-runtime/
job/derivation. Exit0 generation only means artifacts were emitted; no proof is
implied. Exit4 is invalid input/mismatched bytes/rejected evidence;5 is missing
proof/witness, unsupported feature, resource exhaustion or unresolved claim;
6 is I/O/identity/readback/flush failure. Failed outputs may remain. Exit7 is
only an independently replayed admitted original-source counterexample;
complete artifacts are written or compared first, status REFUTED is bound to
them. This refutes the scoped contract claim, never objective feasibility.

Scope records reconstructed sites/ranges, complete abstract leaves, witnesses,
actual caller storage/share/count facts, target-original binding status and any
counterexample. Target package-result checking is distinct from mathematical
obligations and concrete contractual effect/frame checking. Non-counterexample
failures use stderr:

```text
!1 (format trame.memory-result/1 released ~ status INVALID
 message '...' part 0 offset 0)
```

Unsupported/resource/internal uncertainty uses UNRESOLVED. Malformed proofs
and caller inputs never become REFUTED. No overwrites, installation, deletion,
network, native execution or external service occurs.

## Closure and evidence

Reuse unchanged arithmetic checker libraries by reference: obligations/
`numbers.trame inputs.trame goals.trame intervals.trame paths.trame`.
New group order: `affine.trame inputs.trame goals.trame paths.trame replay.trame
controls.trame main.trame`. The [host selection](../obligations/tools.trc)
excludes arithmetic main/controls/witnesses.
Full host/compiler/startup/OS and independent model assumptions
remain external prerequisites, not authenticated by a source digest alone.

21 authored controls cover the public original, inclusive/swapped guards,
wrong alias/byte/status, extra-store fuel uncertainty, unsupported free/load,
uninitialized/short/unknown-object/nonzero-base caller states, missing effects,
partial root permissions, wrong contract identity, forbidden faults field, and
stock-kernel Word8 data-map / Bool initialization-map lookup and frame proofs.
All freshly generated documents are parsed by the stock compact reader.

See the [abstraction and ledger argument](CONTRACT.md) and
[integrated checks](../README.md#development-evidence).
