# Encoder arithmetic proof slice

Current bindings are listed in the [integration reseal note](../README.md#current-integration-bindings).
Historical source pins/results below are preserved; the resealed artifacts require fresh replay.

Twelve standalone sequents for the completed UM16 encoder at commit
`6080ea2d874b780df47a1633ca994de011b37029`, checked by the existing
`trame.derivation/1` kernel. No executable compiler or checker source changes.

The statements cover merged B/C digit bounds and ordered-band separation,
instruction offsets and slot separation, direct-edge scan advancement,
terminal-edge impossibility, scan rank, reserve/count bounds, header count
intervals, the fixed header byte sum, and the two literal opcode cases
`const` and `ret`. The latter are finite mapping facts, not a theorem about
all opcode keys or mnemonic collisions.

## Boundary

`goals.trc` contains explicitly selected mathematical lemmas, **not an
independently generated complete compiler obligation set**. Their proof
does not establish the lowering from shifts/OR, pointer provenance, live
aligned nonwrapping allocation ranges, initialization, shares, parser or
loop establishment, all-word scan induction, or whole-compiler refinement.
Those obligations remain open. No result here grants release authority.

Contexts use mathematical `Int` values. Variable order, oldest first:

| Goal family | Domain | Hypotheses / relevant scope |
|---|---|---|
| word-at bounds | pc | 0 <= pc < 64 |
| word-at separation | pc, next | 0 <= pc < next < 64 |
| merge bounds | b, c | each register in 0..15 |
| merge separation | b, c, b2, c2 | each register in 0..15; c < c2 |
| edges direct-next | count, pc, target | 1 <= count <= 64; 0 <= pc < target < count |
| edges terminal-impossible | count, pc, target | preceding bounds plus pc+1 = count, represented by two orders |
| edges rank | count, pc | 1 <= count <= 64; 0 <= pc; pc+1 < count |
| reserve bounds | pc | 0 <= pc < 64 |
| header range | count | 1 <= count <= 64 |

The terminal contradiction concerns an inconsistent *child* branch; its
parent is satisfiable (count=3, pc=0, target=1). Other example valuations
are pc=0/63, pc=0 next=1, b=c=0, b=15 c=0 b2=0 c2=1, and count=1/64.
An invalid direct edge is never exempt merely because code is unreachable.

## Replay

From the repository root, use a separately selected read-only checker built
from this revision's `verify` program in `bootstrap/host/tools.trc`:

```text
recovery-verify derivation proofs/compiler/encoder/problem.trc proofs/compiler/encoder/goals.trc proofs/compiler/encoder/derivation.trc
```

Require the exact compact result `format trame.derivation-result/1`,
`status checked`, and `released ~`; process exit alone is insufficient.
The problem's ordered references bind the exact source/specification and
kernel files listed below, followed by the exact goal bytes. They do not
claim an approved semantics-to-goals compiler exists.

The two negative derivations must be refused: `reject-linear-slack.trc`
retains a wrong header slack (60,000 too large); `reject-root-order.trc`
swaps the first two roots. A changed goals byte stream must also fail the
problem binding. Revalidate every artifact identity after any edit.

## Frozen role mapping

| Problem role | Repository path |
|---|---|
| encoder | progress/provisional/self-host/encoder-01/work/encoder.trame |
| um16-spec | design/spec/02-um16.md |
| compact-spec | progress/0001-compact.md |
| proof-kernel-spec | design/spec/12-proof-kernel.md |
| checker-manifest | bootstrap/host/tools.trc |
| proof-kernel | bootstrap/recovery/trame/proof_kernel.trame |
| proof-terms | bootstrap/recovery/trame/proof_terms.trame |
| proof-rules | bootstrap/recovery/trame/proof_rules.trame |
| proof-inference | bootstrap/recovery/trame/proof_inference.trame |
| proof-affine | bootstrap/recovery/trame/proof_affine.trame |
| proof-integer | bootstrap/recovery/trame/proof_integer.trame |
| derivation-process | bootstrap/recovery/trame/derivation_process.trame |
| goals | proofs/compiler/encoder/goals.trc |
