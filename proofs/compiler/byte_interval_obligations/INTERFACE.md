# P87 supplemental byte_at bounded-Int bridges

Author sources, unbuilt/untested by author. No derivations/new rules or release
authority. P68's 14 original judgments, shards and OPEN gaps remain unchanged.
This package supplements them; its logical Int model is NOT a replacement for
physical Word/Int interpretation or an assertion those gaps are discharged.

## Build and binding

Copy the selected closure and local tools.trc to scratch's bootstrap/host/tools.trc,
not the original manifest. All paths are quoted; names use underscores.

```text
START build byte_interval NEW_TOOL
START check byte_interval NEW_TOOL BYTE_INTERVAL_PROFILE_0_INPUT_PIN
START build byte_interval_cases NEW_CASES
START check byte_interval_cases NEW_CASES BYTE_INTERVAL_CASES_PROFILE_0_INPUT_PIN
START pack byte_interval_library NEW_PACKET BYTE_INTERVAL_LIBRARY_PROFILE_2_INPUT_PIN
```

Distinct admitted input pins are required. The library is entry-free. Run from
the original source root, with fresh destinations:

```text
NEW_TOOL dependencies NEW_DEPENDENCIES.trc
NEW_TOOL emit compiler.trc CODE NEW_DEPENDENCIES.trc NEW_DIRECTORY
NEW_TOOL check compiler.trc CODE NEW_DEPENDENCIES.trc DIRECTORY
NEW_CASES compiler.trc CODE NEW_DEPENDENCIES.trc
```

Enforced manifest SHA256:
1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff.
CODE is the actual separately supplied complete TCODE01. P68 bt_bundle and
bt_capture enforce the full typed byte_at function0/part0 graph, literals,
word positions, simultaneous payloads, qualifiers/sorts and return linkage;
P53/P33 compare/decode the complete image including cold instructions.
No peer CLI/controls/candidate proofs are imported. P52 LOAD guard/reason and
P68 template substitution are used directly, not copied. The same validated
u8 load, i128 widen and u16 extension/EOF256 are selected for each model side.

The first nine P68 artifact bindings are reused with a new explicit scope:
originals, partition, compiler-manifest, dependencies, generator, code, sites,
shapes, roles. Originals and boundaries remain exact. The descriptor recomputes
all actual source/spec/interface bytes, lengths, SHA256 and reversible raw-text
retention under the exact local manifest closure. The executing binary is
retained separately. Input snapshots are revalidated before/after emission.
This is not a filesystem lock or executable/host/OS provenance proof.

## D/H and actual logical conditions

Per side twelve slots, source then target:

```text
Int Int Nat Int Int Bool Bool [Map Int Bool] [Map Int Int]
[Map Int [Word 8]] Int [Map Nat [Word 16]]
```

They mean i,n,allocation identity,offset,length,live,ordinary,I,P,M,Q,return bank.
Append other-key k:Nat and destination d:Nat (26 variables). Slot s is v(25-s).
Baseline H has twelve paired-state equalities, positive source Q, then separate
0<=x<=U bounds for i,n,offset,length on both sides, U=18446744073709551615.
Thus H has29 entries. No C, success, result or individual-key grant is assumed.

C=i<n; S=offset+i; K=add(S,0). Logical widening returns the mathematical i,
conditional on -2^127<=i<=2^127-1. OFF requires live and 0<=S<=length. LOAD uses
the actual P52 u8 ordered guards with O=A=S, L=length, alignment=+ for byte
alignment1, and actual I/P/M/Q. Its read key is exactly K. Extension requires
0<=uint(read(M,K))<=65535; payload is wrap16(uint(read(M,K))).
Definedness/first-fault/read/return flags retain the same eager stage order as
P68, but no symbolic Word64/128 wrap is used for logical input/address arithmetic.
LOAD first-fault is the P52 first-failed condition ordinal, not an assumed code.
First fault tags are widen1/OFF2/LOAD(2+reason)/extend(3+guard-count).
Read occurrence requires C and successful widen/OFF/LOAD; later extension cannot
hide an earlier read. Return requires all stages on the inside path; EOF returns
the independently decoded actual literal. Fault return zero is only a placeholder,
not a physical ABI assertion. Maps/permission/initialization are never written.

For side S the ONLY additional safety hypothesis is the original interval G:

```text
live and ordinary and offset+n<=length and
all key:Int, (offset<=key and key<offset+n) implies
  (I[key] and 0<P[key] and P[key]<=Q)
```

G is one conjunction appended to baseline H (30 entries). Both grant instantiation
and reads use identical K syntax. allE can instantiate K directly; arithmetic
interval membership is an order proof, not an assumed granted individual key.
Under G and C, roots derive all widen/OFF/LOAD/extension conditions, definedness,
zero first-fault, read occurrence and RETURN=wrap16(uint(read(M,K))). A separate
all Word8 root proves uint(byte)<=255 by enum with256 instances, not by assuming
an upper bound for the selected byte. Memory is universally arbitrary.

No-G roots retain baseline H29 and require first-fault/failing-read behavior as
separate implications for each first failed eager stage, with earlier stages
successful in the antecedent. They do NOT assume G or collapse failure into success.

## Mandatory single-root order

Each goals-N.trc is !1 [[ID [D H B]]], with problem-N.trc binding the same full
subjects and exact final role goals. All25 pairs are mandatory and status stays
open irrespective of partial replay. The order is:

0..6: grant-at-key-0, sum-domain-0, all-stages-0, read-return-0,
map-key-equality-0, map-key-transport-0, faults-without-grant-0.
7..13: the same seven names with suffix1.
14: byte-upper-256. 15: quotient-nonnegative.
16..18: residue-128, existence-128, uniqueness-128.
19..21: residue-64, existence-64, uniqueness-64.
22..24: logical-nonvacuity-0, logical-nonvacuity-1, logical-nonvacuity-2.

The first four per-side roots have H30 and conclude C implies, respectively:
actual K access, 0<=S<=U, all actual stage/return/no-fault/read conditions, and
exact returned payload. The last three have H29: Eq(S,K); Eq(S,K) implies
Eq(read(M,S),read(M,K)); and ordered fault implications. MAP KEY Eq is separate
from E. No E-to-Eq assumption is smuggled into grant/read safety.

## Residue relations, not supplied identities

E(a,b) means [and [le a b] [le b a]]. B128=2^128, B64=2^64. Quotients have Nat
sort and are interpreted through toZ. This is an exact nonnegative mathematical
integer quotient domain and permits existing Nat induction; no Word enumeration
or new arithmetic inference rule is requested. Root15 is all q:Nat, 0<=toZ(q).

For each B, residue root D=[Int Int] (x,r), H=[0<=x<=U,0<=r,r<B]. B-formula is:

```text
all q:Nat,
 (0<=toZ(q) and E(x,B*toZ(q)+r)) implies
 (E(r,x) and q=Nat0 [and, for B128 only, r<2^127])
```

Desired r=x/q=0 are conclusions, never hypotheses. Under the binder x,r,q are
v2,v1,v0. B64 does NOT claim r<2^63: such a claim would be false for u64 sums.
The sum-domain roots provide the bounded S needed for later B64 instantiation.

Existence D=[Int] H=[0<=x<=U] concludes some q:Nat, some r:Int,
0<=r<B and 0<=toZ(q) and E(x,B*toZ(q)+r). Under both binders x,q,r are v2,v1,v0.
Witnesses q=0,r=x are available, not added premises or generated proofs.
Uniqueness D=[Int Int Int] (x,r,r2), H=x bounded and each residue in[0,B),
concludes all q:Nat,all q2:Nat: both relations imply E(r,r2) and Eq(q,q2).
Under the two binders x,r,r2,q,q2 are v4,v3,v2,v1,v0.
These are mathematical Euclidean relation statements, not supplied interpretation
of physical wrap/sint/uint. That bridge remains OPEN even if these roots replay.

## Constructive nonvacuity

D=[Map Int Word8,Map Int Bool,Map Int Int,Nat,Map Nat Word16], H=[],
B=some i:Int, 0<=i<=U and actual logical scenario. Under the binder base data,
init,permission,id,bank are v5,v4,v3,v2,v1; i=v0. Use n1/off0/length1/live+/
ordinary+/Q1, I=put(baseI,0,+), P=put(baseP,0,1), leaving data/bank arbitrary.
Scenario0 requires actual inside, defined and read. Scenario1 changes n to0
and requires actual EOF, defined/no-read and the actual EOF literal. Scenario2
instead sets P=put(baseP,0,0), requiring actual inside, fault/no-read and
first-fault=2+actual LOAD reason. This invalid witness reaches a permission
failure after valid widen/OFF, rather than assuming a success flag. i=0 is an
available Int witness; no Word64 enumeration is needed. These are full-model
existential predicates, not physical caller admission or coverage evidence.

## Package, controls and remaining gates

Reuse P33 role/artifact/problem construction. One sites inventory and full common
subject set precede25 paired goal/problem shards, then manifest (60 files).
Finalize all59 role/path rows before problem hashes. Problems contain exactly
the common nine Artifacts and final goals. Each Artifact has actual byte length
and SHA256; the manifest pins roles and every artifact. No circular self-hash,
proof/verdict input or count-based acceptance. P68 originals remain in their
separate unchanged package; constructing its common bindings here does not
publish substitute judgments. Dependency/source bytes are retained verbatim;
new compact records have no BOM/final LF. Check requires a closed directory.

Controls are authored, not run: complete deterministic artifacts, mandatory25
root order/signatures and final goal binding, real selected byte_at word mutations
must refuse, permission0/1 changes first-fault and definedness expressions,
EOF literal changes the actual return goal. No proofs or expected source totals.
All builds, controls, kernel typing/replay and resource measurements are owner-run.

Inherited limits apply (source/CODE/dependencies4 MiB, tool32 MiB, term1 MiB,
goal16 MiB, artifact count64 here). Bounded invocation lifetime is required:
shared graph/term error allocations are not fully reclaimed. P68 binding reuse
constructs its unchanged roots in memory and performs repeated capture; this
cost is unmeasured, not an optimization claim. Capacity/allocation failure refuses.

Always OPEN: physical Word/Int and Euclidean interpretation; E-to-key Eq/transport;
actual identity/allocation/ordinary/grant representation and caller admission;
source/target operational/fault/coverage bridges; ALL original P68 gaps and
complete compiler correctness. New logical-Int theorems do not discharge them.