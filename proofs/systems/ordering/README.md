# Ordering checker

Independent installed verification for [trame.order/1](CONTRACT.md), using
complete symbolic weak orders and stock Int proof rules, not machine-input
enumeration or a producer's expected result.

```text
systems_order generate SOURCE CONTRACT PRODUCT NEW_DIR
systems_order check SOURCE CONTRACT PRODUCT DIR DERIVATION
systems_order controls
```

Use `PRODUCT -` for source-only. Native scope requires a complete original-bound
Windows package and closed u32 wrapper. Outputs are exactly `goals.trc`,
`scope.trc`, `problem.trc`. Generation is `OPEN` or a reproduced `REFUTED`, never
an admission. Check is `CHECKED` only after fresh full reconstruction, real VM
nonvacuity, exact evidence and the stock kernel. Every result is `released ~`.

Read result and exit together: 0 for generated/open or checked work, 4 invalid,
5 unresolved/unsupported, 6 I/O/internal failure, 7 actual VM refutation.
Controls use `trame.order-controls/1`, profile `weak-orders-20261226-1`, with
20 bounded regression controls, class counts `[3 13 75]` and 1024 additional
u8 boundary inputs. They do not grant release or independent acceptance.

Modules are `inputs`, `orders`, `proofs`, `replay`, `controls`, `main` in that
order. They reuse stock recovery/VM/kernel/native verification and prior
arithmetic exact-number/input/artifact helpers. See [the full boundary and
limits](CONTRACT.md); no stock tool or existing protocol is changed.