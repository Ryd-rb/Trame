# B04 · local replay

Base `3911d035861c26193bc5e5cde9f7273ae46d13d0`. Windows 11 build
26300, Ryzen AI Z2 Extreme; no qualification of caches, affinity,
instrument error or interference. This is a functional pilot, not a
speed comparison.

Frozen host inputs: `start check start` passed (starter SHA-256
`58c00e0a916c2df9431c6f8ef1e004f9a1123c4ffd73af4e960f01b0ee1cfb92`).
The standalone harness and pilot have no input or embedding in the
bootstrap C0–C3 or installed member closure; no bootstrap or native VM
sources changed. Following [the replay recipe](README.md#replay-the-pilot),
`pack`, `build`, and `check` exited 0 in separate staging roots:

| Program | Source packet SHA-256 | Executable SHA-256 |
|---|---|---|
| harness | `b28e344877435563a32e426008476f6b371e44f8d02d61578a2fadac552f5d21` | `e4ed07f084857617dc3474d9bbdf3f1f04dc1b030a106cba608407817d97bb98` |
| pilot | `fa94c5c33332fbdc84524c28cff782e18ad5bcbb40eefb18e0bc67221f63a740` | `5072dde6b3fb94f094fbf15bbdfbb105a81d5c1397755e17895ad58e589ca2bc` |

Final checked wave: 2026-12-31 04:32 UTC. The pack, build and check stages
took 0.06–0.10 s each; the jobs were joined before the 2.58 s synthetic
pilot, followed by a 0.95 s readback and dispatch test. Fresh scratch
roots, commands, environment, exact start/end and exit diagnostics are
retained locally. Earlier attempts stopped on a mistyped local starter
pin, an unmatched bracket and a host/source boundary call; each was
corrected and its affected gate rerun.

| Check | Result |
|---|---|
| clock | 10,000,000 Hz; 64 raw empty brackets each before and after the pilot, max 1 tick each. In-block sleep was charged in cold and resident. Delaying post-stop notification yielded 1,401,101 parent ticks versus 29,542 resident ticks for that resident diagnostic; only the latter is the block total. A configured minimum above the observed span refused both legs. |
| variation | Recomputed 44 timed/warm result streams directly from operands using a separate same-author decoder. Ran both leg orders and both modes, including actual raw file reads and result publication. Rejected repeated bodies and a changed body with the same useful projection. |
| reuse | The declared warm-result cache hit failed the reuse gate. Unreported replay of the warm result also failed full-byte validation, on an input with a different required result. |
| negatives | Empty result and last-byte drift failed full-result validation. Early measured-request ingestion, despite correct bytes, failed the resident acceptance gate. |

`run` dispatch also passed in both orders for cold and resident using
two distinct diagnostic products (the second computes the same pilot
formula via addition). This is not an independent LLVM/Rust control.
Those runs used synthetic uncertainty settings, not registered
calibration. SHA-256 of retained stdout: pilot
`324ec7a9183eb6ee59aa66246a346352be98a6027952a7295eae4c000b20cea1`,
resident `53da0a7dc6e347184c7fe9bbff8ad0a607b7a7a6277a2ef633a0c13d8561de5d`,
cold `d904b72272a7c218016580c696c1bbc9c01266c008bfedb5e6d4c72e89a61b6b`.
Independent technical review still required.
