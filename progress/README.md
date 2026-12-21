# Durable project state

Initial state is zero accepted tasks. The coordinator reconstructs all subsequent state from the numbered journal. Keep the entire directory when handing work to another session. Do not populate it with the original ZIP after starting work.

From the project root, run `node session.mjs status`. Follow [the recovery guide](../handbook/SESSION.md). The lead writes journal entries through the coordinator. Keep decision notes and independent reviews alongside the journal. Keep model credentials, live user data, unpublished binaries and hidden evaluation artifacts elsewhere.

A useful checkpoint identifies what changed, the last actual test and result, the location of evidence, remaining risks and the next concrete action. Save the work itself with the checkpoint. A command in a log is never automatically executed.
