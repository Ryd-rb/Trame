# Scanner ASCII classifier obligations

Originally authored against source snapshot
`6080ea2d874b780df47a1633ca994de011b37029`. That identifies the original
scanner interpretation, not a required whole-checkout or compiler-manifest
revision. This author supplies no build, control-execution, proof-replay or
release result. No proof derivations are included.

## Scope and trust boundary

The installed `scanner-ascii/1` interpretation relates selected typed scalar
expressions in `stdlib/bytes/scan.trame` to the public scanner contract and
ASCII. It binds the actual `byte_at`, `decimal16` and `short_word` definitions,
selected entry edges, classifier def-use chains, both digit uses, branch
conditions and branch destination parameters. Every selected block, site,
result binding, signature and byte-reader call must have the supported shape.

The library independently parses the original `!s1` subject with the existing
compact parser. It resolves earlier SSA definitions rather than accepting a
candidate expression or supplied goal text. It lowers unsigned typed literals,
checked widening casts, modular `subw`, unsigned `lt`/`le`, and Boolean `or`/`and`
into chapter 12 terms. Unknown operations, malformed or duplicate bindings,
forward references, narrowing casts, changed branch linkage and unsupported
structure are refused. The fixed read/cast and entry skeletons are validated;
scalar constants and supported scalar expressions are extracted, not replaced
by constants from the public target.

Public target predicates are separately constructed from the installed ASCII
intervals 48..57 and 97..122, and the EOF value 256. The scanner contract,
chapters 02/03/12/13 and compact decision 0001 are pinned to their locally read
frozen byte identities in `binding.trame`. A new public target or semantics
revision fails closed and needs a separately reviewed interpretation. No caller
can provide a digest to bless a changed target. Source classifier changes can
produce new, false obligations; successful generation is not proof acceptance.

This component does **not** establish any complete scanner, loop, numeric parse,
leading-zero, overflow, packing, five-byte capacity, termination, observation,
allocation, opcode, encoder, pointer or memory-safety theorem. The byte domain
is a `Word8` supplied to the selected widening path, not a claim that a memory
load is legal. The separate EOF case substitutes the actual typed EOF return.
The checked read guard records where EOF is selected, but no pointer validity,
read permission, initialized storage or caller grant is discharged here.
The encoder and its public interface are bound context, not proved subjects.

## Standalone interfaces

The library requires only the independently authored recovery transport,
container, canonical byte-output and exact-file/hash helpers listed in the
local manifest, plus the existing OS adapters. It imports no derivation checker,
proof producer, expected verdict, scanner interpreter or candidate implementation.

* `co_generate(c, originalScannerBytes)` returns two owned references:
  `[goalsBytes, linkageBytes]`. Release with `co_generated_drop`.
* `co_bind(c, repo)` reads the installed ordered closure and returns
  `[problemBytes, goalsBytes, linkageBytes]`. Release with `co_bound_drop`.
* `co_emit(c, repo, freshDirectory)` writes the three records below. The caller
  must supply a new, private, quiescent destination, separate from the source.
* `classifier_obligations emit REPO NEW_OUTDIR`
* `classifier_obligations controls REPO`

All `.trc` **outputs** use canonical compact bytes: shortest legal atoms and
quoting, sorted map keys, one separator space, no trailing LF. Process stdout
uses a single LF-framed status record. The standalone host build manifest is not
a generated proof record: its
module paths are single-quoted as required by the frozen host manifest reader.
Input bytes, including legal alternate
spellings, are never rewritten before hashing.

Output files:

| File | Meaning |
| --- | --- |
| `goals.trc` | `!1 [[id [D H B]] ...]`, exactly 12 ordered chapter 12 goals |
| `linkage.trc` | `trame.classifier-linkage/1`; ordered role-to-source-path mapping, source definition spans, signatures/contracts and decoded selected sites with original half-open byte spans |
| `problem.trc` | `!1 [Artifact ...]`; exact ordered dependencies, then linkage, then goals |

`problem.trc` is written last. A partial output directory, missing final file,
nonzero process status or failed independent input comparison has no usable
result. There is no certificate, verdict, proof-search, candidate-hit, assumption,
caller-hash or release argument and no fallback parser.

## Public goal contract

All sequents have `H=[]`. The first ten also have `D=[]`; the last two have
`D=[[Word 64]]`, an arbitrary packed-word input. No symbolic Bool variable or
Boolean case-split assumption is introduced. Every `.byte` goal (and the widening
goal) has one explicit `all [Word 8]` binder. The EOF cases are **not** a 257th
byte or a coercion to Word8.

The following are exact structural abbreviations for the frozen input, not
accepted input syntax or named definitions passed to the kernel:

```text
U       = [uint [v 0]]
X       = [wrap 16 [uint [v 0]]]
E       = [word 16 '256']
DG(t)   = [lt [uint [wrap 16 [sub [uint t] [uint [word 16 '48']]]]] [uint [word 16 '10']]]
AL(t)   = [lt [uint [wrap 16 [sub [uint t] [uint [word 16 '97']]]]] [uint [word 16 '26']]]
WD(t)   = [or AL(t) DG(t)]
TD      = [and [le [z '48'] U] [le U [z '57']]]
TA      = [and [le [z '97'] U] [le U [z '122']]]
TW      = [or TA TD]
F(t)    = [lt [uint t] [uint [word 64 '1099511627776']]]
```

`DG` in `decimal16` and in `short_word` is expanded from each function's own
actual definitions. Coincident terms do not merge or replace those obligations.
`X` comes from the actual checked widening cast, and `E` from the EOF return.

| Index | ID | D | B using the abbreviations above |
| ---: | --- | --- | --- |
| 0 | `classifier.byte_at.extend` | `[]` | `[all [Word 8] [eq [uint X] U]]` |
| 1 | `classifier.byte_at.eof` | `[]` | `[eq [uint E] [z '256']]` |
| 2 | `classifier.decimal16.digit.byte` | `[]` | `[all [Word 8] [eq DG(X) TD]]` |
| 3 | `classifier.decimal16.digit.eof` | `[]` | `[eq DG(E) -]` |
| 4 | `classifier.short_word.alpha.byte` | `[]` | `[all [Word 8] [eq AL(X) TA]]` |
| 5 | `classifier.short_word.alpha.eof` | `[]` | `[eq AL(E) -]` |
| 6 | `classifier.short_word.decimal.byte` | `[]` | `[all [Word 8] [eq DG(X) TD]]` |
| 7 | `classifier.short_word.decimal.eof` | `[]` | `[eq DG(E) -]` |
| 8 | `classifier.short_word.word.byte` | `[]` | `[all [Word 8] [eq WD(X) TW]]` |
| 9 | `classifier.short_word.word.eof` | `[]` | `[eq WD(E) -]` |
| 10 | `classifier.short_word.take.byte` | `[[Word 64]]` | `[all [Word 8] [eq [and WD(X) F([v 1])] [and TW F([v 1])]]]` |
| 11 | `classifier.short_word.take.eof` | `[[Word 64]]` | `[imp [and WD(E) F([v 0])] -]` |

In goal 10 the byte binder makes the packed-word variable `[v 1]`; in goal 11
it remains `[v 0]`. `F` preserves the actual source capacity predicate on both
sides. It does not assert that this predicate suffices for correct packing or
that the loop implements the public five-byte maximum. Goal 11 asserts that the
actual combined EOF branch guard cannot be true, for any packed-word value.
No free variable is evaluated as if it were a concrete test case.

## Exact binding order and non-circularity

There are exactly 30 Artifact references, each with canonical fields
`(bytes N name ROLE sha256 DIGEST)` computed from the actual retained bytes.
Artifact `name` is a **role-local identifier, never the source file path**.
The installed roles use the strict safe subset `[a-z0-9]+(-[a-z0-9]+)*`, with
at most 96 ASCII bytes, and must be unique. Paths may contain slashes and
uppercase letters only as path strings in the separate metadata below.

The `inputs` field of `linkage.trc` is the ordered 28-item list
`[[role-id original-relative-path] ...]` for the first 28 references. This
separate mapping is bound by the exact `classifier-linkage` reference; it is
not a supplied lookup table or authority for extra inputs. The installed map
is fixed, checked and used to read the actual original files.

| Index | Artifact role ID | Original source path or generated bytes |
| ---: | --- | --- |
| 0 | `scanner` | `stdlib/bytes/scan.trame` |
| 1 | `scanner-contract` | `stdlib/bytes/README.md` |
| 2 | `um16-encoder` | `progress/provisional/self-host/encoder-01/work/encoder.trame` |
| 3 | `encoder-interface` | `progress/provisional/self-host/encoder-01/work/INTERFACE.md` |
| 4 | `spec-um16` | `design/spec/02-um16.md` |
| 5 | `spec-systems` | `design/spec/03-systems.md` |
| 6 | `spec-kernel` | `design/spec/12-proof-kernel.md` |
| 7 | `spec-systems-format` | `design/spec/13-systems-format.md` |
| 8 | `compact-transport` | `progress/0001-compact.md` |
| 9 | `host-profile` | `bootstrap/host/PROFILE.md` |
| 10 | `original-host-manifest` | `bootstrap/host/tools.trc` (the **original** repo manifest) |
| 11 | `classifier-manifest` | `proofs/compiler/classifier_obligations/tools.trc` (the local manifest) |
| 12 | `classifier-interface` | `proofs/compiler/classifier_obligations/README.md` |
| 13 | `host-memory` | `bootstrap/host/memory.trame` |
| 14 | `host-io` | `bootstrap/host/io.trame` |
| 15 | `host-files` | `bootstrap/host/files.trame` |
| 16 | `host-output` | `bootstrap/host/output.trame` |
| 17 | `host-digest` | `bootstrap/host/digest.trame` |
| 18 | `host-entry` | `bootstrap/host/entry.trame` |
| 19 | `transport-core` | `bootstrap/recovery/trame/core.trame` |
| 20 | `transport-containers` | `bootstrap/recovery/trame/containers.trame` |
| 21 | `transport-compact` | `bootstrap/recovery/trame/compact.trame` |
| 22 | `transport-canonical` | `bootstrap/recovery/trame/canonical.trame` |
| 23 | `transport-files` | `bootstrap/recovery/trame/files.trame` |
| 24 | `classifier-source` | `proofs/compiler/classifier_obligations/classifier.trame` |
| 25 | `classifier-binding` | `proofs/compiler/classifier_obligations/binding.trame` |
| 26 | `classifier-controls` | `proofs/compiler/classifier_obligations/controls.trame` |
| 27 | `classifier-cli` | `proofs/compiler/classifier_obligations/main.trame` |
| 28 | `classifier-linkage` | Exact generated `linkage.trc` bytes |
| 29 | `goals` | Exact generated `goals.trc` bytes; this final role is mandatory |

Kernel-facing bindings remain closed three-field Artifact records. `bytes` is
an exact unsigned integer no greater than 2147483647 (each installed input and
output is further limited to 4 MiB), and `sha256` is exactly 64 lowercase hex
characters computed from the complete original bytes. No input is re-encoded
before hashing. The problem is the exact ordered array above, not a path record
or reserialized identity. Goal IDs, sequent contexts and all 12 goal formulas
are unchanged by the role-ID correction. No checker rule or admission condition
is loosened.

The manifest has paths and authority but no generated digests, so binding its
own original bytes is not circular. Neither generated record references the
problem. The problem contains neither itself, a derivation, a verdict nor a
container referring back to them. Changed whitespace in an original subject
changes its Artifact identity even if decoded behavior is unchanged.

Each original file is limited to 4 MiB, the total retained input closure to
32 MiB and each generated record to 4 MiB. Lowering has depth at most 32;
compact parsing/canonicalization retain their existing bounds. Paths are
installed, normalized and repository-relative; the CLI does not load arbitrary
paths from a supplied manifest. Duplicate ordinary-file identities are refused.
The exact local manifest group order, module order and host/source authority
are checked against the installed closure.

The supervising owner must independently bind the executable, startup tool and
source packet, and ensure the repo sources used at runtime match the checked
build closure. Hashing source files is not proof of executable provenance.
The Windows file/hash adapters and original compact infrastructure remain
explicit trust inputs. Quiescent protected paths are required; this is not a
concurrent-adversary filesystem defense.

## Reproduction for the integration owner (not executed here)

Freeze all inputs first. Prepare a fresh private scratch tree containing the
exact relative paths selected by this component's `tools.trc`. In that scratch
only, copy the local manifest to `bootstrap/host/tools.trc`. Do not replace the
original repo manifest, refresh shared bindings or modify fixtures.

From the scratch root, using the independently bound startup compiler:

```powershell
& $Start build classifier_obligations "$Build/classifier_obligations.exe"
& $Start check classifier_obligations "$Build/classifier_obligations.exe" $ClassifierInputPin
```

`$Build` is a private existing build directory with a fresh output filename.
`$ClassifierInputPin` is the independently established exact source-packet pin
for the **classifier_obligations program and this local manifest**, not the
startup executable pin or a pin from another program. Do not copy an unverified
candidate's claimed digest. Keep command settings, identities,
exit statuses and diagnostics with the owner's validation evidence.

Run the checked executable against the **original** source repo:

```powershell
& "$Build/classifier_obligations.exe" controls $Repo
& "$Build/classifier_obligations.exe" emit $Repo "$Evidence/classifier_obligations"
```

The emit destination must not exist. Independently verify all 30 references
using the bound role-to-path mapping and the exact original bytes and generated
files, then use the installed
kernel to consume the exact goal/problem bytes. This worker provides neither
that replay nor a positive verdict. No final artifacts may be accepted merely
because the CLI says `generated` or the development controls pass.

## Authored controls and limits

The controls exercise the generated statements using a small separate concrete
scalar evaluator, not the proof kernel and not a derivation producer. They
check all 256 byte values for quantified Word8 goals, closed EOF goals and the
branch gate at packed-word values 0, 1099511627775, 1099511627776 and
281474976710656. These samples do not prove a Word64 universal statement.
They also check ordered IDs and contexts, canonical output, exact identities,
legal alternate spacing, original byte spans and the final goal reference.
The role regression checks all 30 unique role IDs, all 30 exact byte lengths and
digests against re-read original files or generated bytes, closed Artifact
fields and the separate ordered role-to-path mapping. Path-like, uppercase,
empty, leading/trailing-hyphen and duplicate role IDs, a changed final goals
role, a stale byte count and a changed digest are negative controls. Artifact
emission itself refuses an invalid role ID before writing a reference.

In-memory source controls change each digit use independently, the letter
range, OR operands and EOF value; these must change the generated statements
and expose a false statement. A capacity-predicate mutation must change the
bound statements without falsely claiming a complete capacity theorem.
Unsupported checked subtraction, narrowing cast, out-of-range sentinel,
redirected branches/call, duplicate site, forward reference, wrong Boolean
type, changed gate operator, wrong header and suffix record must be refused.
Changed public target bytes and local-manifest authority must also be refused.
No fixture or source subject is rewritten by the controls.

This authoring report supplies no control-execution result. The supervising
owner must validate each newly frozen source/tool/input closure; historical
results do not transfer to changed identities. Build failures, control failures
or kernel failures must remain unresolved; none has release authority.

## P187 current-base integration binding review

The current local scanner contract and all six installed public-target/spec
pins were rehashed and match binding.trame. The scanner/encoder interpretation,
12 original formulas, their order, D/H and controls are unchanged. Implementation
and local manifest files require no metadata or authority-binding correction.

Host PROFILE.md, the original repository host tools.trc, the selected recovery
transport modules and this slice's own sources/manifest/guide are NOT admitted
by stale publication hashes. co_bind reads their current exact bytes and emits
actual counts/SHA256s under the unchanged ordered roles; co_manifest separately
checks the local build selection and host/source authority. Build/admit the
current selected closure in fresh scratch as above, with a newly established
program-specific input pin, then run against the same frozen original repo.
Regenerate problem/linkage/goals and independently rebind/replay them. Even this
guide-only edit changes classifier-interface and the exact problem identity.

compiler.trc and unselected recovery modules, including m1_contract.trame, are
not consumed by this standalone slice. Its statements therefore neither pin
nor establish correctness of the updated whole compiler or those modules.
Pre-existing scanner proofs are not imported, replayed or credited as these
source-generated obligations. Independent executable provenance and acceptance
remain owner gates. This review used static source/identity inspection only;
no builds, tests, Trame/proof execution or Git operations were performed.
