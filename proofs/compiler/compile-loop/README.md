# Compile loop: count, size and first-error components

Current bindings are listed in the [integration reseal note](../README.md#current-integration-bindings).
Historical source pins/results below are preserved; the resealed artifacts require fresh replay.

Conditional package for source pin
`6080ea2d874b780df47a1633ca994de011b37029`: eight selected mathematical
roots, 226 derivation nodes.
No compiler/checker source, public interface or other proof slice is changed.

## Model and exact statements

All arithmetic below is mathematical Int; iteration indices are Nat.
An exact relation `x=y` in an arithmetic statement means the **pair**
`x<=y` and `y<=x` actually present in the goal, not an unproved equality
conversion. Let `B(p)=8+4*p`, `N(p)=4*p+12`, `p'=p+1`.
The logical size counts the reserved eight-byte header plus completed words;
it does **not** assert that the header is already initialized or published.

The first two roots use total ghost maps `C,S : Nat -> Int`. Their five
ordered hypotheses are `C(0)<=0`, `0<=C(0)`, `S(0)<=8`, `8<=S(0)`,
and, for every k, both directions of `C(k+1)=C(k)+1` and
`S(k+1)=S(k)+4`. These summaries are premises, not source semantics.

The control roots expand the following pure one-iteration outcome, F.
The tuple is (status, position). Here i is the incoming line cursor, j and d
are instruction's returned cursor and status, n is source length, e and q
are check_edges' returned status and PC, cap is capacity, and tail is an
arbitrary Int/Int tuple summarizing the next parse when j!=n:

`F = if p<64 then (if d=0 then (if N(p)<=cap then`
`      (if j=n then (if e=0 then (0,N(p)) else (e,q)) else tail)`
`      else (8,N(p))) else (d,j)) else (5,i).`

This expression models reached parse, not the preceding length/header/body
checks. It neither evaluates later calls on earlier-failure paths nor
models their side effects. An arbitrary tail makes earlier errors independent
of every later continuation, rather than assuming a successful tail.

| Goal suffix (all IDs begin compile-loop.) | Exact conclusion and extra hypotheses |
|---|---|
| trace-count-size | From the five trace hypotheses, Nat induction proves for every k that C(k)=toZ(k) and S(k)=B(C(k)), each as paired orders. |
| reached-prefix-budget | Reuses the induction derivation, with C(t)<=64 and S(t)<=cap: toZ(t)<=64, B(toZ(t))<=cap, and S(t)=B(toZ(t)). |
| store-step | With 0<=p<64, size=B(p), N(p)<=cap: 1<=p'<=64; size+4=N(p)=B(p'); 12<=N(p)<=264; 64-p'<64-p; N(p)<=cap. All exact relations are paired orders. |
| count-first-at-saturation | Reuses induction, with 64<=C(t)<=64 and p=C(t): F=(5,i), toZ(t)=64, S(t)=264, and N(p)=268. d, cap, e, q and tail are unrestricted: count failure wins before decoding or reserve. |
| line-before-capacity | With 0<=p<64, size=B(p), cap<N(p), d!=0 and 0<=i<=j<=n: F=(d,j), not(N(p)<=cap), size+4=N(p), 0<=j<=n and 1<=p'<=64. A pending capacity failure cannot replace the line error's status/cursor. |
| capacity-before-write | With 0<=p<64, size=B(p), size<=cap<N(p) and d=0: F=(8,N(p)), size+4=N(p), 0<=cap-size<4 and 12<=N(p)<=264. EOF, edge outcome and tail are unrestricted. |
| edge-error-after-final-write | With store-step's hypotheses, d=0, j=n, e!=0 and 0<=q<p': F=(e,q), every store-step conclusion, and 0<=q<=63. Thus the already-accounted last word is not mistaken for an unpublished success, and the error position is a PC, not j or N(p). |
| seal-success-exact-size | With store-step's hypotheses, d=0, j=n and e=0: F=(0,N(p)) and every store-step conclusion. The returned size is exactly both size+4 and 8+4*p', not the old prefix size. |

The terminal roots actually lift/weaken and reuse the store-step derivation;
the prefix and count-saturation roots reuse the induction derivation. They
do not assume copies of those conclusions. Every node is in a root's
transitive dependency closure. Only installed hyp, lin, andI/andL/andR,
allE, ind, lift, weak, impI, branch and typed subst rules are used.

## Nonvacuity and caller handoff

The trace hypotheses have the ordinary model C(k)=toZ(k),
S(k)=8+4*toZ(k), for every Nat, with no globally bounded-count premise.
They describe a ghost extension, not an impossible infinite bounded u64
execution. A stopped finite execution can extend these ghost maps
arithmetically after its last store; the caller must justify that extension
or provide an equivalent verified finite-prefix translation.

Examples satisfying the other mathematical root contexts:

* Prefix budget: t=2, cap=16; saturation: t=64, any cap, arbitrary later
  outcomes. These use the preceding map model.
* Store: p=0, size=8, cap=12.
* Line before capacity: p=0, size=8, cap=8, i=0, j=1, n=2, d=3.
* Capacity: p=1, size=12, cap=14, d=0 (two bytes short of N(p)=16).
* Terminal edge: p=2, size=16, cap=20, d=0, j=n=3, e=6, q=1.
  Terminal success uses e=0 instead. Unrestricted fields can be zero.

These are satisfying valuations, **not sampled proofs or execution witnesses**.
The source correspondence still needs independent checking:

* Accepted header/body must establish the first parse with count zero and
  the logical size eight; empty body and pre-parse errors are outside F.
* Instruction must terminate without an unmodeled fault, return the actual
  status/cursor/word and preserve the required state. Line-before-capacity
  additionally needs its stated 0<=i<=j<=n summary on that error path;
  other roots do not silently assume cursor progress or parser acceptance.
* check_edges must terminate over the completed words and supply its actual
  status and error-PC summary. The edge root assumes e!=0 and 0<=q<count;
  it does not prove that e is specifically 6 or 7, target legality, or the
  edge scanner's own loop invariants.
* Relate actual stores, count increments, guard order, EOF comparison and
  return values to F and the trace transitions, including every fault.
  The 64-store prefix bound and strict count-rank decrease then support
  loop termination; call termination and at-most-65 parse-entry coverage
  remain source-level obligations, not a checked whole-function theorem.
* Establish every machine-to-Int cast and nonwrapping arithmetic step,
  memory access/ownership, allocation, alignment and fault obligation.
  The local 1..64 / 12..264 bounds help discharge count/size arithmetic;
  they do not prove pointer safety. Seal's header store must complete and
  have its separately established summary before using its (0,size) return.

The manual correspondence is to compile's body/parse/decode/reserve/write/
verify/seal blocks in encoder.trame. No header packing, magic byte,
address/frame, instruction packing or scanner arithmetic proof is duplicated.
No independent source-to-goals generator, complete path partition,
whole-compiler correctness or release authority is claimed.

## Binding and replay

problem.trc preserves the complete ordered non-goals reference prefix of
../bytes/problem.trc. The added compiler-interface role binds
progress/provisional/self-host/encoder-01/work/INTERFACE.md exactly; the
last role binds this package's actual goals.trc. derivation.trc binds the
actual new problem.trc. Shared exact role paths are documented by the
existing bytes, encoder, scanner and contracts slices.

From the repository root, using a separately selected read-only checker:

`recovery-verify derivation proofs/compiler/compile-loop/problem.trc proofs/compiler/compile-loop/goals.trc proofs/compiler/compile-loop/derivation.trc`

Require exit 0 and the exact compact result fields
`format trame.derivation-result/1`, `status checked`, `released ~`.
See REJECTION.md for the deliberate invalid four-byte-invariant coefficient.

| Frozen artifact | Bytes | SHA-256 |
|---|---:|---|
| goals.trc | 8431 | 0662fc0313587acb4eca684f136b669befc690854bfd49b9cbd3477b5b58302f |
| problem.trc | 1997 | e7de3168e738e06d1725ed2802c85276aee1d585b33e950e05a5471aa0a9266d |
| derivation.trc | 145975 | 55a4351ef30bb25891c36b748f6cfcb5e1fd98276cdab90f2d0bf054832626e8 |
