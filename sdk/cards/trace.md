# Trace | debug a !u1 source program

Use the SDK CLI on a file you may read. It validates **all** instructions,
including cold ones, before returning output. Source limit: 4 MiB. On
failure check stderr and exit status; PC 0 means source line 2. See
card `um16` for the register and branch rules.

```text
trame-ai trace examples/split.trame 2049
```

```text
k 2049
pc 0 1 2Z 6 7
ret 1 0 0 ticks 5
```

Each PC costs one tick. At `br0`, Z means taken (zero), N means fall
through (nonzero), even when both successors coincide. At 2048 expect
`pc 0 1 2N 3 4 5`, then `ret 0 2048 0 ticks 6`. If a path is wrong, first
inspect the register feeding the divergent branch and recount targets.

`trame-ai table SOURCE` emits 65,536 headerless ASCII rows, one per
input in ascending order, LF terminated: `k a b c ticks`. **Keep the
table out of model context.** The test runner accepts an independent
NAME.test.table next to NAME.trame (card testing). Compare against rows derived
from the objective, not from the candidate. Example for split, PowerShell:

```powershell
$k = 0
trame-ai table examples/split.trame | ForEach-Object {
  $want = if ($k -le 2048) { "$k 0 $k $(2048-$k) 6" } else { "$k 1 0 0 5" }
  if ($_ -cne $want) { throw "k=$k expected $want got $_" }
  $k++
}
if ($LASTEXITCODE -ne 0 -or $k -ne 65536) { throw "incomplete table" }
```

Trace a failing k. Fix the source, then repeat the full comparison.
These are development observations of source only. The table does
not check intermediate operations, prove coverage of every PC or branch
outcome, verify compiled bytes, or authorize release. Those checks
remain separate, even when every output and tick count matches.
