# Source-bound opcode obligations, version 1

## Authority and scope

This is a deliberately narrow development generator, not a proof producer,
compiler, release gate, or general UM-S validator. Its only subject is
`Um16Encoder.opcode` in
`progress/provisional/self-host/encoder-01/work/encoder.trame` at source
revision `6080ea2d874b780df47a1633ca994de011b37029`. This is the unchanged
subject-byte origin, not the current whole-checkout identity or proof provenance.
The selected compiler list now has SHA256
`9cc4c62a0b46d5117d639b7fbed75329addbb27064a29fe1e9f092584335cefc`;
its unrelated module updates do not broaden this opcode slice. The ordered
37-row `pins.trc` binds the actual selected host/kernel metadata and transport
bytes. Rebinding those identities does not change any goal or root context,
prove executable/source correspondence, validate changed protected transport,
or transfer an earlier problem's derivation to the new problem identity.

Two distinct sources determine each correspondence claim:

1. The actual `!s1` subject supplies its typed instructions, operand order,
   constants, locals, and actual return. No producer evaluator, result,
   symbol table, goal, derivation, or claimed fingerprint is consulted.
2. The actual opcode table in `design/spec/02-um16.md` supplies the 16
   mnemonic/opcode pairs in table order. `stdlib/bytes/README.md` supplies
   the published leading-byte-1, first-five-byte packed key convention.
   Packing is installed here as the audited recurrence `k := 256*k + byte`,
   starting at 1, for each lowercase ASCII letter or digit in the mnemonic.
   Digits are valid at any position, including the `0` in `br0`. All 16
   names fit. Empty mnemonics and names exceeding five bytes are outside
   this table slice; uppercase, punctuation, control and non-ASCII bytes
   are refused, not folded, skipped or truncated.
   This is a translation of that public interface, not a proof of Scan.

The published encoder interface, source list, UM-S semantics, compact
decision, host profile, independent parser/canonical encoder, and installed
kernel sources are bound as exact dependencies. `pins.trc` contains their
ordered role/path/length/SHA256 entries. Its exact digest is installed in
`binding.trame`; neither it nor its expected digest is a command argument.
Every listed file is read and hashed, even documentary dependencies.
The source must also appear exactly once in the independently parsed
`compiler.trc`, with its actual digest. No other compiler module is loaded.

The whole subject file is frozen. Other functions/imports are neither
executed nor proved. Their exact identities are retained through that file;
this function contains no calls. Its opaque `opcode_contract` identifier
contributes no assumed fact. No external assumptions are added to the
refinement or coverage root contexts.

## Accepted slice and accounting

The independent compact reader consumes the entire source, checks duplicate
decoded record keys, bounds, syntax and trailing input. The root must have
exactly `name entry decls`, naming `Um16Encoder` and `compile`; declaration
names must be distinct and the target must exist exactly once.

The target must have signature `[u64] -> [u8]`, contract name
`opcode_contract`, exactly one block, exactly one `u64` block parameter,
32 instructions, and a single one-value `ret`. Each instruction has one
fresh typed result and a unique site. Exactly 16 are `eq` of two `u64`
operands producing `bool`; exactly 16 are `select` of `bool,u8,u8`
producing `u8`. The instructions alternate comparison/selection pairs.
Each comparison tests the input against an explicit distinct key literal;
the 16 literals must bijectively cover the independently extracted
normative keys. Each selection consumes its paired comparison, an explicit
u8 code, and the preceding selection result (or an explicit initial
fallback). This independently checked shape links the partition and its
witnesses to the actual source sites and both outcomes of every selection.
Operands are previously bound locals or canonical quoted
decimal literals fitting the explicitly stated `u64`/`u8` type. Names are
ASCII UM-S identifiers. No implicit conversions, forward references,
shadowing, effects, calls, alternate operations, blocks or transfers exist.

Source-order symbolic substitution produces `F(x)`. `eq` lowers to kernel
`eq`, and UM-S `select` lowers to kernel `ite`. Both candidates have already
been checked and are total. A dependency bitset follows every value; the
actual return must depend on all 32 instruction definitions and the input.
Unused, missing, extra or bypassed instructions are refused. This checks
syntactic dependency coverage, not an exemption for semantic dead code.
These operations are total, effect-free and finite: 32 instructions plus
the return. There is no branch transfer, fault alternative, scheduler,
memory, resource capability, import, or loop to omit in this slice. No
native timing or whole-module validity claim follows.

The specification reader locates the actual table, reads its hexadecimal
opcode and mnemonic columns, and requires exactly 16 distinct nonzero
opcodes and distinct keys. Changed normative bytes are refused before
extraction. The opcode values used in expected results never come from the
subject. No correspondence sample is substituted for an arbitrary key.

## Exact ordered goal construction

The emitted `goals` is the canonical compact encoding of the ordered array
below, under `!1 `. Every item is `[id [D H B]]`. A sequent quantifies over
every valuation of `D` satisfying `H`. In `D = [[Word 64]]`, `[v 0]` is an
arbitrary unsigned 64-bit key, including every unknown key.

For table rows `i = 0..15`, let `K_i` be the independently packed key and
`V_i` the hexadecimal opcode interpreted as an integer. In actual terms,
the following decimal placeholders are canonical quoted decimal strings:

```text
P_i(x) = [eq x [word 64 'K_i']]
N_i(x) = [imp P_i(x) -]
DN(B)  = [imp [imp B -] -]

U_0(x) = +
U_{i+1}(x) = [and U_i(x) N_i(x)]              (ascending i)
U(x) = U_16(x)

C_16(x) = U(x)
C_i(x) = [or P_i(x) C_{i+1}(x)]              (descending i)

M_16(x) = [word 8 '0']
M_i(x) = [ite P_i(x) [word 8 'V_i'] M_{i+1}(x)] (descending i)
```

The independent model `M_0` uses first-row priority. The actual source `F`
is built only in source order and has last-selection priority. They are
not copied from one another or normalized to identical syntax. Distinct
keys make the different priority orders consistent, which remains a
derivation obligation rather than an assumed equality.

| Ordinal | ID | D | H | B |
|---:|---|---|---|---|
| 0 | `ums.opcode.refinement.0` | `[[Word 64]]` | `[]` | `DN([eq F([v 0]) M_0([v 0])])` |
| 1..16 | `ums.opcode.known.0` .. `.15` | `[[Word 64]]` | `[P_i([v 0])]` | `[eq F([v 0]) [word 8 'V_i']]` |
| 17 | `ums.opcode.unknown.0` | `[[Word 64]]` | `[U([v 0])]` | `[eq F([v 0]) [word 8 '0']]` |
| 18 | `ums.opcode.coverage.0` | `[[Word 64]]` | `[]` | `DN(C_0([v 0]))` |
| 19..35 | `ums.opcode.witness.0` .. `.16` | `[]` | `[]` | `W_i` below |

For witness `i`, set `x = [word 64 'K_i']` when `i < 16`, otherwise
`x = [word 64 '0']`. Start at `+` and left-fold `and` over rows
`j = 0..15`, adding `P_j(x)` when `j = i` and `N_j(x)` otherwise. Thus
each known witness belongs to exactly its one case; witness 16 belongs
to the unknown case. These are non-vacuity claims, not sampled correctness.

Example known-case sequent syntax, with `F` expanded in real output:

```text
[[[Word 64]] [[eq [v 0] [word 64 '1526582899572']]]
 [eq F([v 0]) [word 8 '1']]]
```

Only refinement and coverage use `DN`. Under the installed two-valued
Boolean interpretation, `imp a -` is negation, so `DN(B)` has exactly
the same truth value as `B` for every valuation. This encoding therefore
does not weaken the all-u64 contract or add an assumption. Its translation
is an explicit reviewed trust boundary. The installed inference rules
do NOT include double-negation elimination or positive arbitrary Boolean
case splitting; `enum` rejects Word64 (implementation requires width < 32).
No such rule or exhaustive-u64 enumeration is claimed or introduced here.
No coverage or correspondence root is closed until independent kernel
replay succeeds. The author of this generator supplies no derivations.

## Exact problem and acceptance

The emitted `problem` is `!1 ` followed by a canonical ordered array of
Artifact records `(bytes N name ROLE sha256 DIGEST)`. Reference identity
is the exact retained input bytes, not a normalized copy. Order is:

1. Every row of `pins.trc` in its literal order: subject, compiler-list,
   encoder-interface, scanner-interface, um16-spec, systems-spec,
   proof-spec, compact-decision, compact-guide, host-profile,
   kernel-manifest; seven host source identities; then the 19 listed
   independent parser/kernel source identities. There are 37 rows.
2. `generator-manifest`, `generator-source`, `generator-goals`,
   `generator-binding`, `generator-controls`, `generator-main`,
   `generator-contract`, `generator-readme`, in that order, read from
   this directory without normalizing their bytes.
3. `dependency-pins`, referring to the exact `pins.trc` bytes.
4. `goals`, referring to the exact emitted goal-list bytes.

There are 47 problem members. No derivation, result, verdict, executable
container or problem self-reference is admitted. Generation creates no
proof body, searches no proofs, and changes no installed checker.

`compare GOALS_FILE PROBLEM_FILE` always resnapshots frozen inputs and
regenerates both files before comparing every byte. It does not merely
check caller hashes. A reordered, noncanonical, edited, omitted, stale
or jointly forged pair fails, even when its supplied references hash
correctly. Acceptance requires successful exact regeneration AND kernel
checking of every one of the 36 ordered roots against these bytes; neither
step alone is enough. An unchanged derivation checker authenticates no
goal-generation policy on its own. There is no integrated release route.

The admitted generator executable and its build/check provenance, admitted
kernel executable, host compiler/runtime, OS/loader, hash implementation,
and the audited translation from the published specifications remain
explicit trust. Source identities do not prove executable correspondence.
The owner must freeze the generator manifest and all five source files,
dependency pins, this contract, and README externally before building;
the executable must be independently admitted. Runtime self-source
references retain revision identity, not self-authentication. Editing this
trusted implementation or its installed pin is a new reviewed generator,
not an alternate caller input. No supplied fingerprint grants authority.

Limits remain fail-closed: 4 MiB per loaded document/output, the inherited
128-container compact limit, exact slice bounds, and the admitted host's
heap budget. Unsupported scope and malformed input are refusals, never
proofs of impossibility. Missing kernel replay or resource exhaustion
leaves this development slice unresolved.
