# 16. A complete M1 exchange with a required refusal

The public split fixture exercises all six [chapter 07](07-protocol.md) wire records. **Success for this test means the program passes its numerical checks and publication is refused.** No authenticated human intake, isolated critic or independent release checker participated. It cannot count toward [the autonomy trial](01-intent-and-ai.md).

## Reproduce the exchange

Use Node.js 24 from the design directory. The first command checks the complete fixture in memory. The second additionally materializes all 30 roles as raw files in a new directory beside the design, using a distinct filename for each exact role name.

```sh
node tools/test-exchange.mjs
node tools/test-exchange.mjs --export ../split-exchange
```

Choose a fresh output directory with an existing parent outside the frozen design. The export is public test data. Never load a tool merely because its bytes were included as an artifact. Implementations resolve a checker independently from a trusted local registry.

Use the exported role named `verdict` as a root, then follow its Artifact values in a local role map. Compare the digest and byte length of every object before parsing or using it. The worked files deliberately keep their original whitespace. Hash the exact bytes including the final LF in the sample JSON. The fixture reader enforces this spelling to detect drift. A production receiver accepts every legal spelling under chapter 07, preserves original bytes and validates duplicate keys before object construction.

## Walk through the messages

| Record | Fixed input | Mandatory check |
|---|---|---|
| Objective | [objective.json](../examples/split/objective.json) | `split-v1` is the example root. [history.json](../examples/exchange/history.json) contains exactly its reference. |
| Contract | [contract.json](../examples/split/contract.json) | Every input is admissible, there are three ordered outputs, no effects and a bound of 16 logical ticks. |
| Program | [split.trame](../examples/split/split.trame) | The first four stage roles carry these same 456 bytes. The final virtual machine image uses [chapter 02](02-um16.md) encoding. |
| Review | [review.json](../examples/exchange/review.json) | Check numeric equality against [the alternative expression](../examples/exchange/independent.json) and resolve all [challenge entries](../examples/exchange/challenge-log.json). |
| Request | [request.json](../examples/exchange/request.json) | Pin the model, tool identities, all seven ordered dispositions, immutable inputs and evidence for this attempt. |
| Verdict | [verdict.json](../examples/exchange/verdict.json) | Recompute five StageResults. Confirm `reject`, diagnostics `intent.example` and `review.missing`, and `released = null`. |

For this example, claim strings are JSON Pointers into the Contract. The five half-open byte ranges in the decoded 200-byte objective are [0,36), [37,102), [103,127), [128,168) and [169,200). Intervening single spaces are separators. The second and third clauses each govern all three components. The alternative tests `2048 < k` first and swaps the arms. At 2048 its third component computes (2047 − 2048) + 1 in the integers. Thus a checker that rejects a negative intermediate would reject a legitimate expression. Also check the success sum identity and ordered values, the failure triple, declared timing, effects and domain.

The Review field `independent` labels the expected input port for an alternative contract. Both texts are public here. The `aligned` value exercises the successful mathematical comparison path. Neither field proves isolation. The fixture evaluator continues through replay to exercise the other checks. A production coordinator must enforce authentication and isolation before real synthesis. It can stop much earlier on these inputs.

## Evidence and executable data

- [Tools](../examples/exchange/tools.json) bind three local test files in the compiler, runner and checker slots. They are [the UM16 oracle](../tools/um16.mjs), [the stream summary generator](../tools/replay-example.mjs) and [the exchange test](../tools/test-exchange.mjs). Shared evaluator code is intentional for the regression. Production paths require separate implementations.
- [Generator](../examples/exchange/generator.json), [environment](../examples/exchange/environment.json), [policy](../examples/exchange/policy.json) and [generation log](../examples/exchange/generation-log.json) record one public import with zero generation calls and no authenticated actors. These attachments describe only fixture replay. They make no provenance claims about how the source was originally written.
- [Challenge results](../examples/exchange/challenge-results.json) bind the [six mutations](../fixtures/mutations.json). Each rejected pair contains the variant ID and its first incorrect input. The sixth changes reachability while preserving results and ticks. Reject its missing nonzero outcome at PC 4.
- [Test plan](../examples/exchange/test-plan.json) covers the ascending domain with stride one, five active stage subjects and two explicit scope exclusions. The public UM16 target has no delivered circuit or fault input. These exclusions are valid only in that profile.

The ZIP avoids storing six redundant generated blobs. The `binary` role is the 40-byte image encoded from the source and cross-checked against the hexadecimal bytes in [expected.json](../examples/split/expected.json). Each of the five `STAGE-stream` roles is reconstructed from a fresh replay of its own subject. Stage labels use the lower-case stage names in the Request. The stream digests and byte lengths must match [replay.json](../examples/split/replay.json) and the Verdict.

| Inputs | Rows | Bytes per row | Path as successive PC and numeric tag pairs |
|---|---:|---:|---|
| 0 through 2048 | 2,049 | 21 | (0,0) (1,0) (2,2) (3,0) (4,0) (5,4) |
| 2049 through 65535 | 63,487 | 19 | (0,0) (1,0) (2,1) (6,0) (7,4) |

Each stream has 1,249,282 bytes. The first error result starts at offset 43,029. Compare the row index, three little-endian words, tick byte and every pair against the split-specific expectation. Reusing the digest of a different stage cannot establish that the check ran.

## Acceptance and negative controls

The test checks the closed reference graph, record shapes, source spans, roles, scopes, numerical results and exact paths. It exercises 20 additional rejection controls including changed origin, repeated history, relaxed timing, shifted spans, swapped stage order, missing evidence, substituted checker, altered image, repeated input, wrong tag and false eligibility. The companion design tests reconstruct edge summaries. Use the same vectors from the independent production checker without linking the test oracle.

For an eligible exercise use a new authenticated objective and immutable run ID through the actual role-separated pipeline. Every actor must supply its real inputs, outputs, grants, tool versions and budget history. No edit to the example's origin, status, policy or artifact digests can convert its provenance into a release.
