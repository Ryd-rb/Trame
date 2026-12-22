# Hash map development evidence

On Windows x64, Rust 1.98.1, the three source-machine tests passed in debug and release. Rustfmt and strict all-target Clippy passed. From the project root run the following.

```powershell
$crate = 'stdlib/hash/checks/Cargo.toml'
$target = '.trame-build/stdlib-hash'
cargo fmt --manifest-path $crate -- --check
cargo test --manifest-path $crate --offline --locked --target-dir $target
cargo test --manifest-path $crate --offline --locked --target-dir $target --release
cargo clippy --manifest-path $crate --offline --locked --target-dir $target --all-targets -- -D warnings
```

Tests execute the compact sources directly. Five keys map to the last bucket, forcing wraparound or a long chain. Deleting a middle key and updating a later key exercises duplicate prevention. Refill and reset test reuse. Further controls compare both maps with Rust HashMap at capacities 0, 1, 3 and 7, exercise extreme keys, malformed states, invalid links, a cycle, byte guards, failed updates and no-change refusals. Measurements are tracked separately in [the collection benchmarks](../../benchmarks/collections/).

These are bounded development checks. The caller must establish the representation invariant, storage rights and lifetime. No release, general theorem or performance claim follows from these tests.
