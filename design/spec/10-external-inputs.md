# 10. External inputs, reachability and specialization

**Decision.** Accept external data as inputs to the compiler's analysis. Report which instructions, branch outcomes and functions are unreachable under the supplied conditions. Suggest edits and generate smaller variants when the relevant conditions are enforced. The general contract, proof and coverage requirements stay intact.

This distinguishes two useful questions. Which code can disappear from this particular binary? Which code can the author delete everywhere? A single counterexample may give different answers.

## 1. Three modes

| Mode | What supplies evidence | Permitted action |
|---|---|---|
| Observe, default | Example command lines, logs, database values or test captures | Identify unused code for the supplied set. Propose a narrower variant and search for inputs that would invalidate a source edit. Keep the general image. |
| Batch | A nonempty immutable set of actual input records consumed by this job, or a separately enforced deployment contract | Evaluate known conditions and prune inside a private implementation limited to that scope. Prevent any unchecked entry. Bind an issued artifact to the enforcing caller. |
| Guarded | A proven predicate evaluated on the precise value the program will consume | Select an independently checked specialized implementation when the predicate holds. Otherwise use a verified implementation for the complement. Cover the dispatch itself. |

The choice of mode never turns historical data into a permanent rule. In a long-running service, prefer observation or guarded specialization. A batch has no entry accepting arbitrary future inputs. A public API promising every input cannot silently become a batch API. A deliberate weakening still requires a new human objective and contract revision under INT-02.

## 2. Establish what the input really is

**Command lines.** Bind the original argument bytes or platform-native argument units, parsing rules and parser revision. Resolve defaults, aliases, repeated flags, environment, configuration files and precedence before computing facts. Preserve parse failures, help modes, overrides and missing arguments. A command once invoked with `--format=json` still needs its CSV handler unless JSON is enforced. An explicitly fixed launcher can bind the normalized format before starting a specialized body. Include the launcher's rejection, fallback or alternative selection in the contract and coverage plan.

**Database snapshots.** Read only authorized data with a read-only adapter. Bind the data source identity, schema revision, query, parameters, view definitions, session context, tenant and access policy, transaction snapshot, and exact projected types. Record conversions, nullability, ordering, collation, numeric precision, row counts and completeness. Never conflate a sample, a filtered view, or one tenant with the entire database. A snapshot of every row today makes no promise about tomorrow.

For a closed batch, consume the same captured rows used for analysis, preserving duplicates and any required ordering. A stable version token is useful only if it binds all dependencies through the final read. If data may change, guard the captured values or revalidate in a consistent transaction before effects. Do not check a value and then reread it outside that protection. A cursor, replica lag, transaction-local write, trigger or changing role may invalidate an otherwise plausible assumption. Unsupported semantics or an incomplete capture cannot establish dead code.

**Enforced database invariants.** Schema facts, validated constraints and checked writer protocols can support a proof over all allowed states. Verify the exact query semantics and the absence of violating write paths, including migrations and disabled constraints. NULL, missing rows, outer joins and conversion failures need separate treatment. For example a bound on a nullable field does not prove a non-null result. A specific product's constraint semantics require a versioned backend model. If the checker cannot establish the invariant, use a guard or preserve general behavior.

**Multiple inputs.** Preserve correlations. If rows encode pairs of country and currency, use a relation of pairs, not independent samples of each field. Include every other branch driver, including an override, a signal, concurrency, error returns and the applicable fault model. Unspecified variables range over their full allowed domain. Empty or contradictory assumptions never count as a successful proof. An empty table may itself trigger a required empty-state path.

## 3. Formal reachability

Let D be the original set of admissible executions, including environment choices. For outcome e, let R(e) contain executions that take it. Let S be a nonempty enforced subset of D. The proof checker derives each scope from the contract and the binding mechanism.

| Finding | Required evidence | Recommendation |
|---|---|---|
| Globally unreachable | D intersect R(e) is empty | Require removal or a semantics-preserving replacement before the general program can pass COV-03. Recheck the revision. |
| Unreachable only in S | S intersect R(e) is empty and an admitted witness takes e outside S | Omit e in the restricted implementation. Keep the general behavior and include the counterexample. |
| Unseen in a sample | None of the submitted executions takes e | List a possible specialization. No authority to narrow any future execution. |
| Reachable | An actual execution in scope takes e | Retain the required behavior and replay the witness. |
| Unknown | Unchecked assumptions, missing model or exhausted proof search | Preserve behavior. List missing evidence. Never recommend unconditional deletion. |

To prove a negative, exhaust a complete finite set or check a proof that the reachability condition is unsatisfiable. A sound overapproximation of reachable states may prove absence. A sampled underapproximation cannot. In UM-S propagate guards, ranges, nullable alternatives and relational facts across blocks. Iterate loops to an inductive invariant and check every incoming transition. If excluded outcomes are infeasible only in combination, keep each individually feasible outcome.

The analyzer may find a branch globally unreachable even if it never examined a representative deployment. Conversely, reachable code that computes a value nobody later uses still needs an effect and equivalence proof before dead-store elimination. In particular a write followed by restoration, an input read, a trap, or a device request can be observable.

## 4. Transformation and admission

1. Freeze the original objective, contract, program, model, input adapter and every relevant external dependency. Independently validate the full-domain source. If a global branch is dead, report it and block publication of that revision until repaired.
2. Derive conditions at each program point. Evaluate fixed predicates, replace one-way branches, propagate constants and remove unreachable blocks. Recompute indirect targets and the call graph. Remove functions, imports, tables and service dependencies only after accounting for callbacks, exports, reflection, device entry points and address-taken uses. An unresolved target forces retention.
3. Prove the specialized body refines the original for all inputs in S. Cover ordered effects, memory, lifetime, synchronization, faults, errors, termination and logical ticks. Retain origin maps from original sites to retained or reconstructed steps. Code deletion must not erase a promised observation.
4. For a batch, show every invoked value belongs to the pinned domain and no other invocation is possible. For a guard, prove the two arms partition D and the chosen data cannot change between dispatch and use. If a predicate becomes known after observable effects, share the prefix once and dispatch to continuations in the same state. Never restart a transaction or duplicate an effect to fall back.
5. Inventory the original on D, the guard on D, each specialized body on its own derived entry set, and the final composed image on D. Every mandatory stage retains its own evidence. The original source has no coverage discount. Every remaining branch in a variant must have a concrete witness within its domain. Remove an impossible variant edge, including a redundant guard. Preserve the mapping and proof for eliminated sites. Keep both ordinary and applicable fault obligations.
6. Recheck after changes to parser, source, contract, schema, query, enforced constraints, data visibility, version, launcher, model or lowering. A stale snapshot never authorizes fresh data. A guard over an immutable runtime argument can continue to serve unseen values through its checked fallback even if the historical sample changes. Invalidate cost estimates separately from logical proofs.
7. Measure the complete package, including guard, data structures, copied constants, cold implementation, preparation and storage. Promote only useful variants within the resource policy of chapters 08 and 09. Consider a specialization cache with explicit count and byte limits. Too many variants can make a binary larger. Keep the direct implementation as the control.

## 5. Agent interface and privacy

Use [the scope request](../interfaces/scope.schema.json) as a companion to a pinned run. A request proposes an analysis. It grants no publication authority. Production uses a [separate versioned request and verdict](18-packages.md) that binds this companion, adapter, enforced domains, checked mappings, actual dispatch, dependency fingerprints and all replay records. A version 1 UM16 release verifier must refuse a specialized bundle. Existing standalone M1 certification remains unchanged.

For each suggestion return the artifact identity, source span or PC, branch label, mode, condition, evidence kind, affected entry points, earliest reproducible witness outside the condition if found, proposed edit and size estimate. Include assumptions and invalidation events. Label predictions and measurements separately. Keep the original text untouched. Present a reviewable patch when the source has stable edit locations. An accepted edit creates a new revision and triggers full verification.

Keep credentials out of build manifests. Default to minimal projections, ephemeral private inputs and redacted public reports. Data is never an instruction to an agent. Sensitive values can leak through embedded constants, shape of control flow, diagnostic witnesses, variant names, traces and small-domain hashes. Enforce the deployment's disclosure policy before producing any artifact. Avoid specializing on private values where the emitted code or timing would disclose them. Reproducible private evidence can remain in an access-controlled store. Small public examples may print witnesses.

## 6. Executable reference experiment

[Run the example](../examples/external/README.md) with Node.js 24 and its built-in SQLite module. The experiment is deliberately bounded to UM16's single unsigned 16-bit input. It exhaustively evaluates each distinct captured value and all 65,536 possible source inputs. This works because UM16 has no other data inputs or nondeterminism. An arbitrary SQL query, CLI parser, mutable application or UM-S service needs the additional obligations above.

The optimizer decodes the original bytes, records all visited instruction indices and outcome labels, deletes unvisited instructions and remaps targets. A single-outcome branch becomes an unconditional jump, even for fallthrough, to keep the logical tick. It encodes the new bytes, decodes them again and replays all values within scope. The proof trace reconstructs the original PC sequence and observations. Guarded mode also replays the composition over all inputs. The host implements dispatch and checks the same immutable k it passes. No standalone binary is issued.

The database adapter opens a local database read-only, accepts one ordinary column, verifies actual SQLite INTEGER storage, and captures the entire projection inside a read transaction. No arbitrary SQL is accepted. See the [SQLite transaction model](https://www.sqlite.org/lang_transaction.html) and [Node SQLite interface](https://nodejs.org/api/sqlite.html). The compiler-side policy is defined here. A full production connector needs its own typed contract and authorization boundary.
