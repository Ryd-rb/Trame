# Untrusted CALL / RETURN candidate construction (P28)

Trame `!s2` library, CLI and controls for the P27 public proof-author contract,
compiler source base `6080ea2d874b780df47a1633ca994de011b37029`.
**Authoring freeze: revised controls build, runs and proof replay are pending.**
The coordinator reported the P28-02 CLI build/check successful. Source modules
use the public opaque-buffer API only, with no host allocation-mode inspection
or runtime-private access. No authority or host-wiring changes are requested.
No selected goals or assumptions, protected compiler/checker sources, or host
wiring are changed. No generated proof artifacts or private inputs are checked in.

## Supported transport boundary

The input is the installed kernel's ordered `[goal-id [D H B]]` list. Every
selected root is required, in input order, with exactly its original D/H/B.
There is no goal-name allowlist, source-path special case or added premise.

P27 orders D as source locals, target locals, source results, target results;
retains aliases; uses Bool, Word(width), and Nat pointer **identity tokens**.
The constructor consumes the supplied typed terms, not source expressions,
decoded instructions, coverage entries or callee implementations:

* Local source/target equalities prove ordered CALL arguments or RETURN values.
* CALL's existing `imp(argument-equality, callee-result-equality)` hypothesis
  is used by `impE` **only after constructing the argument-equality proof**.
  Its result conjunction is selected in order with `andL`/`andR`.
* A forwarding adapter composes those result equalities with its independently
  selected returned operands, including permutations, aliases, locals and
  literals. It does not assume the adapter's desired return equality.
* Empty conjunctions use true. Literals already lowered to identical typed
  kernel terms use `refl`; distinct literals are not evaluated or identified.

The general data subset also admits contextual equality chains, symmetry,
ordered nonempty tuples and static tuple projections. Construction uses only
`hyp`, `refl`, `proj`, `subst`, `andI`, `andL`, `andR`, `impE` and `eval` of
literal true. Substitution templates introduce one fresh binder and lift all
existing variable depths. Failed search recipes are never serialized; emitted
nodes arise only from the selected roots' recursive construction closure.

This is not a checker or evaluator. Restricted sort/term preconditions guide
construction; they have no independent acceptance authority. No inference,
proof oracle, machine interpreter, arithmetic evaluator, protected checker or
separate obligation-generator implementation is imported. The read-only
factory dependency is `../generator/byte_certificates.trame`; recovery
imports are data, compact/canonical, diagnostic, file and container helpers
plus `proof_values.trame`, as listed exactly by `manifest.trc`.

Supported domain sorts: Bool, Nat, Int, Word(8/16/32/64/128), nonempty Tuple,
and Map sorts. Values are variables, Bool literals, canonical `z`/`n`/`word`
literals, tuples and `get`. Formulas are typed equalities, conjunctions,
implication gates and Bool values; a new implication is not synthesized.
There is no quantifier, arithmetic, GO/IF, selector, memory or callee-body
reasoning. An unsupported or unconstructible root rejects the **entire**
shard; neither a partial candidate nor replacement goals are returned.

Construction bounds: 4 MiB input/output records, 8,192 nonempty ordered goals,
4,096 context entries and facts per goal, 4,096 unique problem roles,
1,024-byte goal IDs, tuple arity 256, term/sort/formula and search depth 48,
256-byte mathematical decimals, 200,000 search ticks, 100,000 recipes and
65,536 emitted nodes. Canonical serialization additionally enforces the
existing 128-container bound. Exhaustion is failure, not a proof or a weaker
obligation set. These are construction limits, not measured shard capacity.

## Library and CLI

`r_call_candidate(c, problemRaw, goalsRaw)` returns owned refs:

0. canonical complete `trame.derivation/1` bytes, **without final LF**;
1. a 32-byte metadata buffer: u64 root count, node count, allocated recipe
   count, search ticks, at offsets 0, 8, 16, 24;
2. exact problem-byte SHA-256 text;
3. exact goal-byte SHA-256 text.

`r_call_package_drop(package)` consumes all four buffers and the refs object;
nil is permitted. c and both inputs are borrowed, unchanged, and not consumed.
Callers supply byte buffers through the existing typed data/file API (the CLI
uses r_file_read); the source library does not inspect host allocation modes.
Returned buffers do not borrow the temporary arena or either input. Separate
calls own separate packages; do not concurrently share a writable context.
Cleanup captures normal parse/construction failures. The unchanged helper
allocators do not supply a proved strong recoverable-OOM guarantee; resource
failure must abort rather than be treated as a reusable successful context.

```text
call_candidate PROBLEM GOALS NEW_DIRECTORY
call_candidate_controls PROBLEM GOALS
```

The producer validates the ordered problem-reference envelope and the final
`goals` role's exact byte count/hash. It does not authenticate the other role
contents, their origin, coverage or source correspondence. It hashes the
**original problem bytes** into the derivation's `problem` Artifact.

Construction finishes before creating NEW_DIRECTORY. The CLI then copies
PROBLEM and GOALS unchanged to `problem.trc` and `goals.trc`, writes only
`derivation.trc`, and prints a `trame.call-candidate/1` receipt with exact
input/derivation byte identities, root/node counts, `status candidate` and
`released ~`. Require exit 0 as well: final stdout flush can fail after text
has been written. Host helpers require fresh outputs and complete writes,
flushes and closes. I/O failure may leave partial files only in the newly
created directory; they have no proof authority. Use a private, stable parent
without concurrent path replacement; no hostile-path-race guarantee is added.

## Controls and evidence

The controls CLI uses its supplied pair as the baseline, not a baked-in
compiler shard. It constructs nine repeated baseline packages, checks byte
determinism, independent handles/buffers, mutation/drop isolation, input
immutability and exact digest evidence. After transient packages are dropped,
it rereads the surviving baseline and compares all four returned buffers to
retained derivation/metadata snapshots and input digests. These are supported
opaque-buffer mutation/drop-isolation controls, not allocator-balance, leak,
resource-accounting or physical-memory measurements.
A separate positive control uses 512 distinct non-goal roles plus the final
goals role (513 total), preserving goal evidence and checking the full original
problem hash, root count and surviving-package drop isolation. The reader retains its
4,096-role bound; it does not truncate a closure at 256 roles.

It also constructs 32 deterministic pseudorandom in-memory, three-root
packets varying local/result counts, Bool/Nat/Word sorts, literals, argument
order, result permutations/aliases, empty boundaries, tuple congruence and
projection. Twelve fixed rejection cases cover missing/empty envelopes and
goals, malformed syntax/shape/type, duplicate IDs, unsupported arithmetic,
unprovable equality, a later unsupported root after an earlier supported
root, a missing callee gate and wrong result order. Each random packet also
accepts a whitespace-reencoded problem bound to its new original byte
count/hash, and rejects altered goal bytes against its unchanged problem:
44 negative cases
if the whole control run succeeds. These packets are synthetic controls, not
compiler-coverage evidence or proof-checking oracles, and are never written.

The controls receipt binds the actual baseline problem, goals and generated
derivation; `trame.call-candidate-controls/1 status passed` means these
construction/lifecycle controls passed, **not** that any derivation checked.

Separate process-level controls remain required: missing input paths, wrong
argument count, existing destination/file, failed directory creation, truncated
reads, short/zero/error writes, failed flush/close and final stdout-flush
failure. Use an isolated harness; do not modify protected host wiring. A failed
case must return nonzero, never a successful candidate receipt/exit pair.
No process, allocation-fault, I/O-fault or proof-replay result is claimed here.

## Isolated build, program-specific INPUT_PIN and replay

`manifest.trc` is local and uses quoted paths. It selects only host/data
helpers, the existing factory and this folder's sources. It declares program
IDs `call_candidate` and `call_candidate_controls`, not a checker. Do not copy
it over the worktree's or an installation's protected host manifest.

The integrator stages its exact selected relative paths in a fresh scratch
source tree, with this local manifest as that scratch tree's
`bootstrap/host/tools.trc`. Freeze the manifest, ordered source closure,
startup identity and settings. From that scratch root, using independently
selected startup and fresh product paths:

```powershell
& $Start build call_candidate $Candidate
& $Start check call_candidate $Candidate $CALL_CANDIDATE_INPUT_PIN
& $Start build call_candidate_controls $Controls
& $Start check call_candidate_controls $Controls $CALL_CANDIDATE_CONTROLS_INPUT_PIN
```

Obtain **each program's own INPUT_PIN** from its build receipt and independently
validate it against that program's exact frozen manifest/source closure and
startup. The two pins are not interchangeable. No actual INPUT_PIN is asserted
before those builds; HEAD, the compiler source-base pin, an artifact digest,
or the other program's pin is not a substitute. Retain receipts and checked
product identities outside any installation. This work does not select or
rebuild the independent checker.

For **every** independently selected P27 CALL/RETURN/adapter shard, use its
unchanged supplied problem/goals pair and a new output directory:

```powershell
& $Controls $Problem $Goals
& $Candidate $Problem $Goals $Out
& $Checker derivation "$Out/problem.trc" "$Out/goals.trc" "$Out/derivation.trc"
```

Check each exit immediately. Independently compare both copied inputs to the
original bytes and verify receipt identities. Require the separate checker's
exit 0 and exact compact result
`!1 (format trame.derivation-result/1 released ~ status checked)`.
Do not replace final-artifact replay with control success or favorable samples.
P27's independently checked `coverage.trc` and full shard inventory still have
to establish every site/use instantiation, including cold blocks and every
eligible adapter; this CLI accepts only problem/goals and cannot certify that
inventory by itself.

For a generated shard that actually uses a nonempty callee-result gate, mutate
only an emitted `impE` node's ordered two premise indices by swapping them,
leaving all other bytes/values, problem and goals unchanged. The separate
checker must reject. Also require rejection for a missing root, a changed
ordered result component, and changed goals supplied with the original
problem. These dynamic-artifact controls belong to independent replay; none
has been executed by this authoring task.

## Open gates and trust

Machine values versus logic, independent literal decoding, exact named/imported
callee relational behavior and site-to-goal/source correspondence are not
proved by constructing a certificate. Nat pointer tokens are identities, not
addresses or allocation/liveness proofs. Effects, fault correspondence,
visibility/ownership, pointer identity, frame/call-stack discipline, recursion
invariants, termination and host/kernel/startup trust remain explicit open
gates. All non-CALL/RETURN sites remain open. No arithmetic safety, callee
implementation, function execution, source equivalence, whole-compiler
correctness or release authority follows. Unsupported input fails closed;
there is no fallback weakening or assumed success verdict.
