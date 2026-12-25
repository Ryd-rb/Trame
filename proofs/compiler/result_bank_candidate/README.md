# Successful finite result-bank restoration candidates (P97)

Untrusted Trame producer of ordinary `trame.derivation/1` candidates for the
independently selected P96 result-bank goals. This is supplementary successful
payload restoration, **not** P72 family9, an arbitrary-index partition,
callee-success proof, caller-validity proof or release certificate. No P72
module is imported or edited. No checker/evaluator or compiler reconstruction
is implemented here. No generated proof matrices/artifacts are checked in.

## Exact public contract

`V = [Tuple Nat [Word 128] [Word 64] Bool]`, `K = [Map Int V]`.
`Z(j) = [z 'j']`; `A(d,j) = [add d Z(j)]`, including the literal zero case.
Starting with OLD B, U(j+1) puts `read R Z(j)` at `A(d,j)` in U(j), in actual
ascending order. No readback equality is assumed in the input context.

The independent arity set S comes from **all actual function signatures**,
cross-checked against every actual CALL/RETURN. No function count, observed
arity set or repeated-operand pair matrix is embedded in this candidate.
P96's declared result capacity 16 is its own fail-closed admission limit.
Roots for each admitted k, ascending, remain exactly in supplied order:

| Family | Domain/context and conclusion |
|---|---|
| `rb-z-k-zero` (k=0 only) | `[K K Int]`; no H; U0 equals OLD B |
| `rb-z-k-read-j` | Same D, no H; updated slot j reads ordered result j |
| `rb-z-k-alias-j` | `[K K Int Int]`; `eq x A(d,j)`; aliased readback |
| `rb-z-k-pair-j` | `[K K Int K K Int]`; destination equality followed by all k ordered result-input equalities; each side's restored slot read agrees; OLD banks remain arbitrary and unpaired |
| `rb-z-k-share-j-l` | `[K K Int]`; only an actually observed repeated-return-operand pair; result-input equality implies updated-read equality |
| `rb-z-k-frame` | `[K K Int Int]`; right-associated conjunction of all `imp (eq x A(d,j)) -`, ending in `+`; empty H at k=0; exterior read equals OLD-bank read |
| `rb-n-k-read-j` | Separate exact U-N update: **both** payload and destination ordinals use `toZ N(j)`, not Z(j) |

`N(0) = [n '0']`; `N(j+1) = [succ N(j)]`. Finally, `rb-prefix-p`, ascending
from zero through max(S), has D `[K K Int [Map Nat K]]`. H gives exactly
`read W N(0) = B` and each ordered recurrence through p. The conclusion is
`read W N(p) = U-N-p(B,R,d)`. This is an arbitrary W constrained by those
recurrences, not a reconstruction that silently chooses W. Source/target
variables, exact ordinal constructors, aliases, result types and list order
are preserved. `add d (z '0')` is never collapsed to d, and no equality
between `toZ(N(j))` and `Z(j)` is asserted.

## Independently bound consecutive fragments

The owner reports that host build/check passed, while whole-input generation
and lifecycle encountered `compact node storage exceeds input bound` on the
public 231-root input. This task does not raise an arena, byte, node, work or
depth cap. Continued refusal of the oversized aggregate is appropriate; no
aggregate certificate or replay is claimed.

P96 is to supply mandatory fragments of at most four consecutive roots, with
identical D/H/B formulas and preserved global order/bindings. Use each
fragment's own independently emitted `problem.trc` and `goals.trc`. Do not
pair fragment goals with the aggregate problem or rewrite its goal digest by
hand. Selection/completeness/consecutiveness belongs to the independent
producer's whole-CODE admission and retained coverage, not this candidate.

There is no full-family/count/first-ID assumption in the proof dispatch or
controls. Every received nonempty fragment starts a fresh proof context and
emits exactly its received ordered roots. A fragment may begin/end inside
an arity family, contain only prefix-history roots, or contain a single
root. Each prefix root already supplies its own full base/recurrence H;
no preceding root certificate, previous process or earlier fragment is a
proof premise. No sub-selection, automatic splitting, root renaming,
formula substitution or dependency on an aggregate proof is performed here.

Shared packaging retains the transitive closure of these roots, remaps
backward references and drops disconnected construction nodes before
serialization. Controls additionally parse every successful package and
compare its root count, exact ordered IDs and in-range root references with
the **received fragment**, for the original plus all four repeat packages.
This is a non-inference transport check, not a second checker; exact claims,
backward references, complete closure and inference still require the
separate kernel replay.

For every independently emitted fragment, run the same controls and
candidate programs with that fragment's exact inputs, then replay its exact
outputs separately. A usable fragment does not establish complete-family
coverage: the owner must join all independent fragment receipts and confirm
no missing/overlapping ranges, unchanged formulas and preserved original
order/bindings against P96's complete selected set. Measure per-fragment
construction/output limits; at-most-four selection is not a measured fit
guarantee. Any residual capacity failure remains a refusal, never a partial
proof. Small-fragment controls use the same lifecycle and negative probes,
not the rejected aggregate as a hidden input.

## Construction method and limits

The quoted-path manifest reuses existing data factories, shared canonical
packaging/DAG helpers, binder/congruence helpers, simulation constructors and
the **read-only integrated P76** helper module. Long helper implementations
are not copied. This manifest imports no oracle, inference implementation,
P72 module or independent obligation generator.

- `lookup` reads the last relevant actual put. Exact same keys use `refl`;
  differing slots require a proved negative key equality. Earlier puts are
  traversed only after that explicit negative premise.
- To distinguish `add d ordinal-a` and `add d ordinal-b`, the construction
  requires the exact same base and distinct bounded nonnegative ordinals.
  Under a local key-equality assumption it first emits reflexive integer
  `le`, transports that order with typed `subst`, then emits a coefficient-1,
  zero-slack `lin` contradiction with strictly negative constant. `impI`
  discharges the equality. No `lin` result is reinterpreted as equality.
- Exact-constructor Nat ordinals are recognized as `toZ` of a successor spine
  rooted at `n '0'`. Their count selects the order orientation only. The
  actual constructors remain in every proof; the installed linear rule must
  normalize them itself. Arbitrary Int/Nat equality and unrestricted index
  case splits are not supported.
- Alias equations transport the read key by `subst` before lookup. Reversed
  explicit NE premises are oriented by symmetry under a discharged equality
  assumption. Exterior conjunctions are projected in original order.
  A supplied exterior disjunction may be eliminated with `orE`; only the
  recognized `x < d` or `d+k <= x` branches justify an order contradiction.
- Pair/share conclusions are composed from actual readbacks and the supplied
  payload-input equalities. There is no OLD-bank pairing or extensionality.
- Prefix roots unfold the **supplied** W recurrences and use ordered put
  congruence and reflexivity. No inductive hypothesis at an arbitrary index,
  equality/inequality partition, or cross-constructor conversion is introduced.

Every received root is constructed in order or the entire package call
fails. Unsupported atoms, changed constructor/arity, missing premises and
exhausted resources refuse; no root is omitted, weakened or asserted. The
producer is not an independent catalogue of admissible goals or an
acceptance authority. The separate kernel must check every exact root,
context, type, substitution, lookup, linear certificate and closure.

Shared guards apply: each ordinary input/output is at most 4 MiB; 4,096 roots,
32,768 candidate nodes, context-domain/hypothesis limits 1,024/2,048, syntax
and strategy depth below 64, bounded work/arena and native host resources.
These are refusal limits, not measured allocation/time guarantees or proof
that every admitted shard fits. Offset decimal construction is bounded by
u64; Nat successor-spine inspection is bounded below 65. No arbitrary-size
literal evaluator is implemented. Actual complete-shard byte/node counts,
backward references and exact final replay remain owner-run gates.

## Input binding and ownership

```text
r_rb_package(c, problemRaw, goalsRaw)
    -> owned refs[exactProblemCopy, exactGoalsCopy, canonicalDerivation]
r_rb_package_drop(package)
```

Inputs are borrowed immutable byte buffers. Returned buffers/container own
independent storage and are dropped once; nil-drop is permitted. The final
problem member must bind the received goals' exact byte count and SHA-256;
the derivation binds the entire exact received problem. Original spelling
and framing are preserved for both received subjects. NEW derivation bytes
are canonical compact (minimal quoting, sorted map keys, single spaces,
UTF8, no BOM/final LF). LF-framed stdout is not a hashed object.

Preflight captures parsers before using existing compact parser helpers,
then delegates complete packaging to the shared producer path. Ordinary
captured state is cleaned on refusal. Shared constructors do not establish
a strong recoverable-OOM guarantee: stop after resource failure, rather than
claiming the session can safely recover. Fatal host writes can exit without
running ordinary cleanup. No hostile concurrent path-replacement protection
beyond the existing host is claimed.

## Mandatory original-source/CODE gate

The independent public interface is:

```text
result_bank_obligations emit|check compiler.trc CODE_WORDS DIR
result_bank_obligations controls
```

Run against the original frozen repository, source base
`6080ea2d874b780df47a1633ca994de011b37029`, **not** scratch's replacement host
manifest. P96 must use its integrated read-only P27/P57 closure to reread the
pinned original parts, reconstruct and compare the **complete selected CODE
bytes**, and decode/match every function, block and CALL/RETURN, signatures,
result lists, types/order, callee and destination, including cold sites. No
supplied coverage/digest-only authority, representative sample, baked-in
function count or reconstruction fallback is accepted. Its exact received
problem/goals are the only proof inputs to this CLI; a supplied math package
alone cannot establish that source/CODE gate. This producer does not duplicate
or import the independent reconstruction implementation into proof search.

P96's exact coverage/source/CODE subjects and all role/dependency pins must
be independently checked; package binding alone does not read or validate
every subject named by the problem. Actual typed encoding into V, successful
callee outcome, caller validity, reachability/progress, physical memory and
all original P72 family9 obligations remain external/open. No completion or
unknown-success premise is added to a selected root.

## Owner-run build, controls and replay

Copy the exact manifest-selected relative source closure to a fresh private
build tree. Copy this local manifest **only** to scratch
`bootstrap/host/tools.trc`. Source paths stay single-quoted as required by
the host grammar. Freeze startup identity, exact sources/manifest, settings
and both independently derived program-specific INPUT_PIN values. Use an
absolute trusted startup executable, not PowerShell's `start` alias:

```powershell
& $Start build result_bank_candidate $Candidate
& $Start check result_bank_candidate $Candidate $CandidateInputPin
& $Start build result_bank_candidate_controls $Controls
& $Start check result_bank_candidate_controls $Controls $ControlsInputPin
```

Check every exit immediately; source/manifest edits invalidate previous
pins. Each pin binds that program's ordered inputs, not its product hash or
Git HEAD. Existing startup/compiler, host adapters and OS remain explicit
trust inputs. No protected wiring, installation or release changes here.

After the independent original-source/CODE gate, with absolute subject and
new private output paths:

```powershell
& $Controls $Problem $Goals
& $Candidate $Problem $Goals $Out
& $Checker derivation (Join-Path $Out 'problem.trc') (Join-Path $Out 'goals.trc') (Join-Path $Out 'derivation.trc')
```

Require exit 0 for each. Controls report `trame.proof-generation-test/1`,
`calls 12`, `packages 5`, `refusals 7`, `status passed`, `released ~`;
generation reports only `status candidate`, `released ~`. Require the exact
separate checker result
`!1 (format trame.derivation-result/1 released ~ status checked)` **and exit
0**. A candidate receipt/process launch is not a checked verdict.

Controls compare five whole generated packages, mutate/drop independently
owned results and retain originals, test input ownership, and refuse a
missing library input, malformed compact problem, unsupported local strategy
and four reproducible length-seeded pseudo-random one-byte goal mutations
under the received binding. Root transport is also audited in all five
successful packages. They do not measure leaks, prove inference,
recover from OOM or inject host I/O faults. There is no stored synthetic
accepted obligation catalogue or checked-in private/generated artifact.

Batch all independently selected consecutive fragments covering the full
arity sets and prefix families before validation; validate each fragment on
its own exact problem/goals and join every receipt.
Retain input/product/tool identities, exact commands/settings, stdout/stderr,
start/end, failures, byte/node counts and isolated timings. Independently
mutate order/offset/alias/result position, shared-pair condition, frame NE,
linear/substitution premises, W base/recurrence, Nat versus Int constructors,
root/context/binding, missing or unused nodes; no mutated obligation may
inherit acceptance by name. Test missing/extra CLI arguments, unsafe/existing
outputs with retained sentinels, missing/denied parents and oversized input.
Exercise file and stdout zero/error/invalid-count writes and flush/close
failures, including final stdout flush itself. Positive short writes must
complete. Require nonzero exit even after candidate text/files appear;
missing isolated fault-injection coverage stays pending. Partial files only
in a newly created private output directory have no acceptance authority.

No builds, controls, obligation-tool execution or checker replay were run by
this task. No successful source/CODE or whole-shard verdict is claimed.
