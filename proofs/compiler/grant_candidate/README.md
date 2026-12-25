# Grant ledger candidate (P92)

Untrusted Trame !s2 proof constructor for the P91 permission-ledger slice,
compiler base 6080ea2d874b780df47a1633ca994de011b37029. No build, test,
project execution, compiler/CODE regeneration or kernel replay was run by
this writer. INTERFACE.md records the proposed formulas, received exact
math supplement and constructibility blockers. The complete public P52-link section and both parts of the fixed math
array are received. Static review targets the eight constructible fixed
singletons listed in INTERFACE.md; the three exact-equality gates remain
refused. Precise singleton bindings/replay are pending, not claimed complete.

## Exact equality boundary and effects

Q is an arbitrary positive Int witness scale. Current A,B,R are nonnegative,
A+B+R=Q is represented by BOTH orders, and 0<=t<=A transfers to A-t,B+t,R.
R includes the complete rest of the world, including in-flight shares.
There is no fixed Q=1, silently integralized dyadic model, empty-holder
exemption or inferred actor/recipient identity. Arithmetic bounds and paired
conservation are real linear derivations. Supplied Int EQ facts are used by
subst to derive orders; no reverse orders-to-EQ inference is installed.

P52 LOAD needs a positive per-byte share. Its STORE guard is exact EQ of
that byte's permission numerator to Q, not a paired-order surrogate. The
move-all-required-gate and merge-required-gate remain OPEN, and even the
conditional move-all-exact helper can leave the unproved symbolic identity
EQ(0+Q,Q). No extra equality is assumed. A selected unsupported equality
refuses the whole shard; provide independently selected constructible
shards, never delete an open member and credit an incomplete aggregate.

Point transfer uses both actual puts in the post tuple. proj, lookup,
whole-expression subst and exact unequal-key frames recover both written
values and unchanged rest/world values. This is a separate logical grant
transition, not a second LOAD/STORE effect: P52 leaves its permission map
unchanged on actual memory operations. Positive share does not by itself
prove initialization, liveness, alignment, ranges or the complete success
predicate; STORE need not start with initialized data bytes.

Global allocation identity/freshness/disposal, holder completeness, exact
rational/dyadic scale instantiation, actual actor-byte map interpretation,
edge-wise permission transport, calling histories and physical effects stay
OPEN. P91 must authenticate and independently regenerate the full actual
compiler originals/partition/CODE census, all cold LOAD/STORE sites, widths,
original P52 judgment references and exact defined/fault/mapping identities.
The producer preserves that supplied problem but does not inspect or
substitute the independent P91/P52/P33 implementation or select sites.

## Exact received P52 permission links

The link schema has D=[P:Map Int Int,Q:Int,O:Int], H=[0<Q,forall x,
(O<=x and x<O+w)->G(P,Q,x)], and a balanced conclusion containing G at
EVERY O+i for 0<=i<w. G retains lower/upper bounds and positive LOAD or
exact EQ STORE authorization. Existing guarded allE/conjunction projection
and literal-offset linear proofs handle this interaction without code or
premise changes. Both state sides and the original indices/directions are
retained by P91's authoritative links/reference records; class distinctions
remain separate even when permission op/width schemas dedupe.

Establishing the range-universal premise from ledger/calling history is
OPEN. Complete CODE/source/site comparison, all cold sites, widths and the
original full defined/fault judgments must still be independently bound and
regenerated. No P52 effects/frame/readback roots are duplicated here. A
checked permission factor does not establish the remaining access guards.

## Construction and API

Read-only dependencies: P52's map/frame proof helpers, scalar/selector data
and proof factories, xbytes term and affine-witness builders, and P42's
input/error transport. No checker, evaluator, native generator or inference
oracle is imported. The common q producer layout is frozen by those source
bytes. Arithmetic search uses up to five unit-weight order premises with
exact slack and a proved zero order, bounded to 64 order facts. Actual EQ
premises, definitions and map/projection readbacks are preserved as proof
nodes. Closed factories contain only five fixed split/merge identities,
not an arbitrary arithmetic-equality evaluator. Universal contracts use
explicit allI/allE and prove their instantiated guards. Other shapes stop
unresolved, never a proof of impossibility.

r_gc_package(c,problem_raw,goals_raw) borrows both inputs and returns owned
refs[3]: exact problem, exact goals, canonical derivation with no final LF.
Drop once with r_gc_package_drop (nil permitted). Outputs do not borrow the
arena; independent calls own separate buffers. All selected roots and their
entire transitive closure are required. Roles are neither folded nor
filtered; duplicate/circular/misplaced roles and goal IDs refuse. Final
goals binding, source bytes and root sequents are checked for identity,
not source-to-goal correctness. Other role contents require separate admission.

Limits inherit 4 MiB records, 4096 goals, 1024 domains/2048 hypotheses,
32768 nodes, depth 64 and 20,000,000 construction work units. Integer/arena
and host bounds also apply. Budget/OOM failure is terminal; no strong
recoverable-OOM cleanup of every inherited temporary is claimed.

## Reproduction and pending controls

Copy every manifest-selected relative source into a fresh private scratch
root and put this manifest at scratch bootstrap/host/tools.trc only. Never
change the protected host manifest. Freeze sources, startup and settings.
Each program needs its OWN independently bound INPUT_PIN from its build
receipt; neither the product hash nor the other program's pin substitutes.

~~~powershell
& $Start build grant_candidate $Candidate
& $Start check grant_candidate $Candidate $CandidateInputPin
& $Start build grant_candidate_controls $Controls
& $Start check grant_candidate_controls $Controls $ControlsInputPin
& $Controls $Problem $Goals
& $Candidate $Problem $Goals $NewDirectory
& $Checker derivation "$NewDirectory/problem.trc" "$NewDirectory/goals.trc" "$NewDirectory/derivation.trc"
~~~

Use a trusted absolute startup (not a shell alias), fresh paths and private
quiescent parents. Check every exit before dependent work. The CLI retains
and rechecks input file identity/bytes, refuses existing output, constructs
all proofs first, and checks host write/flush/close and stdout flush. Require
exit 0 plus the candidate receipt. Partial failures have no proof authority;
no defense against hostile concurrent path replacement is claimed.

The independently selected inputs must be regenerated/compared first.
Select the read-only checker separately, never from this manifest. Replay
requires exit 0 plus format trame.derivation-result/1, status checked,
released ~. Even success leaves the stated equality/representation/ledger
and execution gates open and grants no release authority.

Controls repeat complete package construction and byte equality, preserve
input bytes and independent lifetimes, refuse malformed/missing inputs and
32 seeded stale-binding mutations, and demand unresolved for false. In-memory
math controls cover split, recovery and conflict, and refusal of a positive
zero-recipient read after zero transfer. A consistent paired-bound-to-EQ
control must remain unresolved; it is not called a false theorem. No private
artifacts are emitted. Missing CLI arguments, existing destinations and
checker negatives (changed transfer sign, omitted rest share/root/byte,
changed coefficient/slack, weakened STORE EQ, unlifted subst) still require
coordinator checks against the unchanged independent selected inputs.
