# byte_at: readable interval and return separation

Current bindings are listed in the [integration reseal note](../README.md#current-integration-bindings).
Historical source pins/results below are preserved; the resealed artifacts require fresh replay.

**Partial conditional proof package**, pinned to source revision
`6080ea2d874b780df47a1633ca994de011b37029`. Four ordered roots and 113
explicit kernel nodes; no source, compiler, checker or language changes.

## Exact abstract contract

The first two roots use these domains, oldest first:
`lo, s, n, e, t, r, heap, live`. The first six are mathematical Ints.
`heap : Map Int (Map Int (Map Int (Tuple Int Bool Int)))` is indexed by
logical state, allocation identity, then physical byte address. Each slot
contains its already-widened integer byte value, initialization flag, and
this reader's share numerator at fixed denominator 256. `live` maps state
then allocation identity to Bool. These maps are logical snapshots, not
machine pointers. Define:

* `C = read(heap,t)`, `P(a) = read(read(C,r),a)`;
* `G(a) = initialized(P(a)) and 0 < share(P(a)) <= 256 and
  0 <= value(P(a)) < 256`;
* `A = s+i`, `L = s+n-1`;
* `R(C) = ite(i<n, value(P(s+i)), 256)`.

Ordered root hypotheses are exactly:

1. `0 <= lo`;
2. `lo <= s`;
3. `0 <= n`;
4. `n <= 18446744073709551615`;
5. `s+n <= e`;
6. `e <= 18446744073709551616`;
7. allocation `r` is live in logical state `t`;
8. for every physical address `a`, `s <= a < s+n` implies `G(a)`.

Thus the declared source is the half-open subinterval `[s,s+n)` of a
live allocation `[lo,e)`. One-past end `e=2^64` is allowed, but an
address is at most `2^64-1`. No conclusion or selected-address grant is
inserted as a hypothesis. The interval contract is instantiated only after
proving physical inclusion. Share positivity and initialization are
separate fields, taken from the same current-state/allocation slot.

## Four exact statements

* `byte-access.inside-readable-interval`: for every integer `i`,
  `0 <= i < n` implies all of:
  `s <= A < s+n`, `lo <= A < e`, `A+1 <= e`,
  `0 <= A <= 2^64-1`, `i <= 2^64-2`,
  `-2^127 <= i <= 2^127-1`, `s <= L < e`,
  `L <= 2^64-1`, current-allocation liveness, and `G(A)`.
  The last-byte and signed-offset bounds are symbolic linear derivations,
  not finite examples. A source satisfying the inside premise is nonempty;
  the zero-length case is not silently assigned a last-byte read.
* `byte-access.inside-exact-return`: under the same interval contract,
  for every `0 <= i < n`, `R(C)=value(P(A))`,
  `0 <= R(C) < 256`, and `R(C)=256` implies false. This reuses the
  instantiated interval's byte range; it does not duplicate the existing
  Word8 enumeration or classifier proofs.
* `byte-access.outside-exact-sentinel`: domains are only integer
  `n,i,c`; the sole hypothesis is `n<=i`. Then
  `ite(i<n,c,256)=256`, and for every integer `b`,
  `0<=b<256` implies that this result equals `b` only if false.
  This covers `i=n`, `i>n`, empty input, and maximal u64 `i`,
  without any memory, allocation, initialization or share premise. The
  negative inside guard is derived from integer orders, not assumed.
* `byte-access.other-state-read-frame`: append domains `u,newstate`
  and hypothesis `(u=t) implies false`. Replace the complete heap
  snapshot at state `u` by arbitrary `newstate`, of the matching
  state-map sort. For every `0<=i<n`, prove the entire first and second
  roots' conclusions for the updated heap, and equality of its selected
  return to the original return. `lookup` proves inequality-key framing;
  `lift/allE/impE/subst` then transport the actual earlier roots. No
  equality of unrelated states or permission frames is assumed.

Every root context is satisfiable. For the common contract choose
`lo=s=4096,n=3,e=4099,t=7,r=11`, live allocation true, and every slot
of its current state `(42,true,128)`. The inside instance `i=2` reads
the last byte. For the frame choose `u=8` and any replacement state,
even one with uninitialized zero-share slots. The EOF root admits
`n=3,i=3`, `n=3,i=4`, and `n=0,i=0`, with unrestricted `c`.
A physical-boundary model is `lo=s=2^64-1,n=1,e=2^64,i=0`.

## Live-code correspondence and remaining obligations

`stdlib/bytes/scan.trame` tests unsigned `i<n`, widens `i` to i128,
uses `off`, loads one u8, widens it to u16, or returns 256 without a
load. The encoder imports this function; its public `INTERFACE.md`
requires a live initialized read-only source. These roots advance beyond
`contracts/byte-at-inside-summary` by deriving whole-byte allocation
inclusion, signed representability, nonwrapping last/selected addresses,
current-state grants and byte/sentinel separation together.

The caller must establish the stated interval contract for the actual
allocation identity and current state, preserve it until the read, and
provide the source's unsigned input interpretation. Width-one alignment
has no extra base modulus requirement. The fixed share denominator is one
explicit admissible ledger model; the complete holders' sum, visibility,
conflict ordering and reclamation obligations are **not** proved here.
The state-map frame is a functional snapshot theorem, not authorization to
mutate a real past/future machine state or a proof of an execution step.

The value field is explicitly the abstract loaded, widened byte. The
package does not establish source-to-term correspondence for the guard,
i128 cast, pointer provenance/off, load, u8-to-u16 cast, or return, nor
construct the live heap/grants from a caller. The signed bound proves
representability, not the machine cast law. The declared 64-bit physical
address model is an explicit allocation assumption, not a universal UM-S
address-width claim. No source-loop, ASCII, skip, line_end, termination,
whole-compiler, independently generated obligation-set, or release claim
follows from these conditional statements.

## Binding and replay

`problem.trc` preserves the ordered reference prefix of
`../bytes/problem.trc`, excluding its old final goals role. It appends
`encoder-interface`, bound to
`progress/provisional/self-host/encoder-01/work/INTERFACE.md`, then the
actual new goals. Shared role paths are exactly those documented in the
encoder/scanner/bytes slice guides. The derivation binds the exact new
problem bytes. Records use compact canonical UTF-8 without BOM, CR or
terminal newline; this README is LF-only.

From the repository root, using a separately trusted read-only checker:

~~~text
recovery-verify derivation proofs/compiler/byte-access/problem.trc proofs/compiler/byte-access/goals.trc proofs/compiler/byte-access/derivation.trc
~~~

Require exit 0 and exact compact `format trame.derivation-result/1`,
`status checked`, `released ~`.

Meaningful rejection control (avoid duplicating the 115,756-byte body):
copy the derivation to an isolated temporary file; in **zero-based
node 25 only**, change its argument array from `['1' '1' '0']` to
`['1' '1' '1']`, keeping its rule `lin`, premises `[23 24]`,
sequent, problem reference, and all roots unchanged. Replay that copy
against the unchanged problem and goals. It must reject at the linear
certificate check: the weighted affine sum now differs by one from the
unchanged last-byte bound. A positive or unresolved outcome is not acceptance.
Separately changing even one goal byte without rebinding must fail the
problem's goals reference.
