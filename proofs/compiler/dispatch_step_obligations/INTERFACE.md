# P140: dispatch/local-history step factors

Fifteen independent source-only singleton obligations. P111 s3/s4 and their
whole-history/authority gates remain OPEN. No proofs, verdicts, candidate code,
new trusted rules, physical execution or prior-scope edits. No builds/tests or
kernel replay were run by this author. Static inspection is not validation.

## Commands and exact retained P111 subjects

From the ORIGINAL frozen repository root:

```text
dispatch_step_obligations controls
dispatch_step_obligations dependencies NEW_OWN_DEPS.trc
dispatch_step_obligations generate compiler.trc ACTUAL_CODE P111_DEPS RETAINED_P111_EXE P111_DIR OWN_DEPS NEW_OUTDIR
dispatch_step_obligations compare compiler.trc ACTUAL_CODE P111_DEPS RETAINED_P111_EXE P111_DIR OWN_DEPS OUTDIR
```

Generate requires an absent output directory. Compare requires the complete
exact closed 33-file set and regenerates/compares EVERY byte. Dependency output
also requires a new file. No overwrite, source refresh or release authority.

compiler.trc must have SHA256
1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff.
r_read_frozen reads/hashes every original source and positive part boundary,
independently reconstructing types, signatures, definitions, operands, code and
origins. Actual CODE is a separately supplied COMPLETE raw TCODE01 byte string,
not a PE file, supplied hash, favorable event count or selected opcode excerpt.
P111 hd_bundle/P59 complete capture compares every byte with reconstruction and
decodes every instruction, all operands/results, both IF edges, cold sites,
headers and final sentinel. No expected site/class count is embedded.

The retained P111 dependency file is compared byte-for-byte with freshly
regenerated hd_dependencies on those original frozen paths. RETAINED_P111_EXE
is read as DATA, never invoked, and supplied as hd_bundle's original generator
bytes. It is NOT replaced by this new executable. Regenerate all 31 P111 bundle
members, then require exact names/count, ordinary snapshots and complete bytes
in the supplied immutable P111_DIR, including its original external manifest.
No supplied manifest, proof, status or digest authorizes acceptance by itself.

Reconstruct hd_collect a second time on the same original/CODE snapshot; compare
its complete use table and both-column class table with the regenerated P111
members. Both columns independently construct lookup terms. Classes are first
occurrence ordered opcode pairs, M derived in 1..256, with no membership premise.
Tags outside M preserve P111's exact last-class alias totalization; this does NOT
prove a tag is a legal actual runtime class index. No class selection, priority,
source/target diagonal assumption or branch-arm omission is introduced.

Own dependencies are independently regenerated and compared. The local quoted-
path manifest selects 32 source/host files, importing P111 and its independent
P59/P75/P94/P101/P33 dependency libraries read-only, not old CLI/control entries.
The local manifest has a compiled actual SHA256 pin (not self-circular).
The selected manifest, every selected source, all parent interfaces/manifests,
original host manifest and normative documents are actually read/hashed. P140's
executable is separately bound as factor-generator under stable logical path
dispatch_step_obligations.exe. No caller
manifest/CODE/dependency/generator/directory absolute path is serialized.

Binding the retained generator bytes is not proof of its provenance or historical
execution. Selected CODE, old/new tool/source-packet/startup admission and actual
runtime-history correspondence remain independent external OPEN gates.

## Exact mathematical definitions

E = [Tuple Nat Nat Int Bool Bool Nat]. Fields, in order: opcode, site,
observation, fault, halt, paid. T(e)=[or get(e,3) get(e,4)]. Not(p)=[imp p -],
Dec(p)=[or p Not(p)]. C and O are the original midpoint-balanced and/or trees
(si_join), never a reordered or flattened hypothesis context.

Match(m,x,y) is C of these SIX ordered equalities:

```text
eq(get(x,0),get(y,0))
eq(read(m,get(x,1)),get(y,1))
eq(get(x,2),get(y,2))
eq(get(x,3),get(y,3))
eq(get(x,4),get(y,4))
eq(get(x,5),get(y,5))
```

Rel(r,s,t)=read(r,tuple(s,t)). Step(u,s,e)=read(u,tuple(s,e)).
First(d,e,f)=ite(d,f,ite(T(e),e,f)).
Obs(d,o,e)=ite(d,o,get(e,2)). Paid(d,p)=ite(d,p,succ(p)).
Done(d,e)=or(d,T(e)). These are the literal original local recurrence TERMS,
not assumed output equations. Kernel syntax is elementary same-named terms;
get has a static unsigned field index. Equality stays exact typed eq.

Family_j(op), j=0..5 in exact order:

```text
0: and(le(z('8'),toZ(op)),le(toZ(op),z('30')))
1: eq(op,n('4'))
2: eq(op,n('5'))
3: eq(op,n('3'))
4: eq(op,n('33'))
5: or(eq(op,n('31')),eq(op,n('32')))
```

F(tag)=or(eq(tag,word8('1')),eq(tag,word8('3'))).
Halt(tag)=or(eq(tag,word8('2')),eq(tag,word8('3'))).
Tag 3 retains BOTH flags. All other non-1/2/3 codes retain BOTH false. No
source/target flag equality, outcome priority or arbitrary Bool decidability is
assumed. P111/P101's separately bound byte-level helper supports finite decisions;
its replay/composition is not imported as a new hypothesis or trusted rule.

D below is oldest first. All macros expand before kernel entry. B is a Boolean
formula, H an ordered list. No H entry asserts a desired NextInv or current Match
outright. Some cuts use earlier-event Match or a local cover, which must be
DERIVED at application; they are not new assumptions in the original histories.

## Mandatory root order and exact D/H/B

0. **dispatch-step.initial-done**
D=[Bool DS, Bool DT]. H=[eq(DS,-), eq(DT,-)].
B=and(Dec(DS),Dec(DT)).
Initial done dichotomy is derived from the exact retained false-done clauses,
not added to P111's initial/history hypotheses.

1. **dispatch-step.flag-support**
D=[Bool L, Word8 RX, Word8 RY, Bool SF, Bool SH, Bool TF, Bool TH].
H, EXACT order:

```text
imp(L,eq(SF,F(RX)))
imp(L,eq(SH,Halt(RX)))
imp(L,eq(TF,F(RY)))
imp(L,eq(TH,Halt(RY)))
```

B=imp(L,C([Dec(SF),Dec(SH),Dec(or(SF,SH)),
           Dec(TF),Dec(TH),Dec(or(TF,TH))])).
L specializes to the ORIGINAL LT(n), not LT/Inv/Active or a new unconditional
representation. RX,RY remain independent; K below is a DIFFERENT dispatch tag.

2. **dispatch-step.dispatch-family**
D=[Bool L, Bool I, Bool DS, Bool DT, Nat OS, Nat OT, Word8 K].
A=and(Not(DS),Not(DT)); G=and(L,and(I,A)).
LookupS/T are the exact P111 balanced lookup trees over the actual separate
source/target columns, with uint(K)<mid tests and exact Nat opcode leaves.
H=[imp(G,eq(OS,LookupS(K))), imp(G,eq(OT,LookupT(K)))].
B=imp(G,O_j=0..5(and(Family_j(OS),Family_j(OT)))).
I is instantiated with ORIGINAL Inv(n), NEVER Inv*. No membership, family-cover
or unconditional decode equation is H. The guarded cover is the CONCLUSION.
Its closed table support still requires exact P111 helper replay/composition.

3. **dispatch-step.family-apply**
D, 13 entries in order:

```text
[Bool L Bool DS Bool DT Int s Int t Int sn Int tn
 [Map [Tuple Int Int] Bool] R
 [Map [Tuple Int E] Int] US [Map [Tuple Int E] Int] UT
 [Map Nat Nat] SiteMap E X E Y]
```

Use A=and(Not(DS),Not(DT)); R0=Rel(R,s,t);
SS=eq(sn,Step(US,s,X)); ST=eq(tn,Step(UT,t,Y));
P_j=and(Family_j(get(X,0)),Family_j(get(Y,0)));
Result=and(Rel(R,sn,tn),Match(SiteMap,X,Y)).
H is EXACTLY these 12 entries:

```text
L; R0; SS; ST; A; O(P_0..P_5);
for j=0..5: imp(C([L,R0,SS,ST,and(A,P_j)]),Result)
```

B=Result. The last six are the EXACT five-guard original local family clauses,
including directions, separate source/target step equations and active family.
They are NOT bare Result/NextInv/Match hypotheses. The cover at H[5] is a local
cut input obtained from root 2 under G; it is NOT silently restored as P59's
removed unconditional history-cover hypothesis. Application must extract R0,
instantiate BOTH side laws and the six original family obligations, and derive
the local cover before using this root. Both IF arms remain in retained CODE
and original family/step semantics; this factor does not choose an arm.

4. **dispatch-step.active-observation**
D=[Bool DS, Bool DT, Int OS, Int OT, E X, E Y].
H=[eq(OS,OT), and(Not(DS),Not(DT)), eq(get(X,2),get(Y,2))].
B=eq(Obs(DS,OS,X),Obs(DT,OT,Y)).
Prior observation equality is retained as requested. The needed CURRENT event
observation equality comes from Match, not an assumed successor conclusion.

5. **dispatch-step.active-paid**
D=[Bool DS, Bool DT, Nat PS, Nat PT].
H=[eq(PS,PT),and(Not(DS),Not(DT))].
B=eq(Paid(DS,PS),Paid(DT,PT)).
No integer equality-from-two-orders or unchecked cancellation is substituted.

6. **dispatch-step.done-congruence**
D=[Bool DS, Bool DT, Bool SF, Bool SH, Bool TF, Bool TH].
H=[eq(DS,DT),eq(SF,TF),eq(SH,TH)].
B=eq(or(DS,or(SF,SH)),or(DT,or(TF,TH))).
This is exact equality transported through identical constructors. It does NOT
infer Boolean equality just because both sides are propositions known true.
The flag equalities must come from active current Match or stutter saved-event
Match plus original event-equals-first laws.

7. **dispatch-step.done-support**
D=[Bool D, Bool T]. H=[Dec(D),Dec(T)]. B=Dec(or(D,T)).
These are earlier derived decidability cuts: initial-done/Inv* supplies Dec(D),
guarded flag support supplies Dec(T). No arbitrary Bool split is available, and
this root appends no such assumption to the parent H. The actual history
successor equation must still transport the result to read(Done,succ(n)).

8. **dispatch-step.active-first**
D=[Bool D,E X,E First]. H=[Not(D)].
B=imp(Done(D,X),and(eq(First(D,X,First),X),T(X))).
The notation First(...) is the update constructor, while the D variable First
is the old saved event. Its output equality is a CONCLUSION. Successor-done
under active implies current terminality by ordinary orE and Not(D); no assumed
terminal dichotomy or hidden Bool split is needed. Tag 3 is not reduced to one
terminal outcome. Source and target apply independently, with successor done
agreement supplying the target antecedent when required.

9. **dispatch-step.stutter-observation**
Same D as root 4. H=[eq(OS,OT),DS,DT].
B=eq(Obs(DS,OS,X),Obs(DT,OT,Y)).
No current observation equality or dispatch classification is needed.

10. **dispatch-step.stutter-paid**
Same D as root 5. H=[eq(PS,PT),DS,DT].
B=eq(Paid(DS,PS),Paid(DT,PT)).

11. **dispatch-step.stutter-first**
D=[Bool D,E X,E First]. H=[D]. B=eq(First(D,X,First),First).
No terminal decision or event change is assumed.

12. **dispatch-step.stutter-state**
D=[[Map [Tuple Int Int] Bool] R,Int s,Int t,Int sn,Int tn].
H=[Rel(R,s,t),eq(sn,s),eq(tn,t)]. B=Rel(R,sn,tn).
The stutter equations are local specializations of the original done-guarded
side laws, not an assumed next relation.

13. **dispatch-step.stutter-match**
D=[[Map Nat Nat] SiteMap,E X,E Y,E FS,E FT].
H=[eq(X,FS),eq(Y,FT),Match(SiteMap,FS,FT)].
B=Match(SiteMap,X,Y).
The H Match is about OLD SAVED events, not the desired CURRENT events. It must
be obtained from the original Inv done implication and original done/first
laws. Every ordered field, mapped site, fault, halt and paid value is retained.

14. **dispatch-step.prefix-join**
D and ordered H are BYTE-EXACT canonical P111 s3/s4 domains/hypotheses: 20 sorts,
15 premises. Both original D and H lists are compared before construction.
B=imp(P111.s3.B,P111.s4.B), retaining the exact original formulas/directions:

```text
s3.B = all n. LT(n) -> (Inv*(n) -> (Inv*(succ(n)) and Match(n)))
Inv*(n) = and(Inv(n),and(Dec(DS[n]),Dec(DT[n])))
s4.B = all n. and(imp(n<=h,Inv(n)),imp(n<h,Match(n)))
```

This is a remaining prefix-join implication, NOT proof or assumption that s3
holds. Initial Inv* must be derived from original H[0]: relation/observations,
zero paid clocks and false done fields. Saved-field conditions in initial Inv
are discharged under false done, not assumed. Prefix induction uses the exact
predicate directly; no unproved Map-Bool reification/choice, predicate-substitution
rule or opaque replacement invariant is introduced. Existing ind/all/imp rules
and exact kernel DAG assembly are still required. This factor has the larger
original context; it stays OPEN if its proof exceeds unchanged caps.

## Residual application to P111 histories (not new assumptions)

The new link retains references to EXACT P111 goals-3 and goals-4 and names these
remaining obligations. It is NOT an implication receipt or theorem importer.

1. At each LT index, instantiate BOTH ordered side-law conjunctions, with all
   state, done, observation, paid, first and event-paid recurrences/directions.
2. Extract every needed current Inv component; derive initial done dichotomy,
   then carry done decidability only through exact representation/support and
   successor recurrences. Never assume global done/flag decidability.
3. Split using the PROVED current done dichotomy; transport DS/DT truth or
   negation with their exact Inv equality, not Boolean truth extensionality.
4. Active: instantiate the two ORIGINAL Inv-guarded lookup equations and derive
   local cover using both actual columns; instantiate all six original family
   implications. No history-level cover or independent across-side opcode
   equality is assumed. Derive next relation and current full Match.
5. Stutter: derive both state stutters and event-equals-saved equations; use the
   saved-event Match implication in current Inv. Do not classify stutter events.
6. Apply local observation/paid/done cuts, then exact recurrence equalities to
   the actual next history cells. Local update terms are not freely equated to
   those cells without specializing the retained laws.
7. Under successor done, active-first gives the current terminal event and exact
   saved-event equality. Use successor done agreement for the opposite side;
   transport current Match into saved-first Match and both terminal clauses.
   Use each side's event-paid field equality and observation recurrence for
   saved first paid/observation clauses. In stutter, transport ALL old saved
   clauses using preserved first/observation/paid fields. No successor component
   is simply supplied as an input hypothesis.
8. Reassemble the EXACT ten conjuncts of NextInv, plus both next done decisions,
   and the EXACT six-field Match, yielding the retained s3 B under its unchanged H.
9. Derive initial Inv* and apply exact prefix join to obtain original s4 B.
   Helper replay alone does not close either parent. Every substitution, binder
   lift, hypothesis order, DAG topology and final parent sequent must be checked.
10. Actual runtime histories, legal indices, correlated source/target PC/site,
    actual paired-class K, RX/RY flag encoding, semantic state/event relations,
    ordered family-law instantiation, complete coverage/progress and source/tool/
    generator/CODE provenance remain separately OPEN. Unused-tag aliasing and
    equal counts establish none of these. No operational/compiler acceptance.

## Output, identities and caps

Thirty mandatory bare singleton files goals-N.trc/problem-N.trc, N=0..14, plus
roles.trc, link.trc and manifest.trc: 33 files. Output order is roles/link, then
pairs in exact index order, external manifest LAST. Original P111_DIR is retained
in place and never rewritten/copied/normalized; logical p111/ paths in roles.trc
refer to that immutable external subject directory, not hidden output members.

Every new problem is a canonical bare artifact-reference array with EXACTLY
36 ordered roles: all 31 original P111 artifact roles prefixed p111- in original
bundle order; factor-dependencies; factor-generator; factor-roles; factor-link;
exact goals LAST. Prefixing IDs is only in the NEW references; no original
problem, schema, goal, role table or manifest is modified. All roles are distinct
short lowercase letter/digit/hyphen IDs, alphanumeric endpoints, <=96 bytes, not
paths. Actual bytes/count/SHA256 are recomputed, with the separate ordered
role/path table. No supplied hash replaces a read and no circular identity.
The new external manifest pins all preceding 32 output artifacts, not itself.
No proof/derivation/verdict, generated class output or producer art is in Git.

Every new compact record uses canonical minimal quoting, one ASCII space,
byte-sorted named-record keys and no trailing LF. Human source/manifest files
are LF UTF8 without BOM. Original subjects retain exact byte identity, even
where legal alternate compact spelling could otherwise parse the same way.

Inherited limits: original source/actual CODE/each dependency list <=4 MiB;
retained old and own executable <=32 MiB each; inventories/use-index/opaque
artifact snapshots <=64 MiB; ordinary new records <=4 MiB; shared builders'
tighter 1 MiB term bounds and depth 128 remain; at most 256 paired classes.
P111 regenerated bundle remains 31 artifacts, own bundle 33, directory listing
cap 64. Use bounded process lifetime: inherited reconstruction/generation also
retains intermediate allocations, including failed attempts. No giant 256-cubed
proof, larger wire cap, truncation, membership premise, weakened H/B, dropped
component or favorable subset is introduced. Proof size/operation limits remain
unmeasured here; failure or exhausted resources stays unresolved.

## Owner reproduction and authored controls (not run)

Freeze both source closures and immutable subjects. Copy only local-manifest
selected relative files to fresh private scratch, copying its tools.trc to
scratch bootstrap/host/tools.trc. Never replace the original host manifest.
With independently admitted startup/source-packet provenance:

```text
start build dispatch_step_obligations NEW.exe
start check dispatch_step_obligations NEW.exe DISPATCH_STEP_INPUT_PIN
```

Use this program's updated independently established input pin, not a parent,
startup, CODE or candidate digest. From original root run controls, generate
fresh own dependencies, then generate/compare with the actual retained P111
subjects as shown above. Independently validate every D/H/B and reference,
all root proof DAGs and residual parent assembly under unchanged caps. Record
identities, commands/settings/times/exits/diagnostics and failures. No refresh
during validation. No monitor, UI automation, network or release authority.

Authored controls reconstruct a small complete typed CODE with both IF arms and
a cold terminal, check full P111 use binding, all 15 IDs/context sizes/canonical
singleton forms, exact LT-only flag scope and LT/original-Inv/Active dispatch
guards, active-observation prior/current premise order, true ordered original
reference bytes/digests and exact final
goals role, literal parent D/H and prefix-join direction/antecedent/consequent.
They mutate only the target lookup column to ensure source independence, retain
tag 3's two true flags and other tags' two false flags, and require complete CODE
mutation rejection rather than success or an unrelated resource failure. Synthetic
control subjects are not admitted original compiler or runtime-history evidence.
Author performed static source/delimiter/arity/text inspection only. All builds,
controls, real bundle generation/compare, typing, kernel replay and parent DAG
composition remain owner-run and outstanding at this delivery.
