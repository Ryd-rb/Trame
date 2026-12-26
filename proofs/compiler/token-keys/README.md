# Sentinel-fold token-key discrimination

Current bindings are listed in the [integration reseal note](../README.md#current-integration-bindings).
Historical source pins/results below are preserved; the resealed artifacts require fresh replay.

Mathematical component pinned to source revision
`6080ea2d874b780df47a1633ca994de011b37029`: eight ordered roots,
142 nodes, using only installed kernel rules.

## Exact statements

Write F(p,[]) = p and F(p,[b,...]) = F(256*p+b,[...]); F_n is
F(1,the first n bytes). These are mathematical Int expressions, not new
kernel operators. Bounds below are inclusive 0..255, a superset of the
scanner's admitted ASCII digits and lowercase letters.

* `token-keys.fold-ranges`: for five arbitrary bounded bytes, every
  prefix n=0..5 satisfies 256^n <= F_n < 2*256^n. The empty key is 1;
  leading zero bytes cannot erase the sentinel or the encoded length.
* `token-keys.unequal-lengths`: for independent bounded arrays a[0..3]
  and b[0..4], every pair 0 <= n < m <= 5 satisfies F_n(a) < F_m(b).
  Its 15 conjuncts are ordered by increasing n, then increasing m.
  Swapping the arrays covers the opposite length ordering. These are
  symbolic arrays of arbitrary bytes, not enumerated mnemonic examples.
* `token-keys.first-difference-tail-r`, r=0..4: for any common Int
  prefix p, ordered differing bytes b<c, and independently bounded
  r-byte tails x,y, F(p,[b]+x) < F(p,[c]+y), and their equality implies
  false. No bound on p,b,c is needed for this stronger integer statement.
  Concrete byte prefixes instantiate it. Choose r as the number of bytes
  after the first differing position; even maximal adverse suffixes cannot
  cancel that position. Reversing the inputs handles c<b.
* `token-keys.long-prefix-excludes-short-key`: for a bounded five-byte
  prefix and any Int k<256^5, k<F_5 and F_5=k implies false.

Variable order (oldest first): ranges b0..b4; unequal lengths a0..a3,
b0..b4; first-difference p,b,c,x0..x(r-1),y0..y(r-1); long-prefix
b0..b4,k. Each bounded byte contributes hypotheses 0<=b, b<=255 in
that order. First-difference starts with b<c; long-prefix ends with
k<256^5. Root contexts are satisfiable: choose every bounded byte 48,
p=1,b=48,c=49 in the difference roots, and k=0 in the last root.

The linear separation certificate uses weight 256^r on c-b-1 and
weights 256^(r-i-1) on 255-x_i and y_i. Their constant sum is exactly
-1, not a rounding assumption. Unequal-length slack is
256^m-2*256^n, always nonnegative for n<m. Equality rejection uses
weak, typed subst under an extra Int binder, lin, and impI; only those
local equality branches are contradictory. Every node feeds a root.

## Live-code handoff and limits

`stdlib/bytes/scan.trame` starts short_word at 1, admits only digits or
lowercase letters, and appends by u64 shl(8), cast of the u16 byte, and
bitwise OR while word<1099511627776 (=256^5). The intervals imply every
prefix through length four passes that accumulator guard and every
five-byte prefix fails it; F_5 < 2^41 < 2^64. The previously available five-byte
lower bound is subsumed by these stronger symbolic intervals, not
presented as a new standalone result or an imported proof rule.

These certificates do NOT establish source-to-term correspondence. The
caller still must prove: readable initialized immutable input and shares;
byte_at's ordinary byte versus EOF-256 behavior; exact classifier bounds;
representable casts and cursor increments; loop/cursor correspondence;
and that u64 shl has count 8<64, loses no high bits in these ranges, and
OR equals addition because the shifted prefix has eight zero low bits
and the appended value lies in 0..255. Machine lowering and bit
non-overlap are not assumed as extra root hypotheses or proved here.

To infer bounded-token injectivity, the caller must identify the first
unequal byte and its ordering, establish the common prefix, instantiate
the appropriate tail root, and identify the first non-token byte/EOF.
The checked conclusions cover folds through five bytes, not list
induction, delimiter classification, all input strings or execution traces.

`encoder.trame` passes this key to opcode. Compose the length/difference
roots with the existing mnemonic-fold identities and opcode selectors;
no mnemonic constants or opcode arithmetic are reproved here. In
particular, **const has five bytes**: the last root excludes shorter
keys, NOT that five-byte opcode key. A longer token sharing its first
five bytes with const has the same capped key and can reach that opcode
selector. More generally, distinct longer inputs sharing five bytes
collide. Establishing the first non-token byte/EOF immediately after
the complete token of at most five bytes, or a separate proof about the
caller's required operand separator, is essential to any full-token claim. No claim that every unknown long token selects
opcode zero, or that its eventual rejection has been proved, is made.

## Binding and replay

problem.trc preserves the ordered reference prefix from
../bytes/problem.trc, adds encoder-interface for the exact public
`progress/provisional/self-host/encoder-01/work/INTERFACE.md` bytes, and
replaces the final goals reference with this directory's actual goal
bytes. The retained roles have the paths documented in the encoder,
scanner and bytes slice READMEs. The derivation binds this real problem.
All compact records are canonical UTF-8 without BOM, CR or final LF.
This is a selected partial mathematical component, not a complete
independent obligation generator, compiler proof or release authority.

From the repository root, using a separately selected read-only checker:

```text
recovery-verify derivation proofs/compiler/token-keys/problem.trc proofs/compiler/token-keys/goals.trc proofs/compiler/token-keys/derivation.trc
```

Require exit 0 and exact compact result format trame.derivation-result/1,
status checked, released ~. No favorable candidate report substitutes.

Meaningful rejection control (avoid duplicating the 90,769-byte candidate):
in an isolated copy of derivation.trc, change only body.nodes[122][2][0]
from the string '4294967296' to '4294967295'. This is the weight on the
first-difference hypothesis in the four-byte-tail lin node. Preserve the
goals, problem, roots and all other fields. Replay against the unchanged
problem/goals must reject with proof.lin (nonmatching affine forms), not
produce status checked. Replaying a changed goal byte stream against the
original problem must also fail the artifact binding.
