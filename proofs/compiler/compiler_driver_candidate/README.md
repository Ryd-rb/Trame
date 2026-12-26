# Compiler-driver derivation constructor (P162)

Untrusted proof author for the fourteen P159 SINGLETON normal-return driver
statements. No checker, evaluator, compiler/interpreter, semantics import,
checked-status input, proof import or release authority is implemented here.
The worker has run no build, test, controls, profiler or kernel replay. The
fourteen authorized public `goals-0.trc` .. `goals-13.trc` were inspected read-only;
no peer generator, selected problem/product, checker or protected source was read.
Actual emission, resource capacity and every proof remain unverified until the
supervisor replays the frozen packet.

## Interface

Quoted-path local `manifest.trc` defines ONLY:

```text
compiler_driver_candidate PROBLEM GOALS NEW_DIRECTORY
compiler_driver_candidate_controls PROBLEM GOALS
```

Reusable library: `r_cd_package(c,problemBytes,goalsBytes)` returns three owned,
independent buffers in problem/goals/derivation order; release with
`r_sc_package_drop`. `r_cd_package_profiled` adds an optional owned-data diagnostic
sink, not an assumption or acceptance input. Original input buffers are borrowed.
One invocation requires one complete bare singleton goal list, empty H and the
exact public six-Word cut domain, empty witness domain, or single Word8 domain.
It constructs the literal supplied formula; it does not replace source/CODE Qs
with a favorable template or correlate actual executions by parameter names.

There is NO root-ID dispatch or acceptance list. Arbitrary valid lowercase IDs
are retained exactly; changing a name is neither proof nor rejection. Domain,
binder-free syntax and bounded construction capability determine support.
Independent P159 regeneration remains the authority for which exact D/H/B and
source/product bindings the requested ID denotes.

The ordered problem Artifacts must end in role `goals`, exactly binding the actual
goals bytes/count/SHA256. Circular or misplaced problem/derivation/verdict/goals
roles refuse. The derivation binds the complete actual problem, not a supplied
verdict or a reserialized problem identity. Output problem/goals are unchanged
byte copies; derivation alone is shortest canonical compact, with no final LF.

The CLI refuses existing output paths, constructs before making a directory,
rechecks both original file identities/bytes, writes goals and derivation before
problem LAST, rereads all three exactly and rechecks originals. Partial output is
unusable, not resumed or silently overwritten. No unproved partial root emits.
Exit4 is malformed/binding input, exit5 unsupported/unresolved/resource/internal,
exit6 I/O. Resource failure never proves falsehood or permits weaker statements.

## Actual finite proof construction

`decisions.trame` rederives this CLOSED helper inside the SAME earlier-node DAG:

```text
all Word8 t. (t=word8(0) OR (t=word8(0) -> false))
```

It has exactly 256 ascending literal `eval` premises and one `enum`. No imported
root, trusted helper result or new rule supplies the decision. It is lifted over
the actual domains, weakened only over the actual local hypotheses and opened by
`allE` at each exact sc/sp zero-test operand. The root13 result is its instance
at the arbitrary supplied Word8. No 65,536-pair enumeration, Word64 enumeration,
arbitrary Bool excluded middle, Bool equality reflection or comparison premise
is added to a selected root.

For source/CODE cut roots, explicit `orE` uses those derived decisions for the two
actual Word8 variables (at most four logical cases). Each case retains ALL exact
input cut values; it does not select a favorable cut, evaluate a helper or assume
an actual normal return. `normalize.trame` builds explicit `branch`, `proj`,
`refl` and capture-safe `subst` derivations on the supplied Qs. Guard proofs come
from the exact discharged cases or literal `eval`; no recursive search through
an unknown Q guard, hidden guard premise or unguarded Boolean split is used.
All complete ordered tuples survive: return triple, requested-call flag, all five
request-profile fields, and normal-cut label.

The iff directions use the actual normalized status observation. For a failure
case its equality with zero contradicts the corresponding derived negative guard;
`impE` obtains false and `absurd` discharges that particular implication case.
This is not a contradictory ROOT H or a proof that a helper returned. The reverse
direction and the coverage disjunction retain their exact antecedents/branches.
All selected H remain EMPTY. No input/output equality across actual executions,
comparison answer, returned value or compiler-correct predicate is seeded.

Closed witness terms are reduced by constructor equalities, guarded selection
and literal `eval` proposals on scalar/tuple constructor patterns. This is a
syntax-directed untrusted proof factory, not a standalone formula evaluator or
acceptance path: the existing kernel must independently check EVERY retained
step. The unequal-return witness includes complete returned tuples; the equal
witness also retains the unequal requested-call flags. The success witness proves
both instantiated success implications AND their explicit zero antecedents on
BOTH separately extracted Qs. These are nonvacuous mathematical witnesses, not
executions, favorable samples replacing universal roots, or payload codecs.

`package.trame` removes only unused speculative nodes by ordinary DAG
reachability/reindexing; every retained premise is earlier and every retained
node must replay. There are no omitted nodes, external reference IDs, checker
rules, theorem certificates or prior positive verdicts. Shared frozen factory
modules provide AST/canonical/artifact/cache/equality builders only. The new
Word8 helper and all logical cuts are emitted anew; shared byte-factory theorem
packages are never called or imported as proof results.

Bounds are unchanged: 4 MiB ordinary input/output, 32,768 proof nodes and bounded
cache entries, 2,000,000 construction work. Local syntax/normalization/proof depth
is96; literal-constructor depth32; there are at most two free Word8 zero-test
operands. Any exceeded bound is unresolved. Timings and peak capacity are not
predicted from syntax or prior components.

## Controls, diagnostics and independent replay

Controls consume the actual singleton packet. They cover deterministic repeated
construction; separate package/buffer ownership while retaining the first through
a second call; unchanged borrowed input bytes; parsed evidence bound to the REAL
problem and original ID; exact singleton root count; no final LF; independent
mutation/release and retained output. They also require malformed goals,
missing/stale/circular binding, missing/duplicate singleton roots, changed domain,
wrong nonempty H, and unsupported false formula to refuse. Expected unsupported
cases require their precise constructor message; allocator/search exhaustion
cannot masquerade as an expected exit5. Four seeded nonce/ID variants are freshly
bound and positively constructed, then rejected against stale original goals.
The renamed-ID positives specifically prevent name-based verdict acceptance.

All arenas, parser objects and retained cache keys are per call and released
between calls. At most two finished packages are retained together for ownership
correlation. Failure-only `trame.compiler-driver-profile/1` stderr precedes the
ordinary error after cleanup: case/phase, package stage/root, calls, proof work
and nodes, owned syntax-arena nodes/allocated node-region bytes, retained cache
keys, retained derivation and package bytes, evidence nodes and observed maxima.
These are OWNED-data counters, not host-private allocation state, rt_context,
OS RSS, measured wall time or acceptance. Unknown/unretained serialization
prefixes are not invented. Successful output has no diagnostic side record.

For supervisor replay, copy this manifest and its exact relative dependency
closure to an isolated packet; use it as scratch `bootstrap/host/tools.trc`, not
protected wiring. Independently admit startup/compiler/host/OS. Obtain separate
program-specific INPUT_PIN and CONTROL_INPUT_PIN from their own build receipts;
source base, HEAD, executable digest or another program's pin cannot substitute.
No pre-build input pin or receipt is invented here.

```text
START build compiler_driver_candidate NEW_EXECUTABLE
START check compiler_driver_candidate NEW_EXECUTABLE INPUT_PIN
START build compiler_driver_candidate_controls NEW_CONTROLS
START check compiler_driver_candidate_controls NEW_CONTROLS CONTROL_INPUT_PIN
NEW_CONTROLS PROBLEM_N GOALS_N
NEW_EXECUTABLE PROBLEM_N GOALS_N NEW_DIRECTORY_N
recovery-verify derivation NEW_DIRECTORY_N/problem.trc NEW_DIRECTORY_N/goals.trc NEW_DIRECTORY_N/derivation.trc
```

Run controls/emission/replay for EVERY exact singleton N=0..13: source cuts0..4,
CODE cuts5..9, witnesses10..12 and Word8 decision13. Require independent P159
source/product/problem/goal checks first, then all fourteen kernel exits0 with
`trame.derivation-result/1`, `status checked`, `released ~`. Join every job;
retain exact input identities, commands/settings/times, separate check pins,
output counts/hashes and failures. Candidate/controls stdout never substitutes.

On disposable output copies, preserve positive originals and require rejection
of: changed goal bytes with unchanged problem/derivation; an `enum` with a missing
literal premise; a changed zero-test byte at one closed premise; a `branch`
using the opposite guard; or a changed root context/reference. These are kernel
negative-control instructions, not a new local checker. Separately exercise
missing files, existing output path and changing original identity around CLI
I/O. No automated image tests or project execution are part of this worker task.

## Scope and open applications

Source freeze is `6080ea2d874b780df47a1633ca994de011b37029`; this constructor does
not authenticate it or any actual selected build. Independent P159 must bind the
complete original/selected CODE, exact acyclic CALL/EQ/IF/GO/RET profile, all seven
ordered calls and input origins, distinct entry tokens, destination/label
resolution, conditions/ordered arms, source/target reconstruction and every
request-profile slot. A source/product hash or positive control is not a logical
registration rule for those facts.

Every cut denotes a NORMAL helper return. Occurrence/termination/fault behavior,
helper semantics and unrestricted effects before/between driver requests remain
OPEN. Wnone is not absence of helper writes; Wyes describes ordered driver-owned
REQUESTS, not physical stores. Requested native call is not OS execution. Cut
labels are mathematical annotations, not P59 event tags or exit codes. Source
and CODE universal cut schemas are not correlated runs merely because their
formal parameters match. Pointer/scalar/capacity representations, caller grants,
arithmetic/memory validity, actual source/target step laws, normal-return
composition, reachability and faults remain separate obligations.

Compiler correctness A/B and actual execution applications remain explicitly
OPEN. No whole-function totality, safety, trace agreement, native correctness,
global history, unconditional compiler theorem or operational release follows.
