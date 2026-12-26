# Decimal16 finite-prefix and first-failure contracts

Current bindings are listed in the [integration reseal note](../README.md#current-integration-bindings).
Historical source pins/results below are preserved; the resealed artifacts require fresh replay.

Seven connected roots, 356 nodes, source pin
`6080ea2d874b780df47a1633ca994de011b37029`.
This is a conditional mathematical trace proof, not source-to-term validation,
a complete parser/whole-compiler proof, or release authority.

## Exact model and assumptions

The eight variables, oldest first, are `start:Int, n:Int, limit:Nat`, then
`cursor, acc:Map Nat Int`, `seen:Map Nat Bool`, `digit:Map Nat Int`, and
`valid:Map Nat Bool`. Write their readings as `c(k), x(k), s(k), d(k), q(k)`,
and write `K=limit`. Define:

- `t(k)=10*x(k); v(k)=t(k)+d(k); j(k)=c(k)+1`.
- `leading(k)=(x(k)=0 and s(k))`;
  `bad(k)=leading(k) or 65535<v(k)`.
- `error(k)=(false,c(k),0)`, `next(k)=(true,j(k),v(k))`,
  `done(k)=(s(k),c(k),x(k))`.
- `ret(k)=if q(k) then (if bad(k) then error(k) else next(k)) else done(k)`.
  The true/not-bad arm denotes a **loop successor**, not a function return.
- `obs(k)=(t(k),v(k),j(k),ret(k))` is the eager append observation, used
  only when `q(k)` holds. Its first three fields are outside the bad selector.
  It does not assert these operations occur on the finish arm.

The nine common hypotheses, in exact goal order, are:

0. `0<=start`.
1. `start<=n`.
2. `n<=4194304` (the encoder caller's transport cap).
3. `c(0)=start`.
4. `x(0)=0`.
5. `not s(0)`.
6. For every `k`, `q(k)` implies `0<=d(k)<10` and `c(k)<n`.
   This is the explicit classifier/read interface, not a byte-read proof.
7. For every `k` with `toZ(k)<toZ(K)`, the normalized **accepted edge**
   has `q(k)`, `not leading(k)`, `v(k)<=65535`,
   `c(succ(k))=j(k)`, `x(succ(k))=v(k)`, and `s(succ(k))`.
8. The universal implication closure of the existing scanner
   `decimal-preguard` sequent: `0<=x<=65535, 0<=d<10` imply
   `0<=10*x+d<=655359`. This is an explicit **linked arithmetic fact**.
   Replay its bound package; the kernel has no cross-file import rule.
   A problem reference alone does not discharge a hypothesis.

Only `k<K` is required to take an accepted edge. No infinite successful
bounded trace is assumed. The successor invariant itself is not a hypothesis.
The normalized guard fact in hypothesis 7 must be justified from the actual
not-bad branch and unsigned operations by the eventual source linkage.

## Checked statements

All arithmetic is mathematical Int. Paired opposite orders mean numeric
identity, not a machine equality/coercion theorem. Define `I(k)` as:

- `0<=x(k)<=65535`;
- paired bounds `c(k)=start+toZ(k)`, plus `start<=c(k)<=n`;
- `not s(k)` implies `x(k)=0` and paired bounds `c(k)=start`;
- `0<toZ(k)` implies `s(k)`.

| Root | Exact scope |
|---|---|
| `decimal-loop.reachable` | Nat induction proves every `k<=K` satisfies `I(k)`. It composes input digit bounds, accepted recurrences and guard bounds; it does not assume `I` as a transition contract. |
| `decimal-loop.first-failure` | If `q(K) and bad(K)`, then `I(K)`; every earlier `k<K` has `q(k) and not bad(k)`; all three eager observation fields equal `t,v,j` and are nonnegative, with `t,v<2^32` and `j<2^64`; `c(K)<j(K)<=n`; observation result is exactly `(false,c(K),0)` and its position is `c(K)`, not `j(K)`. The paired cursor bound therefore locates the first error at `start+toZ(K)`. |
| `decimal-loop.end-contract` | If `not q(K)`, then `I(K)` and `ret(K)=done(K)`. If unseen, result status is false, value is zero and position is the original start. If seen, result status is true, value lies in 0..65535 and position is exactly the consumed-prefix cursor. Zero accumulators return zero; positive accumulators return a positive value. |
| `decimal-loop.leading-zero-first` | Additional hypotheses `q(K), s(K), x(K)=0` imply the entire first-failure conclusion, including no earlier finish/error, eager-operation bounds and the unadvanced error position. This extends the existing isolated leading-zero selector fact rather than repeating it. |
| `decimal-loop.overflow-first` | Additional hypotheses `q(K), 65535<v(K)` imply that same full first-failure conclusion, even though multiplication, addition and next have already been represented in the eager observation. No threshold partition or bootstrap arithmetic is duplicated. |
| `decimal-loop.eof` | Additional `c(K)=n` rules out `q(K)` using hypothesis 6 and proves the full end-contract conclusion, including unseen/zero/nonzero returns. |
| `decimal-loop.strict-progress` | Every earlier accepted step satisfies `c(succ(k))=c(k)+1` and `c(k)<c(succ(k))`. Together with reachable cursor bounds this prevents revisiting an earlier cursor and gives exact finite-prefix consumption. |

The first three roots are composed again by the specialized roots; the first
root uses genuine Nat induction. Every submitted node is in a root's premise
closure. There is no finite enumeration standing in for arbitrary prefixes.

## Nonvacuity and caller handoff

The root contexts have ordinary models. For the common/end/EOF contexts use
`start=n=K=0`, `x(0)=0`, unseen and no classified digits. For a seen-zero
EOF use the accepted prefix `0`, `K=n=1`; for nonzero EOF use `7` instead.
For leading-zero/first-failure use input `01`, `K=1,n=2`. For overflowing
first-failure use `65536`, `K=4,n=5`, with accepted accumulators
`0,6,65,655,6553`. Set `c(k)=k` on these prefixes, `q` true for their
digits, false elsewhere, and choose arbitrary map values outside the used
prefix. These are satisfying witnesses, not the proof method or test results.

The live correspondence is `decimal16/start,scan,append,finish,error` in
`stdlib/bytes/scan.trame`; `operand/number` in the pinned encoder propagates
its returned tuple unchanged. The source eagerly executes `shift,extend,sum`
and `next` before the `continue if bad` edge, including an error. The eager
observation includes those values on that arm; its proved bounds are usable
for u32 multiplication/addition and u64 increment safety once scalar
interpretation/evaluation order is linked. This package itself proves neither
that instruction-order linkage nor word-to-Int refinement.

Callers still owe exact byte_at/classifier-to-trace correspondence (including
EOF sentinel 256 and u16 subw classification), readable initialized source
bytes, positive read shares, live nonwrapping pointers, actual normalized
guard coverage and source-to-map recurrence linkage. The finish u16 cast
needs the proved range plus cast semantics. The linked preguard theorem must
be independently replayed and its universal closure discharged. No accepted
trace is constructed from arbitrary bytes here, and there is no approved
complete compiler-obligation generator or memory/termination certificate.

## Binding and replay

`problem.trc` reuses, in order, the entire reference prefix of
`../bytes/problem.trc` before its final goals reference. The shared exact
role paths are documented in `../encoder/README.md`, `../scanner/README.md`
and `../bytes/README.md`. Four additional exact roles precede the new goals:

- `scanner-preguard-problem` -> `../scanner/decimal-preguard.problem.trc`
- `scanner-preguard-goals` -> `../scanner/decimal-preguard.goals.trc`
- `scanner-preguard-derivation` -> `../scanner/decimal-preguard.derivation.trc`
- `encoder-interface` ->
  `progress/provisional/self-host/encoder-01/work/INTERFACE.md` (repo-relative).

The final goals role binds these actual goal bytes; the derivation binds the
actual new problem digest. Compact artifacts are canonical UTF-8, no BOM,
no CR and no final newline. This README is LF-only UTF-8.

From the repository root, replay the linked dependency and aggregate with
a separately selected read-only checker:

```text
recovery-verify derivation proofs/compiler/scanner/decimal-preguard.problem.trc proofs/compiler/scanner/decimal-preguard.goals.trc proofs/compiler/scanner/decimal-preguard.derivation.trc
recovery-verify derivation proofs/compiler/decimal-loop/problem.trc proofs/compiler/decimal-loop/goals.trc proofs/compiler/decimal-loop/derivation.trc
```

Require exit 0 and exact compact `format trame.derivation-result/1`,
`status checked`, `released ~`. Also resolve/reference-check the pinned
inputs; a checked mathematical derivation alone is not source validation.

### Meaningful rejection control

To avoid checking in another 693 KB attachment, mutate a private copy of
`derivation.trc`: at zero-based `body.nodes[74]`, change only its arguments
(`[2]`) from `['10' '1' '0']` to `['9' '1' '0']`. This is the induction
step's accumulator-lower-bound linear combination, not a root/order trick.
Keep its premises, sequent, all other nodes, problem and goals unchanged.
Replay the copy against the original problem/goals. It must reject with
`proof.lin`: nine times the prior nonnegative accumulator plus the digit
cannot reconstruct a claimed `10*x+d` bound coefficient-by-coefficient.
An unchanged positive replay is required as well.
