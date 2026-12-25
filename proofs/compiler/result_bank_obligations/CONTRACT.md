# Finite successful result-bank restoration (P96)

## Bound subject and limited claim

This companion supplements, and does NOT close or replace, P72 family9.
It imports no P72 module, proof body, candidate verdict or producer implementation.
The original compiler manifest must have SHA256
`1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff`.
The CLI requires separately selected complete CODE words, not just a call table.
P27 independently reconstructs words from the original module bytes/boundaries;
all selected bytes must equal that reconstruction BEFORE target decoding.
P27's target parser/matcher and P57's complete-local/operand/code primitives
are reused read-only. No existing folder, host wiring or checker is changed.

Every source function and ordered signature, block identity/parameter list,
complete local-type prefix and instruction is matched with the independently
decoded target, including cold rows. Actual function output lengths determine
S, the arity set. Every CALL result list is checked against its actual resolved
callee, and every RETURN operand list against its current function signature.
Original/target operand types, order, local indices, literal bits, destinations,
callee ordinals/import declaration binding, source spans and target word starts
are retained. The complete raw target supplies exact ends and any non-CALL body.
No observed function/site count or list of actual arities is embedded.

Capacity: 0..16 ordered results; source aggregate, complete target and each ordinary
artifact <=4 MiB; package <=64 MiB; at most4096 total output files; installed source/parser,
proof-term depth128/context4096 and host budgets remain unchanged. Exceeding any
bound refuses; there is no truncation or alternative semantics. Coverage tables
are deterministic P27 shards of <=256 rows, soft limit65536 bytes, preserving
exact row order and complete contiguous descriptors. No favorable table proves
that any instruction is reachable or a callee succeeds.

## Typed notation and exact effects

V = `[Tuple Nat [Word 128] [Word 64] Bool]`.
K = `[Map Int V]` (expand V inline in emitted syntax).
A V is an abstract four-component carrier, NOT a new coercion rule for every
source type or a claim that physical pointer/Boolean/payload state is valid.
That embedding and all type-dependent unused fields require the explicit gate.

`Z(j)=[z 'j']`; the decimal is a string, not an unsigned record number.
`N(0)=[n '0']`; `N(j+1)=[succ N(j)]`, literally nested, NOT `[n 'j+1']`.
`T(j)=[toZ N(j)]`.
`A(d,j)=[add d Z(j)]`; `AN(d,j)=[add d T(j)]`.
The `add` constructor remains present at zero. No normalization identifies
`add(d,Z(0))` with d or T(j) with Z(j).

Define U0(B,R,d)=B and, ascending j from0 to k-1:

```text
U(j+1)(B,R,d) = [put Uj(B,R,d) [add d Z(j)] [read R Z(j)]]
```

UN is a SEPARATE exact-constructor effect replacing BOTH occurrences of Z(j)
by T(j). It does not repair or assume a missing equality bridge. For example:

```text
U2 = [put [put B [add d [z '0']] [read R [z '0']]]
          [add d [z '1']] [read R [z '1']]]
```

This syntax fixes ascending update order even though distinct-key updates can
have equal extensional reads in another order. No accidental simplifier is used.
All emitted terms/sequents pass the installed proof SORT/TERM checker during
generation. That is type/shape validation, not a derivation or kernel replay.

## Exact root order and D/H/B

Aggregate goals and every mandatory goal shard are bare canonical `!1 [[id [D H B]] ...]`, with V/K expanded.
Within each ascending actual k in S, emit the following families IN THIS ORDER:
zero (only k=0); all read j; all alias j; all pair j; observed share pairs (j,l)
lexicographically; frame; all n-read j. Then emit all prefix p in0..max(S).
This is not a full matrix over all type lists or unrelated operand pairs.

### `rb-z-k-zero`, only k=0

D=`[K K Int]`; (B,R,d)=([v 2],[v 1],[v 0]); H=`[]`.
Conclusion `[eq U0(B,R,d) B]`. Zero results perform no bank put.

### `rb-z-k-read-j`, j=0..k-1

Same D/variables; H=`[]`.
Conclusion `[eq [read Uk(B,R,d) A(d,j)] [read R Z(j)]]`.
Every actual result slot is read back, with no readback fact in H.

### `rb-z-k-alias-j`, j=0..k-1

D=`[K K Int Int]`; (B,R,d,x)=([v 3],[v 2],[v 1],[v 0]).
H=`[[eq x A(d,j)]]`.
Conclusion `[eq [read Uk(B,R,d) x] [read R Z(j)]]`.
This covers any equal logical destination address, not physical pointer aliasing.

### `rb-z-k-pair-j`, j=0..k-1

D=`[K K Int K K Int]`;
(B,R,d,B2,R2,d2)=([v 5],[v 4],[v 3],[v 2],[v 1],[v 0]).
H starts with `[eq d d2]`, then ALL ordered input payload equalities
`[eq [read R Z(i)] [read R2 Z(i)]]`, ascending i=0..k-1.
Conclusion:
`[eq [read Uk(B,R,d) A(d,j)] [read Uk(B2,R2,d2) A(d2,j)]]`.
The OLD caller banks B/B2 are arbitrary and UNPAIRED. Exterior cells need not
match. No empty result equality or tuple-of-zero-values syntax is fabricated.

### `rb-z-k-share-j-l`, only actual repeated RETURN operand pairs j<l

D=`[K K Int]` as in read.
H=`[[eq [read R Z(j)] [read R Z(l)]]]`.
Conclusion `[eq [read Uk(B,R,d) A(d,j)] [read Uk(B,R,d) A(d,l)]]`.
The union of pairs is independently derived from actual RETURNs at this k.
For each pair the source AND target's full `[type local-or-null low high]`
descriptors must repeat; source/target repeat flags must agree. Literals retain
all raw limbs and type; repeated locals retain their exact local identity.
The table is structural alias evidence, not proof of the payload premise under
arbitrary execution. Results that only become equal dynamically remain outside
this deduplicated family; the generic read/alias roots still apply.

### `rb-z-k-frame`

D/variables as in alias. For k>0, H is exactly `[E0]`, where
Ek=`+` and Ej=`[and [imp [eq x A(d,j)] -] E(j+1)]` for j descending k-1..0.
For zero, H=`[]`.
Conclusion `[eq [read Uk(B,R,d) x] [read B x]]`.
This is an arbitrary exterior-key frame, with explicit NE premises. It does NOT
assume that every arbitrary Int x has been partitioned into interval positions.

### `rb-n-k-read-j`, j=0..k-1

D=`[K K Int]` as in read; H=`[]`.
Conclusion `[eq [read UNk(B,R,d) AN(d,j)] [read R T(j)]]`.
These exact-N constructor readbacks accompany, but do not identify with, Z reads.

### `rb-prefix-p`, ascending p=0..max(S), after all arity groups

D=`[K K Int [Map Nat K]]`;
(B,R,d,W)=([v 3],[v 2],[v 1],[v 0]).
H begins with `[eq [read W N(0)] B]`, followed by each recurrence i=0..p-1:

```text
[eq [read W N(i+1)]
    [put [read W N(i)] [add d [toZ N(i)]] [read R [toZ N(i)]]]]
```

Conclusion `[eq [read W N(p)] UNp(B,R,d)]`.
Only the finite ordered recurrence through this prefix is an input. An arbitrary
W is not assumed to be a completed run or a callee witness. Supporting prefixes
are emitted even if that prefix length is not itself an actual return arity.

### Concrete syntax example, k=1 readback

```text
[rb-z-1-read-0 [[[Map Int [Tuple Nat [Word 128] [Word 64] Bool]] [Map Int [Tuple Nat [Word 128] [Word 64] Bool]] Int] [] [eq [read [put [v 2] [add [v 0] [z '0']] [read [v 1] [z '0']]] [add [v 0] [z '0']]] [read [v 1] [z '0']]]]]
```

No arbitrary Int/Word enumeration, classical case split, assumed output equality,
proof search, derivation body or new trusted rule is supplied. Installed lookup,
equality substitution and integer-order reasoning have their actual restricted
meaning: `lin` proves orders/contradictions, not arbitrary integer equalities.
All roots remain open until exact independent derivations replay in the kernel.
Premises are genuine payload/destination/NE/recurrence inputs; they do not contain
updated-bank readback conclusions. Pair premises can hold with R2=R,d2=d and any
older banks; alias/share and finite recurrence facts are likewise conditional,
not declarations that a successful compiler/callee outcome exists.

## Coverage record and application

`coverage.trc` is trame.result-bank-coverage/1 with:
- arities rows `[k function-count call-count return-count observed-share-pairs]`;
- counts `[functions blocks sites calls returns distinct-share-schemas]`;
- functions/blocks/sites: contiguous P27 shard descriptors
  `[first count Artifact path]`, in original traversal order;
- conditional scope/status. k selects exactly the above root families.

Function rows:
`[fi name contract part begin end source-input-types source-output-types
 target-input-types target-output-types k]`.
Block rows: `[fi bi global-block-id checked-shared-complete-local-types]`.
Source/target complete prefixes must compare equal BEFORE sharing this row.

All site rows start `[fi bi ii part site begin end target-word opcode]`.
Other opcodes append only `open-other-class`. CALL/RETURN rows instead append:
`[source-qualifier target-qualifier source-destination target-destination
 source-result-types target-result-types source-operands target-operands k
 callee-binding-or-null repeated-pairs conditional-successful-result-bank]`.
Operand rows are P57's exact `[type local-or-null low high]`, not V terms.
CALL callee binding is P27's exact `[ordinal fn-or-import begin end]` in the
original caller module. A RETURN destination/qualifier sentinel is retained raw;
it is not reinterpreted as a successful call storage destination. CALL pairs are
empty; its actual callee's RETURN rows carry any observed repeated results.
Unknown classes remain explicit inventory rows, not omissions. No body proof,
contract authority or permission follows merely from matching a callee name.

Instantiation gates are separately listed in `dependencies.trc`: actual ordered
successful R and its type-sensitive embedding in V; effective caller bank and
destination representation; allocation identity/offset and canonical Bool facts;
input alias premise transport; real grants/bounds/ownership and fault behavior;
control/event/continuation, fuel/check-bound, coverage and compiler history;
selected product provenance and admitted generator/start/kernel implementation.
Nothing here proves callee success, caller validity, reachability, actual physical
state, real hardware/PE behavior, global execution or the P72 theorem.

## Packaging, identity and API

CLI: `result_bank_obligations emit|check compiler.trc CODE_WORDS DIR` or `controls`.
Emit requires a fresh directory; check regenerates from original inputs and byte
compares ALL named members, every mandatory shard/catalog and the bare aggregate problem. It accepts no fingerprint,
coverage hint, earlier goal set or supplied identity to replace reconstruction.
Input/source/code bytes and filesystem identities are revalidated before and
after output. New records are canonical compact bytes without a final LF;
original source, manifest, executable and CODE bytes are never normalized.
Unknown extra files in DIR have no authority; only exact listed roles are bound.
Any partial output is unusable, and regeneration is required for changed inputs.

Bare `problem.trc` is `!1 [(bytes ... name ... sha256 ...) ...]`, actual byte counts
and SHA256, exact `goals` role LAST. Role identifiers are not paths. All raw
subjects/dependencies are copied to package members, including individual
original source parts and original boundaries. Ordered roles:
input-list; dep-N; generator-N (goals/inventory/binder/main/tools/CONTRACT/README);
generator-exe; code-index; original-manifest; original-sources; original-parts;
source-part-N; modules-parts-N; modules; target-selected;
functions-N; blocks-N; sites-N; coverage; dependencies; roles; goals.
`roles.trc` is a separately bound output role/path table. `code-index.trc` maps
stable original logical file names to actual dependency references; executable
logical name is `generator-executable`, never os_arg0's machine-dependent path.
`inputs.trc` is a compiled-hash-pinned ordered dependency list; tools.trc has its
own compiled pin. Own source/docs and the running executable's bytes are captured
and bound, but no self-capture authenticates their execution/source relationship.
That requires owner validation with independently admitted tools. The aggregate problem
cannot hash itself; it is written last and bound by the eventual certificate.

Reusable !s2 group result_bank_library has no OS entry and uses the read-only
call_public/call_library/pointer_support groups and host system adapters.
`rb_inventory(c,package,program,target,trace)` returns `[arity-bytes share-bytes
stats]` after adding sharded coverage. `rb_goals(c,arity-bytes,share-bytes)` returns
bare goals bytes; those banks must come from the validated original inventory,
not from a caller's scope assertion. `rb_goal_set` additionally returns the mandatory ordered root parts and aggregate count;
`rb_update`/`rb_prefix` retain exact constructors.
`rb_package(c,manifest,selected-code,executable,directory,checking,trace)` performs
the complete binding/packaging flow and returns stats. CLI supplies its own
executable path only for byte capture, never as an authority or logical path.

## Mandatory bounded replay shards

The complete aggregate `goals.trc` remains the exact original ordered goal array;
no D/H/B, root name/order, scope, family, source/CODE role or assumption changes.
`problem.trc` remains the bare aggregate binding with the SAME ordered closure
and final exact goals role. Generator source/executable references must of course
refresh when this implementation changes; old self-source digests are not reused.
The original `roles.trc` remains the aggregate role/path table in the same order.

Additionally, emit EVERY consecutive root shard, zero-based N:
- `goals-N.trc`: canonical bare goal array, at most FOUR consecutive roots;
- `problem-N.trc`: canonical bare Artifact array with the exact SAME ordered
  aggregate closure, replacing ONLY its last `goals` reference with this exact
  `goals-N.trc` byte count/SHA256, still with kernel role name `goals`;
- `shards.trc`: canonical trame.result-bank-shards/1 catalog, all shards mandatory.
No CLI selection, range, omit or scope-hint argument is admitted. Every nonfinal
shard has exactly4 roots; the last has1..4. No empty shard or extra root is emitted.
The aggregate files are retained, not used as a fallback parsing profile.

One generated root row is canonically serialized once, then appended unchanged
to the aggregate and the pending shard. Each shard is parsed independently under
the UNCHANGED compact storage/depth limits; its declared count, row arities and
identifier spelling/uniqueness are checked. Starts must equal the preceding end,
all IDs must be unique across shards, and the total must equal the actual emitted
aggregate root count. Stripping only the shard array framing and joining bodies
in order must reproduce aggregate goal bytes EXACTLY. This check never parses the
large aggregate into a compact node arena. The CLI repeats complete regeneration
and checks every shard/problem/catalog byte, not caller-supplied membership.

Catalog fields: `format`, `root-rows` (4), `root-count`, `shard-count`, `shards`,
`aggregate-goals`, `aggregate-problem`, `base-member-bytes`,
`aggregate-problem-bytes`, `additional-goal-bytes`, `additional-problem-bytes`,
`status` (all-shards-mandatory-no-selection). Each ordered shards row is:

```text
[first count goals-path problem-path goalArtifact problemArtifact]
```

Goal/path = `goals-N.trc`; problem/path = `problem-N.trc`.
Their catalog Artifact names are `goals-shard-N` and `problem-shard-N`, unique
stable role IDs, NOT paths. Inside each actual kernel problem, its own last
role is ALWAYS the required `goals`, not the catalog's global member identifier.
`aggregate-goals` names the existing final goals Artifact; `aggregate-problem`
names its actual bytes as role `aggregate-problem`. The catalog's rows therefore
supply the separate ordered role/path table for these additional files.

The original shared closure is not enlarged with the catalog or sibling shards:
that would change the requested closure and can introduce index/hash cycles.
`shards.trc` is a mandatory regenerated/byte-checked package catalog, not a new
kernel inference or a proof that a subset closes the aggregate. The owner must
retain its exact identity and replay ALL indexed problems, with separate exact
certificates, before claiming the aggregate roots closed. A valid certificate
for just one shard proves only its own listed roots, NEVER the aggregate.
No P72 closure, provenance, execution or release claim follows after all replay.

Cost is explicit, bounded and measured from actual bytes: if aggregate goal size
is G and shard count T, the additional goal-file sizes sum to G+4*(T-1). Additional
problem bytes sum to the catalog's `additional-problem-bytes`; raw closure inputs
are shared, not copied per shard. Total package bytes are base-member-bytes +
aggregate-problem-bytes + additional-goal-bytes + additional-problem-bytes + exact
catalog length. ALL are charged against the unchanged64MiB package cap, and all aggregate/shard/
catalog files count against4096 total files; each
ordinary record retains4MiB and all installed compact node limits are unchanged.
The shard catalog itself cannot contain its own size/digest without a cycle, so
those come from its actual file bytes and the owner's external binding.

`rb_goal_set(c,arities,shares)` returns `[aggregate-bytes parts fields]`; fields[0]
is the u64 total root count. Each ordered part is `[span goals-bytes problem-or-nil]`,
span=`[first count]` as two u64s. `rb_goals` remains the aggregate-byte compatibility
API. `rb_join(c,aggregate,parts,total)` validates the full partition and exact join,
not a prefix. `rb_shards` fills each problem from the frozen shared closure and
returns `[parts catalog-bytes]`. Additional controls exercise count/gap/omission,
reorder/duplicate-ID, aggregate-byte and per-shard exact final-role binding failures.
