# Public producer interface / proposed ledger formulas

P92 consumes exact independent problem/goals bytes. P91's selected D/H/B
and exact site/shard bindings remain pending; this is a construction
interface, not a replacement independently selected obligation set.

Write LE(a,b)=[le a b], LT(a,b)=[lt a b], EQ(a,b)=[eq a b],
PAIR(a,b)=and(LE(a,b),LE(b,a)), NOT(p)=[imp p -]. All numbers below
are mathematical Int and all map keys are Int. No PAIR-to-EQ rule exists.

Suggested core domains oldest first: Q,A,B,R,t. Core assumptions, in order:
LT(0,Q), LE(0,A), LE(0,B), LE(0,R), LE(A+B+R,Q), LE(Q,A+B+R),
LE(0,t), LE(t,A). Post values are A'=A-t, B'=B+t, R'=R.
The constructor targets nonnegativity and <=Q of all three post shares,
PAIR(A'+B'+R',Q), LT(0,t)->LT(0,B'), and preservation of R.
R stands for all other holders INCLUDING in-flight shares, not an omitted
competing actor. Integral scaling is arbitrary positive Q, never fixed to 1.

With the actual premise EQ(A,Q), derive LE(B,0), LE(R,0) and contradictions
from LT(0,B) or LT(0,R). With additionally EQ(t,A), derive full-recipient
PAIR(B',Q) and zero-source PAIR(A',0); these are NOT EQ conclusions. Recovery
of A+B has PAIR(A+B,Q) when R is zero, while LT(0,R) yields LT(A+B,Q) and
NOT(EQ(A+B,Q)). Mirrored transfer/merge uses the same affine construction.

For maps MA,MB and byte key k:
MA'=put(MA,k,read(MA,k)-t), MB'=put(MB,k,read(MB,k)+t).
Exact readbacks at k use lookup and actual expressions on BOTH post writes.
At j with NOT(EQ(k,j)), each post map reads its own old value at j. Full
per-byte universal contracts can be instantiated at every actual O+i with
allE; literal offset distinctness is delegated to the existing memory
candidate helper. No width, byte, cold instruction or role may be omitted. The ledger
transfer is a distinct logical ownership transition; it must NOT be added
as a second effect of LOAD/STORE. P52 leaves its permission map unchanged
for those actual memory operations.

P52's PUBLIC INTERFACE.md defines LOAD permission as LT(0,read(P,O+i)),
and STORE permission as the actual EQ(read(P,O+i),Q), plus each byte's
nonnegative/upper bounds. EQ(read(P,k),Q) and LT(0,Q) imply all those bounds
and a positive read by typed substitution/linear proofs. Paired bounds at
Q do NOT supply this EQ. An exact write of Q admits an exact lookup result;
showing that it is the numeric transfer A-t/B+t still requires the missing
arithmetic-equality/representation bridge unless an actual equality is
supplied. Do not silently weaken STORE, strengthen input hypotheses or
infer EQ from PAIR. P91 must retain this boundary in its selected goals and
scope; a root demanding unsupported EQ will stop the whole candidate.

Nonvacuity examples: Q=4,A=3,B=0,R=1,t=1 gives (2,1,1); moving all from
Q=A=t=4,B=R=0 gives (0,4,0); merging 1+3 with R=0 recovers 4. A zero
transfer does not enable a read for an initially zero recipient. These are
ordinary mathematical controls, not measured executions or release claims.

Allocation identity/freshness/disposal, exact rational/dyadic scale
instantiation, global holder completeness, edge-wise grant transport,
calling/execution histories and physical effects remain OPEN. P52's exact
complete compiler/CODE inventory, defined-fault/profile identity and every
site/shard binding must be independently regenerated/compared; the producer
does not inspect or duplicate that independent implementation.

## P91 exact math supplement received

P91's grant.transfer, positive-read, exclusive-conflict, merge-loss and
merge-recovery agree with the arithmetic contract above. Its required gates
move-all-required-gate and merge-required-gate retain EQ(B+t,Q) and are
OPEN. The extra move-all-exact premise EQ(B,0) is NOT inferred from orders;
substitution can still leave EQ(0+Q,Q), whose symbolic arithmetic identity
is not supplied by these recipes. This conditional helper may remain open
too; no goal or premise will be rewritten in the independently selected list.

The exact map-step shape uses D=[MapA,MapB,MapR,Q,k,t,j] and the tuple
(put MapA k (read(MapA,k)-t), put MapB k (read(MapB,k)+t), MapR).
The producer explicitly emits proj before lookup for get(T,0/1/2), including
both numeric post writes, unchanged world and j!=k frames. This does not
assume the readback expressions. Split/merge witness values are Q=4 with
4->2+2 and 2+2->4; fixed closed arithmetic eval factories support these
particular identities, not an arbitrary arithmetic equality rule.

The complete P91 P52-link contract is now received. For every actual
operation/width schema, D=[P:Map Int Int,Q:Int,O:Int]; H is 0<Q and
all x:Int, (O<=x and x<O+w) -> G(P,Q,x), with
G=(0<=read(P,x) and (read(P,x)<=Q and AUTH)). AUTH is positive read for
LOAD or the EXACT EQ(read(P,x),Q) for STORE. B is balanced AND of the same
G at every O+i, i=0..w-1. Bound indices P/Q/O/x=3/2/1/0 become 2/1/0
outside the binder. Existing allE consequent matching projects every factor;
linear guard proofs establish O<=O+i<O+w for each literal offset. STORE
EQ is transported from its actual universal premise, never from two bounds.

The range-universal premise itself remains OPEN from per-key history and
common transition schemas. This is permission-factor instantiation only,
not proof of the complete P52 defined/fault predicate. Other live, ordinary,
alignment, range, initialization and representation conditions remain OPEN.

Authoritative P91 outputs retain all original/cold LOAD31/STORE32 sites,
complete actual CODE reconstruction and P33 decode through EOF, unchanged
p52-sites.trc and both full ordered condition vectors plus original P52
defined-fault D/H/B in each p52-reference-N.trc. The exact compiler manifest
pin is 1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff.
Permission links retain source [8,9,0] and target [19,20,11] grant/scale/offset
slots, original condition indices starting at 9 with LOAD stride 4 and
STORE stride 3, and every byte's lower, upper and original auth condition.
P52 D totals are 24 for LOAD and 24+2*w for STORE. Signed/unsigned/Bool
class references remain distinct; only permission op/width schemas dedupe.
Widths 1/2/4/8/16 come from the complete inventory, not a site census
constant. These reference/mapping outputs must be independently regenerated
and compared; this candidate neither duplicates P52 effects/readback roots
nor authenticates those references by their supplied names.

Precise raw generated problem/goals and their full binding closure are still
pending. No build, execution, proof replay or original compiler/CODE
regeneration was performed by this producer author.

## Fixed singleton public array review

Both public array parts are received, without formula changes. Manual
construction review targets these eight singletons: grant.transfer,
grant.positive-read, grant.exclusive-conflict, grant.merge-recovery,
grant.merge-loss, grant.map-step, grant.split-witness, grant.merge-witness.
Transfer upper bounds need at most four nonzero unit premises; the five-slot
linear recipe pads with its proved zero order. Exclusive/merge facts use
only the supplied equalities and exact normalized order derivations.
Map-step projects the actual post tuple and then reads both puts; its
j!=k implication is handled by the existing opposite-direction disequality
lemma, not by an extra key assumption. Q=4 witness equalities are among
the fixed closed eval identities. This is static review, not replay evidence.

The three unproved equality singletons remain refused: grant.move-all-exact,
grant.move-all-required-gate, grant.merge-required-gate. Their mathematical
truth is not denied; the required symbolic equality derivations are absent.
No code or selected statement changes are needed for this singleton split.
Each actual singleton problem/goals binding still needs coordinator replay.
