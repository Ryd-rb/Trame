# Checked hardware proposals

The development lab integrates the RV64I selection experiment from
`Trame-hardware-lab.zip` at a01996e. All 17 listed files passed the
archive length, CRC and SHA-256 checks. The ZIP digest is
`57fb8ffa3c84f2ff1b32dcc5fd009c3bca31df8332e6bfd49bdc4068211631be`.
The original reports are comparison data. No archive script is installed
as a compiler or checker.

## Full-domain replay

Run `node tools/verify.mjs --hardware` at the repository root with the
locked dependencies present. The hook keeps a fresh private directory
with the ten-file candidate bundles, exact closure inputs, independent
receipts and separate local timings. [The compact receipt](evidence/rv64.trc)
binds the deterministic public checks. No target code executes on the host.

[The Rust proposal pass](src/lib.rs) follows the input and constant values
through register moves and overwrites. It recognizes an inclusive threshold
and both complete output tuples, including the same bound in the subtraction.
A strict inequality may establish an equivalent bound. It never uses the
source hash, filename, objective name or sample answers to select a rule.
Unsupported shapes keep the generic selector subject to the same checks.
A short rewrite is available only if the negated bound fits the signed
12-bit immediate. Otherwise constant construction uses one or two words.

For input k and bound b in 0 through 65535, b−k lies in [−65535,65535],
so its RV64I sign bit gives the exact violation predicate. On the allowed
arm the nonnegative difference fits UM16. On the other arm the original
program returns zero in both value registers. The branch and mask forms
perform that selection differently. This argument does not discharge
coverage, path, byte or loading obligations.

The producer reuses the register selector and exact sealer. Its proposal
record carries the entire caller pin list. Only enclosing target plans can
express approved pin constraints. The runner compares that list with its
original input and translates each item into an independently checked byte
range with its own contract, package, source and ABI. A candidate alone
never authorizes use. Independent `cuts-02` processes check all 65,536
inputs, all five stages, final bytes, path histories, cost, labels and
outcome witnesses. The producer imports no checker code. Circuit and fault
stages have explicit exclusions under the healthy register-only model.

## Results

The split contract allows 16 logical ticks. Its two paths take 6 and 5,
totaling 329,729 across the domain for *every* checked version.

| Selection | Bytes | Modeled steps |
| --- | ---: | ---: |
| Generic | 376 | 3,706,898 |
| Branch | 40 | 395,265 |
| Mask | 32 | 524,288 |
| Short branch | 28 | 454,654 |
| Short mask | 28 | 458,752 |

The five positive and two negative bundle receipts reproduce all seven
archive digests exactly. The false history has fresh bindings on both
affected maps. Replay identifies the first disagreement at input 2049.
Other controls cover a re-bound incorrect byte pin, an altered loader
dependency and unsupported features. The last case remains unresolved.

There were 24 attempts, 15 complete checked candidates including 10
replacements, two groups that kept generic code and one impossible pin
set with no selection. The remaining groups use the split input and
different register assignments with bounds 37 and 60000. The latter
excludes both short forms. Size-first and step-first choices each require
no regression in either cost relative to any checked generic baseline.
An explicit user preference would determine a final trade-off.

Local run 2 spent 2,884,851,300 ns on the 15 successful full requests,
including process startup and I/O. Timings are recorded independently of
the deterministic receipt. They vary with system load. Neither modeled
instruction counts nor checker wall time establish native execution speed,
energy, peak memory, model approval, trial success or release eligibility.
