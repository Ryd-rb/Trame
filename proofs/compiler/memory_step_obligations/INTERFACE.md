# P52: local memory-step correspondence

This standalone !s2 library/CLI is authored only in this directory. P33's
public scalar-step decode/terms/driver libraries are reused read-only. No peer,
producer, protected/native or shared checker code is changed. No derivations,
new trusted rule, acceptance verdict, physical execution or release authority.
Author builds, controls, selected CODE ingestion and kernel replay are unrun.
Static source structural inspection is not compilation or runtime validation.

Original authoring disclosures above are historical. The refreshed pin below
selects the same fixed stream-enabled compiler as P33; regenerate dependencies
and selected artifacts for that identity. Prior artifacts and proof results do
not acquire the refreshed identity.

## Commands and immutable selection

Run from the original frozen repository root, not the scratch build root:

```text
memory_steps dependencies NEW_DEPENDENCIES.trc
memory_steps emit compiler.trc CODE DEPENDENCIES.trc NEW_DIRECTORY [CODE NEW_DIRECTORY ...]
memory_steps check compiler.trc CODE DEPENDENCIES.trc DIRECTORY [CODE DIRECTORY ...]
memory_steps emit-pilot compiler.trc CODE DEPENDENCIES.trc NEW_DIRECTORY [CODE NEW_DIRECTORY ...]
memory_steps check-pilot compiler.trc CODE DEPENDENCIES.trc DIRECTORY [CODE DIRECTORY ...]
memory_steps controls
```

CODE is a separately read, actual, complete raw TCODE01 stream. There is no
source-only reconstruction success mode. Every selected complete stream is
compared byte-for-byte to the independent typed reconstruction **before** site
selection. P33's independent reader then decodes all actual headers, signatures,
instructions, results, destinations, literal/local operands, edges and final
sentinel through exact EOF, including cold instructions. LOAD/STORE actual type
qualifiers are read separately from the actual instruction word; actual operand
and result types are checked again. Source and target local/literal identities,
word positions and sequential destinations cannot be substituted by a supplied
site list. Signed literal normalization is only P33's explicit width trimming.

`r_read_frozen` checks all compiler.trc-selected originals, import contracts,
types, ordered operands, exact source hashes and part boundaries. Its exact
manifest bytes must hash to
`d2ee4b6c172ed333afaa41e7fc5d9e0fd550749c73cbf964fdca4fcc646ce487`.
No expected site/class count is read or embedded. Every original LOAD31 and
STORE32 is inventoried in function/block/instruction order; no feasibility or
cold-code filter. Unsupported/malformed type/code correspondence refuses the
run, not a silently reduced inventory. All other opcode semantics stay open.

The dependencies command hashes the local manifest, every selected source in
all groups, both public interfaces, original host manifest/profile, specs03/12/13
and compact decision. Emit/check independently reread those actual files and
require exact canonical descriptor bytes. Noncanonical or incomplete dependency
descriptors are refused, not rewritten. The executable's actual bytes are bound
separately. These checks do not prove startup/executable/OS provenance; external
admission and semantic trust remain owner duties. Protected quiescent paths are
required; this is not a concurrent-adversary filesystem defense.

Default commands require >=8 discovered classes, matching P33's normal full-run
class floor. Explicit pilot commands permit fewer classes but do not filter any
site, drop roots or close extra gates. At least one class is always required.
Multiple CODE/directory pairs share the exact frozen originals/dependencies;
each produces or checks a complete separately bound bundle. Partial batch
completion is not batch acceptance. Check requires a closed directory and exact
regeneration of every named artifact, rejecting missing/extra/renamed/changed
members. Outputs never overwrite existing files.

## Local abstract model and exact D/H

Classes are discovered in first-site order, one per `(operation, exact element
type)`, including Bool and signed/unsigned 8/16/32/64/128-bit integers. Byte widths
are 1/2/4/8/16. Bool is distinct from u8. Source and actual target operation/type
fields remain separately retained and separately drive condition/update builders;
exact compatibility is checked, never inferred from an arbitrary supplied type.
Class IDs are `load-T` / `store-T`, T the independent type code (Bool=1,
u8/u16/u32/u64/u128=3..7, i8/i16/i32/i64/i128=8..12).

Let w be the byte width. D lists slots oldest-to-newest. A slot s is
`[v (total-1-s)]`, with no implicit binders. Source slots 0..10 and target slots
11..21 each have this exact order:

| Relative slot | Sort | Meaning |
| ---: | --- | --- |
| 0 | Int | arbitrary offset O |
| 1 | Int | arbitrary allocation length L |
| 2 | Int | arbitrary target effective address A |
| 3 | Bool | live allocation |
| 4 | Bool | logical alignment predicate |
| 5 | Bool | valid ordinary/nonvolatile/non-atomic byte representation |
| 6 | `[Map Int [Word 8]]` | byte data M |
| 7 | `[Map Int Bool]` | initialization I |
| 8 | `[Map Int Int]` | per-byte scaled grant numerator P |
| 9 | Int | common witness scale Q |
| 10 | `[Map Int [Word 8]]` | abstract byte-expanded local bank K |

Then slot22 is arbitrary observation index j:Int; slot23 is byte-bank destination
base d:Int. LOAD total=24. STORE appends w source Word8 byte inputs in ascending
byte order, then w separate target Word8 byte inputs; total=24+2*w.

H, in exact order: equality of each paired state slot 0..10, then (STORE only)
equality of each paired byte input, then `[lt [z '0'] sourceScale]`.
All inputs remain separately quantified and arbitrary subject to this explicit
correspondence and positive witness. No success, liveness, alignment, range,
initialization, valid payload or permissions are assumed. The common positive
scale is a representation witness, not a successful-operation hypothesis. It
may be any positive Int; actual dyadic/common-denominator representation and
fraction conservation remain open. No implicit scale=1 or fixed denominator.

This is one corresponding ordinary allocation and one abstract byte bank, not
an alias-free global heap. No disjointness of other allocations, address/base
relation, actual pointer identity, native storage, volatile/atomic effects,
ownership transfer or reachability is silently supplied.

## Exact conditions, derived reason profile and updates

All arithmetic constants below are `[z 'decimal']`. Every byte key is exactly
`[add BASE [z 'i']]`, including i=0. No bare BASE key shortcut. Source/target
terms are independently built from their corresponding arbitrary variables.
Let MAX=`[z '18446744073709551615']`.

The ordered condition vector C for each side is:

1. live; 2. ordinary-valid; 3. 0<=O; 4. 0<=L; 5. L<=MAX;
6. O+w<=L; 7. 0<=A; 8. A+w<=MAX; 9. aligned.
Then, for i=0..w-1: 0<=read(P,O+i), read(P,O+i)<=Q,
positive read grant `0<read(P,O+i)` for LOAD or exact full grant
`read(P,O+i)=Q` for STORE; LOAD additionally requires read(I,O+i).
Finally Bool LOAD requires uint(read(M,O+0))<=1; Bool STORE requires
uint(payloadByte0)<=1. Integers need no additional canonical-byte predicate
because every w-byte sequence is a valid fixed-width integer representation.

D_s/D_t are balanced conjunctions of C_s/C_t. The abstract reason term is
`ite(C0,ite(C1,...ite(Cn-1,z0,zn)...,z2),z1)`.
This is the **derived ordered-guards fault profile**, not an assertion about
normative UM-S or concrete interpreter fault priority. Correspondence with
actual failure traces/reasons remains open. Address-end checking is explicit
u64 nonwrapping half-open-end representation; the relation to original pointer
base/offset and physical allocation validity must be proved separately.

Updates start at each side's own M,I,K and iterate bytes ascending:

* LOAD: payload byte i=read(M,O+i); K'=put(K',d+i,byte_i); M'=M, I'=I.
* STORE: payload byte i=that side's Word8 input; M'=put(M',O+i,byte_i),
  I'=put(I',O+i,+); K'=K.
* Permission map P is unchanged. No other effects are modeled.

These are local abstract byte operations. Numeric payload/byte expansion,
endianness/sign/Bool decoding into actual local values, pointer/address/offset
representation, bank destination expansion and physical effects are explicitly
unproved bridges. The actual original and separately decoded operand/destination
fields are bound in every site row, not replaced by assumed abstract values.

For STORE literals, source and actual target literal bytes are independently
expanded from their own typed 128-bit low/high fields into exactly w little-endian
bytes; both vectors must agree and are inventoried. For local payloads, vectors
remain open symbolic inputs. Class formulas universally quantify **all** paired
Word8 byte vectors, a stronger schema that includes the checked literal vectors;
no literal correlation is silently discarded. Applying it to actual typed
payloads still requires the byte-expansion bridge. Bool canonicality is a
condition, not an input assumption.

## Public roots, frames, readbacks and order

Each class emits `memory.<class>.defined-fault`, then
`memory.<class>.effects-frame`, each as its own one-root bare shard:
`!1 [[id [D H B]]]`. No proof nodes, derivations or solver assertions are emitted.
Only elementary installed sorts/terms are used.

Defined/fault root B is exactly:

```text
[and [eq Ds Dt]
     [and [eq [imp Ds -] [imp Dt -]] [eq reasonS reasonT]]]
```

Effects/frame B is `[imp [and Ds Dt] AND(checks)]`. AND is balanced, in the
following deterministic order:

1. Equality of updated source/target M', then I', then K'.
2. Equality of source/target unchanged permission maps.
3. Per-byte payload equality, i ascending.
4. Source side, then target side: data/init guarded frame, bank frame,
   unchanged permission-map equality, then (widths <8 only) per-byte readback(s).

Define NE(a,b)=`[imp [eq a b] -]` and
N(BASE,j)=AND over i ascending of NE(add(BASE,zi),j).
Data/init frame is
`[imp N(O,j) [and [eq [read M' j] [read M j]]
                      [eq [read I' j] [read I j]]]]`.
LOAD bank frame is `[imp N(d,j) [eq [read K' j] [read K j]]]`.
STORE bank frame is `[eq [read K' j] [read K j]]` without a key guard.
The permission-map assertion per side is reflexive equality of unchanged P.
There is no ordering disjunction or excluded-middle split on arbitrary Int keys.

For byte readback i, BASE=d and updated map=K' for LOAD; BASE=O and map=M'
for STORE. Antecedent A_i is balanced AND of all directed
NE(add(BASE,zJ),add(BASE,zI)), J ascending excluding I. Define
R_data=`[imp A_i [eq [read updatedMap [add BASE zi]] byte_i]]`.
STORE additionally has
R_init=`[imp A_i [eq [read I' [add O zi]] +]]`.
Empty conjunction is +. These mathematical antecedents are not silently added
to H and do not assume physical alias freedom.

For widths <8 bytes the two existing root formulas are unchanged, including
readbacks interleaved at their previous source-side/target-side positions.
For widths >=8 bytes, .effects-frame retains precisely the paired effects,
payload equalities and source/target frames, but every readback moves into a
mandatory separately bound root. The indexed root for side S or T and byte I
retains **exactly the same complete D and H**, including every other byte input,
all correlated memory/bank/permission state and the common witness. Its body is:

* LOAD: `[imp [and Ds Dt] R_data]`.
* STORE: `[imp [and Ds Dt] [and R_data R_init]]`.

Each root handles exactly one byte; its key is always `[add BASE [z 'I']]`.
The original per-byte guard and readback terms are copied without changing
success, fault, alignment, range, ownership or alias conditions. This is a
conjunction segmentation, not an instruction/path selection or a safety
shortcut. All extracted roots are mandatory output entries with their own
exact goal/problem pairing and hashes; no term or hypothesis disappears.
Together the family has the exact semantic content of the previous combined
conjunction under the same success antecedent. No root/node/transport capacity
is raised. The offset companion remains last and unchanged.

The **final separate shard** has ID `memory.offset-distinctness-W`, W the largest
actual inventoried byte width, with D=`[Int]`, H=`[]`, BASE=`[v 0]`.
B is balanced AND over I ascending, then J ascending excluding I, of
`[imp [eq [add [v 0] [z 'J']] [add [v 0] [z 'I']]] -]`.
Only offsets 0..W-1 are included. This companion discharges the elementary
mathematical antecedents, not a representation or physical memory condition.
For W=1 its body is +. No offsets are truncated to fit transport.

Class order remains first occurrence. Within each class root order is
.defined-fault, .effects-frame, then (for w>=8) .readback-s-0 through
.readback-s-(w-1), then .readback-t-0 through .readback-t-(w-1).
Its root count is r(w)=2 for w<8, otherwise 2+2*w. Shard ordinals are consecutive
from zero through the complete families. The offset companion has final ordinal
sum(r(w)) over classes. Every shard still contains exactly one complete root,
without dropping any correlated state or memory input. The existing artifact
budget remains 256: exhaustion fails before publishing a bundle, never by
truncating families, dropping readbacks or raising a cap.

## Coverage and exact packaging

The inventory retains original part/function/block order, instruction and
operand spans, local definition spans, original opcode spelling, word offset,
source and actual target destination, source/actual type, both decoded operand
records, separate literal byte vectors and class binding. Every cold LOAD/STORE
remains. Each site has the explicit open byte/pointer/memory-bridge marker.
Actual LOAD result types and STORE payload types are checked independently.
No source-only replacement or local selected-fragment CODE acceptance exists.

P33 packaging helpers are reused unchanged. Bundle has original sources and
partition, exact original compiler manifest, checked dependencies, actual tool,
actual CODE, sites, shapes, separately pinned roles, paired goal/problem shards,
then the external manifest. Every new compact output is canonical, with no LF.
The directly consumable problem for each shard is a bare array of exactly ten
closed Artifact records `(bytes N name ROLE sha256 DIGEST)` in order:
`originals partition compiler-manifest dependencies generator code sites shapes
roles goals` (the last name is exactly goals, not goals-N). Byte counts/digests
are calculated from actual bytes; source inputs are never re-encoded for identity.
External role IDs are distinct lowercase local identifiers, never file paths;
roles.trc separately maps IDs to flat filenames. Roles have paths only and no
self-hash; problems bind finalized roles bytes; external manifest seals outputs
without self-reference. No derivation/verdict/problem self-dependency.

Shapes record operation, exact type and byte width, plus derived reason-profile
name. Manifest status is always open and lists byte-expansion, valid
representations, physical memory, ownership/volatile, reachability, actual fault
order and execution gates. Pairwise input equality is explicit correspondence,
not evidence that actual executions satisfy those hypotheses. No actual safety,
full-state transition, global frame, concurrent ownership or execution claim.

Inherited limits: originals/CODE/dependencies <=4 MiB each, tool <=32 MiB,
inventory <=64 MiB, shapes/shards <=16 MiB, individual sequent <=1 MiB,
<=65,536 locals/block. At most 22 operation/type classes and one offset companion
are possible. Balanced conjunctions and at most 73 ordered guard ites for a
16-byte LOAD keep terms shallow. Intermediate term allocations follow P33's
bounded process-lifetime discipline and are not fully reclaimed on error;
choose multi-selection batches within the host heap budget. Exhaustion/failure
stays unresolved, never partial credit or a fabricated impossibility result.

## Owner build and validation (unrun by author)

Freeze inputs. Copy only local-manifest-selected relative sources to fresh
private scratch; copy local tools.trc to scratch bootstrap/host/tools.trc.
Never modify the original/shared host manifest. From scratch:

```text
start build memory_steps NEW.exe
start check memory_steps NEW.exe MEMORY_STEPS_PROGRAM_INPUT_PIN
```

The pin is the independently established input identity for this exact program's
selected source packet, not a product digest, startup pin or candidate assertion.
Then use the CLI from the original root, generate a fresh checked dependency
descriptor, run controls, emit/check each selected complete CODE and independently
verify kernel typing/replay and all exact artifact references. Do not refresh
pins as part of a build. Retain command/settings/start/end/exit/failure evidence.

Authored controls exercise all Bool/signed/unsigned element types, both memory
operations and cold sites through independent typed miniature modules and full
TCODE decoding, every root context and canonical encoding, exact wide readback
extraction, identical D/H and full success antecedents, indexed source/target
byte coverage, target op/Bool-u8
substitution refusal, changed complete sentinel, 128-bit low/high literal byte
correlation, fractional reads versus exclusive stores, arbitrary positive witness
scale, uninitialized stores, and invalid live/alignment/representation/init/
permission/Bool/address/range cases. They are public synthetic development
controls, not actual compiler execution or a proof verdict. No fixtures are
rewritten. All build/control/kernel/integration checks remain owner-run.

The current readback segmentation has only static source inspection by the
author. Owner build/control/generate/compare/kernel checks must be repeated for
this frozen revision and its new dependency/goal/problem identities.
