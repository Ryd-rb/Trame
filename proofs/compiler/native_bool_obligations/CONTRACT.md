# Whole-slot Boolean representation v1 (P81)

## Scope and trust boundary

This is a bounded CONDITIONAL representation layer, not a proof that every
machine Boolean is canonical. It adds no kernel rules and executes no ISA.
It does not repeat the prior PC, SELECT-result or general EQ proofs. P41,
P44, P60 and P62 independent helpers are linked read-only, not copied.
No previous folder, protected compiler, checker or host wiring is edited.

Original compiler.trc is fixed by SHA256
`1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff`.
Every original part/hash/type, ordered boundary, linked source, complete words,
sites and origins is independently reconstructed and compared. The complete
PE/map/fixed services/padding are checked by independent `r_check_pe`.
All 11 actual product files are retained and bound, in P60 order:
sources.bin, lengths.bin, linked.trame, code.words, sites.tsv, origins.bin,
map.bin, program.exe, build.bin, input.trc, manifest.trc. The last three are
unauthenticated context, not receipts or proof of selected C0 history.

Sources/words/context cap 4 MiB; lengths/origins 32 MiB; map 16 MiB; complete
PE 64 MiB; retained product aggregate 256 MiB. Existing checker limits apply.
No truncation, fallback, assembly execution or partial successful inventory.
The owner supplies a separately check-bound immutable C0 and admitted tools;
this program never authenticates that provenance from a supplied identity.

## Shared real-product attachment

One original/program/product snapshot is used throughout. P62 `nb_sites`
regenerates its complete ordered IF table, validating every mapped row,
guard, both arms, ordered edge arguments, literal/local paired loads, full
TEST RAX/JZ polarity, independently resolved targets and final body extent.
Its exact unframed row-stream bytes are returned as opaque **if-table.bin**,
not relabeled as an ordinary compact record or reserialized. P60 `ne_uses`
regenerates the canonical complete EQ table as **eq-table.trc**, including
all cold EQs; its generic numeric/ISA gaps are NOT removed by this layer.
Neither table nor any caller-supplied digest/verdict is accepted as input.

P81's compact unified inventory additionally walks every original instruction
and every block parameter. It records all Bool parameters, every Bool result,
and all rows with Bool operands or Bool edge arguments. It reuses P41's exact
SELECT decoder at every SELECT (including non-Bool results), P60's exact
two-limb EQ decoder for Bool-EQ, and P62's IF validation. Thus every IF/SELECT
condition and Bool-EQ input has exact paired-load/type/local/literal linkage.
All source rows, cold code and unknown carriers remain in scope; no totals
are assumed. At least one real condition use is required.

Bool-result AND/OR/XOR/INV rows have an additional exact anchored decoder,
including guard, operands, full low/high destination stores and commit cut:

```text
AND: 48 21 c8 4c 21 c2
OR:  48 09 c8 4c 09 c2
XOR: 48 31 c8 4c 31 c2
INV: 48 f7 d0 48 f7 d2 83 e0 01 31 d2
```

INV's AND EAX,1 normalizes the entire low register, then XOR EDX,EDX clears
the high lane. Bool width is one bit in this profile: no nonexistent MOVZX
is inserted into this template. P60 EQ separately checks SETE/MOVZX/EDX-zero;
P41 checks TEST RAX and both CMOVE lanes. Full binary fields are bytewise LE.
Any wrong, missing, cold, unsupported or malformed byte/type/row refuses.

The unified carrier array entries are exactly:
`[rowOrdinal opcode family orderedRawOperands boolResultSlots
  [[targetBlockIndex orderedRawEdgeOperands] ...] cutsOrNull]`.
Operand tuples are `[type local literalLow literalHigh]`; local all-ones
means literal, otherwise both lanes refer to the same incoming bank slot.
Rows index the separately bound COMPLETE original map, giving exact word,
part, source span and native extents; no lossy name matching or supplied row
identity is used. Bool parameter entries are `[part functionIndex blockIndex
slot]`; their caller/edge state is OPEN. Original manifest and lengths remain
available even if source decoding coincides.

Families: 0=open/unknown carrier, 1=AND, 2=OR, 3=XOR, 4=INV, 5=Bool-EQ,
6=Bool-result SELECT. A family identifies decoded syntax and applicable
CONDITIONAL common kernels, NOT established canonical machine state.
Integer/pointer comparisons returning Bool, loads, calls/returns, non-IF
edge/copy carriers and other producers stay explicit family 0. IF edge data
is additionally fully present in the P62 table. All results and parameters
are counted at runtime without assuming any expected count.

## Exact common kernel contract (31 roots)

All generated items are `[id [D H B]]` under bare `!1 [...]`. Define macros
(not new kernel operators):

```text
W(k)=[word 64 'k']; Z(k)=[z 'k']; N(p)=[imp p -]
Same(a,b)=[and [imp a b] [imp b a]]
Canon(b,L,H)=
 [or [and N(b) [and [eq L W(0)] [eq H W(0)]]]
     [and b    [and [eq L W(1)] [eq H W(0)]]]]
```

Same is logical Bool equality in the two-valued semantics, expressed as
two implications. It is not an uninstalled proposition-to-`eq(p,+)` rule,
Bool extensionality inference, or equality-from-ordered-inequality rule.
Connecting a source primitive Bool EQ to this truth-equivalent formulation
is an explicit semantic interpretation, not a proof of arbitrary physical
bits. All main proofs can use the GIVEN Canon disjunction with orE; no
arbitrary Bool split or Word64 enumeration is introduced.

For S=`[Bool [Word 64] [Word 64]]`, b=[v 2], L=[v 1], H=[v 0], C=Canon(b,L,H),
Q=`[eq L W(0)]`, roots 0..3 have D=S, H=[C]:

| ID | B |
|---|---|
| bool-high-zero | `[eq H W(0)]` |
| bool-low-whole | `[eq L [ite b W(1) W(0)]]` |
| bool-test-true | `Same(b,N(Q))` |
| bool-test-false | `Same(N(b),Q)` |

Root 4 `bool-eq-injective`: D=
`[Bool [Word 64] [Word 64] Bool [Word 64] [Word 64]]`.
a=[v 5], AL=[v 4], AH=[v 3], b=[v 2], BL=[v 1], BH=[v 0].
H=`[Canon(a,AL,AH) Canon(b,BL,BH)]`.
B=`Same([and [eq AL BL] [eq AH BH]], Same(a,b))`.
Both limbs are included, never low-byte-only or low-limb-only comparison.

Root 5 `bool-copy`: D=
`[Bool [Word 64] [Word 64] [Map Nat [Tuple [Word 64] [Word 64]]] Nat]`.
b=[v 4], L=[v 3], H=[v 2], bank=[v 1], destination=[v 0].
H=`[Canon(b,L,H)]`. Let R=`[read [put bank destination [tuple L H]] destination]`.
B=`Canon(b,[get R 0],[get R 1])`. This is a whole-pair functional copy lemma;
physical alias/grant/history validity is not proved by the map.

Root 6 `bool-select`: D=three consecutive Bool/Word64/Word64 groups:
`[Bool [Word 64] [Word 64] Bool [Word 64] [Word 64] Bool [Word 64] [Word 64]]`.
p=[v 8], PL=[v 7], PH=[v 6], a=[v 5], AL=[v 4], AH=[v 3],
b=[v 2], BL=[v 1], BH=[v 0]. H contains the three Canon facts in that order.
Let Q=`[eq PL W(0)]`. B is exactly
`Canon([ite p a b], [ite Q BL AL], [ite Q BH AH])`.
This is canonicality preservation, not a new PC/SELECT-result proof.

Roots 7/8: `bool-write-true`, `bool-write-false`: D=[Bool], b=[v 0].
H=[b], B=Canon(b,W(1),W(0)); and H=[N(b)], B=Canon(b,W(0),W(0)).
These are genuine positive/negative output-constructor branches, not
an unconditional synthesis theorem requiring an arbitrary Bool split.

Roots 9..24, in exact outer/inner order:
`bool-and-00,01,10,11; bool-or-00,01,10,11;
 bool-xor-00,01,10,11; bool-eq-00,01,10,11` (each abbreviated suffix retains
its `bool-and-` etc prefix). Use root 4's six-sort D and a/AL/AH/b/BL/BH.
H starts with both Canon facts, then a or N(a) according to first bit,
then b or N(b) according to second bit. Define x=`[uint AL]`, y=`[uint BL]`:

| Class | logical output O | whole low-word model Lout |
|---|---|---|
| AND | `[and a b]` | `[wrap 64 [mul x y]]` |
| OR | `[or a b]` | `[wrap 64 [sub [add x y] [mul x y]]]` |
| XOR | `[or [and a N(b)] [and N(a) b]]` | `[wrap 64 [sub [add x y] [mul Z(2) [mul x y]]]]` |
| Bool-EQ | Same(a,b) | `[ite [eq XOR_low W(0)] W(1) W(0)]` |

B is Canon(O,Lout,W(0)). These arithmetic formulas are valid models of the
observed bit operations ONLY on the given canonical whole-slot inputs.
Word-bit/ISA correspondence and effective state representation remain open;
no arbitrary raw AND/OR/XOR output is assumed to equal these formulas.
High-lane AND/OR/XOR is zero for canonical zero highs under that same ISA
bridge. EQ uses the decoded normalized zero test, not an assumed source result.

Roots 25/26 `bool-inv-0`, `bool-inv-1`: D=S, H=[C,N(b)] or [C,b].
B=`Canon(N(b),[wrap 64 [sub Z(1) [uint L]]],W(0))`.
This is the masked NOT/zero-high model on 0/1, NOT arbitrary word complement.

Roots 27/28 `bool-witness-0`, `bool-witness-1`: D=[], H=[],
B=Canon(-,W(0),W(0)) and Canon(+,W(1),W(0)), respectively.

Root 29 `bool-weak-low-byte`: D=[], H=[], B=
`[and [eq [wrap 8 [uint W(256)]] [word 8 '0']]
      [and N([eq W(256) W(0)]) N(Canon(-,W(256),W(0)))]]`.
The low byte is zero yet the full TEST input is nonzero and noncanonical.

Root 30 `bool-weak-high`: D=[], H=[], B=
`[and N(Canon(+,W(1),W(1)))
      N([eq [tuple W(1) W(1)] [tuple W(1) W(0)]])]`.
Equal low limbs do not repair a differing high limb under two-limb comparison.
All witnesses/counterexamples are closed mathematics, not executed machine code.

## Always-open state and admission obligations

The roots prove a useful conditional invariant, not its initialization or
global maintenance in actual execution. Input Canon facts must come from
an independently established effective-state relation. Literal/local origins
are retained exactly; caller parameters, payload/callee history, loads and
unvalidated copy/return carriers are not automatically canonical. Decoded
constructor classes remain conditional on incoming Canon, valid backing and
grants, ISA/bit-to-arithmetic behavior and source logical meaning. No favorable
table status establishes those premises. Full-word TEST and zero-high EQ
bridges can strengthen prior local helpers ONLY after these gates are met.
Control/event/continuation, fuel/check-bound, provenance, compiler history,
reachability and exhaustive branch coverage remain open. No global proof,
physical-state validation, hardware observation or release follows.

## Binding and outputs

CLI: `native_bool_obligations emit|check compiler.trc VERIFIED_PRODUCT_DIR DIR`,
or `controls`. Library cb_generate returns goals/problem/mapping/lengths/
EQ-table/IF-table owned bytes in that order. Emit requires a new directory,
writes problem last, never overwrites. Check rereads originals, regenerates
and compares ALL outputs, not supplied identities. A partial write is unusable.

Outputs: goals.trc and problem.trc are bare arrays; mapping.trc is canonical
ordered carrier/scope metadata; lengths.bin retains original raw part lengths;
eq-table.trc is the exact canonical P60 table; if-table.bin is P62's exact
opaque unframed ordered row-stream. The binary stream is not a new ordinary
record or parser fallback. New ordinary records use canonical compact bytes,
no final LF. Originals are never normalized. Table/source identities include
actual byte counts and SHA256, not producer hints.

Problem order: compiler; source-N in original manifest order; source-parts;
product-0..10; input-list; dep-N in installed list order; generator-N for
goals/binder/main/tools/CONTRACT/README; eq-table; if-table; mapping; exact
goals LAST. Artifact roles are short lowercase alphanumeric/hyphen IDs,
not paths; a separately bound logical role-path table has no machine paths.
All consumed helpers/specifications are pinned and byte-bound; no prior
main/entry module, certificate, verdict, problem container or proof body is
imported. Own source identity is not executable self-authentication: the owner
must externally admit/freeze the selected source packet, generator, kernel
and startup route. The installed dependency list has its own compiled pin.
