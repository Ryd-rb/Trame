# Independent arithmetic obligation checker (development)

The checker was developed separately from the proof producer, without
its implementation or expected verdicts. Shared infrastructure and a shared
checkout mean this is not protected review, acceptance or release authority.

## Interface

```text
systems_obligations generate SOURCE CONTRACT PRODUCT OUTDIR
systems_obligations check SOURCE CONTRACT PRODUCT OUTDIR DERIVATION
systems_obligations controls
```

SOURCE is the exact authoritative single `!s1` file, not a package copy or a
source manifest. CONTRACT is an independently selected `!1` record:

```text
!1 (format trame.arithmetic/1 functions [
 [helper helper_contract [['0' '100']] [['0' '101']]]
 [main main_contract [] [~]]
])
```

Rows cover **all functions in source order**, including cold functions.
Signatures and declared contract names must match the typed source. Each
parameter/result has `~` (the complete declared type) or two inclusive,
canonical decimal **Strings**. Empty or out-of-type ranges are invalid. Bool
uses 0..1. No implicit default contracts, external imports or extra fields.

PRODUCT is a complete `windows-x64` package from the ordinary native build.
The real root must take no arguments. The independent stock `r_source_bound`
checks the exact original/target correspondence; candidate native code is not
executed. All ten package members and its manifest are retained and bound.
The explicit token `-` instead requests **source-only** mathematical checking,
allowing a typed root; it makes no native/PE or application claim.

OUTDIR must be new for generate. The complete generated inventory is exactly:

* `goals.trc`: ordered `[id,sequent]` pairs compatible with stock
  `trame.derivation/1`;
* `scope.trc`: site/abstract-range ledger, complete path traces and independent
  concrete witnesses, scope/limitation flags, and any validated counterexample;
* `problem.trc`: ordered Artifact references to source, contract, actual checker
  executable, installed semantics/profile, scope, complete optional target,
  and **goals last**. Derivation/verdict/container identities are excluded.

Check starts from authoritative inputs, decodes and reconstructs everything
again, compares all three files exactly, requires safety/nonvacuity closure,
then calls unchanged stock `r_verify_derivation`. It checks/revalidates all
inputs and outputs again before returning. It never trusts a candidate's goal
inventory, inferred verdict, certificate transition model or counterexample.
A missing derivation, including explicit `-`, is unresolved.

No cwd-relative source/tool files are opened. Actual image path comes from
`os_self`, not spoofable argv[0]. The immutable checker-runtime Artifact is serialized once per process and its
exact record bytes are reused in problem and reply. Fresh actual-image capture,
identity checks and exact retained-byte revalidation (including after proof
checking) are unchanged; control-only state stubs need no runtime cache.

The externally authenticated full host source
packet, actual startup/compiler bytes and ordinary host primitives remain
prerequisites: source hashes do not independently authenticate the emitter.

## Results

Normal stdout is one compact record:

```text
!1 (format trame.arithmetic-result/1 operation generate
 status OPEN scope source-only released ~
 problem ARTIFACT goals ARTIFACT scopeRecord ARTIFACT
 source ARTIFACT contract ARTIFACT checker ARTIFACT derivation ~)
```

Successful check uses `operation check`, `status CHECKED` and an exact
`derivation` Artifact. Optional native scope is `windows-x64`. Artifact role
names are problem/goals/scope/source/contract/checker-runtime/derivation.
Generate exit 0 only means artifacts were generated, never that a proof exists.
Status CHECKED is scoped mathematical/development checking, not publication.

| Exit | Meaning |
|---|---|
| 0 | Generation, successful complete check, or successful controls command |
| 4 | Invalid input, regenerated-byte mismatch or rejected evidence |
| 5 | Unsupported feature, possible abstract fault, missing proof/witness, resource exhaustion or internal uncertainty |
| 6 | I/O/identity/readback/flush failure; partial new outputs may remain |
| 7 | Actual validated original-source counterexample, never a proof-search guess |

Exit 7 emits the same bound result record with `status REFUTED`. Generate first
writes/readbacks all three artifacts; check compares the freshly regenerated
three. `scope.trc` retains reason, root function, fault, completed tick, original
site word, current function/opcode, admitted typed root input, observed argument
or return tuple and root transfer trace. This refutes the scoped safety/contract
claim, **not** the human objective's feasibility. Candidate/native execution is
not used as an oracle. Remaining failures emit one stderr record:

```text
!1 (format trame.arithmetic-result/1 released ~ status INVALID
 message '...' part 0 offset 0)
```

Unsupported/resource/internal uncertainty uses `status UNRESOLVED`. No output
is installed, overwritten or deleted. Failed creation is not success.

## Source group and verification

Ordered `.trame` files: numbers, inputs, goals, intervals, paths, witnesses,
controls, main. The [manifest](tools.trc) selects the standalone host from
stock verify groups (without observe), plus host environment for `os_self`.
The implementation uses only independent recovery typed source, arithmetic,
VM, package and proof interfaces. No trusted kernel rule was added. Boolean-true roots for total operations,
select/call transfers and empty returns are explicit event/coverage markers,
not kernel proofs of general transition semantics; those semantics are the
installed independently checked rules documented in CONTRACT.md.

`controls` contains 49 authored controls: every integer width, guarded helper,
four signed product corners, u64→i128 widening, simultaneous transfer,
checked overflow, cold division-by-zero, invalid shift, MIN/-1 remainder,
return-contract failure, dead branch refusal, cross-block predicate provenance,
wrapping, checked casts, divisor/shift bounds, select, le/eq branches, call precondition, loop/missing-contract refusal, tagged uncertainty and stock
proof acceptance/rejection (missing root, false claim, unused node, wrong context).

See [integrated checks](../README.md#development-evidence) and
[trusted semantics](CONTRACT.md). Arithmetic alone does not establish
memory, resource or loop contracts.

The application checker additionally rejects duplicate canonical proof
sequents after successful stock checking (16,384 nodes, 8 MiB canonical pool).
This is evidence canonicality: reachable duplicate proofs remain logically valid
in the unchanged stock protocol, but are invalid evidence for these profiles.

## Opt-in successor

The separately versioned [affine/known-bit profile](AFFINE.md) accepts
`trame.arithmetic/2` with exact original-input affine results. It retains the
same generate/check arguments and result envelope; `controls2` exercises its
independent checker controls. The original `/1` profile and `controls` remain
unchanged. See that profile for its trusted lemmas, limits and independent-admission boundaries.

## Exact checked-arithmetic elision

The opt-in [elision profile](ELISION.md) verifies one exact all-site checked-to-
wrapping source correspondence plus both original-bound Windows packages.
`elide-generate`, `elide-check` and `elide-controls` do not alter the established
arithmetic schemas, run the target, generate an optimizer result or grant
release authority. See that profile for the modulo-law TCB and full-original
proof, stability, coverage and native-package requirements.
