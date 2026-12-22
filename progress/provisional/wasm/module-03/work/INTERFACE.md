# W1 compact control flow

Provisional alternative to [module-02](../../module-02/work/INTERFACE.md). The previous emitter, exchange model, numeric fixtures and tests remain intact. This producer uses the existing request implementation and tests by path. Contributors are sol-wasm, sol-wasm2 and astra-lead. It targets the exact `!u1` source, `web-um16/1` profile, five distinct subject roles, unsigned constant patterns and canonical signed binary encodings. The sole export remains a pure four-result `run`.

## Why the two rewrites preserve the contract

[The plan](src/plan.rs) records one label per distinct explicit forward destination. It opens them in reverse target order. Immediately before executing PC p, labels up through p have closed. The innermost open label is the smallest target greater than p. Exiting depth equal to the number of targets strictly between p and q therefore reaches exactly q. This handles shared and crossing edges. A transfer to its fallthrough retains both labels of the original conditional. Every original PC has a separate cut, including code with no known arrival.

The clock analysis starts with zero ticks at entry. Every nonterminal instruction advances time by one along every syntactic successor. Returns have no successor. All edges go forward, so an ascending pass has all predecessors before each union. Arrival at p takes at most p prior instructions. Only PCs up to 62 can forward a bit, so a 64-bit set holds every possible arrival length without loss. A singleton proves the counter's value after this instruction, including jumps and returns. Multiple or empty sets keep the dynamic increment. Every cut still has unit tick delta. No coverage or reachability conclusion follows from this analysis.

The producer recomputes all target and absolute byte intervals after canonical encoding, including section and body length prefixes. Each construction regenerates the source, target, binary and map bindings. Only the independent checker can validate the actual module. Full verification and the other admission gates still apply to every candidate.

## Numeric evidence

Three unit tests, five original backend tests, four optimization tests and one request test passed per profile with strict lint and formatting. The plan was compared to path enumeration over all 23,040 six-word control shapes using fallthrough, return, conditional and jump. Additional tests cover high bits, unequal joins, unproved arrivals, same-destination branches, repeated labels and the signed encoding of 64. The retained Node engine harness reported 393,958 numeric inputs per profile across the corpus.

The separate [decode-02](../../../wasm-check/decode-02/work/INTERFACE.md) executable used its own pinned dependencies. [The driver](checks.mjs) checked the original split module and seven new numeric subjects over all 65,536 inputs and five stages each. It compared all replay bytes and independently checked each subject and stream digest. [Receipts](results/rows.tsv) identify the exact replays. The new [split report](results/split-replay.trc) binds the [module](results/binary.wasm), [target](results/target.trc) and unchanged source. Its [map](results/maps.trc) uses absolute offsets. The checker rejected changed last rows in each of five streams, a shifted cut, a changed counter in both target and binary with fresh digests, trailing bytes, an unvisited PC and a missing outcome at a shared destination.

| Public split | Prior | Candidate |
| --- | ---: | ---: |
| Binary bytes | 174 | 130 |
| Target bytes | 652 | 488 |
| Map bytes | 1,543 | 1,507 |
| Target or binary stream bytes each | 16,638,012 | 10,371,112 |
| Source, preopt or postopt stream bytes each | 1,249,282 | 1,249,282 |
| Target and map tokens, counted separately and summed | 889 | 800 |

Source-stage streams matched byte for byte. The target and binary together saved 12,533,800 witness bytes. Tokens use pinned tiktoken 0.12.0 and o200k_base over each complete compact record. Target counts were 302 and 242, map counts 587 and 558. The 84-byte source stayed at 63 tokens. These are storage and offline text counts. No end-to-end traffic, timing or peak memory estimate follows.

## Reproduce

From the repository root with Rust 1.98.1, Node 24, locked dependencies and a fresh output directory for the public numeric transcripts.

```powershell
$work = 'progress/provisional/wasm/module-03/work'
$check = 'progress/provisional/wasm-check/decode-02/work'
$flags = @('--manifest-path',"$work/Cargo.toml",'--offline','--locked','--target-dir','.trame-build/module-03')
cargo fmt --manifest-path "$work/Cargo.toml" -- --check
cargo test @flags
cargo test @flags --release
cargo clippy @flags --all-targets -- -D warnings
cargo build @flags --release --example lower
cargo build --manifest-path "$check/Cargo.toml" --offline --locked --target-dir .trame-build/w1-verify-03 --release --bin trame-wasm-check
node "$work/checks.mjs" .trame-build/module-03/release/examples/lower.exe .trame-build/w1-verify-03/release/trame-wasm-check.exe private/new-w1-numeric
```

All inputs here are public and numeric. The retained first revision ran the same corpus before the driver added direct hash and diagnostic-code checks. Both replay sets agreed. No visual tests, admission, live isolation, release, independent human review or A56 credit. Trial remains a prerequisite for official transfer. Repeat all checks against the actual protected host and approved request before any use.
