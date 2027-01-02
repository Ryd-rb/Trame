# Effects | linked UM-S

Separate three questions: what the human requires, which operations the
program might perform, and what the caller actually permits. None
substitutes for the others. A source contract ID names an obligation;
it does not implement, prove or grant it.

For the exact Answer program in systems, this proposed policy allows
no memory effects, returned pointers or operation faults. The shift
count is a safe literal. Save the reviewed policy separately, e.g.
`limits.trc`, and pass `--effects limits.trc` to the checked
`trame-dev` Windows source build when required. Never regenerate the
limits from the candidate during that build.

```text
!1 (format trame.effects/1 entry choose services [] functions (
  halve (contract floor_half inputs [u32] outputs [u32]
    needs [] returns [] fails [])
  choose (contract answer inputs [] outputs [u32]
    needs [] returns [] fails [])))
```

Match the linked entry, services, every function (even unused helpers),
contract IDs and ordered types. Include possible effects across both
branches, loops and calls. The implementation may use fewer effects
than allowed, never more.

- `needs [[read 1] [write 1]]`: argument 1 may be read and written.
  Positions count from zero over **all** arguments, not just pointers.
- `returns [[0 1]]`: result 0 may alias input 1. List every possible
  pointer origin. Different arguments need not mean disjoint storage.
- `fails` describes possible operation faults, NOT error statuses.
  Consider `overflow`, `zero` (divisor), `cast`, `shift`. A pointer
  offset can require `identity position`; a multi-byte integer load
  can require `identity access alignment uninitialized`. Boolean loads
  also check the encoding (`boolean`).

On rejection, compare the first offending function to the reviewed
row. Trace through providers and all incoming edges. For a `zero`
diagnostic test the divisor against zero before passing it on the
nonzero edge to a dedicated block; a check on only one predecessor
of a join is insufficient. Repair the implementation, not the policy.
Stop if the objective is unclear or the change requires new authority.
Never drop a required policy.

Policy success does not prove correct outputs, access rights, bounds,
progress or timing. Independently check the full artifact and contract,
including fault paths, partial writes and logical ticks. Each completed
UM-S step and terminator costs a tick, including call and return; do not
count only the successful path. See memory for an example and
`bootstrap/verify/RECONSTRUCTION.md` (Checked effect contracts) for the
rules, not application commands.
