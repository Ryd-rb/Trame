# Word allocation, update sequences and header frames

Current bindings are listed in the [integration reseal note](../README.md#current-integration-bindings).
Historical source pins/results below are preserved; the resealed artifacts require fresh replay.

Conditional aggregate for source pin
`6080ea2d874b780df47a1633ca994de011b37029`: four selected roots,
164 installed-kernel nodes. No compiler, checker or source files were changed.

## Exact statements

Use mathematical integers, `A(b,p)=b+8+4*p`, total functional maps and
zero-based Nat traces. Context variables below are oldest first.

* `word-frame.absolute-allocation-alignment` has context
  `q,cap,count,pc : Int`, base `b=8*q`, endpoint `E=b+cap`.
  Assumptions: `q>=0`, `1<=count<=64`, `0<=pc<count`,
  `8+4*count<=cap`, `E<=2^64`. It jointly derives `0<=b`,
  `b+8<=A(b,pc)`, `A(b,pc)+4<=E`, `A(b,pc)+3<2^64`,
  `b+7<E`, `4*pc+12<=264`, and an existential four-alignment
  witness for the absolute instruction address. The witness is
  `2*q+pc+2`; equality is expressed as two integer orders.
  Thus the whole four-byte store and eight-byte header fit the same
  absolute nonwrapping half-open allocation. Base eight-alignment is a
  stated parameterization, not inferred from relative alignment.
* `word-frame.byte-prefix-induction` has context
  `base,pc,key : Int; trace : Map Nat (Map Int Word8);
  values : Map Nat (Tuple Word8 Word8 Word8 Word8)`.
  Assume `pc>=0`, `base<=key<A(base,pc)`, and that each successor
  trace map is its predecessor updated, in order, at
  `A(base,pc)+4*toZ(k)+j` for each `j=0,1,2,3`, using that step's
  four arbitrary byte values. For every Nat prefix length k it derives
  `0<=toZ(k)` and exact equality of the protected byte at trace(k)
  and trace(0). Nat induction proves the separation anew from arithmetic
  and uses four lookup frames per step; no per-step frame is assumed.
  Taking pc=0 protects every header byte. Taking pc=i+1 protects the
  header and every byte of instructions 0 through i, across arbitrarily
  many subsequent instruction writes and later byte rereads.
* `word-frame.initialized-word-reread` has context
  `base,pc : Int; memory : Map Int Word32; word : Word32;
  trace : Map Nat (Map Int Word32); values : Map Nat Word32`.
  Assume `pc>=0`, `trace(0)=put(memory,A(base,pc),word)`, and
  `trace(k+1)=put(trace(k),A(base,pc+1+toZ(k)),values(k))`.
  For every Nat k it derives `0<=toZ(k)` and
  `read(trace(k),A(base,pc))=word`. The initial hit is composed
  through an arbitrary suffix by induction, deriving unequal slot keys
  rather than assuming them. This is a separate word-cell abstraction;
  it does not by itself identify a word load with four byte lookups.
* `word-frame.seal-header-preserves-instructions` has context
  `memory : Map Int Word8; base,pc,lane : Int;
  header : Tuple Word8 Word8 Word8 Word8 Word8 Word8 Word8 Word8`.
  Under `pc>=0` and `0<=lane<4`, eight successive updates at
  `base+j` for j=0..7 leave the byte at `A(base,pc)+lane` exactly
  equal to its value before the whole header update. This composes all
  eight frames, not just one header-byte update.

## Source connection and handoff

The pinned encoder's `word_at` computes pc*4+8, widens it to i128 and
applies `off`. `compile` bounds pc below 64, guards pc*4+12 by cap,
stores u32 at word_at, increments pc, and later rereads instructions in
`check_edges`. Its u64 header store occurs **last**, in `seal`.
The byte-prefix theorem also supports a caller's initially established
header facts; the final theorem covers the actual encoder's reverse
header ordering. No theorem assumes the encoder writes a header first.

To compose with allocation, restrict the abstract suffix to actual
instruction indices below count (count<=64) and use the allocation root
for every written/reread slot. Disjointness is byte-level: the next
instruction starts strictly beyond every protected earlier-byte key;
header keys are strictly below every instruction key. Arbitrary initial
header/earlier-byte facts transfer by the derived equality, without
claiming particular magic bytes or packing values.

The caller must separately establish a live allocation identity, extent,
exclusive write grants, positive read shares, initialization, lifetimes,
absence of interference and pointer/source-to-term correspondence.
It must bind the machine's u32/u64 stores and later loads to these map
updates (including byte order and word/byte consistency), establish the
trace recurrence and pc/count loop invariants, and connect bounded u64
arithmetic, casts and pointer offsets to these mathematical terms.
The interface's actual cap is u64; the arithmetic root admits a more
general mathematical extent. No source-read, edge-control, packing,
complete compiler/refinement or release claim is made. The existing
single-store/relative-offset results are not duplicated as new roots.

All root contexts have models. Allocation permits q=0,cap=16,count=2,
pc=1. For the byte recurrence take base=0,pc=1,key=8, initial header
bytes 85 and instruction bytes 8..11 equal to 17, with other bytes zero;
step k writes four ones at 12+4*k..15+4*k. For the word recurrence take
base=pc=0, initial memory zero, word=7, and later slots containing 9.
Each trace is defined by those updates for every Nat prefix. The seal
root permits arbitrary header values and pc=lane=0. These describe
nonvacuity, not samples substituting for universal certificates.

## Exact binding, replay and negative control

`problem.trc` retains the ordered shared reference prefix of
`../bytes/problem.trc`, with the same role/path mapping documented by
bytes, encoder and scanner. It adds `encoder-interface` bound to
`progress/provisional/self-host/encoder-01/work/INTERFACE.md` and replaces
only the final goals reference with this package's exact goal bytes.
The derivation binds the exact resulting problem. Records are canonical
compact UTF-8 without BOM, CR or final newline; this README is LF-only.

From the repository root, using a separately selected read-only checker:

```text
recovery-verify derivation proofs/compiler/word-frame/problem.trc proofs/compiler/word-frame/goals.trc proofs/compiler/word-frame/derivation.trc
```

Require exit 0 and the compact result `format trame.derivation-result/1`,
`status checked`, `released ~`.

Meaningful rejection control, without duplicating this large aggregate:
in a temporary copy of the derivation, change **only** zero-based node
81's argument list from `['4' '3']` to `['4' '4']`. This is the strict
separation step for the initialized word's first later slot; the changed
slack no longer matches the claimed order coefficient by coefficient.
Keep its conclusion, roots, goals and problem reference unchanged.
Replay that copy with the same problem/goals: require rejection, not
`status checked`. Delete only the temporary copy created for that replay.
