# Source tests in the Trame AI SDK

Run `trame-ai test sdk/examples --coverage` from the checkout root or
`.\trame-ai.exe test examples --coverage` in the built SDK. See the
[short card](cards/testing.md) for all assertion forms, and [build the SDK](README.md#build-from-a-reviewed-checkout-windows-x64)
if the optional CLI is absent. The runner is written in Trame. It needs no
external compiler, shell or network at run time.

## From a first failure to a regression

Copy [sum.trame](examples/sum.trame) to an empty writable project. Save
this as `sum.test.trame` there and run `trame-ai test` in that directory:

```text
test boundary ::
  expect eq total 2 3
```

Look for `FAIL sum.test.trame:2 boundary expected 3 actual 1` and exit 1.
Here the loop excludes 2, so the independent sum is 0 + 1. Change the
expected value to 1, rerun with `--failed`, then run the full suite. In
general check the requirement first, not just what the program returned.

## Discovery and selection

Scan DIR and its immediate `tests/` child, in that order, non-recursively
in byte order. Both locations target **DIR/NAME.trame**. A filename must be
1-128 ASCII letters, digits, underscores, dots or hyphens including the
lowercase suffix, not start with a dot, and have a nonempty stem. No
redirected paths. Use a quiet, reviewed local directory with one writer.
Up to 64 suites. No matches is an error. A partial selection is not a full
pass. `--list` lists declarations without checking sources or tables.

- `--name NAME` selects exact, case-sensitive group names across files.
  Combine with one of `--property` and `--exhaustive` to narrow by kind.
  UM16 tables have name `table` and kind `exhaustive`.
- After a completed run with mismatches, the runner creates a new compact
  record in DIR/.trame-tests/ containing the failing group IDs, run number
  and seed. Never executable code or paths to load. No edits to existing
  records. Successful runs leave the **last failing run** available.
  `--failed` uses that selection and seed, not other filters or a new seed.
  Missing names, missing history or a malformed latest record are errors.
  This index is not evidence of unchanged bytes. Preserve exact inputs,
  CLI identity, flags, output and exit for replay. Archive the directory
  before 4,096 failing runs. A read-only directory cannot save failures.
- Each group stops at its first counterexample. Other groups still run.
  A parse, type, resource or I/O error stops the run, not a passing test.
  Treat any nonzero exit as a stop. A printed PASS line alone is insufficient.

## Kernel suites

Use single-module, indented `!k2` as in the CPU card. Use an ASCII group
identifier (letter or underscore first, then letters, digits or underscores,
max 64, unique per file). UTF-8 without BOM, spaces not tabs, blank lines
and whole-line `#` comments allowed. No inline comments. Up to 1 MiB,
8,192 lines, 4,096 bytes per line and 64 expectations per suite. Expressions
use ordinary prefix tokens (max 256), not counted lists or statements.
Reserve names starting with `sdkCheck` for generated test functions.
Parameterized suites reserve `x` for the input; avoid functions and
constants with that name.

`test` supplies no parameters. `cases` supplies 1-256 explicit x values
in 0..2147483647. `property` and `exhaustive` use 0 <= LO <= HI <= 65535.
Each expectation checks its entire sequence before the next expectation.
Property draws with replacement (1..65536); start each expectation at
`--seed` (0..4294967295, default 1), advance
`s = (1664525*s + 1013904223) mod 2^32`, then
`x = LO + floor(s*(HI-LO+1)/2^32)`. Sampling does not establish a bound.
Use exhaustive for all inputs in the declared interval.

The runner checks the original program, appends scalar wrappers in memory
and checks that module too (4 MiB, 1,024 functions including wrappers).
It uses the recovery source evaluator, not a production binary. Only i32
and Boolean expression results; no pointer fixtures, device or OS effects.
A fault poisons its evaluator; the next invocation gets a fresh one.
Limits: 1,000,000 source work units per assertion input by default. For
larger calculations pass `--work N` (1..5000000); repeat that option on
`--failed`. The total stays capped at 100,000,000 units per command.
These are not VM ticks. Call depth is 24 including the test wrapper.
Source errors use zero-based byte offsets; errors
in generated expressions also point back to the test line.

## Exhaustive UM16 and coverage

Supply a separately derived table in `NAME.test.table` (max 2 MiB).
See [trace](cards/trace.md) for the shape. Do **not** capture the candidate
as its own oracle. The SDK checks all instructions, then compares every
row including ticks, stopping on the first mismatch. A short or extra
table fails. Use `trame-ai trace NAME.trame K` for a witness.

`--coverage` counts both directions of each original `if`, `for`, `while`
or UM16 `br0`, including uncalled functions and coincident successors.
Counts are per suite, not a union across files. Up to eight missed directions
are printed. There is no coverage threshold. A stopped UM16 comparison
has no complete coverage result. Passing does not establish path, fuel,
contract or compiled-stage equivalence. See [verification](cards/verify.md).
