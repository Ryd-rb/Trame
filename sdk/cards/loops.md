# CPU | !k2 | Branches, loops and scope

Insert functions under `decls :` before their callers (see `cpu`).
Tests need a Boolean, not a nonzero integer: use `ne n 0`. Compare with
`lt le gt ge eq ne`. Boolean literals are `+` (true), `-` (false).

```text
  fn even b n ::
    return eq rem n 2 0
  fn countEven i lo hi ::
    let count 0
    for k lo hi ::
      if even k ::
        set count add count 1
    return count
```

`for k lo hi ::` evaluates both bounds once, left to right. It visits
`lo` through `hi - 1` by ones; zero iterations if `lo >= hi`. Its counter
is immutable. For nonnegative bounds, `countEven 2 7` returns 3 (2,4,6);
`countEven 7 7` returns 0. Declare accumulators outside the loop. A local
created inside an arm or loop is unavailable after dedenting.

```text
  fn digits i n ::
    let x n
    let width 1
    while ge x 10 ::
      set x div x 10
      set width add width 1
    return width
```

For nonnegative n this counts decimal digits: 0 gives 1; 100 gives 3.
`while` checks before each iteration. Ensure progress and budget for
every iteration, including the test. Even a loop intended to always
return needs a valid path for its syntactic exit.

- `if test ::` runs one arm. For an alternative, return from the true
  arm, then dedent and return the other result:

```text
  fn smaller i a b ::
    if lt a b ::
      return a
    return b
```

- There is no `else` keyword. For two arms use `otherwise` instead
  of `if`. The second `::` lines up with `otherwise`:

```text
  fn distance i x y ::
    otherwise lt x y ::
      return sub y x
    ::
      return sub x y
```

- Don't assume short-circuiting. `and`, `or` and `select` evaluate their
  operands eagerly. Use nested `if` blocks before a risky operation.
  `select condition yes no` is suitable for already-computed scalars.

Sources: `bootstrap/kernel/README.md`, `bootstrap/source/README.md`.
