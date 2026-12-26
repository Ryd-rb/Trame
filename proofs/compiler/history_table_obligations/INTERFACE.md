# P136 A: constructive finite-table interpretation

Independent source-only obligations. P126 and its complete public dependency
closure stay unchanged and read-only. No proof producer, derivation, verdict,
new trusted rule/evaluator, build/test result or release authority is consumed.
Option B (complete concrete row registration/composition) remains OPEN.

## Commands and admission

Copy the selected closure and local tools.trc into private scratch, with its
copy at bootstrap/host/tools.trc; never replace the original host manifest.
Build and separately admit both programs using independent source-input pins:

```text
start build history_table_obligations NEW.exe
start check history_table_obligations NEW.exe TABLE_INPUT_PIN
start build history_table_cases NEW_cases.exe
start check history_table_cases NEW_cases.exe CASES_INPUT_PIN
```

Run from the original frozen source root. DEPS and the generated directory must
be absent for generation; P126_DIRECTORY is an existing complete P126-03 closure:

```text
NEW.exe dependencies NEW_DEPS.trc
NEW.exe generate compiler.trc ACTUAL_COMPLETE_CODE NEW_DEPS.trc P126_DIRECTORY NEW_DIRECTORY
NEW.exe compare compiler.trc ACTUAL_COMPLETE_CODE NEW_DEPS.trc P126_DIRECTORY DIRECTORY
NEW_cases.exe
```

P126's executable is DATA, never executed by this CLI. Its independent admission
pin/provenance remains an owner gate. Pins must not come from candidate digests.
The original compiler.trc SHA256 must be
1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff.
No current site count, entry coordinate or class count is hardcoded.

The CLI uses r_read_frozen for complete original bytes, positive part boundaries,
original manifest pins and independent typed graph. It independently regenerates
P126 dependencies from the frozen source root and compares the supplied P126
dependency bytes; hp_bundle regenerates every retained file using selected full
CODE and the supplied P126 tool bytes. Every actual directory file is read and
compared; extra/missing files fail. P126 independently reconstructs and separately
decodes the entire actual TCODE01 through EOF, including cold sites, both entry
identities, all fields, operands, literal/local identities and terminal payloads.
A source-only reconstruction, native image or favorable verdict is not a substitute.

ht_bundle(c,frozen,code,dependencies,tool,p126Artifacts) is the standalone library
entry. Callers must authenticate the complete closure as the CLI does; ht_retained
is the validating retained-directory adapter. Inputs remain caller-owned.

## Correlated data and construction profile

Let N be the collected site count, e the original entry site ordinal, t the
separately decoded actual entry first word, and k the actual paired-class count.
All are regenerated from full originals/CODE, not supplied counters. Full P126
cell/instance shards, site mapping, class table and original goal/problem bytes
are retained, including all cold data and identical-target alternatives.

The 18 row columns are exactly P126 cells order:

```text
0 actual-IP        1 class (Word8)    2 source-op       3 target-op
4 fall-source      5 fall-target      6 go-source       7 go-target
8 true-source      9 true-target     10 false-source   11 false-target
12 call-source    13 call-target     14 caller-source  15 caller-target
16 dest-source    17 dest-target
```

Each column is a Map Nat value, with Word8 only at column 1 and Nat otherwise.
R is their Tuple in this order. A correlated row at p means reading EVERY
column at the SAME original site ordinal p; source and target remain distinct.
U is a Tuple in the same order, but each field has sort Map Nat (Map Nat value),
representing an indexed history of construction maps. R is NOT automatically
interpreted as the retained files by merely binding their hashes.

All notation below expands to the literal chapter-12 syntax in terms.trame.
Nat comparisons use toZ/lt/le; conjunction lists use P59's midpoint-balanced tree.
At a root with D=[R-sort U-sort], R is v1 and U is v0. Every binder lifts these
indices; m,p underneath two binders are v1,v0, R=v3 and U=v2.

```text
rowc(p) = read(get(R,c),p)
Uc(i)   = read(get(U,c),i)
keyc(p) = row0(p) for c in {3,5,7,9,11,13,15,17}; p otherwise
Adj     = all i:Nat. succ(i)<N -> row0(i)<row0(succ(i))
Build   = all i:Nat. i<N -> balanced-AND c=0..17:
            Uc(succ(i)) = put(Uc(i),keyc(i),rowc(i))
Prefix  = all m:Nat. all p:Nat. (m<=N AND p<m) -> balanced-AND c=0..17:
            read(Uc(m),keyc(p)) = rowc(p)
```

The initial maps Uc(0) are arbitrary. No completed-table lookup, source/target
opcode agreement, desired successor mapping, RowCoherence or P126 H1/H2 is a
premise of the constructive prefix family. Adj is independent actual-address
geometry, not reachability; its concrete registration/application remains OPEN.
Sparse writes require this geometry so later target-IP writes cannot overwrite
an earlier row. Source writes use dense ordinal keys regardless of coldness.

## Nine mandatory k=1 shards: exact D/H/B

Each table-goals-i.trc is !1 [[id [D H B]]] with ONE ordered root. Each has a
companion table-problem-i.trc. No proof nodes/derivations are generated.

Helpers below use a variable N. Write
Insert(N,I,V,H)=all i. i<N -> H(succ i)=put(H(i),I(i),V(i)), with dense form
replacing I(i) by i. Stored is all m,p. (m<=N AND p<m) ->
read(H(m),I(p))=V(p), with dense form replacing I(p) by p.

0. history-table-dense-nat:
   D=[Nat, Map Nat Nat, Map Nat (Map Nat Nat)] = [N,V,H].
   H=[dense Insert]. B=dense Stored.
1. history-table-dense-word8: identical, replacing V/H payload Nat by Word8.
   Keys/stages/bounds remain Nat; H still contains just the insertion recurrence.
2. history-table-adjacent-order:
   D=[Nat, Map Nat Nat]=[N,I]. H=[all i. succ(i)<N -> I(i)<I(succ(i))].
   B=all i,j. (i<j AND j<N) -> I(i)<I(j).
3. history-table-sparse-nat:
   D=[Nat, Map Nat Nat, Map Nat Nat, Map Nat (Map Nat Nat)]=[N,I,V,H].
   H=[adjacent order, Insert(N,I,V,H)], IN THAT ORDER. B=Stored.
   Global injectivity/order is not assumed; any adjacent-order cut must be replayed.
4. history-table-prefix-interpretation:
   D=[R-sort,U-sort], H=[Adj,Build], B=Prefix, with actual literal N.
5. history-table-entry-h1:
   D=[Map Nat Nat, Map Nat (Map Nat Nat)]=[I,A-history].
   Define V=put(I,literal e,literal t). The SOLE H is dense Insert(N,V,A-history).
   B is the EXACT original P126 H1 with A replaced by read(A-history,literal N):
   read(read(A-history,N),e)=t.
   The entry-site value is registered by an explicit literal insertion, not a
   hypothesis I(e)=t or a hypothesis of the desired completed lookup. The generated
   table-entry record retains the entire independently selected actual entry row.
   Other rows are unrestricted here, not declared valid; their complete input bytes
   remain bound. This specializes one genuine actual row datum, not the originals.
6. history-table-h2-from-rows:
   D=[R-sort,U-sort], H=[Adj,Build]. B=RowCoherence -> FinalH2.
7. history-table-rows-from-h2:
   same D/H. B=FinalH2 -> RowCoherence.
8. history-table-h2-correspondence:
   same D/H. B=and(RowCoherence -> FinalH2, FinalH2 -> RowCoherence).

FinalH2 is captured from the unchanged public P126 goals-4 root's H[2]. Each
of its 18 original map variables is simultaneously replaced, capture-safely,
by Uc(N), c=0..17. Original H1 comes from that same root's H[1]. Original D=29,
H=8 and root ID are checked first. Bound variables remain bound; replacements
are lifted under each binder. No alpha/semantic rewriting or new inference rule
is performed. Exact original terms/selectors are retained in table-schema.trc.

RowCoherence is a SEPARATELY constructed all p. p<N -> balanced eight clauses:

```text
uint(row1(p))<k
row2(p)=Ls(row1(p))
row3(p)=Lt(row1(p))
if op!=3 and op!=4 and op!=5:
  row4(p)<N and row0(row4(p))=row5(p)
if op=4: row6(p)<N and row0(row6(p))=row7(p)
if op=5: row8(p)<N and row0(row8(p))=row9(p)
if op=5: row10(p)<N and row0(row10(p))=row11(p)
if op=33:
  (row12(p)<N and row0(row12(p))=row13(p)) and
  (row14(p)=row15(p) and row16(p)=row17(p))
```

Here op=row2(p); Ls/Lt are the unchanged P111 balanced lookup constructors from
separately collected source/target class fields. Class bounds exclude unused
byte aliases. Cases, guards, conjunction shape, CALL frame fields and true/false
order match the original H2 exactly. RowCoherence is NOT in H. Its appearance
as a discharged implication antecedent is a correspondence reduction, not a
claim that it has been established on actual registered rows.

Roots 4..8 assume no helper replay, Prefix, previous result or favorable verdict.
The helper cuts and both correspondence directions must be mechanically composed
in their exact contexts. Root 8 is not credited from separate successes alone.
Nat induction/guarded order cases and map lookup/put are sufficient intended
facilities; proof construction/capacity is unmeasured, no derivations are supplied.

## What is closed by this cut, and what is not

When replayed, Prefix derives finite-map read semantics from functional insertion,
including target non-overwrite. The entry slice derives the exact H1 application
for a builder that explicitly registers the genuine entry datum. The two H2
reductions identify the exact remaining data condition without assuming H2.

NONE of this turns the existing per-site numeric equalities into universal
RowCoherence. Option B is still required: registration of all correlated literal
row values, independent geometry/class/successor facts, complete use coverage,
and mechanically checked composition. A row-file hash, equal count, favorable
control or previous component verdict supplies no logical registration rule.
In particular P126's existing opcode-equality instances alone do not establish
both selected class lookup equations on the abstract row profile.

Also OPEN: supplied R/U implementing the retained finite data/build profile;
physical storage and actual runtime table interpretation; native/interpreter
PC/state/event/stack/flag/output links; P111/P59 application; P126 preservation
and finite-prefix composition; global history and operational acceptance.
All original flag alternatives, terminal distinctions and cold edges stay intact.
No whole compiler, reachability, totality or correctness claim is made.

## Closure and limits

The new dependency CLI emits real trame.history-table-sources/1 module rows
[path byte-count sha256], regenerated exactly on generate/compare. It includes
the local manifest, every selected source including helpers/CLI/controls, this
guide, and the complete original P126 dependency/doc/reference closure. Every
consumed file is actually read and bound. The original P126 executable and new
executable have separate roles. Host/compiler/kernel semantics and independent
executable admissions remain owner gates.

Every P126 artifact is retained with identical role, path and complete bytes,
including both P126/P59 manifests and original goals/problems. New roles/paths
are table-dependencies, table-generator, table-entry, table-schema, table-roles,
then alternating table-goals-i/table-problem-i, and outer table-manifest. Files
use matching .trc or .bin suffixes; the P126 manifest alone keeps manifest.trc.
New role/path preflight uses P126's independent safe/unique checks, including
forbidden exact roles derivation/verdict/problem and Windows alias exclusions.

Let B be the DERIVED retained P126 artifact count. Each new problem pins the
first B+5 artifacts in exact order, then its exact new goal bytes under role
goals LAST. table-roles separately binds paths. The external table manifest pins
all complete byte counts and SHA256s except itself. Original problem records
are retained as data, not silently rebound, superseded or used as proof results.

New compact records are canonical/no-final-LF. All retained input bytes stay
unchanged. Output must be a fresh directory; compare requires exact closed file
count and exact bytes. All validation/generation/preflight finishes before writes;
OS failures during writing do not promise rollback. No generated outputs in Git.

Unrun controls independently expand the dense/sparse helper binders, all 18
construction/prefix columns and payload sorts, original H1 specialization, both
H2 directions and their exact balanced RowCoherence. They exercise nested binder
capture, missing replacements, source/target-column mutation, changed full CODE,
complete inherited P126 byte/role/path retention, every descriptor and manifest
count/digest/order, actual dependency files/coverage, canonical no-LF records,
reserved-role and path collisions. The synthetic source retains CALL/RET, cold
GO, identical IF arms and distinct true/false alternatives. These controls supply
no proof derivations; their execution is exclusively owner-run and unreported.
Nine singleton shards avoid a corpus-sized expanded theorem. Inherited P126 caps
remain unchanged. New artifacts/root records <=4 MiB, parser depth <=128, artifact
vector <=128 (at P126's maximum site cap the combined package has <=121 files).
Actual proof byte/node/sort/operation budgets and memory costs remain unmeasured.
Use a bounded process lifetime: intermediate allocations are not fully reclaimed.
Refuse on limits, never truncate rows or strengthen premises to obtain a result.
