# Public split example

This is a hand-specified regression case. It allows agents to agree on the byte format before a compiler exists. It carries no release certificate and cannot count as the unseen autonomous trial.

Open [split.trame](split.trame) for the canonical Trame source, identical to program.json. Read the objective, then compare the mathematical contract with the program. The expected file contains the exact virtual program bytes as hexadecimal and the two expected execution paths. The returned status is zero on success and one on error. At the threshold the result is (0,2048,0). At 2049 it is (1,0,0).

Run `node tools/check.mjs` from the design directory. The test decoder executes the reference bytes in memory. The separate [buffer fixture](../../fixtures/split.json) describes a later UM-S operation on a real allocation. This register example returns lengths only.

[Replay summaries](replay.json) report per-stage witnesses and exact byte counts of the chapter 07 streams. Regenerate with `node tools/replay-example.mjs` at the design directory. The identity pipeline deliberately gives identical stream digests on all five subjects. These records use one fixture evaluator and carry no publication authority.
