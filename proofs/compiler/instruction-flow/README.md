# Operand and instruction composition

Current bindings are listed in the [integration reseal note](../README.md#current-integration-bindings).
Historical source pins/results below are preserved; the resealed artifacts require fresh replay.

Source pin: `6080ea2d874b780df47a1633ca994de011b37029`.
Four roots, 360 kernel-rule nodes.

## Exact statements

`goals.trc` is authoritative. Below `!p=imp(p,false)`; conjunction and
disjunction associate right. Cursors are Int abstractions of unsigned u64
values; statuses are Word(8), payloads Word(16)/Word(32). Depth zero denotes
the last domain entry. Source-to-abstraction correspondence is not proved.

### instruction-flow.operand-composition

Domain: `n,i,h,decimal_ok,d,decimal_value`. Explicit assumptions:
`0<=i`, `n<=4194304`; skip_horizontal returns
`(h=i && h<=n) || (i<h && h<=n)`; if `i<h`, decimal16 at h returns
`h<=d<=n`. Its Boolean and u16 value are unrestricted.

Define `M=(false,i,0:u16)`, `D=(decimal_ok,d,decimal_value)`,
`O=ite(i<h,D,M)`. The exhaustive proved relation is:

* `!(i<h) && h=i && O=M && i<=i && i<=n`; or
* `i<h && O=D && i<d && d<=n`.

Missing separators retain the input cursor, false and zero. Otherwise the
entire decimal tuple, including failure position/value, is preserved.
Consuming a separator guarantees strict entry-to-return progress even if
decimal16 fails; no decimal-success progress fact is assumed.

### instruction-flow.instruction-composition

Domain: `n,i,h,k,op,status,a,word,t,line_ok,l`. Here h is indentation end,
k mnemonic end, a arguments end, t trailing trim end, l line_end's result.
Explicit callee assumptions, with guards matching actual calls:

1. `0<=i`, `n<=4194304`;
2. skip_horizontal at entry: `i<=h<=n`;
3. short_word at h: `h<=k<=n`;
4. opcode decision: `op=0 || !(op=0)`;
5. if `op!=0`, arguments returns either `status=0 && k<a<=n`, or
   `status!=0 && (status=3 || status=4 || status=10) && k<=a<=n`;
6. if `op!=0 && status=0`, skip_horizontal at a gives `a<=t<=n`;
7. on that same guard, line_end returns
   `(line_ok && t<=l<=n) || !line_ok`.

Define `U=(2,h,0:u32)`, `F=(status,a,0:u32)`, `L=(3,t,0:u32)`,
`S=(0,l,word)`, `I=ite(op=0,U,ite(status=0,ite(line_ok,S,L),F))`.
The proved exhaustive disjunction has this exact order:

| Guard | Exact return | Additional conclusions |
|---|---|---|
| op=0 | I=U | i<=h<=n |
| op!=0, status!=0 | I=F | status in {3,4,10}; i<=a<=n |
| op!=0, status=0, !line_ok | I=L | i<t<=n |
| op!=0, status=0, line_ok | I=S | i<l<=n |

Unknown-op offsets are h, **not** i or k. Argument failure status/position
are preserved but its word is discarded. Line failure reports t, **not** a
or l. Summary 7 deliberately leaves failure l unconstrained: instruction
ignores it (actual line_end has a stronger failure-position property).
Success retains arbitrary Word(32) payload. Progress follows from
`i<=h<=k<a<=t<=l`; line_end need not advance at exact EOF.

### instruction-flow.observable-contract

Reuses the full second root by disjunction elimination, projection and
substitution. For `(s,p,w)=(get(I,0),get(I,1),get(I,2))`, proves
`i<=p<=n && s in {0,2,3,4,10} && (s=0 => i<p) && (s!=0 => w=0:u32)`.
No successful-payload-zero assumption is made. Each substitution predicate
binds the replaced value and lifts every free variable by one.

### instruction-flow.contracts-inhabited

Closed conjunction of seven existential statements: each complete callee
context plus its branch guard has a model. These prove **nonvacuity**, not
sample-based correctness; the first three roots remain fully symbolic.
Operand witnesses, in domain order:
`(20,3,3,true,0,7)`, `(20,3,5,false,5,0)`, `(20,3,5,true,7,17)`.
Instruction witnesses share
`(n,i,h,k,a,word,t)=(20,1,3,6,9,305419896,11)`, with
`(op,status,line_ok,l)` equal to `(0,0,true,12)`, `(17,4,true,12)`,
`(17,0,false,19)`, `(17,0,true,12)` respectively. Failure l=19 differs
from t=11 intentionally. These are models of conservative summaries, not
claimed concrete source traces.

## Source scope and caller handoff

Read against every operand block read/number/missing and instruction block
start/parse/ending/done/invalid/fail in `encoder.trame`. Scanner source is
`stdlib/bytes/scan.trame`. No arguments internals, compile, scanner-loop,
packing arithmetic or existing single-selector lemma is duplicated.
The arguments contract must discharge summary 5 over **all** success and error
paths. The operand root supplies a per-call return/progress handoff, not a
claim that an arguments proof has already connected these roots to execution.

Caller obligations remain: prove each callee summary for actual results,
termination and faults; source/control/unsigned-word correspondence; readable
initialized immutable bytes, live nonwrapping pointer ranges and grants;
valid call/signature links and absence of machine faults. The opcode
partition is an explicit decidability input, not a decoding theorem.
Bounded cursor summaries are assumptions, not inferred scanner invariants.
No complete independent obligation generator, source-refinement proof,
whole-compiler correctness or release authority is claimed.

## Exact binding and replay

`problem.trc` preserves the ordered 17-role prefix of
`../bytes/problem.trc` byte-for-byte; adds `encoder-interface` bound to
`progress/provisional/self-host/encoder-01/work/INTERFACE.md` and
`scanner-interface` bound to `stdlib/bytes/README.md`; replaces the final
`goals` reference with these actual goal bytes. Other role paths are in the
encoder/scanner/bytes READMEs. The derivation binds the actual problem digest.
Records are canonical UTF-8, no BOM or trailing newline; this README is LF.

From the repository root, using a separately trusted read-only checker:

`recovery-verify derivation proofs/compiler/instruction-flow/problem.trc proofs/compiler/instruction-flow/goals.trc proofs/compiler/instruction-flow/derivation.trc`

Require exit 0 and exactly
`!1 (format trame.derivation-result/1 released ~ status checked)`.

### Precise rejection mutations for this large package

Use scratch derivation copies. Keep problem/goals, every other node field,
roots and the derivation's problem reference unchanged. Indices below are
zero-based body.nodes indices:

* Node **73**, success-progress lin: change its arguments from
  `['1' '1' '1' '1' '1' '0']` to `['1' '1' '1' '1' '1' '1']`, keeping
  conclusion `lt(v9,v0)`. Must reject with `proof.lin` (incorrect slack).
* Node **35**, branch: in the **right side only** of its equality conclusion,
  replace `[tuple [word 8 '2'] [v 8] [word 32 '0']]` with
  `[tuple [word 8 '2'] [v 7] [word 32 '0']]`. Wrong unknown-op offset;
  must reject with `proof.inference`.
* Node **87**, branch: in the **right side only** of its equality conclusion,
  replace `[tuple [word 8 '3'] [v 2] [word 32 '0']]` with
  `[tuple [word 8 '3'] [v 0] [word 32 '0']]`. Discarded line cursor instead
  of trim cursor; must reject with `proof.inference`.

Every changed byte requires replay. These are certificate rejection controls,
not source-mutation coverage or a complete-obligation claim.
