# Horizontal scan accepted-prefix induction

Current bindings are listed in the [integration reseal note](../README.md#current-integration-bindings).
Historical source pins/results below are preserved; the resealed artifacts require fresh replay.

Conditional `trame.derivation/1` package for `skip_horizontal` in
`stdlib/bytes/scan.trame`, source pin
`6080ea2d874b780df47a1633ca994de011b37029`.
Nine connected roots, 238 nodes, using the existing kernel only.
No compiler, checker or protected source changed.

## Exact model and assumptions

Domains, oldest first: `s:Int, n:Nat, b:Map Int Int, c:Map Nat Int, m:Nat`.
Write `N=toZ(n)`, `M=toZ(m)`, `C(k)=read(c,k)`,
`B(i)=read(b,i)`, and `Sep(x)=(x=32 or x=9)`.
Here `b` is the immutable **byte_at result map**, not an untyped heap;
256 is its EOF sentinel. `c` records visits at the scan block, including
the visit after the last of `M` successful advance edges.

Every root has exactly these six assumptions, in this order:

1. `0 <= s`.
2. `s <= N`.
3. `C(0)=s`.
4. For every integer `i>=0`, either
   `i<N and 0<=B(i)<256`, or `N<=i and B(i)=256`.
5. For every natural `k` with `toZ(k)<M`,
   `Sep(B(C(k))) and C(succ(k))=C(k)+1`.
6. `N < 18446744073709551616`.

Assumption 4 is an explicit read summary with a complete inside/outside
partition, not a claim that a memory load has been proved safe. Assumption 5
is the local successful-edge summary of the actual `scan -> advance -> scan`
blocks. It does **not** assume cursor bounds, total scan length, a final
nonseparator, exact cursor-vs-step-count arithmetic, or a terminal return.
Its separator disjunction retains both space 32 and horizontal tab 9.
No arbitrary growth-map lemma is imported.

## Statements

All equalities described below as arithmetic identities are represented
by **both integer orders**, not an uninstalled arithmetic-equality rule.

| Root suffix (all IDs start `horizontal.`) | Exact result |
| --- | --- |
| `scan-invariant` | For every Nat `k<=m`: `0<=C(k)<=N` and `s+toZ(k)<=C(k)<=s+toZ(k)`. |
| `consumed-prefix` | For every Nat `k<m`: `Sep(B(C(k)))`, `0<=C(k)<N`, `s<=C(k)<C(m)`, and both orders identifying `C(k)` with `s+toZ(k)`. |
| `prefix-budget` | `M<=N-s`; `0<=N-C(m)<=N-s`; both orders identifying `(N-C(m))+M` with `N-s`. |
| `rank-progress` | For every Nat `k<m`: successor rank `N-C(succ(k))` is nonnegative, strictly smaller than `N-C(k)`, and exactly one less (both orders); also `0<=C(k)` and `C(k)+1<2^64`. |
| `first-stop` | If `not Sep(B(C(m)))`, combine the endpoint invariant, that stop guard, and the complete consumed-prefix theorem. Hence the returned cursor, **if linked to the source stop return**, is the first nonseparator visit after consecutive accepted positions. |
| `eof-stop` | If `N<=C(m)`, then `C(m)<=N<=C(m)`, `B(C(m))=256`, and `not Sep(B(C(m)))`. |
| `full-budget-stop` | If `N<=s+M`, then `not Sep(B(C(m)))`. A full remaining-length budget cannot be followed by another accepted separator. |
| `no-overlong-prefix` | `N-s<M` implies false. This is a contradictory child condition, not an inconsistent root context or an unreachable-edge exemption. |
| `stop-partition` | Under the endpoint nonseparator guard: either `C(m)<N`, `0<=B(C(m))<256`, and that guard; or `N<=C(m)<=N`, `B(C(m))=256`, and that guard. This retains ordinary nonseparator stops as well as EOF. |

The main `ind` predicate is `k<=m -> invariant(k)`.
Its base transports the initial cursor equality with typed `subst`.
The successor uses the accepted separator, the read-summary disjunction,
and exclusion of both separator values from 256 to prove `C(k)<N`;
it then transports the exact source `+1` edge. Bounds and exact position
are thus established together, not supplied as root assumptions.
A small separate Nat induction supplies nonnegative step counts.

The prefix theorem is trace-indexed, not merely a bound on trace length:
every accepted visit is a space/tab **read at a consecutive source offset**,
strictly before the endpoint. There are no cursor jumps in this abstract
successful-edge trace. No additional universal heap/substring theorem is
claimed. The first-stop theorem adds the false guard from the source stop
edge, rather than assuming or proving that every arbitrary finite prefix
is already terminal.

## Nonvacuity and termination boundary

Ordinary models of the entire root context include:

* Empty EOF: `s=N=M=0`, `C(k)=0`, `B(i)=256` for `i>=0`.
* Mixed accepted prefix then ordinary stop: `s=0,N=3,M=2`;
  `B(0)=32,B(1)=9,B(2)=10`, sentinel at `i>=3`;
  `C(0)=0,C(1)=1,C(k)=2` for `k>=2`.
* Same two accepted separators with `N=M=2`: the endpoint read is
  sentinel 256, and the full-budget stop implication is exercised.

Values at negative map keys are unrestricted; assumption 4 is guarded by
nonnegativity, which the scan induction establishes for every reached key.
These models document satisfiability, not finite-sample proof evidence.

The checked statements exclude an accepted-edge prefix
longer than `N-s`, give a nonnegative rank decreasing by one, and force a
false guard if that entire budget is consumed. Thus they provide the loop's
finite-advance argument under the local source summaries. They do not prove
that a concrete machine execution exists, its reads/calls/returns terminate,
it is scheduled, or its faults are impossible. Those links remain caller
and source-semantics obligations, not hidden hypotheses of a whole-runtime
termination claim.

## Source linkage and caller handoff

The actual `skip_horizontal` reads via `byte_at`, compares its u16 result
with 32 and 9, ORs the flags, adds one using checked u64 `add` only on the
accepted edge, and returns the unchanged cursor on the false edge.
`stdlib/bytes/README.md` documents that public interface.
The encoder calls it in `operand` and in `instruction` before the mnemonic
and before `line_end`; see its adjacent public `INTERFACE.md`.

An independent source-to-obligations pass must establish assumptions 3--5
from those exact operations and all actual paths, connect the returned value
to `C(m)`, and establish `0<=s<=N<2^64` at each relevant call. The encoder's
4 MiB source guard is stronger than the numeric length limit, but does not
by itself establish each cursor invariant. Calls with initial `s>N` are
outside this induction's stated scope (the live function immediately returns
that outside cursor); no bounded-start result is claimed for them.

Also still required: immutable initialized live source bytes and positive
read shares, exact allocation extent/provenance, nonwrapping pointer
arithmetic and representable casts in `byte_at`, complete branch/fault
coverage, checked source Bool/u16/u64 lowering, call/return and execution
trace correspondence, and the source contract's resource/termination
obligations. The numeric `add` bound is not pointer safety. No buffer writes,
allocation, parser acceptance, compiler correctness or release authority
follow from this package.

## Binding, replay and negative control

`problem.trc` reuses, in order, **every reference preceding goals** in
`../bytes/problem.trc`. It appends these exact additional roles, then its
own final `goals` reference:

* `scanner-interface`: `stdlib/bytes/README.md`.
* `encoder-interface`: `progress/provisional/self-host/encoder-01/work/INTERFACE.md`.

The inherited roles, including `proof-eval` and `proof-values`, retain their
existing mappings and exact identities. The derivation binds the real
2,104-byte problem digest
`3639226fcdf13dc7351de3621e6567f804cec2a5c959726ff7b942dd5b24e159`.
All compact records use shortest legal scalar spellings, one-space
separators, no BOM, no CR, and no final newline.

From the repository root, using a separately selected read-only checker:

```text
recovery-verify derivation proofs/compiler/horizontal/problem.trc proofs/compiler/horizontal/goals.trc proofs/compiler/horizontal/derivation.trc
```

Require exit 0 and the exact result fields `format trame.derivation-result/1`,
`status checked`, `released ~`.

For a **single meaningful rejection control**, copy the large derivation
to a scratch negative artifact. Change only the second argument string of
zero-based `body.nodes[46]` from `'1'` to `'2'`:
the node's rule/premises/arguments change from
`[lin [23] ['1' '1'] ...]` to `[lin [23] ['1' '2'] ...]`.
This is the main induction successor's nonnegative-cursor certificate.
Keep its conclusion, all other nodes, original problem and goals unchanged.
It must reject with `proof.lin`: the added slack no longer equals the
claimed affine form. This node is in root 57's transitive closure.
A separately changed goal byte must also fail the immutable goals binding.
