# `trame.handoff/1` — checker scope and soundness boundary

## Authoritative inputs

The contract is the compact record, in this order:

```text
!1 (format trame.handoff/1 bytes N split S)
```

`2 <= N <= 4096` and `0 < S < N`. Additional fields, duplicate fields, a changed
format or invalid endpoints are invalid. The exact actual contract bytes, length
and digest are bound, not a registered literal or a digest copied from a caller.

The source is one original `!s1` module named `Exchange`, entry `exchange`, with
exactly these defined functions in declaration order:

```text
exchange [ptr u8 u8] [u8 u8] exchange_contract
receive  [[rx [ptr u8]]] [ptr] receive_contract
```

Both have one straight-line block. Block, site and local names are unrestricted.
Stock decoding checks the complete original, all signatures and every binding;
the profile then independently examines every decoded instruction, qualifier,
target, operand reference and literal. There are no omitted cold declarations,
imports, statics, calls, branches, allocations, frees, atomics or services.
Acceptance is not recognition of a source byte blob or one successful execution.

The root's exact instruction order is channel `[ptr u8]`, spawn `receive(rx)`,
post `(tx,p,x)`, off `(p,i128(S))`, store.u8 `(offset,y)`, join, load.u8 from the
returned base, load.u8 from the offset pointer, return the two loaded bytes in
that order. The child's order is take, store.u8 `(received_base,received_x)`,
return the received base. Operand identity is checked against the actual decoded
def-use positions; a coincidentally equal literal is not an independent argument.
There are exactly two stores and two loads. All other valid source shapes are
unsupported, rather than silently interpreted as this profile.

The authoritative `trame.run/1` has exactly its nine stock ordered fields:
`format args objects contracts channels services ports schedule fuel`.
It supplies `[[0 1] [x 0] [y 0]]` with arbitrary independent u8 x,y, one ordinary
live N-byte object of alignment 1 and all marks 01. Its initial bytes are
unconstrained. The two contract rows have the exact function identity, authority
`Exchange`, actual contract byte length/digest and actual stock-checked types.
The inclusive masks are 51 and 34; root TAKE/GIVE and child TAKE are empty.
Child GIVE is exactly `[[result 0 [constant 0] [constant S] 1 0 0 0]]`.
The sole channel row is exactly
`[0 0 [[arg 0 [constant 0] [constant S] 1 0 0 0]]]`, binding the actual original
channel-creation site. Services and ports are empty. Schedule is a complete array
of twelve enabled `[task id 0]` choices; fuel is 12. No omitted/extra assumptions,
fault authorization, entry override or private-module policy is admitted.

The stock root ABI moves the object's full exclusive share from external to
root at offset zero before the first source instruction. Disposal authority
stays external throughout; no profile operation exercises it.

## Independent transition model

Let `(r,c)` count completed root and child instructions. Child creation occurs
at `r=2`; take is enabled only at `r>=3`. Root join, at `r=5`, is enabled only at
`c=3`. All other unfinished ordinary steps are enabled; finished tasks are not.
There are no external steps, idle ticks or implicit continuation ticks.

Reachable pairs are `(0,0),(1,0),(2,0)`, the grid `3<=r<=5,0<=c<=3`, and
`(6,3),(7,3),(8,3),(9,3)`. The model enumerates enabled successors, not just this
description or a producer-supplied list. The expected 19-state/24-edge/10-leaf
inventory is checked against traversal. Each edge increases `r+c` by one and
decreases `12-r-c`. Every nonterminal state has an enabled edge. Terminal is
exactly `(9,3)` at tick 12. Thus no fairness assumption or unexamined infinite
schedule is needed. The supplied job is not the schedule quantifier.

All ordinary byte holders are enumerated in fixed order:
external, root frame 0, channel 0, child frame 1, child completion 1. No service,
device, nested frame, second object or second task can arise from the complete
admitted instruction inventory. Inactive holders are represented by zero, not
omitted from a sum. For each byte `k`, the right region `[S,N)` stays root-held
until root return. The left region `[0,S)` follows:

```text
external -> root -> channel -> child -> completion -> root -> external
 entry       post     take      child ret     join      root ret
```

At every stage one holder has share one and all four others have zero. Separate
entry and transition roots prove each subtraction/addition, positive transfer,
sender sufficiency, complete successor vector, nonnegativity and total one.
Identity steps prove the same vector unchanged. State access roots require
full ownership at each store and positive ownership at each load. The caller's
complete grant is restored only after join; publication into transit is not
treated as acquisition, and completion is not treated as an early root grant.
State records also retain all linear-handle and pending-payload stages; root
post consumes tx, child take consumes rx and root join consumes the task handle.
Terminal has none left. Disposal, identity, extent, lifetime and alignment are
unchanged by every admitted opcode.

Each complete schedule's kernel roots check program order, spawn-to-child,
post-to-take, child-return-to-join and both writes before both loads. Visibility
uses the corresponding stock channel/completion acquire rules. The two writes
are to different bytes; neither store order is excluded or given an invented
HB edge. The rank and enabled-successor model handle blocking atomically.

Capacity roots use the actual stock limits. Structural upper bounds are two
tasks, one frame per task, thirteen live register slots, three linear handles,
one object, one channel, at most two permission segments/four permission nodes,
at most one channel payload and one child completion, twelve events, at most
4096 active value bytes and three task/channel clocks of the stock dimension.
Observation bytes are bounded by source length plus 65536: each original site
occurs once, its text comes from the bound original, and the fixed typed value
and effect inventory is bounded independently. These bounds are not timed host
performance claims. A stock-capacity or model disagreement blocks checking.

## Universal memory and return facts

Kernel maps have sorts `Map Int [Word 8]` and `Map Int Bool`; they are not replaced
by sampled bytes. x and y are separate universally quantified words with no
equality premise. Byte-map roots cover a single store and its frame, then both
`put(put(M,0,x),S,y)` and `put(put(M,S,y),0,x)`. For both orders they prove reads
at 0 and S return x and y respectively, and reads at every other in-object key
equal the original map. Initialization-map roots cover written bytes and the
exact frame at every other initialized byte. There is no assumption about the
contents of the old byte map.

The checker constructs the exact adjacent half-open partitions `[0,S),[S,N)`
for rights and `[0,1),[1,S),[S,S+1),[S+1,N)` for map cases. It checks ordered
endpoints, singleton integer cases and opposed-order infeasible gaps/overlaps
with the stock kernel. Empty interiors at S=1 or S=N-1 omit no byte. Remaining
frame cases have explicit written-key/read-key disequality hypotheses; these
are the authoritative non-written cases, not a weakened caller precondition.
No unsupported excluded-middle or trichotomy axiom is added to the kernel.

The primitive transition inventory establishes that a store is precisely one
map update and that no other admitted instruction changes bytes or marks.
Induction over the complete finite PC graph therefore connects these map lemmas
to all prefixes, including both possible update orders. All root loads occur
after join and both stores. Root returns exactly the two loaded values. Every
other initial byte, all initialization marks, object identity, lifetime, extent,
alignment and external disposal authority are framed exactly. No object is
disposed of, and all byte grants return to external.

## Binding, evidence and limits

Problem order is exact: source, contract, checker executable, job, installed
handoff semantics, reconstructed scope, every package member if present, goals.
The derivation is deliberately excluded. Captured input identities and bytes are
revalidated before/after use; package membership/bytes are revalidated too.
`PRODUCT != -` always invokes the stock original-bound checker on SOURCE,
PRODUCT and JOB; no profile shortcut stands in for this check.

Checking uses `r_verify_derivation` and `ao_unique_derivation` without changing
their rule tables or transport budgets. Every regenerated goal must have its
exact ordered root. Unknown/unsupported evidence stays unresolved; malformed
known evidence is invalid. No solver assertion is an inference rule. No trusted
certificate path skips the stock kernel or the unique-sequent guard.

The independent model is cross-checked against the actual scheduled source VM,
not used as its own VM oracle. Concrete replay cannot prove all bytes/arguments
and is not presented as doing so. A source outside the shape can be refuted only
by its actual VM's enabled executed prefix reaching a named source fault, or by
an independently observed violation of the final or exact-effect contract.
Invalid schedules and checker/resource failures are not counterexamples.
Recognized-shape disagreement is always unresolved; disagreement/exhaustion has
precedence over any later observation. No claim of complete refutation search
is made.

Trusted boundaries remain the profile extractor/finite transition generator,
the selected UM-S primitive semantics, stock parser/type checker, native checker
compiler/runtime, artifact binding and proof kernel. The arithmetic/map goals
do not prove this extraction implementation correct in a stronger metalogic.
This is a compact development profile, not a general concurrent-program proof,
blind independent review, formal acceptance or release authorization. Package
binding retains its stock target scope for the authoritative job; universal
source facts are not silently promoted to universal native-code refinement.
