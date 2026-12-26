# Exact line_end cursor and result

Current bindings are listed in the [integration reseal note](../README.md#current-integration-bindings).
Historical source pins/results below are preserved; the resealed artifacts require fresh replay.

One conditional aggregate certificate for `stdlib/bytes/scan.trame` at
source revision `6080ea2d874b780df47a1633ca994de011b37029`.
The aggregate has **313 nodes and one root**,
`line-ends.exact-cursor-result`.

## Exact statement

The root variables, oldest first, are
`n:Int, i:Int, B:Map(Int,Word(8)), a:Int, x:Int, c:Int,
r:Tuple(Bool,Int)`. Let `M=18446744073709551615`, `j=i+1`,
`k=(i+1)+1`, and define these mathematical abbreviations:

- `raw(t)=uint(read(B,t))`;
- `A(t)=ite(t<n,raw(t),256)`;
- `BR(t,v)=(t<n AND v=raw(t)) OR (n<=t AND v=256)`.

The eight root hypotheses are exactly:

1. `0<=n`;
2. `n<=M`;
3. `0<=i`;
4. `i<=M`;
5. `BR(i,a)`;
6. `x=ite(a=13,j,i)`;
7. `BR(x,c)`;
8. `r=ite(i<n, ite(c=10,(true,x+1),(false,i)),
   ite(i=n,(true,i),(false,i)))`.

The conclusion is the ordered conjunction of these ten implications.
Every row uses the **same** hypotheses, byte map, selected second index
and result; the content cases do not assume their desired result or an
unrelated second-byte value.

| Condition | Proved consequence |
| --- | --- |
| `i=n` | `r=(true,i)` |
| `n<i` | `r=(false,i)` |
| `i<n` | `0<=j, j<=n, j<=M` |
| `i<n AND a=13` | `x=j, 0<=x, x<=n, x<=M` |
| `i<n AND a!=13` | `x=i, 0<=x, x<n, x<=M` |
| `i<n AND a=10` | `r=(true,j), i<j, 0<=j, j<=n, j<=M` |
| `i<n AND a=13 AND A(j)=10` | `r=(true,k), j<n, i<k, 0<=k, k<=n, k<=M` |
| `i<n AND a=13 AND A(j)!=10` | `r=(false,i)` |
| `i<n AND a=13 AND j=n` | `A(j)=256, c=256, r=(false,i)` |
| `i<n AND a!=13 AND a!=10` | `r=(false,i)` |

Here `!=` abbreviates implication of equality to false, not a new term.
The byte relationships are eliminated with `orE` to derive `a=A(i)`
and `c=A(x)`. The non-CR cases derive `c=a` by same-map/same-index
substitution. CRLF derives `c=A(j)=10`, excludes the second sentinel
arm, and **derives** `j<n`; that bound is not a CRLF hypothesis.
It then derives the exact advanced cursor's bounds. The last-byte CR
case derives its sentinel and reuses the general CR rejection proof.

Thus eager `i+1` is representable even on non-CR read paths. The selected
second index can equal `n` after a final CR, but its `byte_at` is sentinel.
Only the accepted branch computes `x+1`; no representability claim is
made for that unexecuted addition on a rejected final CR at `n=M`.
All rejection rows return the original cursor, not the selected index.
These are exact conditional cases, not a separately certified source-path
partition generator or a whole-function refinement theorem.

## Nonvacuity and caller handoff

Concrete satisfying valuations are below. Set all unlisted map entries
to Word8 zero, and set `a,x,c,r` according to the displayed model.

| Case | n | i | Nonzero bytes | a | x | c | r |
| --- | ---: | ---: | --- | ---: | ---: | ---: | --- |
| Exact EOF | 0 | 0 | none | 256 | 0 | 256 | (true,0) |
| Beyond EOF | 0 | 1 | none | 256 | 1 | 256 | (false,1) |
| LF | 1 | 0 | B[0]=10 | 10 | 0 | 10 | (true,1) |
| CRLF | 2 | 0 | B[0]=13, B[1]=10 | 13 | 1 | 10 | (true,2) |
| Final CR | 1 | 0 | B[0]=13 | 13 | 1 | 256 | (false,0) |
| CR then other | 2 | 0 | B[0]=13, B[1]=65 | 13 | 1 | 65 | (false,0) |
| Other | 1 | 0 | B[0]=65 | 65 | 0 | 65 | (false,0) |

These demonstrate ordinary models, not finite-sample proof substitutes.
`B` is a total ghost map extending actual initialized bytes. Intermediate
values outside the read path are mathematical ghosts, not executed loads.
The caller must establish the two exact `byte_at` relationships and the
path/result model from source execution, readable initialized bytes,
allocation identity/liveness, shares, pointer offsets/casts and machine
semantics. The returned comparison Boolean in the source's `other` block
is normalized to the nested result selection in hypothesis 8; that
source-to-core correspondence is an explicit handoff, not checked here.
The proved arithmetic bounds are available to discharge reached u64
addition definedness obligations; the pointer/memory obligations remain.

The encoder imports `line_end_contract` and uses `line_end` when checking
its header and instruction endings; see its adjacent `INTERFACE.md`.
This package neither proves that import contract nor generates complete
compiler/caller obligations. It extends the existing isolated LF, CRLF
and final-CR facts by connecting both reads, the selection and the one
shared result model; it does not duplicate arguments or packing lemmas.

## Replay and rejection control

`problem.trc` preserves all 17 ordered non-goals roles of
`../bytes/problem.trc`, then binds these actual goal bytes. No extra role
is needed. `derivation.trc` binds the actual problem bytes. The compact
records are canonical UTF-8 without BOM, CR or final newline.

From the repository root, using a separately selected read-only checker:

```text
recovery-verify derivation proofs/compiler/line-ends/problem.trc proofs/compiler/line-ends/goals.trc proofs/compiler/line-ends/derivation.trc
```

Require exit 0 and exact result fields `format trame.derivation-result/1`,
`status checked`, `released ~`.

For one meaningful negative control, copy the derivation into verifier
scratch and change **only the conclusion operator of zero-based node
202** from `le` to `lt`. Its rule is `lin`, premise list `[190]`, and
arguments `['1' '0']`; its original conclusion is:

```text
[le [add [add [v 5] [z '1']] [z '1']] [v 6]]
```

Leave its context, premises, arguments, goals and problem reference
unchanged. The mutated conclusion falsely demands that the accepted CRLF
cursor remain strictly below n. The n=2,i=0 CRLF model above refutes it.
Replay the mutated derivation against the original problem/goals; require
rejection with `proof.lin`, not a successful check or release. The positive
certificate correctly permits an accepted cursor equal to exact EOF.
