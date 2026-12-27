# Native fuel boundaries — P44

Standalone independent !s2 library and CLI. Only this folder is authored.
No compiler emission implementation, peer proof implementation, proof derivation,
new trusted inference rule, execution of machine code or release authority.
Builds, control execution, actual C0 ingestion and kernel replay are unrun by
this worker. Static source inspection is not compilation or acceptance.

## Commands and immutable inputs

Run from the original source root, with independently verified startup/tool
provenance and an externally check-bound, immutable selected C0 product:

```text
native_fuel_obligations controls
native_fuel_obligations emit compiler.trc VERIFIED_PRODUCT_DIR NEWDIR
native_fuel_obligations check compiler.trc VERIFIED_PRODUCT_DIR DIRECTORY
```

Emit requires a nonexistent destination. Check regenerates from original inputs
and compares each complete output byte stream without rewriting it. All statuses
remain unresolved; successful comparison is not a proof of execution or a receipt
for either external gate. No receipt string or caller-supplied digest grants
provenance. The original source root and product must be protected/quiescent.

The compiler manifest must have exact SHA256
`d2ee4b6c172ed333afaa41e7fc5d9e0fd550749c73cbf964fdca4fcc646ce487`.
The existing independent typed `r_read_frozen` checks all manifest parts, positive
lengths, exact hashes, import contracts, local types, ordered operands and cold
instructions. Aggregate sources, boundaries, linked source, complete words,
sites and origins are compared against the selected product, not producer hints.

The product is retained from these actual members, in this order:
`sources.bin lengths.bin linked.trame code.words sites.tsv origins.bin map.bin
program.exe build.bin input.trc manifest.trc`.
All are bound as actual bytes. The last three are retained provenance/context,
not internally authenticated receipts. External check-bound and C0 history
selection remain mandatory open gates. Full original manifest and lengths are
retained even when decoded source values coincide.

`r_check_pe` independently reconstructs and compares complete PE headers,
sections/imports/relocations/unwind, body including cold code and all arms, source
map, fixed startup/fault/trace service bytes and padding. The checker uses only
independent recovery native*.trame, fixed/PE/typing helpers and frozen subjects,
never the compiler emitter. Equality alone does not establish ISA denotation.
Full PE reads allow 64 MiB, maps 16 MiB, total retained product bytes 256 MiB;
existing typed source and native reconstruction caps remain intact. Reads of
unaligned binary fields are bytewise little endian (`r_pe_get`), not get64 on
unaligned storage. No code bytes are executed.

## Exact boundary scope

Every source instruction, including terms, calls, cold instructions and both
conditional-arm map fields, appears in deterministic part/function/block/site
order. The complete independent map must match the product first. Every row's
word, part, original source span and opcode are independently checked again.
Rows must be contiguous, uniquely anchored, in file extent and exhaustive.

Every row's exact leading guard is decoded at its mapped start B:

```text
B:     BD word32             MOV EBP, exact source word index
B+5:   48 85 DB              TEST RBX,RBX
B+8:   0F 84 rel32           JZ 0x3020 (fuel exhausted, fixed fault 2)
B+14:  precommit body starts
```

Success-boundary admission is by opcode, not type: opcodes 8..26 and 29/30
are admitted. This includes pointer-typed SELECT26 (and pointer-typed EQ24 if
present), as well as both signed/unsigned LT/LE comparisons; it implies no
condition, operand, result, type or body meaning. Dedicated pointer OFF/POS27/28,
memory, calls, returns/jumps and conditional transfers are explicitly excluded,
never silently omitted. Guards are decoded for every mapped site, including
cold and excluded rows, and their complete map/body is still compared. A
malformed, truncated, nonunique, unknown or contradictory mapped boundary
refuses the run, not a partial proof. Every admitted row must have no alternate
map arm.

For admitted row end E, commit is anchored at C=E-19, not searched as a generic
byte pattern:

```text
C:     48 FF CB              DEC RBX (one unit)
C+3:   41 80 3F 00           CMP byte [R15],0
C+7:   74 0A                JE E (hook disabled)
C+9:   B9 00000000           MOV ECX,0 (ordinary scalar event)
C+14:  E8 rel32              CALL 0x4000 (optional hook)
E:     next source boundary
```

The leading guard and trailing commit must be disjoint. Both hook arms are
recorded by the exact skip and call destinations. DEC precedes the optional
hook, and the event kind is installed before that call. The fixed exhausted
target is checked as part of complete PE reconstruction. There is no charge
before entry into the precommit body on the immediate exhausted arm.

These are decoded boundaries, not a proof of the intervening body's behavior.
In particular no search or heuristic establishes absence of RBX clobbers,
additional internal effects, early faults, partial stores, hook reentry or
unsupported precommit paths. Whole-body byte agreement is necessary but does
not supply these missing denotation facts.

## Public arithmetic target: six ordered roots

For compactness let Z0=`[z '0']`, Z1=`[z '1']`,
M=`[z '18446744073709551615']`.
E(a,b) expands to `[and [le a b] [le b a]]`: equality as two integer order
claims, not a new inference rule. The observed DEC RBX fixes the one-unit
schema; TEST/JZ fixes the zero guard; MOV ECX fixes scalar event kind zero.
No scalar computation is inserted into these formulas.

Output is the unwrapped `!1 [[id [D H B]] ...]` array. The following expansions
are a public description, not accepted macro input or a bundled derivation.

0. `native-fuel.charge`: D=`[Int Int]`, F=`[v 1]`, T=`[v 0]`.
   H=`[[le Z1 F] [le Z0 T] [le F M]]`.
   B=`[and [le Z0 [sub F Z1]]
          [and E([add [sub F Z1] Z1],F) E([sub [add T Z1] T],Z1)]]`.
1. `native-fuel.exhausted`: same D, H=`[[eq F Z0]]`.
   B=`[and E(F,Z0) E(T,T)]`.
2. `native-fuel.failure-frame`: same D, H=`[]`.
   B=`[and [eq [get [tuple F T] 0] F]
          [eq [get [tuple F T] 1] T]]`.
   This explicitly defines the precharge abort state. It does NOT prove an
   actual failing scalar body implements that frame.
3. `native-fuel.prefix`: D=`[Nat Nat Nat]`, oldest horizon F, source clock C,
   newest target clock T. H is the entry relation and physical fuel bound:
   `[[le [toZ [v 1]] [toZ [v 0]]]
     [le [toZ [v 0]] [toZ [v 1]]]
     [le [toZ [v 2]] M]]`.
   B=`[all Nat [imp [le n F]
       [and [le Z0 [sub F n]]
            [and E([add [sub F n] n],F) E([add C n],[add T n])]]]]`.
   Under the binder n=`[toZ [v 0]]`, F=`[toZ [v 3]]`,
   C=`[toZ [v 2]]`, T=`[toZ [v 1]]`.
4. `native-fuel.prefix-step`: D=`[Nat Nat]`, oldest F, newest T.
   H=`[[le [toZ [v 1]] M]]`.
   B=`[all Nat [imp [le s F]
       [and E([sub [sub F n] Z1],[sub F s])
            E([add [add T n] Z1],[add T s])]]]`.
   Under the binder F=`[toZ [v 2]]`, T=`[toZ [v 1]]`, n=`[toZ [v 0]]`,
   s=`[toZ [succ [v 0]]]`.
5. `native-fuel.nonvacuity`: D=`[]`, H=`[]`.
   B=`[and [eq [sub Z1 Z1] Z0] [eq [add Z0 Z1] Z1]]`.

The prefix goals quantify arbitrary prefixes and horizons, preserve fuel
conservation and relational clocks, and establish successive one-unit charges.
They are not merely a natural nonnegativity goal. Natural induction is available
under the installed rules. Entry clock relation is an explicit external gate,
not the theorem's intended conclusion smuggled into H. Mathematical clock
variables are not a claim about the hook's runtime accumulator or its history.
The hypotheses describe the abstract arithmetic boundary model; transferring
them to actual register/state snapshots remains open.

## Artifacts, inventory and unresolved gates

Files: `goals.trc`, `mapping.trc`, `lengths.bin`, `problem.trc` (written last).
Every new compact record is canonical: byte-sorted map keys, shortest atoms,
one space separators, no final LF. Stdout alone has LF framing. Original inputs
are not normalized before hashing. The local host manifest is a distinct input
syntax and single-quotes every source path; program/group identifiers have no
hyphens. No generated class-specific files are checked into Git.

The problem is an actual ordered Artifact array with exactly fields
`(bytes N name ROLE sha256 DIGEST)`. Digests/counts are computed from consumed
bytes, not copied from a candidate. Role names are unique lowercase ASCII IDs,
never paths. Ordering is compiler-manifest, part-0..part-N, part-lengths,
product-0..product-10, dep-0..dep-35, fuel-map, **goals last**.
The installed dep list is explicit in main.trame: all selected host/recovery
helpers and four local modules, local manifest/README, original host manifest,
host profile, specs03/12/13 and compact decision. These exact paths are separately
mapped in `inputs` as `[role path byteCount]`. Product role paths are relative
to the selected product directory; source and dependency roles resolve from the
original source root (manifest source-part paths from the manifest directory).
The generated part-lengths role refers to the same bytes saved as lengths.bin.
No derivation, result or problem self-reference enters its own identity.
The mapping contains paths/spans and gate names, never a self-digest.

Each site row is:
`[ordinal function block site word part sourceBegin sourceEnd opcode
  nativeBegin nativeEnd alternateArm status commitStart charge eventKind
  exhaustedTarget hookTarget]`.
The eight map fields are retained in exact original order. Excluded rows use
commitStart=0 and the stated exclusion status; boundary-only rows use the exact
commit offset. Common schemas are deduplicated once, with ordered use-site
bindings to every applicable row, not a selected hit list. At least one admitted
site is required before any schema output is produced.

Always-open gates are external check-bound, executable/startup provenance,
ISA boundary denotation, state/register representation and validity,
precommit body and failure-frame preservation, optional hook observations and
reentry, caller and history (including initial clock/fuel relation), and complete
feasible/cold/arm coverage. Missing evidence cannot be inferred from absence.
Rejected snapshots, exhausted resources or failed proof search stay unresolved.
There is no release command or trust acquired from equality alone.

## Validation for the supervising owner (not run here)

Freeze inputs. Copy only local-manifest-selected relative paths into a fresh
private scratch tree; copy local tools.trc to scratch bootstrap/host/tools.trc.
Do not replace the original repo manifest. From scratch, with separately bound
startup/compiler provenance:

```powershell
& $Start build native_fuel_obligations "$Build/native_fuel_obligations.exe"
& $Start check native_fuel_obligations "$Build/native_fuel_obligations.exe" $FuelInputPin
```

`$FuelInputPin` is this program's independently established source-packet pin,
not the startup pin or another program's pin. From the original source root:

```powershell
& "$Build/native_fuel_obligations.exe" controls
& "$Build/native_fuel_obligations.exe" emit compiler.trc $VerifiedC0 "$Evidence/fuel"
& "$Build/native_fuel_obligations.exe" check compiler.trc $VerifiedC0 "$Evidence/fuel"
```

Retain identities, settings, start/end times, diagnostics and failures. Independently
validate ordered references, all site bindings and kernel replay. The controls
use synthetic byte buffers, including unaligned fields, changed EBP word/test,
wrong exhaustion target, changed decrement/event/hook arms, truncated and
overlapping boundaries, canonical six-goal parsing, and finite fuel/clock
conservation at horizons 0..32. They execute no machine bytes and write no
fixtures. They are not actual C0 execution, complete kernel proof or provenance.
