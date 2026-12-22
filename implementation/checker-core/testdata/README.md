# Checker-local compact vectors

These test-only vectors were transcribed offline from immutable normative 1.4 data into compact transport 1 under progress/0001-compact.md. No generator, parser, encoder, reference evaluator or VM source was consulted or imported. Historical files remain frozen. Their old JSON form is accepted only by the one-time development transcription tool and is never accepted by this crate; the two historical include_bytes uses are negative tests. The transcription tool is not shipped.

`program-rows.trc` omits source format/profile fields and is test mutation data for constructing instruction lines, not a live Program record. Positive Program inputs use only `split.trame` with the !u1 header. Other files use !1 ordinary-record syntax.

| Origin | Source SHA-256 | Local vector | Local SHA-256 |
|---|---|---|---|
| `design/fixtures/isa.json` | `b5a7dd897d17914572761efbec9df63425e7c9ba22f5dbd0b44cebbe236f673b` | `isa.trc` | `7427583e32dbdc1fb99a1f145abb830f4a232768cad44f2153abeddcfd5c508c` |
| `design/fixtures/mutations.json` | `d8ea75a61d7b9a9395cb9a65d640c6cfc2d5cae0e444fb8f7726359c7d60dc73` | `mutations.trc` | `e2ae398d934438f21cea6cd9f7ba81c684a18a6436ddb0ecfce99ee8534b92fb` |
| `design/examples/split/contract.json` | `4e181fb65414cf24d3ae735f85650e4035bd292b3ba67abc2ddeb68ed8e32773` | `contract.trc` | `8ac4fc2bc1e7e354ea74660193416ab63504687e42cd4b272e14b500d11705ce` |
| `design/examples/split/replay.json` | `1e893364b4ff998073fd76b1ca1eb47a4857bfd32b7bb766bb2bc22c0af9b5dc` | `replay.trc` | `f9b967f854b42c2ffb5420217be2730adc43877e987ea0f653baf53bcb19c889` |
| `design/examples/exchange/independent.json` | `8dad439f25eaa9e3020366a05296a6acb5325e60378e521a4d0815d2271c85f2` | `independent.trc` | `be98b7974df9b889451c9424d8da782316cbce2ce0ad371f0d0cf0d3b141a6f9` |
| `design/examples/split/split.trame` | `2978b95dcd7461035b8ed4afe75d200236798e8947f28f0f8420d71626a27581` | `program-rows.trc` | `be1221d86366c0ec90109d5f7df698aa9cf1c7dea25ad99026bdf991782e387a` |
| `design/examples/split/split.trame` | `2978b95dcd7461035b8ed4afe75d200236798e8947f28f0f8420d71626a27581` | `split.trame` | `0c7b82d7d640ce085d3dc74421703e31178bcf099cd22749159f81cb453d606f` |
