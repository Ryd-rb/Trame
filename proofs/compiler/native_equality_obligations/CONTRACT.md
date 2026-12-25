# Native equality obligations v1 (P60)

## Authority and scope

Only this folder is authored. Frozen P41 byte readers, paired-load readers,
record emitters and P44 boundary helpers are linked read-only, not copied.
Only independent recovery code reads and reconstructs the original compiler
and actual product. No protected emitter, candidate proof, ISA execution,
new kernel inference rule or release decision is used.

Original compiler.trc must have SHA256
`1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff`.
Every source part is reread/hash-checked and typed with the independent
`r_read_frozen`. Original source bytes and ordered positive lengths, linked
source, full words, sites and origins must equal the actual product members.
`r_check_pe` reconstructs and checks the COMPLETE PE, map, headers/imports,
fixed code, cold sites, services and padding. P44 `nf_sites` independently
checks every ordered row/origin/guard, contiguity and scalar commit boundaries.
Its temporary derived text is not an authoritative supplied input.

All 11 actual files are retained/bound: sources.bin, lengths.bin, linked.trame,
code.words, sites.tsv, origins.bin, map.bin, program.exe, build.bin, input.trc,
manifest.trc. The final three are unauthenticated context, not a provenance
receipt. Source/word/context caps are 4 MiB, length/origin caps 32 MiB,
map cap 16 MiB, complete PE cap 64 MiB, aggregate retained files cap 256 MiB;
existing reconstruction limits also apply. No prefix read or truncation can
produce success. Resource/unsupported cases remain unresolved/refused.

Every typed opcode-24 site is visited in original function/block/instruction
order, including cold sites. Actual count is computed; 4454 is NOT an assumed
count or measured result of this unrun component. A zero/partial/unsupported
inventory cannot receive success. Other opcodes remain denotationally
excluded, although all their bytes/maps/guards are compared/checked too.

## Exact supported actual template and binder

EQ has two same-type operands, one Bool result. Types 1..12 (Bool, pointer,
signed/unsigned integers including 128-bit) are supported; others refuse.
The immutable original source checker determines type/local/literal values.

At exact mapped begin/end, never by search:

1. P44 guard matches MOV EBP, original word; TEST RBX; JZ 0x3020.
2. Exact destination bound guard computes `(dest+1)*16`, compares against
   the bank bound and has the exact 0x3030 fault branch.
3. P41 paired loads decode operand A to RAX/RDX, B to RCX/R8. Local slots
   require exact R14-relative offsets 16*k and 16*k+8; literals require
   exact source low/high immediates. Repeated local operands are permitted.
4. Exact core bytes:
   `48 31 c8` XOR RAX,RCX;
   `4c 31 c2` XOR RDX,R8;
   `48 09 d0` OR RAX,RDX;
   `0f 94 c0` SETE AL;
   `0f b6 c0` MOVZX EAX,AL;
   `31 d2` XOR EDX,EDX.
   No low-only optimization is assumed even for narrow types.
5. Exact R14-relative full low/high destination stores, then the anchored
   P44 DEC/hook-skip/event-kind-zero/CALL-0x4000 boundary. The last modeled
   bank state is immediately AFTER both stores, BEFORE commit/hook effects.

Byte readers/writers are little-endian and alignment-safe. Per-use twelve
cuts are A load, B load, low XOR, high XOR, OR, SETE, MOVZX, EDX zero, low
store, high store, commit start, row end. Every relevant field is consumed;
wrong polarity, lane, result normalization, address or extra byte refuses.
Word span is opcode + result type + type sentinel + both source operands +
value sentinel; local=one word, literal=two or three according to width.
Original part-relative source span, raw complete 64-byte map row, exact word
bytes, types, operands, destination, input/output byte ranges and cuts are
retained for EVERY use. Shared schema roots are listed once; each use names
that schema and provides its full substitution inputs, not a selected hit list.

The symbolic bank maps Nat local slots to ordered pairs of Word64. Each raw
operand is `[type local literalLow literalHigh]`; local all-ones means literal.
Otherwise both lanes are projections of the SAME incoming bank slot. Input
aliasing, equal inputs and destination aliasing are not excluded. All loads
precede stores. Valid backing/grants/origins, canonical lane representation
and source type injectivity are external obligations, not minted by the map.
Returned records own canonical bytes; original parsers/owners remain alive
until all names are serialized. No borrowed text is stored beyond its owner.

## Exact public 19-root contract

Notation: Z(k) is `[z 'k']`; W(k) is `[word 64 'k']`; neg(P) is
`[imp P -]`. Every item is `[id [D H B]]` in the bare ordered goals array.

First eight, in this order:
`eq-xor-bit-00, eq-xor-bit-01, eq-xor-bit-10, eq-xor-bit-11,
eq-or-bit-00, eq-or-bit-01, eq-or-bit-10, eq-or-bit-11`.

```text
D=[Int Int]; a=[v 1]; b=[v 0]
H=[[eq a Z(A)] [eq b Z(B)]]
r=[sub [add a b] [mul Z(C) [mul a b]]]
B=[and [eq r Z(expected)] [and [le Z(0) r] [le r Z(1)]]]
```

C=2 for XOR, 1 for OR. A/B are the named 00/01/10/11 genuine bit-input
branches. Expected XOR results are 0,1,1,0; OR 0,1,1,1. These prove the
bit arithmetic under exact bit inputs, NOT its 64-bit machine composition.

For subsequent word/flag branches:

```text
D=[[Word 64] [Word 64] [Word 64] [Word 64] Int Int]
a0=[v 5]; a1=[v 4]; b0=[v 3]; b1=[v 2]; x0=[v 1]; x1=[v 0]
E0=[eq a0 b0]; E1=[eq a1 b1]
Hbase=[[le Z(0) x0] [le Z(0) x1]]
Z=[le [add x0 x1] Z(0)]
Rt=[tuple [ite Z W(1) W(0)] W(0)]
Rs=[tuple [ite [and E0 E1] W(1) W(0)] W(0)]
```

Three appended hypothesis lists, in exact order:

| Branch | Appended to Hbase | Expected K |
|---|---|---:|
| equal | E0, E1, `[le x0 Z(0)]`, `[le x1 Z(0)]` | 1 |
| low | neg(E0), `[lt Z(0) x0]` | 0 |
| high | E0, neg(E1), `[le x0 Z(0)]`, `[lt Z(0) x1]` | 0 |

Roots 8..10 are `eq-result-equal`, `eq-result-low`, `eq-result-high`:
`[D Hbranch [and [eq Rt Rs] [eq Rt [tuple W(K) W(0)]]]]`.
No equality result is an input hypothesis. Low branch permits ANY high
relation; the high branch explicitly catches high-only differences.

Roots 11..13 are `eq-bank-equal`, `eq-bank-low`, `eq-bank-high`.
Append `[Map Nat [Tuple [Word 64] [Word 64]]] Nat Nat` to D, yielding Db.
Bank=[v 2], destination=[v 1], observation key=[v 0]. Lift all original
variables/hypotheses/terms by three. Conclusion:
`[eq [put bank destination Rt_lifted] [put bank destination Rs_lifted]]`.

Root 14, `eq-frame`, has Db, H=`[[imp [eq [v 1] [v 0]] -]]`, B=
`[eq [read [put [v 2] [v 1] Rt_lifted] [v 0]] [read [v 2] [v 0]]]`.
It is a pure functional frame lemma, not a physical-memory ownership proof.

Roots 15..17, `eq-witness-equal`, `eq-witness-low`, `eq-witness-high`,
have empty D/H. Substitute a0=a1=W(0), b0=W(lo), b1=W(hi), x0=Z(lo),
x1=Z(hi), with (lo,hi)=(0,0),(1,0),(0,1). Let P be respectively
`[and E0 E1]`, neg(E0), `[and E0 neg(E1)]`. B is exactly
`[and P [and [eq Rt Rs] [eq Rt [tuple W(K) W(0)]]]]` after substitution.
These are positive non-vacuity witnesses, NOT sampled actual executions or
evidence that a particular pointer/lane pattern is a valid source value.

Root 18, `eq-source-coverage`, is exactly `[D [] neg(neg(Cases))]`, where
`Cases=[or [and E0 E1] [or neg(E0) [and E0 neg(E1)]]]`.
D is the six-entry sort list above, not an extra nested context wrapper.
It is only a double-negated source-input partition lemma. The kernel lacks
arbitrary Bool case splitting; no new rule, unconditional coverage claim,
execution reachability or residual/candidate correlation follows from it.

## Mandatory open bridges and exclusions

The lane variables are not arbitrary Bool flags asserted equal to a source
result. x0/x1 are nonnegative numeric residuals intended to denote the actual
two decoded XOR results. The actual input-to-residual correlation requires
independent discharge:

- **XOR-zero / limb encoding:** canonical bit/lane decomposition and
  injectivity, and actual XOR residual zero iff corresponding input lanes
  are equal. The eight arithmetic bit roots do not by themselves prove
  packing, existence/uniqueness, bounds or all 64/128 bits of composition.
- **Bitwise OR-zero:** actual 64-bit OR has zero iff both actual XOR
  residuals are zero. The Int threshold uses mathematical x0+x1, which
  cannot overflow; it is NOT an emitted ADD or an assumed wrapping sum.
  In particular high-only differences must not be discarded.
- **ISA/ZF/normalization:** decoded XOR/OR set the required flags; SETE
  uses ZF=true, MOVZX EAX zero-extends the one-byte result to RAX, XOR EDX
  clears the high lane, and subsequent MOV stores preserve that result.
  Byte equality is necessary, not a new trusted ISA inference or proof.
- **Source type / memory ABI:** exact typed equality corresponds to equal
  canonical encoded lanes, including Bool/signed/narrow values and pointer
  allocation identity/offset; bank backing, aliasing, origin, read/write
  grants and nonwrapping ranges must be established separately.
- **Context:** fuel/check-bound, control/event/continuation, hook behavior,
  compiler/C0 history and externally check-bound product provenance,
  actual coverage and reachability remain open. No machine code executes.

The three result/bank families are explicitly conditional on genuine
input predicates AND the residual correlation premises in H. None assumes
the intended source/output result. Even all 19 closed roots do not discharge
the bridges, or certify every EQ execution, the compiler or whole product.
Mapping status is always conditional, provenance unverified, release null.

## Artifacts and source ownership

CLI: `native_equality_obligations emit|check compiler.trc VERIFIED_PRODUCT_DIR DIR`,
or `controls`. Library `ne_generate(c,manifest,productDir)` returns owned
goals/problem/mapping/lengths handles in that order. Emit requires a new
directory; writes problem last. Check rereads originals, regenerates and
compares every complete output byte. It never trusts supplied identities.

Outputs: goals.trc and problem.trc are bare arrays, mapping.trc is the ordered
scope/raw-data manifest, lengths.bin retains original u64 part lengths.
New compact records are canonical, no final LF. Original bytes are retained.
Artifact names are short lowercase alphanumeric/hyphen roles, never paths.
The separately bound role-path table uses logical roots, no machine paths.

Problem order: compiler; source-N in original manifest order; source-parts;
product-0..10 in the product order above; input-list; dep-N in installed
inputs.trc order; generator-N for decode/goals/binder/main/tools/CONTRACT/README;
mapping; exact goals LAST. All references use actual byte counts and SHA256.
No proof body, verdict, problem self-reference or circular input is bound.
Installed input-list digest is compiled into code; own source identity is
not executable self-authentication. The owner must independently admit and
externally freeze the generator packet/product and checker provenance.
