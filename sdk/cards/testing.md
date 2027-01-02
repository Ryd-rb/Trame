# Testing | trame-ai test (SDK 1.2, Windows x64)

Try `trame-ai test sdk/examples --coverage` from the checkout root.
Expect 4 passing groups and branches 2/2. If the CLI isn't installed,
see sdk/README.md. Never claim a prediction as a run.

For a new project put a complete !k2 file (card cpu) in DIR/NAME.trame.
Keep indented `decls :` last. Create DIR/NAME.test.trame alongside it
or in DIR/tests/. Never include tests in the build. Example for sum.trame:

```text
test addition ::
  expect eq total 11 55
  expect eq main 55
  expect eq total 1 0
  expect eq total 65536 2147450880
  expect fault overflow total 65537
cases edges 0 1 2 11 ::
  expect holds eq total x div mul x sub x 1 2
property series 0 100 32 ::
  expect holds eq total add x 1 add total x x
exhaustive small 0 20 ::
  expect holds eq total x div mul x sub x 1 2
```

- Two spaces before expect. One expression per line. `expect eq` compares
  an i32 expression with the last decimal literal (can be -1; inside an
  expression use `neg 1`). `holds` requires a true Boolean. `fault`
  requires an exact i32 fault: overflow, division-by-zero, shift or bit.
  Syntax and work-limit errors never satisfy a fault assertion.
- `x` gets each case value, COUNT seeded draws in LO..HI for property,
  or every value in LO..HI for exhaustive. Both ends included. Derive
  answers independently. Add the first failing x to a cases regression.
- For UM16 use NAME.test.table instead: independent 65,536 ordered
  `k a b c ticks` rows, LF or CRLF, including the final newline. See trace.

```text
trame-ai test DIR --list
trame-ai test DIR
trame-ai test DIR --property --seed 42
trame-ai test DIR --exhaustive --coverage
trame-ai test DIR --name addition
trame-ai test DIR --failed
```

DIR defaults to the current directory. --failed reruns groups from the
last failing run with its seed against current files. Exit 0 passed (or
listed), 1 mismatch, 4 invalid or unresolved. Keep stdout and stderr.
The default work cap is 1000000 units per kernel invocation. For large
calculations use --work N (1..5000000); repeat it on rerun.
Branch counts are observed source directions, not proof. For actual
compiled products still use build and verify. See sdk/TESTING.md for limits.
