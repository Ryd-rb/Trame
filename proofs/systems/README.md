# Application proofs (development)

These programs check **application contracts**, not the compiler's own
[local arithmetic lemmas](../compiler/README.md). Nothing here modifies
`tramec`, authorizes a release, or adds code to an application.

* [Arithmetic obligations](obligations/README.md) independently decode the original
  `!s1` file, reject missing function contracts and follow the typed CFG.
  Read [the trusted transfer semantics](obligations/CONTRACT.md). A
  successful claim covers every declared input interval of every function,
  not just the selected entry call. Partial witnesses are not a proof.
* [Guarded store](memory/) checks the original [put](../../examples/put.trame)
  under the [registered contract](../../progress/provisional/systems-ir/typed-02/work/fixtures/contract.trc)
  and a real caller job. It derives both index partitions, object, permission,
  byte and initialization effects and logical times. Only the single full
  initialized buffer, exclusive grant and supported operations qualify.
  Scheduled replay is for the job; the all-index argument uses symbolic
  transfers and map laws, not an extrapolation from that replay.
* [Search](candidate/generate.trame) is untrusted. It normalizes integer
  differences, selects interval premises with the needed signs, emits
  nonnegative multipliers and exact slack for `lin`, and uses `eval`,
  `hyp`, `andI`, `refl` and `lookup`. Context-sensitive sequent sharing, compact transport,
  number conversion and the command interface reuse the existing
  [scalar producer](../compiler/scalar_candidate/). A candidate contains
  no checker, authority or verdict.
* [The driver](build.trame) uses the ordinary installation, launcher and
  [program replay](../../tools/program.trame). It copies a pinned request to
  a fresh private directory and checks for changes to the originals,
  snapshots and proof inputs. Windows and scheduled builds go through
  original-bound recovery, compiler check, replay and a second original-bound
  check. It compares all eleven members. It then asks the separate checker
  for the proof inputs, invokes search, checks the certificate with the
  installed derivation kernel, and requires fresh reconstruction and checking
  from the originals and complete package. It rechecks retained inputs,
  evidence and product bytes. The two kernel calls use the **same** kernel
  implementation. Compiler, startup, OS and hardware are shared assumptions;
  independent checking code is not an independent installation or approval.

## Reproduce

Use the [bound Windows startup](../../bootstrap/host/PROFILE.md) and
[installed development kit](../../bootstrap/verify/INSTALLED.md), not a
candidate-supplied executable or install digest. From a clean checkout stage
each selection below in its own fresh root: copy its listed modules preserving
repository-relative paths; place that selection's manifest **copy** at
`bootstrap/host/tools.trc` there. Do not edit the checkout manifest.
The [host packet](../../bootstrap/host/PROFILE.md) is in group/module order.
Compute its SHA-256 independently before invoking the bound startup. For each
command run `start build NAME NEW_EXE INPUT_SHA256` then
`start check NAME NEW_EXE INPUT_SHA256` in the staged root. Match both
receipts, ordered input digest, exact executable size and digest. Keep
the checked commands together as `NAME.exe`.

| Manifest | Commands |
| --- | --- |
| [obligations/tools.trc](obligations/tools.trc) | `systems_obligations`, `systems_memory` |
| [candidate/manifest.trc](candidate/manifest.trc) | `systems_candidate`, `systems_controls` |
| [tools.trc](tools.trc) | `math_build`, `math_tests` |

```text
systems_obligations controls
systems_memory controls
systems_controls FRESH
recovery-verify derivation FRESH/problem.trc FRESH/goals.trc FRESH/derivation.trc
math_build windows-x64 SOURCE CONTRACT KIT KITPIN CHECKERPIN CANDIDATEPIN NEW_DIR [OLD_DIR]
math_tests claims CASES KIT KITPIN BUILDPIN CHECKERPIN CANDIDATEPIN NEW_DIR
math_tests tamper CASES KIT KITPIN BUILDPIN CHECKERPIN CANDIDATEPIN NEW_DIR
math_tests reuse CASES KIT KITPIN BUILDPIN CHECKERPIN CANDIDATEPIN NEW_DIR
math_tests parallel CASES KIT KITPIN BUILDPIN CHECKERPIN CANDIDATEPIN NEW_DIR
math_tests put-job 2047 255 NEW_JOB
math_build systems/1 PUT CONTRACT KIT KITPIN MEMORYPIN CANDIDATEPIN NEW_DIR NEW_JOB [OLD_DIR]
math_tests store REPO KIT KITPIN BUILDPIN MEMORYPIN CANDIDATEPIN NEW_DIR
math_tests store-reject REPO KIT KITPIN BUILDPIN MEMORYPIN CANDIDATEPIN NEW_DIR
```

Use a different nonexistent output directory each time. `CASES` is this
[cases](cases/) directory. Pins name the separately confirmed install
manifest, driver, obligation checker and search executable as applicable.
`SOURCE` and `CONTRACT` can be e.g. `invoice.trame` and `invoice.trc`
from that directory. Use `source-only` instead of `windows-x64` for a typed
root with parameters or when no target is claimed.

`PUT` names the original guarded store above, `CONTRACT` its registered
contract, `MEMORYPIN` the checked `systems_memory` digest. `REPO` is the
checkout root. The example job has one initialized 2048-byte object,
index 2047 and byte 255. Its product is a scheduled UM-S package, **not**
a native executable. Run `parallel` only with capacity for two concurrent
compilers. It races writers, changes a test-owned path during a build,
interrupts an owned job and compares retries with clean results.

Read the last driver record and exit together. Exit 0 means `PROVEN` for
the stated mathematics only, 7 a reproduced `REFUTED` witness in
`obligations/scope.trc`. Invalid inputs/evidence (4), unsupported or
inconclusive obligations (5), I/O (6), missing output or any abnormal
termination leave delivery blocked. An error is never a counterexample.
In particular, [boundary](cases/boundary.trame) has a real u64 overflow;
[open](cases/open.trame) subtracts a value from itself, but separate
operand intervals lose the correlation. It is not refuted.

`OLD_DIR` can save **search** only. The driver requires matching dependency
bytes (originals, target, tool and installation identities), regenerated
problem and goals, then repeats the kernel, independent obligation check and
final package checks. It ignores old verdicts. A missing shard is a miss;
a selected but corrupt certificate cannot qualify. This is intentionally
conservative whole-request reuse, not function-level incremental compilation.

The package is under `products/arithmetic` or `products/store`. Never deliver the
private directory; the checks, inputs, logs and proofs stay outside the
eleven-member product. `released ~` means no publication authority. Independent
target reconstruction is not a universal proof of compiler correctness.
No Rust speed, energy, broad safety or release claim follows from these tests.

## Development evidence

Windows x64, development installation
`26a8348bf7ab26fb942b2ed53b033ae7260a1c59833bdccf9a83dc69bab21224`,
startup `0c617bc3c7f681490e3fa0d754d81915d74412e91f4b44cbe9e37836a6eb0ee5`.
These identify the run, **not** a source of installation authority. All
six host commands passed build and check. Both sets of checker controls
(49 arithmetic, 21 memory), candidate controls and the five integrated
groups above passed. For a direct comparison, independently build each
source with `KIT/bin/tramec-native.exe build SOURCE --target windows-x64 --out ORDINARY`,
run `recovery-verify source-bound windows-x64 SOURCE ORDINARY`, compare
all members with the checked product and replay, then run the checked
program. Counts below are generated occurrences, required kernel roots
and distinct proof nodes, not counts of independent theorems.

| Case | Sites | Roots | Nodes | Process exit | PE text bytes (hex) |
| --- | ---: | ---: | ---: | ---: | ---: |
| invoice | 22 | 36 | 25 | 64 | 3aad |
| signed | 18 | 28 | 30 | 0 | 3919 |
| shift | 9 | 13 | 10 | 0 | 3475 |
| wide | 13 | 18 | 9 | 0 | 35cc |
| put (each selected job) | 7 | 50 | 89 | not native | — |

For the four native cases, all eleven files including the 24,576-byte
executable were byte-identical across ordinary build, checked product and
replay. Inspection with MSVC 14.44 `dumpbin /headers /imports /disasm`
showed the same entry RVA 0x2000, image size 0x216000, 0x1000 read-only
and 0x210000 writable virtual bytes, and only ExitProcess, GetStdHandle
and WriteFile imports from KERNEL32. Stack and heap each reserve 0x100000
and initially commit 0x1000. Identical instructions, data and imports
leave no added proof-specific execution or allocation path in these
programs. This is a structural result for those bytes, not a timing
claim, a measurement of OS allocations or proof of the lowering algorithm.

The store tests covered jobs at 0, 2047, 2048 and the largest u64. The
checker reproduced the faulty store at 2048 after changing `lt` to `le`.
Wrong byte, uninitialized or short object, wrong grant, stale job and
damaged map proof controls distinguish violation from invalid evidence.
An unreachable branch leaves checking unresolved even with a kernel-valid
certificate. A reachable duplicate node accepted by the stock kernel is
rejected here as redundant evidence, not reported as a false theorem.
The concurrency tests compared unchanged/edited requests to clean products
and refused a second writer, an in-flight edit and a timed-out request.

No compiler or stock kernel sources changed. A protected independent
acceptance, more general fault and resource semantics, verification of
optimization, and matched resource-bounded Rust measurements remain open.
