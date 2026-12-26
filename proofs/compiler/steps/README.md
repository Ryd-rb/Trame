# Encoder/scanner source-step proof components

Current bindings are listed in the [integration reseal note](../README.md#current-integration-bindings).
Historical source pins/results below are preserved; the resealed artifacts require fresh replay.

Each basename supplies exact compact `goals`, `problem`, and `derivation`
artifacts for a separately selected mathematical component of the completed
encoder and its scanner at source revision
`6080ea2d874b780df47a1633ca994de011b37029`.

```text
recovery-verify derivation proofs/compiler/steps/NAME.problem.trc proofs/compiler/steps/NAME.goals.trc proofs/compiler/steps/NAME.derivation.trc
```

Require `format trame.derivation-result/1`, `status checked`, `released ~`.
The immutable problem binds original source/specification/kernel roles and
the exact selected goal bytes. The roots are **not** a complete independently
generated compiler obligation set. No source-to-term translation, pointer
permission, memory safety, parser acceptance, loop invariant, or whole-compiler
refinement is inferred beyond the explicit mathematical statement.

| Basename family | Mathematical component / boundary |
|---|---|
| opcode-* (four literal groups) | Remaining fourteen exact dictionary cases; together with the encoder slice's const/ret cases these cover the sixteen recognized keys, not arbitrary textual mnemonics. |
| opcode-unknown-fallback | Under all sixteen negated key equalities the complete nested selector returns zero, for every Int key. Context is satisfiable at key=0. This is not a token-key collision theorem. |
| scan-guarded-access-step | Conditional cursor increment/cast-range arithmetic, not readable source bytes or classifier-to-bound correspondence. |
| compile-write-extent | The reached capacity guard covers the four-byte instruction interval; allocation size/alignment/shares remain separate. |
| compile-small-cap-no-room | A capacity below twelve cannot satisfy reserve's guard; this does not assert reserve is reached before earlier errors. |
| edges-target-rank | A valid forward destination decreases mathematical count-pc; no whole VM termination/refinement claim. |
| short-word-five-byte-prefix | Five bounded byte appends establish the accumulator prefix/upper bound. Classification, loop correspondence and shift/OR lowering remain separate. |
| short-word-mnemonic-keys | Sixteen closed base-256 fold identities for the actual mnemonic constants, not general token injectivity. |
| decimal16-nonzero-* | Positive first-digit bootstrap and positive-prefix append preservation, not complete decimal parsing or overflow acceptance. |
| compile-magic-facts | Extract accepted magic/line-end facts from the exact conjunction, without proving any readable input or full parse. |
| arguments-narrow-exclusions | The narrow guard excludes the two wide opcodes; it does not prove a recognized opcode or later register handling. |
| edges-reject-* | Two sufficient invalid-direct-target conditions; not a complete target partition or execution theorem. |
| edges-terminal-* | Exact return/error selectors under the stated local guard; last-PC establishment remains separate. |
| compile-oversize-selector | Pure first-selector result under the oversized-source guard; no assertion about speculative loads or later continuation. |
| arguments-reg-a-fault-selector | Pure reached-register selector, not first-operand parsing or caller reachability. |
| line-end-*-cursor | Conditional LF/CRLF arithmetic with the extra CRLF input bound retained; not lone-CR acceptance. |
| decimal16-leading-zero-guard | Leading-zero rejection/selector fact for arbitrary overflow Boolean, not a scanner invariant. |
| byte-at-sentinel-* | Ordinary-byte/sentinel separation plus a closed EOF classifier fact; memory and machine lowering are not inferred. |

Contexts are mathematical Int/Bool/tuple values exactly as declared in each
goal. Conditional assumptions must be established by the missing source-level
proof generator before these facts can close compiler obligations. Ordinary
parent examples include pc=0,count=3,target=1; cap=12 or cap=0 for the two
capacity regions; input length 4194305 for oversize; and a=16 for the reached
register error. A contradiction inside a child proof is not an inconsistent
root premise and grants no unreachable-code exemption.

The unknown-fallback certificate composes `hyp`, `branch` and typed `subst`
steps; its 47 nodes all lead to its root. The decimal bootstrap uses only
eight linear/logical nodes. All other candidates must be checked by the
existing kernel, never accepted because a reviewer said KEEP.

Role paths extend [the encoder](../encoder/README.md) with `scanner` ->
`stdlib/bytes/scan.trame`, `systems-spec` -> `design/spec/03-systems.md`, and
`compiler-sources` -> `compiler.trc`. No compiler/checker executable sources
or the reserved complete 32-bit instruction-packing lemma are changed.
