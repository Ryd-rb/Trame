# 17. Agent interfaces and candidate generation

A human supplies an objective. The compiler runs a reproducible decision procedure around fallible proposal generators. The [intent policy](01-intent-and-ai.md) governs meaning and authorization. A host model, scripted translator, search algorithm or human-readable editor can propose a term. No proposal channel can make its own evidence eligible.

## Jobs and answers

Use one job per sealed context. The first implementation exchanges a single length-prefixed UTF-8 JSON object on each request and response stream, with a four-byte unsigned little-endian length and no following bytes. Cap the record at 4 MiB. Keep large payloads in the artifact store. On a dedicated connection the coordinator writes one job then closes the request stream. It accepts exactly one reply followed by EOF within the allocated deadline. Record unexpected closure as a failed attempt. Logs travel separately. Apply [chapter 07](07-protocol.md) transport rules including rejection of duplicate keys and unknown fields. Store the original bytes.

Use the following closed records. A Ref is the Artifact type in chapter 07. An ID is a lowercase role-local artifact name with the same lexical limits. Counters are integers in 0..2147483647 unless specified. Field order is immaterial to decoding, but byte identity is preserved. Reject fields beyond those listed.

| Record | Required fields and rules |
|---|---|
| Job | `format` = `trame.job/1`, `run` ID, `job` ID fresh in this run, `role`, `attempt` positive counter, `profile` approved profile ID, `policy` Ref, `inputs` ordered array of Bindings, `limit` Budget |
| Binding | `port` ID, `value` Ref. Exactly one binding per port. Resolve under the role's immutable view. |
| Budget | `inputTokens`, `outputTokens`, `toolCalls`, `wallMs`, `memoryMiB` all counters. Zero prohibits the resource. Charge attempts separately at run level. |
| Reply | `format` = `trame.reply/1`, `run`, `job` and `attempt` matching the job, `state` from the table below, `outputs` ordered array of Bindings, `diagnostics` array of Findings |
| Finding | `code` ID, `detail` nonempty string, `input` u16 or null, `witness` Ref or null. A system trace is an artifact, not a coerced integer. |

Budget enforcement, model identity, tool calls, cross-job accounting, access checks and recorded usage belong to the coordinator. Before launching a worker, bind its local ports to read-only inputs and a fresh output namespace. A model cannot open a free-form path, bind a missing reference, transmit credentials or mint a new capability. An adapter may store a raw reply in its own namespace. A malformed reply consumes an attempt. Never silently fix an invalid answer. Preserve structured outputs, observable calls and tests needed for replay. Internal model reasoning is not an evidence dependency.

| Role | Required inputs | Allowed outputs on `proposed` |
|---|---|---|
| author | objective, history, semantics | contract, clauses |
| critic | objective, history, semantics | contract, clauses, challenges |
| builder | contract, semantics, constraints, regressions | program, derivations, tests |
| challenger | objective, history, contract, candidate, evidence, semantics | challenges, tests |
| optimizer | program, contract, constraints, model, regressions | program, map, cost |

All listed ports are required exactly once for the named role. Use an empty, typed array as a binding value's artifact for a genuinely empty list. A builder sees ordinary regressions only. It has no read access to the blind evaluation storage. Derivations may be empty when the checker reconstructs finite evaluation directly. The publisher, intake, scorer, checker and alignment service are separate protected components outside this model interface.

The `proposed` answer requires all its output ports and empty diagnostics. The other allowed states are `question`, `conflict`, `unsupported` and `failure`. Each has no output ports and at least one diagnostic. These are findings to evaluate. An independently established ambiguity halts the run even if a different worker returned a plausible complete translation. A contradictory objective requires a validated conflict. Failed translation, model refusal or search exhaustion cannot establish impossibility. Missing access, missing evidence and uncertain reviewer disagreement leave the run unresolved. Preserve all simultaneous findings. Never let a syntactically valid reply alter its job, exit code or run history.

### Integration sequence

1. Authenticate and pin the original human event. Use separate sealed sessions for author and critic. Commit both responses before unblinding them. Perform clause accounting and check equivalence including domain, observable effects and timing. A clarification starts a new reviewed revision, with the old objective and all prior restrictions still traceable.
2. On agreement, freeze the selected universal contract. The first implementation uses two blind translation rounds and at most eight candidate proposals per run, unless an approved run policy sets another finite budget before execution. Reserve the complete verification budget before a proposal is considered. Unused generation budget confers no verification credit.
3. Produce the first candidate by a direct, deterministic compiler when applicable. Permit model-assisted alternatives under the same grammar. Track actual authorship per artifact. A compiler generated from an AI-derived formal contract is valid autonomous synthesis when the trial policy admits that path. Do not attribute a rule-based output to a model.
4. Typecheck and preflight each proposal. Replay retained counterexamples and compare full results, effects and bounds. Ask an independent challenger to seek disagreement with the objective, missing cases and unstated assumptions. A disagreement about meaning returns to the intent gate. Repairable code faults create a fresh candidate under the unchanged contract. Never leak a held-out score to the builder.
5. On success bind the exact subjects and request independent replay. Only a checker-authorized, current closure may reach [publication](18-packages.md). Record the profile that was actually checked. A run can have a logical pass, a failed performance hypothesis and unknown physical coverage at the same time.

## Direct UM16 synthesis

The first translation path takes a validated [UM16 Contract](02-um16.md). It proposes a finite program and has explicit failure outcomes. It need not find every expressible program. The [executable design exercise](../tools/test-generation.mjs) implements this path on trusted fixtures. A production generator uses its own implementation and a separate verifier.

1. Process expressions in output order. Start with `k` bound to r0 and zero to r15. Reserve r1 through r14 as a monotone pool. Memoize structurally identical expressions only under the same dominating definitions. Allocate the lowest free register. Emit a const for a new literal. Lower operands left to right then emit addw, subw, mulw, ule, ult or eq as appropriate.
2. For an unconditional arithmetic triple return the three result registers. For a common outer predicate in all three outputs, compute the predicate once and emit br0 with the false arm as its forward target. Clone the post-predicate register environment for each arm. Emit the true triple and return, patch the branch target to the next PC and emit the false triple and return. Register numbers can be reused across exclusive arms. Never import a definition from the opposite arm.
3. Reject an unsupported expression shape, more than 14 fresh simultaneously allocated names on this path, more than 64 instructions or a broken successor. These are limits on this synthesis attempt. Try an explicitly budgeted candidate with alternative allocation, factoring or control flow. Every proposal gets a fresh identity. A failure remains unresolved if no proposal succeeds.
4. A contract uses mathematical integers. The suggested operations implement residues mod 65536. Addition, subtraction and multiplication commute with projection to these residues. Unsigned comparison generally does not. Validate every comparison whose meaning is relied upon or verify the entire implementation extensionally using exact arithmetic. Neither converting expectations to u16 nor truncating a wide result is a legal repair.
5. Run the entire domain, validate every result and demanded tick bound, and require every feasible source branch to be concretely witnessed. A globally dead emitted arm rejects that version. A fresh proposal may omit it only if the resulting contract and observations are checked. After freezing the source, M1 keeps the instruction sequence unchanged and checks every stage again.

### Worked discriminators

For `k < 256`, return `(k*k,255-k,0)` and otherwise `(65535,0,1)`. The first path has 256 inputs. Its maximum square is 65025. The second has 65,280 inputs. A second example with predicate `k+1 < 2` exposes naive lowering. At 65535 the mathematical left side is 65536 and the word-level left side is zero. Reject the generated candidate even if all branch outcomes occur. The tested producer also checks an expression where a wide intermediate cancels, a single-element equality branch, a dead arm and over-budget alternatives.

## Beyond one register argument

Use the [systems transport](13-systems-format.md) for effects and state. Synthesize typed blocks and function contracts together. Give each block explicit live inputs, permission preconditions and postconditions, candidate invariants for every cycle and a progress obligation. Generate candidates for alias splits or runtime guards only under an already specified failure policy. Send proof obligations to the [kernel](12-proof-kernel.md). Failed automatic borrowing is a request for other evidence. Do not reject a sound proof because an inference heuristic failed.

For applications derive event and error grammars before view operations. Generate a reference event reducer and independently specified expected observations first. Then propose the adapter and module as a composite target under [chapter 14](14-web-format.md). For exact hardware requirements preserve pinned bytes, clobber contracts and refinement maps under [chapter 15](15-lowering.md). Try alternative AI representations only through the predeclared [experiment](01-intent-and-ai.md). Until a measurement promotes a representation, typed source records remain the integration baseline.
