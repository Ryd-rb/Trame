# B06 synthetic controls (no host measurements)

Review each admission in isolation. For negatives, start from otherwise
qualified matched evidence and make only the named change. “Reject”
means the affected metric or comparison cannot support a claim; retain
the evidence and reason.

| Check | Input or mutation | Required result |
| --- | --- | --- |
| definitions | In KiB: 8 shared mapped code (two views), 4 committed stack out of 32 reserved, 4 I/O; 12 arena at t0 then retired before a 20 child allocation at t1. The arena contains 8 live payload. | 28 at t0, 36 at t1, peak 36 KiB (36,864 bytes); do not sum to 48, add the second view or payload, or count 28 uncommitted stack. |
| definitions | Same total at the endpoints of a sample interval; allocation and free both occurred between samples. | Sampled peak is a lower bound, not an exact peak. |
| definitions | Registered executable 100 bytes, required table 40 bytes and a required common system component reported separately. | App-delivered closure 140 bytes, not 100; no footprint inference. |
| definitions | Clean and changed-edit verified builds of the same end state, charged from their declared initial states. One-time verified extra build energy 30 J; savings 2 J per equivalent request. | Separate costs; break-even 15 requests. With savings changed to zero, no recovery. |
| calibration | Gross 8 W for 0.5 s then 10 W for 1.5 s. Error bound 0.25 W over the window; 12 W upper bound at both endpoints, each uncertain by 0.01 s. Other terms stipulated zero. | 19 J ± 0.74 J. Idle power is not subtracted. |
| calibration | Non-resetting 8-bit counter goes 250 to 6, 0.5 J per tick, independent bound of fewer than 256 elapsed ticks. | 12 ticks, 6 J before uncertainty. Remove elapsed-tick bound: ambiguous wrap, reject. |
| negative | Substitute PeakWorkingSetSize, or even PeakPagefileUsage, for the simultaneous total. | Reject metric substitution. |
| negative | Omit the child's 20 KiB, discard the already-committed resident input, or charge an observer-owned adapter to the excluded harness. | Reject incomplete accounting in each case. |
| negative | Substitute battery percentage or uncalibrated package readings for whole-system joules; omit an interval without a bound. | Reject each; preserve unknown. |
| negative | Swap to fresh but different input bytes in the resource replay or stop before required persistence. | Reject unmatched work or boundaries. |
| negative | Count a cached no-op as a changed build, omit a generated dependency or skip required replay. | Reject edit-to-verified cost claim. |
