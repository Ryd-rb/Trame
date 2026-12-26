# Scheduled ownership handoff checker

`systems_handoff` is an independently authored, non-releasing symbolic checker
for the narrow `trame.handoff/1` profile described in [CONTRACT.md](CONTRACT.md).
It does not consume producer inventories, proofs, test expectations or semantic
models. Shared-host development independence is not formal independent review
or acceptance.

## Interface

```text
systems_handoff generate SOURCE CONTRACT PRODUCT OUTDIR JOB
systems_handoff check SOURCE CONTRACT PRODUCT OUTDIR JOB DERIVATION
systems_handoff controls
```

`PRODUCT` is `-` or a complete `systems/1` package. `OUTDIR` contains exactly
`goals.trc`, `scope.trc` and `problem.trc`; generation requires a fresh directory.
Checking regenerates the same bytes rather than trusting these files. There is
no operation accepting a hand-written scope or goal inventory. A missing proof
does not close a goal.

Result records have format `trame.handoff-result/1`. Generation emits `OPEN`;
successful stock-kernel checking emits `CHECKED`. Neither releases anything:
`released` is always null. A generated scope can explicitly remain unresolved;
`check` then refuses it even if a derivation is supplied. Exit conventions follow
the existing checker families: 0 successful operation, 4 invalid input/evidence,
5 unresolved/unsupported, 6 I/O failure, 7 reproduced source counterexample.

Malformed caller bindings are invalid, not evidence against the program.
Malformed explicit schedules are invalid. An unsupported valid source stays
unresolved unless an actual-source VM replay reproduces a contract violation.
Only the bounded, structurally inspectable two-function shell is probed; this is
not a complete counterexample search. In particular, failure to reproduce a
violation cannot turn an unsupported source into a proof.

If the recognized source and the independent model disagree with the actual
VM, the result is unresolved, not refuted. Any VM/model disagreement or resource
exhaustion takes precedence over a recorded violation. A concrete fault in an
unsupported source is distinguished from malformed proof evidence and from a
checker disagreement.

## Source order and dependencies

After the existing `systems_memory` closure through its arithmetic group, append:

1. `inputs.trame`
2. `model.trame`
3. `goals.trame`
4. `controls.trame`
5. `main.trame`

No additional checker-only library is required. Reused arithmetic interfaces
are `ao_capture`, `ao_revalidate`, `ao_artifact` and `ao_unique_derivation`.
Memory's affine/store semantics and its result generator are not used to derive
handoff facts. Runtime parsing, scheduled-source decoding, the original-bound
package checker, SHA-256 artifact binding and the proof kernel are the stock
implementations.

## Evidence and bounds

The checker reconstructs 19 reachable pairs of source PCs, 24 enabled atomic
transitions and all 10 complete schedules. Each complete schedule records all
13 prefix PC pairs and the tick of every original instruction. Both store orders
are retained. The mathematical guarantee quantifies over arbitrary initial
bytes and two independent u8 arguments; the supplied job's concrete bytes and
arguments are used only for VM cross-checking or a concrete counterexample.

The symbolic roots cover entry transfer; every distinct state and transition
over both byte regions; positive/full access rights; conserved, nonnegative
five-holder ledgers; exact successor holdings; rank, enabledness and termination;
all schedule HB constraints; bounds, capacity and immutable metadata; typed byte
maps and initialization maps under both update orders; and exact interval
partition endpoints. The current generator has 167 roots, at most six variables
per root, below the 512-root/32-variable application limits. Proofs remain subject
to the stock 16,384-node, 8 MiB canonical-pool and 4 MiB vector/attachment bounds.
Exhaustion is unresolved, never a successful proof.

There is deliberately no open integer excluded-middle or trichotomy goal: the
stock kernel has no such axiom. Exhaustive partition construction belongs to
the authoritative checker. Its certificate checks adjacent endpoints, singleton
integer regions and infeasible gaps/overlaps. Lookup frame premises use
written-key/read-key order. No byte or scheduler path is dropped because a proof
search failed.

The actual source VM replays the supplied job and every generated complete
schedule for its concrete arguments and initial object. It checks final return,
every byte and mark, identity/lifetime/alignment, the external disposal authority,
full recovered grants, consumed handles and the exact per-address store/load
inventory. Recognized-source replays also cross-check original sites, operations,
actors and every transfer effect, including channel and completion holders.
These are semantic cross-checks, not the universal proof by themselves.

With `PRODUCT`, the stock original-bound checker is mandatory for the full
package and authoritative job. All eleven package members are included in the
problem dependency list and revalidated. This is not a new universal native-code
refinement proof: the universally quantified theorem is about the scheduled
source profile, while the target original-binding check retains its stock scope
for the supplied authoritative job.

`controls` contains independently written positive, refuted and unresolved source
controls, malformed caller/contract/schedule/grant controls, and stock-kernel and
unique-sequent-guard controls. Control success is a development check, not a
program certificate or formal review.

No build, test, timing, profiling or job-monitoring command was run by this
checker author during initial authoring. Integration and exact-artifact
verification belong to the coordinating writer.
