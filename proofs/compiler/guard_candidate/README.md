# Untrusted guarded scalar candidate generator

P32 owns only this directory, for the relayed P31 interface at compiler
source base `6080ea2d874b780df47a1633ca994de011b37029`. During this
assignment no separate independent generator/checker implementation was
inspected. P18 remains unchanged; its generic data/construction utilities
are reused read-only. No build, test, generation or verifier replay has
been run by this writer.

## Exact boundary and supported profile

The supplied problem/goals bytes select the work. The tool emits every
selected root in order, or refuses the WHOLE shard. It does not remove an
ingress, feasibility root or unsupported entry, rewrite goals, or choose
an alternative objective. Final goals binding, IDs and circular roles are
checked as input packaging, not as proof approval.

Supported roots:

* Joined entailment: D=[TupleSort], source-type-only H, and
  `[imp JOINED G]`, retaining the exact supplied binary Boolean tree.
* Ingress feasibility: D=[], H=[], and
  `[some TupleSort [and TYPE_BOUNDS Ri]]`.
* TupleSort contains 1..32 Int/Bool fields. Integer operands are canonical
  `[z DECIMAL]` literals or `[get [v 0] INDEX]` projections. Every Int
  field has finite inclusive source bounds; H may fold them with and.
* G has the exact cast lower/upper conjunction, or lower zero plus strict
  shift width 8/16/32/64/128, on a shared integer operand.

P31's independent package check remains responsible for complete/current
source roles, sites, spans, root variables, ingress inventory and residual
gates. This generator checks the final goals binding and binds the actual
problem digest; it does not resolve/authenticate the other source roles
or infer missing ingresses. Its three output files are not a replacement
for the original P31 package and retained input/site-map inventory.

## Construction and explicit limits

Every supplied positive disjunction in an entailment context is split
with orE. H, ancestor joins and each branch's facts remain in the exact
local context. andL/andR retrieve facts; impI discharges only the supplied
join premise. No cold, cyclic or same-destination alternative is pruned.

Positive integer orders propagate bounds through difference constraints.
Their paths generate lin candidates with unit coefficients and exact
nonnegative slack. Integer transfer equality yields both order directions
through reflexive order and typed subst; predicates lift the old tuple
variable below the fresh Int binder. No target range is added as a fact.

Feasibility search proposes a literal Int/Bool tuple from the source
bounds and Ri constraints. It opens the ORIGINAL body at that tuple,
emits a closed eval candidate and closes with someI. There is no evaluator,
inference checker or oracle implementation here: only the independent
installed kernel decides whether the closed instance and every step check.
Model-search constraints never become entailment hypotheses.

A raw negative integer guard is preserved, NOT silently complemented.
For example `[imp [lt X Y] -]` is not used as a newly asserted
`[le Y X]` in an entailment. Such polarity may guide witness search,
but the kernel checks the original closed Ri. Needed unprovided order
complements or Boolean definition-elimination steps cause refusal.

Other sorts, nested tuples/quantifiers, arithmetic operands, unexpanded
ite value/transfer terms and additional goal families refuse. Precise P31
tuple/polarity/select forms and real selected bytes are still needed to
establish actual slice coverage; none is claimed from this implementation.

Feasibility is LOCAL mathematical satisfiability, not real execution
reachability. Contradictory/unsupported selected cases fail, never gain an
unreachable-path exemption. Source correspondence, provenance of root
values, JOINED's coverage of actual executions, multi-hop loop invariants,
machine lowering/faults, memory/ownership, termination and emitted-code
refinement remain external. Earlier eager prefix operations retain their
separate OPEN definedness gates; later branches/selects cannot protect them.

## API, resources and evidence

`r_gc_package(c, problemRaw, goalsRaw)` returns owned refs
[original problem bytes, original goals bytes, canonical derivation bytes].
Inputs are immutable caller-owned loans. Returned buffers are independent;
consume once with `r_gc_package_drop`, including nil. No bytes borrow
an arena/input. Legal original spelling/final LF is preserved. The new
derivation alone is canonicalized, without final LF.

Full D/ordered H/B keys share proof DAG nodes, never merge distinct
contexts, and leave one ordered root per selected ID. Successful output
has no unused proof nodes. Limits: 512 goals, 32 fields, 256 facts,
64 model attempts/nested cases/conjunction paths, inherited 32,768 nodes,
2,000,000 work charges and 4,096-bit arithmetic. Each input AND the complete
wrapped derivation is bounded by 4 MiB; transport depth remains 128.
Exhaustion refuses instead of filtering. Independently rebind smaller shards.

Normal registered state is cleaned. The inherited constructors provide
no proved strong recoverable-OOM guarantee; resource failure is fatal to
the CLI attempt. No allocator, host or recovery theorem is claimed.

The CLI refuses existing/unsafe output, retains input identities/bytes,
generates before creating a directory, revalidates originals, writes fresh
problem.trc/goals.trc/derivation.trc, reads them back, and revalidates again.
Receipts bind actual problem/goals/derivation counts and digests, always
released ~. Candidate status is not checking; controls' passed status is
not proof approval. Require exit 0, the complete receipt and successful
flush. Exits 4/5/6 mean invalid input-binding / unsupported-resource-internal
/ I/O. Failed I/O can leave partial or complete fresh files without a usable
result. Use private quiescent parents; identity checks do not prove safety
against privileged concurrent path replacement.

## Supervisor build, replay and controls

manifest.trc is standalone; every path is explicitly single-quoted for
the frozen host driver. Do not install it or edit protected wiring. Copy
the exact selected relative files and this manifest to a fresh scratch
bootstrap/host/tools.trc, as documented for the existing generator. Freeze
startup, manifest, sources and settings before the supervisor batch.

```text
START build guard_candidate NEW_CANDIDATE
START check guard_candidate NEW_CANDIDATE INPUT_PIN
START build guard_candidate_controls NEW_CONTROLS
START check guard_candidate_controls NEW_CONTROLS CONTROL_INPUT_PIN
guard_obligations check compiler.trc MANIFEST_SHA256 P31_PACKAGE
guard_candidate P31_PACKAGE/problem.trc P31_PACKAGE/goals.trc NEW_DIRECTORY
guard_candidate_controls P31_PACKAGE/problem.trc P31_PACKAGE/goals.trc
recovery-verify derivation NEW_DIRECTORY/problem.trc NEW_DIRECTORY/goals.trc NEW_DIRECTORY/derivation.trc
```

INPUT_PIN and CONTROL_INPUT_PIN are independent PROGRAM-SPECIFIC source
closure pins from receipts, bound to the exact selected manifest/sources,
not product hashes or proof-branch HEAD. Startup/compiler/host/OS remain
trust inputs. Select/bind the checker separately, never from this manifest.
Require exit 0, format trame.derivation-result/1, status checked, released ~.
Retain the original complete independently checked P31 package.

_controls takes real PROBLEM GOALS, writes no files, and exercises repeated
construction, ownership/drop/mutation, exact preservation, problem binding,
complete ordered roots, 16 deterministic binding mutations, stale whitespace,
malformed/missing/circular problems, unsupported/mixed selections and duplicate
IDs. Its receipt binds the exercised inputs/candidate. No control has run
here. Original-file replacement, existing output, file/stdout write/flush/
close failures and capacity/fuel injection remain supervisor host controls.

Independent proof negatives: in scratch mutate a used lin coefficient/slack,
a transfer substitution predicate, or a someI witness while retaining its
instance proof. Keep goals/problem unchanged; replay must reject. Deleting
any required ingress/feasibility record must fail P31's independent inventory/
binding check, not qualify as coverage. No candidate/control receipt
replaces those checks or authorizes release.
