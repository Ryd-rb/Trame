# Debug | get the first failing obligation

Preserve the source, target, tool identity, exact first diagnostic and
evidence path. Identify the profile by its header. Find the earliest
cause before fixing secondary errors. Match symptoms, not invented error
codes. For a single !k2 source and a development build refusal, look at
`checks/logs/candidate-build.out`, not just the launcher log. Run
`trame-ai explain main.trame checks/logs/candidate-build.out` on the
matching inputs. A location hint is not a verdict. If you see `-1`, use
`neg 1` in expressions; this also applies to arguments and expected values.

| Symptom | First check | Repair |
|---|---|---|
| Source rejected immediately | First bytes / BOM / obsolete JSON / tabs | Use a working example of the same profile. No code fences in the file. |
| !k2 bad form or operand count | Prefix expression consumed too many/few words | Count argument slots per operator and function. Define helpers first. Check indentation after `::`. |
| Name not bound / wrong type | Branch-local name, untyped Boolean, duplicate local | Bind an accumulator in the outer block. Use `set` after `let`; make a Boolean test. |
| Division, overflow or load still faults | !k2 `select`, `and`, `or` evaluate both sides | Move the risky operation into an actual `if` arm. Preserve required faults. |
| Wrong last element | Loop end is exclusive; index equals length | Test empty, singleton, last valid and first invalid. Prove a lower bound too. |
| !s1 edge or link rejected | Parameter tuple, site, contract or provider differs | Pass live values explicitly. Match the exact signature; review provider order and digests. |
| Access refused | Missing live loan, wrong direction, uninitialized data | Check grants and extents; do not cast around ownership. |
| !u1 returns zeros or wrong ticks | Absolute PC shifted, wrong branch polarity or clobbered register | Trace the witness. Count every executed instruction, even return. |
| No product | Missing kit/pin, stale inputs, reused path, refusal | Stop. Use card build to distinguish local checks from a release request. |

Change one cause, replay the witness and neighbors, then the full affected
checks. If missing information is about intended behavior, ask the human
instead of guessing. For numeric edge cases use arithmetic; for full
replay use verify.
