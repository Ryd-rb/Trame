# Verify | distinguish predictions from evidence

Write down the objective, input domain, required outputs, side effects,
failure behavior and any logical tick limit before implementing. Derive
expected values independently, not by calling the code under test.
Ambiguity requires clarification. A failed search is unresolved.

- Scalar: compare with hand calculations or an independently authored
  reference. Check zero, sign changes, smallest/largest legal values,
  first overflow, exact and inexact division. Include both branch outcomes,
  zero and multiple iterations. Match the requested result channel.
- Storage: test zero length, exact capacity, one short, last valid index,
  one past, aliases and revoked rights. Observe all writes, including
  partial writes on error. Test fuel boundaries and exact fault order.
- UM16: compare all 65,536 inputs to the contract; include ordered triples,
  logical ticks and branch witnesses. See trace. A table over source is
  not a compiled-stage comparison.
- App: check the permitted inputs, state transitions and close behavior.
  A model run or shader validation is not physical device measurement.

For each run keep exact source and dependency digests, approved tool
identities, target, invocation, exit status, observations and first
counterexample. Rebuild changed inputs into new outputs. Recheck all
affected callers and targets, including cold code. A projection or passing
sample is never a proof. Verification of final bytes needs the appropriate
independent path and full contract; never import the producer as the checker.

Report separately: **predicted**, **built**, **executed**, **independently
checked** (which obligations and artifacts?), **blocked** (why and next
step). A development check or model vote does not authorize publication.
