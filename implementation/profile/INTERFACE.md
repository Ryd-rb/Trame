# Installed semantics for generation

The `semantics` port carries the exact bytes of [um16.trc](um16.trc), also available as `trame_profile::UM16`. This is a fixed compact attachment. Policy must bind its identity before sending jobs and verify it again on recovery. Every generation role sees the same contract, machine, source and observation rules. No examples, precomputed answers, paths or published solutions are part of the grant.

The [frozen machine chapter](../../design/spec/02-um16.md) defines the machine and includes historical syntax and a worked solution. Its original bytes remain a separate machine model binding for the encoder and verifier. Never forward the chapter to a model. The [compact successor](../../progress/0001-compact.md) supplies the only live spelling. A supervisor must isolate the service and prevent access to other files.

The crate exports immutable data. It grants no permissions and has no runtime dependencies. The parent job policy authenticates the role, budget, identity and origin. Both verification paths still execute their own arithmetic, decoding and coverage checks.
