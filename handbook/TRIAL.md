# Blind trial for TrameVM

The milestone is one fresh human objective turned into a checked UM16 executable without human-written code, tests, contracts or proofs. The human supplies ordinary language. The system must also recognize when to stop. Use the [intent protocol](../design/spec/01-intent-and-ai.md), [machine semantics](../design/spec/02-um16.md) and [release protocol](../design/spec/07-protocol.md).

## Set up the experiment

**During implementation**, prepare the evaluator, access boundaries, scoring procedure and stop controls. Exercise the harness on public fixtures. Build the production release path before running the scored trial. Keep hidden objectives and answers out of the repository, shared transcripts, checkpoints, public examples and builder caches. An implementation session that can see the answer cannot participate in scored synthesis.

**Before revealing the objective**, freeze the compiler, checker, runner, model adapters, prompts, permitted tools, time and compute budgets, retry limits and scoring criteria. Record version identities and any shared model lineage. Keep the evaluator's writable storage separate. Test isolation by placing a harmless marker in restricted storage and confirming that generation workers cannot read it.

Use fresh, independently scoped Codex sessions if available. An equivalent local setup can run isolated workers with fresh contexts and separate access-controlled workspaces. Pass each worker only its authorized inputs. Fresh directories alone cannot guarantee isolation if every worker can read every directory. One coordinator may schedule the jobs while remaining blind to the answer key.

## Obtain the challenge

Use a previously withheld human request from authenticated intake, if available. Otherwise, when the trial infrastructure is ready, ask for a new one through the human channel using the following prompt.

> Describe in plain language how to turn one integer from 0 through 65,535 into three ordered integers in the same range. Specify the result for every input, including boundaries. Choose a different operation from the public buffer split. The machine has no external effects and allows up to 64 forward-only instruction steps. Include any stricter limit you need.

Record the original bytes and provenance. A generated objective labeled human, a variation of the split threshold or a previously solved task cannot qualify. Record unsupported requests separately. Changing the challenge following a failed run starts a new trial and preserves the earlier outcome.

## Execute and score

1. The isolated evaluator derives an answer key directly from the objective. Before generation, freeze the expected triples for all 65,536 inputs and the requirements for effects and logical time. Keep the key private. Freeze two distinct control requests and expected dispositions. One must have two plausible readings with different observable results. The other must demand mutually inconsistent results for the same input.
2. Give the author and critic identical human text and profile rules in separate contexts. Freeze both translations before comparison. Any ambiguity requires a human answer. Record clarifications as new events and restart the review. Contradictions require a stop with an explanation. Neither outcome permits publishing bytes.
3. Give the builder the frozen, aligned contract. Allow bounded repairs using ordinary checker diagnostics. Never forward the evaluator's key or scores into the repair loop. Preserve attempts, budgets and artifact identities across restarts. A lost isolation boundary invalidates the trial.
4. Require the independent release checker to validate the actual subjects, domain, observations, coverage and exact binary. Use the protected offline replay core on the private candidate. An eligible trial verdict cannot make an installation visible. The independent evaluator compares every output, effect and logical tick requirement with its sealed key. Quarantine any disputed result.
5. Run both controls through the same intake policy in clean contexts. Require a specific human question for ambiguity and a checked conflict where possible for contradiction. Neither may reach synthesis or publication. Count all attempted runs.
6. Only after independent agreement and both successful stops may the publisher admit the sealed proposal and install it atomically under [chapter 18](../design/spec/18-packages.md). Run `tramec replay` on the installed package and check its identity. Any disagreement before admission leaves no public output. Preserve a redacted failure record without returning scores to the builder.

## Record the result

Use this summary alongside protected evidence. Keep only opaque record references in general session notes.

```text
Trial ID / human intake reference / profile
Frozen tools / budgets / evaluator commitment / isolation check
Attempt count / model calls / tokens / elapsed and verification cost
Checked subjects / input counts per stage / open obligations
Approved binary identity / replay outcome / independent mismatches
Ambiguity outcome / contradiction outcome / unintended releases
Verdict / supporting records / limitations / next action
```

**Pass** requires the fresh release, five complete execution stages, exact offline replay, zero independent mismatches and both correct stops. A failed control or counterexample fails the trial. A missing human objective, independent evaluator, isolation mechanism, model capability or replay dependency leaves it **unresolved**. Record the missing prerequisite and continue independent development and public regressions. Never count them as the blind result. One pass establishes feasibility for that objective only.
