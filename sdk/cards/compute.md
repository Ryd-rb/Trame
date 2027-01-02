# compute | !d2 device graph + !c2 integer kernels

Read `bootstrap/surface/compute/main.trame` then `parallel.trame`. The
!d2 graph names memory, report, graphics, kernels in dependency order,
entries, indirect slots, startup, frame and presentation loop. Unlike
!a2 (card app), persistent arrays live on the device. Example entry row:

```text
  prefix 64 1 1 65 7 :1 input :2 output status
```

Name, local X/Y/Z, shared words per group, loop budget per invocation,
counted read-only and read-write lists. Here: 64 lanes, 65 shared words,
7 iterations. Events and metrics stay read-only. Match each binding
once per entry. Check actual device limits too.

!c2 uses `!c2 (` ... `)` with name matching file stem, const and decls,
no entry field. The plan selects void functions without arguments. In
`decls :`, the sample starts its scan like this:

```text
  fn prefix v ::
    let i local 0; let v ++ i 1
    put shared i v
    if eq i 0 ::
      put shared 64 1
    syncFor round 7 64 ::
      let gap << 1 round
```

- Prefix syntax; `local 0` is lane X, `gid 0` global X. `++ -- **`
  wrap; `add sub mul` check. Use `if`, not eager `select`, for tail
  accesses. Pass buffers to earlier helpers; they cannot capture storage.
- Shared starts zero. `syncFor` reserves all 7 rounds and stops together
  if shared[64] is zero before a round. Use a single continuation writer.
  Place `barrier` unconditionally in the outer entry or directly inside
  a phase, before any possible return. It orders only a workgroup.
  Give each lane disjoint writes or a common reduction such as
  `atomAdd status 5 1`. Bounds checks do not prove race freedom.
- Use separate dispatches for global dependencies. `run init 1 1 1`
  launches one group. Startup runs once; frame runs even on the first
  submission. `via prefix dispatch` requires an unconditional producer
  of that slot earlier in the same phase. Poll, draw, present (graphics).
- Report word 0 requests exit if nonzero. Separate sticky faults:
  1 bounds, 2 arithmetic, 4 loop budget, 8 dispatch, 16 instances.
  A fault invalidates the run without rollback. The sample includes
  deliberate fault cases, not patterns to copy.

Use the development kit application route with `--device`. Check
`bootstrap/gpu/COMPUTE.md` for requirements and observations. No host
fallback; compilation alone cannot verify physical device behavior.
