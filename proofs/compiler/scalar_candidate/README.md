# Untrusted scalar-definedness candidate generator

An ordinary Trame !s2 library with standalone candidate/control entries,
implementing the relayed P17 scalar interface for source pin
`6080ea2d874b780df47a1633ca994de011b37029`. Only this directory is
owned. No separate obligation worktree was inspected. No build, test,
generation or checker replay has been run by this writer.

## Exact API and profile

`r_sc_package(c, problemRaw, goalsRaw)` returns an owned refs object:
[unchanged problem bytes, unchanged goals bytes, candidate derivation bytes].
Input loans remain caller-owned and immutable during the call. Returned
buffers are independently owned, with no arena/input borrowing. Consume
once with `r_sc_package_drop`; nil is allowed.

The nonempty ordered problem Artifact list must end in the exact
name/byte-count/SHA-256 goals reference. Circular or earlier goals roles
are refused. The candidate binds the actual problem bytes. Other role
closure/authority, site-map completeness, source-type interpretation and
selection remain the independent obligation author's responsibility;
this generator does not resolve or authenticate those source references.

Selected sequents must have exactly the public parameterized forms:

* Cast: `[D H [and [le [z A] X] [le X [z B]]]]`.
* Shift: `[D H [and [le [z '0'] X] [lt X [z W]]]]`,
  W in 8,16,32,64,128.
* Local X is `[v 0]`, D=[Int], and H has exactly the inclusive
  bounds L<=X and X<=U, in either order, with L<=U.
* Literal X is an exact `[z DECIMAL]`, with D=[] and H=[].

Every mathematical decimal string must be canonical, including signed
bounds. Extra path assumptions, inverted/vacuous source intervals, other
families and unsolved bounds stop the WHOLE selected shard. In particular
u8's full type envelope does not prove X<64; unsafe narrowing/count goals
are not skipped. No goals are rewritten or independently selected here.
Unselected, OPEN.unprovable and OPEN.noncovered site inventory entries
remain explicit in the independent package, not reclassified by this tool.

## Candidate construction and limits

Only hyp, lin and andI are emitted. Weakening slacks are L-A and B-U;
a strict upper bound uses W-U-1. Closed literal orders use right-left,
minus one for strictness. Exact signed big integers construct these
nonnegative slacks; negative means unsupported. This is untrusted
candidate search, not an inference checker or source-obligation approval.

Reuse: the existing byte generator's list/sequent/node/record factories,
proof_values arena/value utilities, canonical serialization and the
exact-integer foundation. The byte-package generator is never invoked.
No proof_terms, proof_rules, proof_inference, proof_kernel or proof-eval
implementation is selected in this standalone manifest.

A canonical full-sequent cache includes D, ordered H and B. Equal claims
share proof nodes, while every unique selected ID retains its ordered root.
No context is merged merely because intervals are mathematically equal.
No speculative unused proof node survives successful construction.

Limits: 1..512 goals per independently selected shard; 32,768 nodes;
2,000,000 candidate work charges; inherited 4,096-bit arithmetic and
128-container limits. Each input and the COMPLETE wrapped derivation are
bounded by 4 MiB, including header/reference/body. Oversized selections
need independent rebinding/sharding, never automatic filtering. Existing
arena limits also remain in force.

Registered state is cleaned on ordinary failure. The inherited allocators,
numeric constructors and exception paths have no proved strong
recoverable-OOM guarantee. Resource failure is fatal to the CLI attempt;
discard process/outputs. No allocator, host or recovery theorem is claimed.

## Standalone build/use — supervisor only

manifest.trc is NOT installed. Follow the isolated scratch-tree procedure
in ../generator/README.md: copy the exact selected relative source files
and place this manifest at scratch/bootstrap/host/tools.trc only. All
manifest paths are explicitly single-quoted for the frozen host driver.
Freeze startup provenance, manifest, selected sources and settings first.
Keep the separately trusted checker outside this closure.

```text
START build scalar_candidate NEW_EXECUTABLE
START check scalar_candidate NEW_EXECUTABLE INPUT_PIN
START build scalar_candidate_controls NEW_CONTROLS
START check scalar_candidate_controls NEW_CONTROLS CONTROL_INPUT_PIN
NEW_CONTROLS
scalar_candidate P17/problem.trc P17/goals.trc NEW_DIRECTORY
```

Bind program-specific receipt input pins independently to the frozen
closure. Startup/compiler/host/OS remain trust inputs; controls are not a
verifier. The CLI generates before directory creation, retains/revalidates
input identities and bytes, writes fresh problem.trc/goals.trc/derivation.trc,
reads them back, then revalidates originals before its candidate-only
receipt. Require exit 0, the complete receipt and successful stdout flush.
Exit 4 is invalid input/binding, 5 unsupported/resource/internal, 6 I/O.

Original legal spelling and final LF are copied exactly, not normalized.
Generated derivation and CLI receipts have no final LF. I/O/stdout failure
can leave a partial or complete new directory without a usable result;
existence/partial stdout is not success. Use a private quiescent parent:
identity checks do not prove safety against a privileged concurrent path
replacement attacker. No checked/released status is emitted.

## Independent replay and controls

First run P17's independent package check; retain its full inventory and
source closure. Then use the separately selected read-only checker:

```text
recovery-verify derivation NEW_DIRECTORY/problem.trc NEW_DIRECTORY/goals.trc NEW_DIRECTORY/derivation.trc
```

Require exit 0, format trame.derivation-result/1, status checked, released ~.
Candidate receipts or source tests cannot substitute for exact replay.

controls.trame covers signed/>64-bit slacks, zero/ordinary literal shifts,
reversed bound order, preservation of received LF, deterministic/unaliased
returns, DAG roots, 512 shared goals, 513-goal refusal and the full-record
serialization cap. Negative cases cover unsafe narrowing/counts, extra
guards, inverted intervals, unsupported/mixed selections, duplicate IDs,
stale exact goals, missing final binding and circular roles. These controls
have NOT run here. Existing-path, changed-original, file write/flush/close
and stdout-failure injection remain supervisor host-harness checks.

For an independent proof rejection control, copy a generated derivation
containing lin to scratch and increase only one lin node's final slack
argument by one. Keep sequents, roots, goals and problem unchanged. Replay
must reject with proof.lin. Appending a byte to goals without rebinding
must fail binding. Neither control is decided by the candidate process.
