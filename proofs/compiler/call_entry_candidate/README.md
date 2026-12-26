# Named CALL-entry derivation candidate (P150)

Untrusted proof author only. This folder does not generate obligations, inspect
products, execute CALL, validate a transition system, or grant acceptance. It is
restricted to P149's one named `wp_set_record.s0 -> wp_flag` entry cut, including
its two successful Bool witnesses and resource-refusal witness. All other uses
remain residual. No callee output, RETURN effect, global history or release is
claimed. No build, test, controls run or kernel replay was performed by this
worker. The authorized public P149 goals were inspected read-only: 72,147 bytes,
SHA256 `51f2e9d2a933a6d19d57f1ad86ec5614b64ece5238c92303b6aad5de15afddc1`.
Their syntax matches the supported construction families; this is not replay.
Supervisor build, controls and kernel replay of the exact full packet are required.

## Interface and binding

The quoted-path `manifest.trc` defines ONLY `call_entry_candidate` and
`call_entry_candidate_controls`. There is no protected/shared wiring change.

```text
call_entry_candidate PROBLEM GOALS NEW_DIRECTORY
call_entry_candidate_controls PROBLEM GOALS
```

Reusable entry: `r_ca_package(c, problemBytes, goalsBytes)` returns three owned,
independent byte buffers, in problem/goals/derivation order. Release them with
`r_sc_package_drop`. Caller buffers are borrowed and unchanged. Every call owns
its proof arena, syntax caches and retained cache keys; scratch and partial
packages are unwound on construction failure. No imported proof, root reference,
verdict, prior certificate or assumed helper result supplies a premise.

Require one complete four-root bare goals list, in this exact order:

1. `call-entry.wp-set-record.s0`
2. `call-entry.witness-false`
3. `call-entry.witness-true`
4. `call-entry.witness-refusal`

The main root must have the exact 24-entry public typed D and 20 H entries.
Witnesses must have the exact nine-entry public D and empty H. Their actual
formulas are consumed unchanged, not reconstructed from a favorable sample.
This is a proof-construction capability check, NOT independent regeneration or
semantic admission of P149. Exact independent P149 goal/problem bytes remain the
authority; structural profile checks here cannot substitute for them.

Every ordered problem Artifact is decoded; its final role must bind the supplied
goals bytes exactly. Circular/misplaced `problem`, `derivation`, `verdict` or
`goals` roles refuse. The generated derivation binds the complete actual problem
bytes, including size and SHA256. Legal alternate input whitespace is preserved,
not normalized into a new identity. Output derivation alone is canonical compact
`trame.derivation/1`, with no final LF. Problem and goals are byte-exact copies.
A changed proof-author source packet requires separate admission, even if a
problem reference continues to match: source names/digests are not executable
self-authentication.

The CLI refuses an existing output path. It constructs the WHOLE certificate
before making a directory, rechecks original file identity and bytes, writes
`goals.trc`, `derivation.trc`, then `problem.trc` last, rereads all three exactly,
and rechecks both original inputs. A failed/partial directory is unusable, never
silently completed or overwritten. It is not a checked receipt.

## Construction, not evaluation authority

`syntax.trame` builds explicit equality symmetry/transitivity/congruence using
`refl` and capture-safe `subst` predicates. `normalize.trame` builds projection,
functional-map lookup and guarded selection derivations. Each reduction retains
an equality from the original term. Scalar aliases use GIVEN variable equality,
always toward a literal or lower variable index. Canonical argument equations
are used as hypotheses, never recursive rewrite axioms. Complete banks, frames,
values, both events and byte maps are preserved; no map extensionality, physical
alias premise or arbitrary Boolean split is introduced.

Only literal Bool/scalar constructor patterns propose closed `eval` steps.
In particular the refusal fact involving `not(status=0)` uses closed literal
status evaluation, not a proof of a proposition converted into Boolean equality.
Unknown Bool inputs are not equated with truth constants. Payload `ite(bit,1,0)`
can remain symbolic; parent-bank equality transports its independently evaluated
bit across sides. A branch step requires an actual proof of its precise guard
or precise negation, not an unguarded case split.

`linear.trame` proposes small zero/one-premise `lin` certificates with literal
nonnegative slack. It synthesizes coefficient vectors for variables, bounded
Int literals, add and sub only. The kernel still checks every coefficient and
claim; this is not an independent evaluator/checker. It derives the successful
register/frame inequalities from the discharged Good guard and derives
`clock+1 <= budget` from the exact integer clock guard. No equality is obtained
from ordered inequalities. For a lower-stack query, assuming key equality
transports the GIVEN strict query/depth comparison to a literal negative linear
form, discharges that equality, and supplies the non-overwrite lookup premise.
Explicit inequality hypotheses similarly support arbitrary own-bank/stack
queries. There is no enumeration, saturation, new rule, rule fallback or proof
identity by `le`.

`generate.trame` uses only hyp, and introduction/projection, implication
introduction/elimination, disjunction introduction, the equality/lookup/branch
steps above and lin/eval. Small constructive witnesses use the exact substituted
H/guard formulas, not contradictory contexts or an execution witness. The
refusal completed clock is the input clock itself, as clarified in P149.

`package.trame` retains all four roots in one DAG. A data-only reachability pass
removes speculative unused candidate nodes and reindexes strictly earlier
premises. It does not evaluate formulas or choose accepted proof nodes. Every
retained node must replay in the independent kernel, and every mandatory root
must be constructed before ANY package is returned. Unsupported/malformed input,
missing roots/premises, changed domains/order, exhaustion or an unresolved leaf
has no partial emit or success fallback.

Bounds are not enlarged: original/ordinary output 4 MiB inclusive, 32,768 proof
nodes, 2,000,000 construction work, finite caches with the same node cap. Local
tactic depth is 96; affine synthesis is restricted to 64 variable indices,
32 expression levels and Int literal magnitudes at most 1,000,000. Exceeding an
authoring bound is unresolved, not evidence of falsehood or permission to weaken
P149. Capacity and timings are unmeasured pending the supervisor's actual run.

## Controls and independent replay

Controls consume the real complete four-root inputs. They require deterministic
independent package/buffer ownership, unchanged original bytes, exact bound
problem identity in parsed evidence, all four ordered output roots, and no final
LF. Mutating a second result must not alter a first retained result. Repeated
construction releases complete local arenas between calls, rather than retaining
one search arena across the lifecycle loop. This is functional lifecycle evidence,
not a claim of measured allocator high-water memory.

Negative author controls cover a missing root, missing H entry, an unsupported
false witness, changed root identity/order, and removal of the parent-bank join
without changing H count. Further cases cover malformed goals, absent goals
Artifact, circular evidence role, and stale exact goals binding. Four seeded
pseudorandom suffix/nonce variants exercise legal alternate original bytes and
exact problem/goal binding; each is positively constructed, then rejected against
the different original goals bytes. No controls run the kernel, bless a proof,
execute assembly or inspect independent obligation implementation.

For supervisor replay, copy this manifest plus the exact relative source closure
to an isolated scratch packet; use the local manifest as scratch
`bootstrap/host/tools.trc`, never edit protected wiring. Independently admit the
startup/compiler/host/OS. Obtain separate program-specific `INPUT_PIN` and
`CONTROL_INPUT_PIN` from their own build receipts. HEAD, source base, executable
hash or another program's pin is not a substitute; no pre-build pin is invented.

```text
START build call_entry_candidate NEW_EXECUTABLE
START check call_entry_candidate NEW_EXECUTABLE INPUT_PIN
START build call_entry_candidate_controls NEW_CONTROLS
START check call_entry_candidate_controls NEW_CONTROLS CONTROL_INPUT_PIN
NEW_CONTROLS SELECTED/problem.trc SELECTED/goals.trc WINDOW_0_TO_12
NEW_EXECUTABLE SELECTED/problem.trc SELECTED/goals.trc NEW_DIRECTORY
recovery-verify derivation NEW_DIRECTORY/problem.trc NEW_DIRECTORY/goals.trc NEW_DIRECTORY/derivation.trc
```

Require independent regeneration/checking of the selected P149 original/product
binding FIRST. Require all four exact roots, then kernel exit 0 with
`trame.derivation-result/1`, `status checked`, `released ~`. A candidate/controls
stdout record never substitutes. Join every build/replay/control job before
success. Retain the immutable input identity, command/settings, start/end,
failures, output byte counts/digests and program-specific check pins. No worker
execution result is asserted here.

On disposable copies, also replay with unchanged problem/derivation and appended
LF on goals (must reject binding), mutate one reachable `lookup` into `refl`
without changing the claim (must reject inference), and alter a required root's
node reference/order (must reject roots/context/binding). Keep positive originals
unchanged. Exercise missing input files, preexisting output directory and changed
input identity around the CLI separately; require no usable partial evidence.

## Trust and always-open joins

The source base is `6080ea2d874b780df47a1633ca994de011b37029`; this constructor
does not authenticate it. Original/product/CODE equality, exact named-use
selection, signatures, operand/destination/live relationship, both independent
use vectors, all source/target coordinates, spans and full inventory complement
must come from independent P149 registration. This proof author does not read
that implementation, its output authority, protected compiler or checker.

The public normalized typed input-bank equality is deliberately strong. Backing
banks may differ and alias other mathematical maps; no freshness is assumed.
Actual backing storage, permissions, operand evaluation/type realization,
physical alias behavior, active-prefix/frame correspondence, raw255/fault
alternatives, actual resource/fuel2 guards and fault order, paid/completed clock
interpretation, instruction/commit/hooks and return-control interpretation stay
OPEN. The integer budget implication is ONLY arithmetic sufficiency.

P149's source first-word coordinates and P147's source instruction ordinals are
not identified. `p149-p150-boolcell-and-ip-projection` remains an explicit OPEN
projection join to the public `wp_flag` SELECT/RETURN profile. Its BoolCell and
WordCell carriers are not implicitly P122 V. No P122 theorem is imported, and
this local direct-clock refusal form is not called byte-identical P122 transport.
Payload `ite(bit,1,0)` is the declared forward observation projection, not an
inferred runtime codec. Physical safety, reachability, actual execution,
callee/RETURN behavior, global P59 alignment/history and operational acceptance
remain unresolved regardless of any future successful local replay.

## P150-02 bounded control windows and failure evidence

The supervisor reported P150-01 build/check success for BOTH programs and kernel
success for ALL four roots: 2,247,363 derivation bytes, 3,504 ms construction.
The aggregate lifecycle controls instead exhausted host allocation after 29,203
ms. Its old error did not identify a case or factory phase. This evidence does
NOT establish whether the cause was cumulative allocator pressure, a particular
negative search, evidence parsing, or another retention path. No allocator leak,
RSS high-water figure or precise failing case is asserted without measurements.

P150-02 changes no D/H/B, proof rules, tactic, construction budget, capacity,
limits, source binding or acceptance contract. The five proof-producing files
(storage, syntax, linear, normalize and generate) are unchanged. The package
wrapper now accepts an optional owned-data profiler for controls; the normal
library/CLI supplies nil and has the same output construction. Success produces
no diagnostic. The controls retain the original aggregate command, but that
unmeasured cumulative route is NOT the recommended replay after the observed
failure. No same-process allocator behavior is presumed repaired.

Instead, an optional explicit decimal WINDOW selects a genuinely independent
mandatory case in a fresh external process. Each window contains at most TWO
complete factory calls; no internal processes, hidden spawning, host allocation
introspection, fixture substitution or lifted cap is used. Pair determinism,
retained-buffer ownership and evidence checks still execute together in windows
0 and 9..12, never split into separate calls which could lose their correlation.
A same-process factory call still must construct all four roots before returning.
The caller, not this program, starts each fresh process. This contains cumulative
process lifetime without speculating about or modifying the host allocator.

ALL thirteen windows are mandatory. They are exactly the prior cases, including
all four original pseudorandom seeds/suffixes, not a smaller replacement suite:

| Window | Mandatory case |
|---|---|
| 0 | Original pair: determinism, exact input copies, independent mutable buffer ownership, parsed bound problem, all four ordered roots and final-LF check |
| 1 | Missing fourth root |
| 2 | Missing main H entry |
| 3 | Unsupported false witness |
| 4 | Changed mandatory ID/order |
| 5 | Missing parent-bank join with unchanged H count |
| 6 | Malformed goals |
| 7 | Missing goals Artifact |
| 8 | Circular derivation role |
| 9 | Original pseudorandom binding round 0: full positive pair AND stale original-goals rejection |
| 10 | Original pseudorandom binding round 1: full positive pair AND stale original-goals rejection |
| 11 | Original pseudorandom binding round 2: full positive pair AND stale original-goals rejection |
| 12 | Original pseudorandom binding round 3: full positive pair AND stale original-goals rejection |

Each window stdout is `trame.call-entry-control-window/1`, with `complete -`,
`mandatoryWindows 13`, its window number, and actual original problem/goals byte
counts and SHA256. A single `window-passed` is NEVER aggregate controls success,
proof acceptance or release. The supervisor must join all 13 exit-zero records
with no missing/duplicate window, the SAME exact original input hashes and the
SAME independently check-bound controls program/input pin. Any failed, absent,
changed-input or changed-build window leaves the suite unresolved. Kernel replay
of the main certificate remains separately mandatory. The ordinary two-argument
aggregate command preserves its earlier all-cases behavior and output; using it
is optional and it may still hit the unmeasured cumulative resource problem.

Exact external process invocations (same admitted NEW_CONTROLS in every line):

```text
NEW_CONTROLS SELECTED/problem.trc SELECTED/goals.trc 0
NEW_CONTROLS SELECTED/problem.trc SELECTED/goals.trc 1
NEW_CONTROLS SELECTED/problem.trc SELECTED/goals.trc 2
NEW_CONTROLS SELECTED/problem.trc SELECTED/goals.trc 3
NEW_CONTROLS SELECTED/problem.trc SELECTED/goals.trc 4
NEW_CONTROLS SELECTED/problem.trc SELECTED/goals.trc 5
NEW_CONTROLS SELECTED/problem.trc SELECTED/goals.trc 6
NEW_CONTROLS SELECTED/problem.trc SELECTED/goals.trc 7
NEW_CONTROLS SELECTED/problem.trc SELECTED/goals.trc 8
NEW_CONTROLS SELECTED/problem.trc SELECTED/goals.trc 9
NEW_CONTROLS SELECTED/problem.trc SELECTED/goals.trc 10
NEW_CONTROLS SELECTED/problem.trc SELECTED/goals.trc 11
NEW_CONTROLS SELECTED/problem.trc SELECTED/goals.trc 12
```

Expected unsupported controls now require the PRECISE prescribed refusal message,
not just exit 5. In particular host allocation/search-budget exhaustion must NOT
masquerade as the expected unsupported false-witness or missing-join result.
This strengthens error discrimination; no mandatory refusal is dropped.

On unexpected failure, a bounded `trame.call-entry-controls-profile/1` stderr
record precedes the ordinary error AFTER owned cleanup. It includes window,
control phase/case, factory calls started/succeeded, active package stage/root,
actual proof node/work counters, owned syntax-arena nodes and allocated node
region bytes, retained cache-key byte totals, last completed derivation bytes,
currently retained first/second package byte counts and parsed-evidence node
count. Maxima are observations of those OWNED factory regions/caches before
release, not OS/allocator totals or RSS. Failed serialization may have no retained
derivation; no guessed prefix length is reported. The diagnostic reads only
public proof-factory/data structures owned by this invocation, never rt_context,
host-private memory or a checker verdict. No success diagnostic is emitted.

Control phases: 10 inputs; 100 first factory; 101 second factory; 102 evidence
parse/check; 103 ownership mutation; 200 mutation assembly; 201 expected
unsupported refusal; 300 malformed; 301 missing Artifact; 302 circular role;
400 randomized input assembly; 402 stale binding; 500 window receipt. Package
stages: 1 problem parse, 2 goals binding, 3 goals parse, 4 own context construction,
5 current root, 10 DAG compaction, 11 attachment construction, 14 serialization,
15 completed. All-ones root means no active root. These diagnostics distinguish
case-local resource/search failure from the previously unlocalized aggregate
failure when the supervisor replays; they do not themselves establish a cause.

No P150-02 builds, tests, process windows, timing/profiler runs or kernel replay
were performed by this worker. The bounded-window repair path and new diagnostics
are frozen for supervisor measurement, with no claimed validation result.
