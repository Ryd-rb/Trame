# Untrusted selector / word refinement candidate

Standalone `!s2` Trame producer for complete independently supplied P19
`fN.problem.trc` / `fN.goals.trc` shards. It reads no compiler source, TCODE01,
inventory or obligation-author implementation. It grants no checker,
producer-match, compiler or release authority. No builds/tests or replay
were run by this writer. Source pin: `6080ea2d874b780df47a1633ca994de011b37029`.

## Interface and binding

```text
selector_candidate PROBLEM GOALS NEW_DIRECTORY
selector_candidate_controls PROBLEM GOALS
r_sel_package(c, problemRaw, goalsRaw)
    -> owned refs[exactProblemCopy, exactGoalsCopy, canonicalDerivation]
r_sel_package_drop(package)
```

Inputs are borrowed, nonnil immutable byte buffers. Returned buffers own
separate writable storage; drop the package once (nil-drop is permitted).
The final problem Artifact must be named `goals`, with the received goals'
EXACT byte count/SHA-256. Prior references remain untouched; circular or
misplaced goals/problem/derivation/verdict roles reject. The derivation binds
the COMPLETE received problem bytes. Problem/goals outputs are exact copies,
not reserialization; the new derivation is canonical compact without final LF.

Every supplied ID, D, H, conclusion and root order is retained. Empty shards,
missing sequents, duplicate IDs, unsupported goals, absent required register
relations and exhausted budgets fail the ENTIRE shard, never a partial prefix.
All roots are constructed before the CLI creates its fresh directory.
Existing destinations reject; I/O failures may leave unaccepted partial files
in the newly created private directory. Use a quiescent private parent:
existing host checks do not solve hostile path-replacement races. Require
exit 0 AND complete `trame.proof-generation/1`, `status candidate`,
`released ~`, including successful final stdout flush.

Captured failures clean retained state. Existing context/parser/container
constructors do not establish strong recoverable-OOM guarantees; end the
session after resource failure. Fatal host writes can exit without cleanup.

## Public goal grammar and proof construction

Goals are `[id [D H [eq SOURCE_EXPR WORD_EXPR]]]`. D contains separate
source/word Bool or Word(8/16/32/64/128) registers. H contains input-pair
and separate earlier source/word defining equalities. Supported terms:
variables, Boolean/Word literals, `eq`, `ite`, `lt`, `le`, `uint`, `sint`,
and internal decimal Int literals. LT/LE require Int interpretations.
Grammar/sort guards are NOT a kernel type/literal-range acceptance checker.

Only installed `hyp`, `refl`, `subst`, `lift`, and `weak` candidates are built.
Variable equations unfold only toward STRICTLY older reverse-indexed
variables, avoiding circular premises. Structural congruence composes every
operand, guard and arm; typed substitution shifts all free variables under
its added binder. Signedness/literals are not changed. Earlier supplied step
roots are reused only after exact domain-prefix and lifted hypothesis-prefix
matching, through explicit lift/weak nodes, not assumed previous conclusions.
This preserves small-step composition instead of repeatedly expanding the
whole selector chain. Unsupported orientations, different operators/literals,
and missing equalities reject rather than use samples, a solver or new axiom.

Exact-context sequent memoization shares earlier nodes. Final backward root
closure removes unused construction nodes and renumbers every reference.
This is untrusted construction bookkeeping, not inference validation.

Per call: each record <=4 MiB; 1..4096 goals; <=1024 domain entries and
<=2048 hypotheses per goal; depth <64; <=32768 construction proof nodes/cache
keys; 8,000,000 arena nodes; separate 20,000,000 construction and proof-value
operation budgets. Other allocator/container limits may stop earlier. These
are guards, not measured performance or peak-memory claims. Never drop sites
or split an independently selected function shard here to fit limits.

## Supervisor build, replay and controls

The local manifest reuses unchanged host adapters, compact/Artifact/data
helpers and existing byte-generator factories read-only. It imports no
inference checker or P19 implementation. EVERY source path is single-quoted
for the frozen startup manifest grammar. Preserve relative paths in isolated
scratch; copy this manifest to scratch `bootstrap/host/tools.trc` ONLY. With
a separately selected trusted startup, build/check `selector_candidate` and
`selector_candidate_controls`; retain program-specific input pins and all
exact source/tool/product identities. Do not modify protected installations.
For each complete shard, generate a fresh directory, then separately run:

```text
recovery-verify derivation OUTPUT/problem.trc OUTPUT/goals.trc OUTPUT/derivation.trc
```

Require exit 0 and `format trame.derivation-result/1`, `status checked`,
`released ~`. Independently validate every role pin, source/word decoding,
eager typing, tool-source/executed-tool match, inventory/cold-site completeness,
ordered returns and producer-match. Reconstruction's `producer_match open`
remains open. Two supplied records cannot detect a well-bound omitted goal
and newly authored problem: independent inventory completeness is essential.

The controls program requires four successful real-shard constructions with
repeatability, separate writable ownership, input retention and lifetime
checks, plus eight refusals: appended-LF goal bytes without rebinding; empty
shard; missing sequent; duplicate ID; supported first goal followed by an
unpaired-register goal; unsupported arithmetic; malformed problem syntax;
malformed but correctly bound goal syntax. Synthetic control problems
bind their own exact goals solely for refusal checks, not compiler authority.
Require exit 0 and `trame.proof-generation-test/1`, `packages 4`, `refusals 8`,
`status passed`, `released ~`. These controls do not check proofs.

Both entry points use a tag-aware diagnostic reporter: tagged M1 failures
carry an EXIT code in metadata[0], unlike core error kinds. Tagged rejection
exit 4 and unresolved exit 5 are preserved; core failures use the unchanged
`r_exit` mapping (ordinary invalid input/I/O 2, unsupported 3). Stderr is
plain `selector-candidate: CODE: 'DETAIL'`, checked through final flush; no
M1 tag is printed as an offset or interpreted as a core error kind. The
stdout candidate/control records are unchanged except refusal count 8.
Expected-refusal controls require the exact tag family, numeric exit/kind,
status code and (for tagged cases) input role 65536; unrelated failures do
not count. Recheck real CLI malformed records (exit 4, transport.syntax),
stale goal bindings (exit 4, binding.bytes) and missing/extra arguments
(exit 2, invalid-input); each must leave the output directory absent.
Also exercise missing/extra CLI arguments, existing sentinel file/directory,
unsafe/missing/denied parent, file write/flush/close and stdout failures:
nonzero, no accepted candidate; unsupported late goals leave the destination
absent. Fault injection is supervisor work, never protected-adapter edits.

For derivation rejection, take a nontrivial generated shard with a reachable
`hyp` node proving an input-pair equality. Change ONLY its hypothesis index
to unsigned `len(H)`, retaining its sequent, roots and problem/goals. The
separate checker must reject with `proof.index`. Reordered roots and changed
goal bytes against unchanged bindings must also reject. All replay/control
outcomes and actual P19 shard compatibility remain pending integration.
