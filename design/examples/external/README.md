# Try a database or command-line input

From the extracted Trame/design directory use Node.js 24 with the built-in SQLite module. The only included data is a small synthetic [SQLite file](offsets.sqlite). No credentials or installation step are needed. The default program is the [split function](../split/README.md).

## One prediction that can be falsified

The database has four rows in `build_inputs(k)`. Their values are 0, 1024, 1024 and 2048. None takes the error branch. Does that make the error handler removable?

```sh
node tools/specialize.mjs --sqlite examples/external/offsets.sqlite
node tools/specialize.mjs --mode batch --sqlite examples/external/offsets.sqlite
node tools/specialize.mjs --mode guarded --sqlite examples/external/offsets.sqlite --probe 2049
```

| Report | What happened | Encoded UM16 bytes |
|---|---|---|
| [Observation](observe.json) | PCs 6 and 7 never ran on these rows. The smallest counterexample to general deletion is 2049. | Original 40 |
| [Captured batch](batch.json) | The private worker can only process the captured values. It executes all four rows. The proof of equivalence needs only the three distinct inputs. | Worker 32 |
| [Guarded execution](guarded.json) | New input 2049 reaches the fallback, returning (1,0,0) in five logical ticks. All 65,536 inputs agree with the source. | Worker 32 plus fallback 40 |

The captured worker uses 20% fewer instruction-image bytes including its header. A guarded pair uses 72 bytes before adding the host guard or storing the membership set. Retain the generic 40-byte implementation if the objective is minimal total size for unrestricted input. These data say nothing about native speed, peak memory or energy.

## Supply values yourself

```sh
node tools/specialize.mjs --mode observe --arg 1024
node tools/specialize.mjs --mode batch --arg 2049 --arg 65535
node tools/specialize.mjs --mode guarded --arg 0 --arg 2048 --probe 1024
node tools/specialize.mjs --mode batch --arg 1024 --arg 2049
```

The second command leaves only the error path, producing a 28-byte private worker. In the third command 1024 uses the fallback. The guard checks exact membership, even when a wider interval might also work. The fourth command needs both paths and therefore retains 40 bytes. In this example the program counter identifies a source instruction index starting at zero.

Pass a trusted local SQLite file with `--sqlite FILE --table NAME --column NAME`. Supply one source per command. Repeating `--arg` supplies a list of independent invocations. The normalized k value must be decimal 0..65535 without signs or leading zeroes except zero itself. SQLite names are simple identifiers with exact case. The prototype accepts one ordinary column, up to 1,000,000 rows, no nulls and no type coercions. A failed or empty read yields no recommendation. No table is modified. Use the synthetic file first and avoid sensitive data. The local report prints counterexample values.

Supply `--image FILE.um16` to analyze another valid raw UM16 image. The report's `omitted` and `folded` arrays are scoped suggestions in observation mode. Only `globalDeadPcs` and `globalDeadEdges` describe the full UM16 domain, and the general source must then be repaired. The analyzer does not edit source files, issue a certificate or export its private candidates.

Run `node tools/test-specialize.mjs` for the external-input tests. They also create a temporary database, add the first out-of-profile row and confirm that a fresh capture restores the error path. See [the full design](../../spec/10-external-inputs.md) for program effects, checked deployment invariants and invalidation semantics.
