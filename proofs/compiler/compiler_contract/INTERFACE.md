# P159 compiler contract boundary and concrete driver cut

Independent source-only !s2 library and CLI. No proof derivations, producer
imports, checker edits, new rules, verdict input, execution or release claim.
Only this directory is authored. The author has run no build or test. P59,
P126 and P138 remain unchanged; their public results are not imported rules.

## Reproduce and inputs

Copy the manifest-selected closure and this tools.trc to fresh private scratch,
placing its copied manifest at scratch bootstrap/host/tools.trc. Do not edit the
original manifest. Every host manifest source path is single quoted.

```text
start build compiler_contract NEW.exe
start check compiler_contract NEW.exe CONTRACT_INPUT_PIN
start build compiler_contract_cases NEW_cases.exe
start check compiler_contract_cases NEW_cases.exe CASES_INPUT_PIN
```

The two input pins are independently computed, distinct program-specific
source-input pins, not product hashes. Run admitted tools at the frozen source
root. Output/dependency destinations must be absent:

```text
NEW_cases.exe
NEW_cases.exe VERIFIED_C0_PRODUCT_DIR
NEW.exe dependencies NEW_DEPS.trc
NEW.exe generate compiler.trc VERIFIED_C0_PRODUCT_DIR NEW_DIRECTORY
NEW.exe compare compiler.trc VERIFIED_C0_PRODUCT_DIR DIRECTORY
```

No additional CODE argument, supplied contract authority or Boolean authority
is accepted. Dependencies are freshly computed internally for each invocation;
the dependencies command only exports the identical record. Product filenames,
in role order product-0..10, are:

```text
sources.bin lengths.bin linked.trame code.words sites.tsv origins.bin
map.bin program.exe build.bin input.trc manifest.trc
```

r_read_frozen independently parses/types every original module and checks its
actual SHA256 against the retained original compiler.trc. The complete manifest
must actually hash to
1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff.
Original bytes, order and positive part boundaries are preserved. Products
0..5 must equal independently reconstructed originals, partition, joined source,
complete CODE, sites and origins. P59 si_inventory and P126 hp_model separately
decode the selected entire CODE to sentinel/exact EOF, including cold sites.

The existing independent recovery r_check_pe checks the complete selected map,
body, headers/imports/relocations/unwind/fixed data, startup/services/fault/trace
regions and padding against complete typed reconstruction. This is a byte and
layout binding, NOT a proof of native ISA semantics, OS behavior or execution.
The original native public contracts and recovery trust record are pinned.

Products8..10 are retained and hashed as received ancillary evidence, NOT
semantically checked package admissions. Supplied-directory C0 provenance and
tool/bootstrap admission remain external OPEN gates. Extra unconsumed input
files confer no authority. No supplied verdict, derivation or proof is read.

## Artifacts and evidence

The output contains the original manifest/subjects/partition, all eleven actual
product members, complete executing tool and fresh dependency record, followed
by:

- catalog: every original function, contract LABEL, signature, part/span and
  every module entry/procedure import. Labels are not semantic definitions.
- exposures: complete canonical derived declarations for all functions in the
  driver, shell, command parser, target table, native ABI/target/startup/invoke/
  file-services/PE/snapshot/package modules, plus set_word and win_common.
  Exact originals are retained separately; exposures do not replace them.
- native-exposure: actual selected entry RVA and all actual supported import
  thunk names/locations read from the validated PE, plus original WinBuildV1 /
  WinFilesV1 role functions, their actual first CODE words and native entry
  offsets read from the complete validated map. The supported PE profile has
  coincident body RVA/file offsets. This does not prove which paths execute.
- driver-cuts: separately constructed source and actual-CODE expressions below.
- helper-cuts-i: every actual compiler CALL in the corresponding 4096-site
  interval, including cold calls, with global
  site, original function/block/local index, actual word, both callee IDs,
  source result types and both operand vectors. Every such cut explicitly
  retains OPEN normal-return/fault/halt/exhaustion/divergence/service/grant/
  effect obligations. No unhandled helper outcome is converted to success.
- paired-sites-i: P126's complete data rows, never its proof claims, for every
  ascending site in [4096*i,min(N,4096*(i+1))). N is independently derived.
- open-boundary: distinct full A/B claims and unresolved decisions, not opaque
  Boolean assumptions or automatically satisfied kernel goals.

Catalog function row:
`[function part begin end name contractLabel inputTypeCodes outputTypeCodes]`.
Module row: `[part moduleName entryName originalProcedureImports]`.
Helper row: `[site function block instruction actualWord sourceCallee
targetCallee calleeName resultTypes sourceArgs targetArgs openOutcomeNames]`.
The unchanged P126 INTERFACE.md defines paired-sites row/operand identity shape.
All original qualifiers, destinations, both directed arms and simultaneous
argument bindings remain available, including same-label/cold arms.

Role/path table is separately bound. Fourteen singleton goal/problem pairs
follow: `!1 [[ID [D H B]]]`, with an exact ordered common-input reference array
and actual `goals` role LAST in each problem. No own problem/manifest/verdict/
derivation is a problem input. The manifest binds preceding artifacts, not
itself. Common SHA256/length references are computed once in an immutable
per-run prefix, never cached across runs. Fresh compare regenerates all data.
New generated ordinary records use canonical minimal quoting, one space,
byte-sorted map keys, and no final LF. Original evidence retains exact bytes.

Caps: ordinary generated/dependency/CODE/source records 4 MiB; map16 MiB;
PE64 MiB; partition/origins32 MiB; executing tool32 MiB; supplied product total
256 MiB; output artifacts128; typed sites inherit P126's 131072 cap. Driver
normalization depth is strictly below8 and only the stated op/call profile is
supported. Every original driver site must be visited, including cold sites;
cycles, unvisited blocks, extra calls/ops, wrong qualifiers/destinations/operands
or unsupported resources refuse. Nothing truncates to claim completeness.
Proof ceilings remain 4 MiB / 8M. No replay or proof-size claim is measured.

## Exact normal-return driver mathematics

These are PARTIAL EXECUTION-CUT mathematics, not an interpreter, a proof of
helper semantics or an unconditional whole-function execution theorem.

The source and selected CODE are normalized separately. Source operands and
edges come from the original typed graph; target operands/destinations come
from separate ss_decode_step records, target conditions/ordered arms from
actual selected payloads, and target labels resolve through actual block IDs.
Only build_exe's exact acyclic CALL/EQ/IF/GO/RET profile is admitted. Every
encountered call checks the actual callee and the complete ordered input vector.
All entry pointer/scalar tokens remain distinct; count is entry argument3.

Seven call stages, with exact linkage, are required:

```text
0 win_common(entry0..15,entry18,entry19) -> sc,pc,mc
1 get_word(entry18,0)                  -> cut-size
2 get_word(entry18,1)                  -> cut-words
3 native_roles(entry6,cut-size,entry4) -> cut-builder,cut-shell
4 native_pe(entry8,cut-words,entry4,entry5,entry14,mc,
            entry16,entry17,cut-builder,cut-shell) -> sp,len
5 set_word(entry18,5,len)              -> ()
6 set_word(entry18,6,word64(1))        -> ()
```

Opaque pointer/capacity/intermediate tokens are used ONLY for checked structural
correlations, never emitted as undefined mathematical terms. Each cut denotes
a NORMAL helper return. Their occurrence, data representation, caller grants,
arithmetic/memory validity and actual source/target step laws remain OPEN.
Faults or nonreturning helpers are not asserted to reach the next stage.

For roots0..9, exact oldest-to-newest D and de Bruijn indices:

```text
D = [[Word 8] [Word 64] [Word 64] [Word 64] [Word 8] [Word 64]]
       sc         pc        mc         k        sp        len
v =     5          4         3          2         1          0
H = []
```

All terms below expand to chapter12 syntax; n/word decimal payloads are strings.
Neg(P)=imp(P,-). C=eq(sc,word8(0)); P=eq(sp,word8(0)).

```text
Wnone = tuple(n(0),n(0),n(0),word64(0),word64(0))
Wyes  = tuple(n(2),n(5),n(6),len,word64(1))

Q0 = tuple(tuple(sc,pc,mc), -, Wnone, n(0))
Q1 = tuple(tuple(sp,k,len), +, Wnone, n(1))
Q2 = tuple(tuple(word8(0),k,len), +, Wyes, n(2))
Q  = ite(C,ite(P,Q2,Q1),Q0)
```

Both Qs are separately reconstructed from the actual original/decoded bodies,
not accepted by assigning this displayed template. Q fields are return triple,
native-call-requested, ordered driver-owned write-request profile, abstract
normal-return cut label. W fields are count, first/second word indices and
first/second Word64 values. Cut labels are annotations, NOT actual P59 event
tags or physical exit codes. A mathematical requested-call flag is not an OS
execution claim. The actual set_word body is exposed; its physical stores
require caller/memory/native semantic application before calling them writes.
Helper effects before/between these driver-owned requests remain unrestricted
except by their still-unproved contracts. Wnone does NOT mean no helper writes.

Define Fact(Q,R,b,W,j) as the balanced conjunction of these four equalities:
`get(Q,0)=R`, `get(Q,1)=b`, `get(Q,2)=W`, `get(Q,3)=n(j)`; split at2.

Five B formulas, applied separately to source Q and actual-CODE Q:

```text
first-failure:  imp(Neg(C),Fact(Q,tuple(sc,pc,mc),-,Wnone,0))
native-failure: imp(and(C,Neg(P)),Fact(Q,tuple(sp,k,len),+,Wnone,1))
success:        imp(and(C,P),Fact(Q,tuple(word8(0),k,len),+,Wyes,2))
success-iff:    and(imp(eq(get(get(Q,0),0),word8(0)),and(C,P)),
                    imp(and(C,P),eq(get(get(Q,0),0),word8(0))))
coverage:       and(or(Neg(C),or(and(C,Neg(P)),and(C,P))),
                    or(eq(get(Q,3),n(0)),
                       or(eq(get(Q,3),n(1)),eq(get(Q,3),n(2)))))
```

No desired comparison answer, returned value, source-target output equality,
helper correctness, whole-trace agreement or compiler-correct predicate occurs
in H. Each side is universally quantified over arbitrary cut values. They are
NOT correlated actual source/native executions merely because a common schema
names their respective formal parameters alike. A/B application is separate.

Mandatory singleton order, artifact suffix0..13:

```text
0..4 compiler-driver-source-{first-failure,native-failure,success,success-iff,coverage}
5..9 compiler-driver-code-{first-failure,native-failure,success,success-iff,coverage}
10   compiler-driver-witness-equal-returns
11   compiler-driver-witness-unequal-returns
12   compiler-driver-witness-success
13   compiler-driver-word8-zero-decides
```

Roots10..12 have D=[],H=[] and substitute literal cut vectors, not input gates.
Each covers BOTH independently extracted Qs:

- Equal witness: (sc,pc,mc,k,sp,len)=(7,4,5,4,7,5) versus (0,4,5,4,7,5).
  Returned triples are equal but native-call-request flags are unequal.
- Unequal witness: (7,2,3,4,7,5) versus (0,4,5,4,9,5); return triples unequal.
- Success witness: (0,4,5,4,0,5). Prove the instantiated success implication
  AND both zero antecedents explicitly, so the implication is nonvacuous.

Root13 has D=[[Word8]],H=[],B=or(eq(v0,word8(0)),Neg(eq(v0,word8(0)))).
It is a mandatory decidability obligation, NOT an arbitrary Bool-split rule.
Witness substitution is restricted to the binder-free emitted cut expressions.

## A/B boundary, actual commands and OPEN decisions

A is implementation refinement of the actual C0 PROCESS against frozen source
PLUS explicitly modeled startup and services. B is correctness of compilation
and other command operations on ARBITRARY supplied bytes/arguments, including
invalid/rejected/unsupported inputs and resource/service failures. Neither is
replaced by these cut theorems, reproducibility, output hashes or product layout.

Actual source-exposed verbs include build/check/replay, migrate/syntax/canonical,
observe/run-um16/encode-um16, propose/preflight/audit-contract, specialize/preview,
fragments/bootstrap. Target names and branch/option predicates are taken from
the retained declarations, typed literals and complete paired rows, not credited
as a hand-maintained accepted-mode list. Every other command branch remains
named by its original function/block/site identity in those artifacts. This
component does not prove the command parser or targets semantically correct.

Required, separately OPEN semantic decisions/obligations:

1. Reviewed meanings of every contract LABEL, actual input domains and caller
   grants. No CONTRACTS input or supplied Boolean can choose their truth.
2. Exact original-source -> typed-CODE execution application, P126/P138 PC,
   stack and event joins; complete native ISA/ABI/PE/startup/helper applications.
3. Pointer identity/provenance, low/high representation, liveness, initialized
   bytes, alignment, aliasing, ownership/share conservation and framed state.
4. OS behavior and nondeterminism, reads/short reads/metadata/enumeration,
   command-line layout, file identity, stdout, writes/flush/close and errors.
   A successful service reply or immutable filesystem is not silently assumed.
5. Fault/halt/exit meaning, fuel/exhaustion/charge/hook behavior, interruptions,
   partial writes, resource recovery, commit atomicity/durability and replay.
6. For EACH supported command/target, independent validity/acceptance soundness,
   rejection/resource behavior and a strong successful postcondition. Successful
   translation requires executable behavior refinement for EVERY admitted
   program entry, not just output validity. Nontranslation verbs need their own
   operation-specific postconditions. Supported valid resource-sufficient inputs
   must also have a positive progress/success obligation: always-reject is not
   correctness. Oversized input/service failure cannot be filtered from B.
7. Actual selected C0 provenance, bootstrap/tool/checker/model independence and
   deployment authority. Source/target contract definitions and physical models
   not present in the frozen inputs remain unresolved; none are invented.

The independent PE binder reads all imported API names, including filesystem
and process APIs. Byte validation alone supplies no Windows authority/model.
Helper terminal/fault/nonreturn outcomes remain individually linked to every
actual call in helper-cuts-i, not discarded for the normal-return mathematics.

## Proof application and controls

Unchanged chapter12 rules only. Prove Word8 zero decisions or use legitimate
explicit disjunctions; no unrestricted Bool split. Tuple projections/ite branch
equalities and subst establish normal-return cuts. Logical biconditional above
is two implications, not Boolean extensionality. There is no theorem-import or
registration rule: close/instantiate lemmas with impI/allI/allE/impE and replay
the required DAG. Separately registered successes confer no s0, P126, A or B
credit. No additional unproved desired conclusion may be inserted into H.

The cases program uses only the actual frozen public compiler originals and
independent reconstructed CODE, plus optional actual product. It checks all
singleton contexts/IDs/canonical forms, independent-side mutations, wrong
callee/operands, missing cold rows, changed complete CODE and nonvacuity shapes.
With PRODUCT it also runs the complete selected-product binder, tests changed
PE/map bytes and validates every actual ordered problem reference and digest.
These are authored structural controls, not author-executed results or proofs.

Owner filesystem controls should use disposable copies: omit an input member;
alter validated source/partition/CODE/cold row/map/PE fixed/body/tail bytes or
swap branch operands/arms. Generation must refuse these inconsistent products.
Alter generated goal/problem/role/hash or omit/rename an output at the same
count: compare must refuse. Changing inert ancillary products8..10 must change
their bindings and refuse comparison with the frozen output; fresh generation
does not pretend to validate their otherwise unspecified semantics. Restore
clean inputs between mutations. Independently try
all mandatory kernel roots under unchanged caps, then retain explicit OPEN A/B
and application obligations regardless of local replay results.
