# CPU | !k2 | Executable checks

For source tests see `testing`. For a test executable, use a separate
main. The first n odd numbers sum to n squared. Inside `decls :`:

```text
  fn odds i n ::
    if lt n 0 ::
      return neg 1
    let s 0
    for k 0 n ::
      set s add s add 1 mul k 2
    return s
  fn main i ::
    if ne odds neg 1 neg 1 ::
      return 1
    for n 0 101 ::
      if ne odds n mul n n ::
        return add n 2
    return 0
```

Exit 0 only after all checks. Assign a unique positive failure number
per case. Check **both sides** of each cutoff in the deciding variable,
not just nearby inputs. Check state just before and after a timer expires.

Derive answers independently using a different method. Check short
examples first. On mismatch, preserve the witness, rederive both sides,
repair, rebuild and rerun. Report the final build ID, actual exit and
any untested requirements.
