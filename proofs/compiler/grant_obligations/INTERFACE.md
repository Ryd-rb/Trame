# P91 grant ledger bridge (source-only)

Only this directory is authored. P52 memory_step_obligations and P33
scalar_step_obligations are reused READ-ONLY through the local manifest. No
producer/candidate proofs are read, no checker/rule/host wiring is changed,
and no proof, execution, build, acceptance or release result is claimed.

## Owner build/run

Copy local tools.trc into scratch bootstrap/host/tools.trc, preserving selected
sources; never overwrite the original host manifest. Use an independently bound
startup tool and independently established program-specific host INPUT_PIN:

    start build grant_obligations NEW_TOOL.exe INPUT_PIN
    start check grant_obligations NEW_TOOL.exe INPUT_PIN

Run from the original frozen source root, with a separately supplied complete
CODE (raw code.words); outputs must be fresh:

    NEW_TOOL.exe cases
    NEW_TOOL.exe generate compiler.trc CODE DIRECTORY
    NEW_TOOL.exe compare compiler.trc CODE DIRECTORY

For problem-N in manifest numeric order, use the installed kernel:

    recovery derivation DIRECTORY/problem-N.trc GOAL_FILE DERIVATION_N

GOAL_FILE is the corresponding goals path in roles.trc, with scoped kernel role
`goals`; attachment problem role is `problem`. Keep derivations/logs outside
the closed package. Compare before/after replay. No derivations are supplied.
The original fixed shard retains all 11 roots, unchanged. Each discovered
operation/width retains its prior one-root shard, in prior order. After those
pairs, eleven additional mandatory one-root fixed pairs are appended in original
aggregate root order. The start ordinal is derived from the completed prior
selection, never from an assumed width count: with eight widths it is 9..19.
The append operation preserves and byte-checks all prior roles/paths/goal bytes.
Every singleton is copied from the original aggregate root span without term
reserialization, then independently parsed and byte-compared against that exact
root pair, including ID and complete ordered D/H/B. Exact singleton count,
role/path/order and closed directory/manifest selection are checked. Every
problem uses the identical finalized common prefix followed by its exact goals
reference. All original and appended pairs are mandatory; singleton checking is
not a waiver for the retained aggregate. No equality/assumption is rewritten.
Rebuild/rebind actual input/executable/problem identities after this packaging
change, even though prior goal term content is unchanged.

## Exact math contract / equality gates

Oldest-first D=[Q,A,B,R,t]:Int. H in order is:

    0<Q; 0<=A; 0<=B; 0<=R;
    A+B+R<=Q; Q<=A+B+R; 0<=t; t<=A.

A and B are arbitrary current actor/recipient scaled shares; R aggregates the
entire remaining world, including in-flight shares. Post shares are A-t,B+t,R.
`grant.transfer` concludes nonnegative post A/B, upper bounds on post A/B/R,
and both directions of post conservation. These two inequalities are the exact
sum representation, NOT a proof of an equality constructor.
`positive-read` adds 0<t and concludes 0<B+t. `exclusive-conflict` adds eq A Q
and proves B<=0, R<=0 and rejection of positive B/R. `merge-loss` adds 0<R,t=A,
proving B+t<Q and impossibility of eq(B+t,Q). `merge-recovery` with eq R 0,t=A
proves both bounds toward Q, deliberately not an equality.

The original, unweakened exact equality conclusions are retained as OPEN roots:
`move-all-required-gate`: base H plus eq A Q, eq t A, B=eq(B+t,Q).
`merge-required-gate`: base H plus eq R 0, eq t A, same B.
No derivation from le to eq is supplied or assumed. These roots must not be
credited merely from the two-le results. An additional equality-directed helper
`move-all-exact` explicitly adds eq B 0; this is a conditional lemma, not closure
of the required gate. Its zero-equality premise is visible, not inferred from le.
Exact STORE authorization remains unresolved until the exact gate is checked.

`grant.map-step` has D=[MapA,MapB,MapR,Q,k,t,j], maps of Int to Int, remaining
sorts Int. A/B/R in base H are read(MapA/B/R,k). It models the actual post tuple

    T = tuple(put MapA k (read(MapA,k)-t),
              put MapB k (read(MapB,k)+t), MapR).

B reads back BOTH writes through get(T,0/1), proves post nonnegativity/upper
bounds and both sum inequalities, reads back unchanged world through get(T,2),
and under j!=k proves both other-key frames. It does not merely name a post
map or assume its readbacks. Separate split/merge witness roots use Q=4,
4->2+2 and 2+2->4. Arbitrary actors/keys are modeled, not actual actor identities;
actor-byte map instantiation and role aliasing remain external gates.

## Exact P52 link, every typed LOAD/STORE

r_read_frozen independently authenticates all original !s1 source parts and
ordered positive lengths. The compiler manifest SHA256 must be exactly
1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff.
ms_walk compares complete actual CODE to r_source_words, then P33 separately
decodes all actual fields/qualifiers/operands through EOF. All LOAD31/STORE32
sites, including cold, are retained without filtering or supplied site lists.
Original P52 site mapping is emitted unchanged as p52-sites.trc. Its original
source/actual types, spans, operands, local bindings and byte-literal correlation
remain the authoritative site-to-class correspondence. An oversized ordinary
site record fails unsupported; it is never truncated or granted a bigger cap.

For every discovered exact (op,type) class, p52-reference-N.trc contains BOTH
full ordered condition vectors and the faithfully regenerated original P52
`defined-fault` D/H/B judgment. No P52 effects/frame/readback proof roots are
emitted again. This retains exact fault-test ordering and reason identity as a
bound reference, not a claim that permissions close the entire fault predicate.
P52 D has source slots0..10, target11..21; grant/scale/offset slots are respectively
[8,9,0] and [19,20,11]. LOAD total=24; STORE total=24+2*w.

links.trc rows are:

    [class op type actual-op actual-type width reference-role bridge-root
     [[8 9 0] [19 20 11]] [[byte lower-index upper-index auth-index] ...]]

Permission indices begin at 9; stride is 4 for LOAD (initialization follows)
and 3 for STORE. Each byte retains all three conditions: 0<=P, P<=Q, then
LOAD 0<P or STORE eq P Q in its original direction. Bool and signed/unsigned
classes stay separate in references, while permission-only operation/width
schemas are deduplicated. Widths are derived 1/2/4/8/16, never a site census
constant. No class can be absent while the original fixed source pin matches.

For each operation/width, D=[Map Int Int,Int,Int] ordered P,Q,O; H is 0<Q and

    all x:Int, (O<=x and x<O+w) => G(P,Q,x),
    G = (0<=read(P,x) and (read(P,x)<=Q and AUTH)),
    AUTH = 0<read(P,x) for LOAD, eq(read(P,x),Q) for STORE.

B is the balanced conjunction of G(P,Q,O+i) for every 0<=i<w. The bound all
body uses P=[v3],Q=[v2],O=[v1],x=[v0]; outside it P=[v2],Q=[v1],O=[v0].
This is a concrete allE instantiation link for each actual byte width and both
P52 state sides, not an assumption of successful access. Establishing the
range-universal premise from per-key history and the common transition schemas
is explicitly OPEN. STORE eq remains exact in H and B: no weaker <= gate is
substituted. Alignment, bounds, live allocation, initialization, representation,
nonvolatile/ordinary conditions, and all other P52 guards remain open. Checking
one permission factor does not prove P52's complete defined/fault judgment.

## Binding / immutable package

Every selected helper source in the local manifest, the manifest itself, scope,
this contract, public P52/P33 interfaces and normative references are actually
read and retained once with computed byte count/SHA256. The actual executable
is also retained/pinned (not thereby trusted). Original manifest, concatenated
originals and exact ordered binary partition are retained; manifest module
hashes plus partition preserve original part boundaries without normalization.
Complete actual CODE is bound. All helper/code identities and bytes are reread
before output; originals are regenerated and compared in full. Protected
quiescent paths and independent owner build/input pins are required.

Each problem binds the entire finalized common closure, including all P52
references, sites, links, sources and separately pinned roles table, followed by
exact role `goals`. Problems and manifest are excluded from common inputs to
avoid cycles. roles.trc anticipates immutable numeric problem/goal paths and
scoped goals aliases. manifest.trc seals every file with exact content pins and
ordered problem membership; compare checks exact files and closed cardinality.
Missing, extra, renamed or altered records refuse. Original input bytes are
retained exactly. New records have canonical separators/no final LF; new sources
are LF UTF8 without BOM. IDs are role IDs, not paths. All ordinary records are
bounded at 4 MiB; goal/problem builders at 128 KiB, <=32 classes and <=1024 files.
Binary executable has a separate 32 MiB cap. Exhaustion is unsupported, never
partial proof credit. No measured timings or runtime validation are claimed.

## Controls and unresolved scope

Cases exercise positive split/merge/read/loss/conflict witnesses, two real
mutable point writes and a preserved other cell; width-constructor records;
fixed root count, derived singleton placement with nonproduction width counts, exact prior-goal preservation, aggregate/subrecord equality and reordered-singleton refusal; and the integrated P52 positive/negative controls. These are
public synthetic data, not protected inputs or proofs. Owner must run builds,
cases, full actual-subject generation, exact compare, independently audit every
link/index/byte, and submit all roots to the installed kernel. Include corrupted
source/code/dependency, role/order/goal/site/reference and directory-set refusals.
No test or kernel run has been executed by this author.

Open: exact dyadic numerator/common positive integral scale instantiation;
allocation identity/freshness/disposal; holder-role/actor-byte indexing;
range-wide delivery; exact equality gates above; edge-wise permission transport;
actual calling and in-flight history; all P52 nonpermission/machine/fault-order
bridges, and whole-program correctness. Copying an address conveys no grant.
No new trusted rule, unapproved weakening, or release authority is introduced.
