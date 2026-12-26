# Memory-helper proof candidate generator

An untrusted ordinary Trame `!s2` generator for the 30-goal public
memory-helper profile at source pin
`6080ea2d874b780df47a1633ca994de011b37029`. No compiler, checker,
source helper, public obligation or protected installation is changed.

## Exact interface and construction

The supported exact goal stream has SHA-256
`2b5ff6fb5af29c3032bdafae0c1e37562c6db161ab06a1c142f84f8a93483ef6`.
It covers `slot/get_word/set_word` in `stdlib/hash/hash_map.trame` and
`byte_ptr` in `progress/provisional/self-host/compiler-01/work/paths.trame`.
Only the public problem, goals, open and coverage records are the external
interface; the independent producer implementation is not used.

The CLI receives exact problem/goals bytes. It checks the problem's final
goals Artifact, then the supported goal-stream identity. It preserves both
raw streams unchanged and binds the derivation to the actual raw problem.
It never selects, edits, weakens, skips or appends goals or preconditions.
Source/role authentication, bindings, coverage and open obligations remain
independent producer/caller records; the generator does not regenerate them.

The source contains construction recipes for all 30 current goals:

* eight-byte checked-offset and i128 representability bounds;
* base-plus-offset allocation bounds, tuple identity projections and
  paired-order one-past pointer formation;
* overflow exclusion from the explicit strict threshold premise;
* scaled call-slot entailments without fractional linear coefficients;
* complete eight-byte dereference intervals and paired-order alignment;
* initialized/read/write-grant transport through the supplied base equality;
* a weighted eight-byte mathematical value range;
* exact eight-update byte/init effects and arbitrary-key frames, deriving
  distinct tuple keys through projections, equality substitution and strict
  arithmetic separation;
* arithmetic nonvacuity witnesses and one-past dereference exclusion.

`memory_builder.trame` reuses P01 data factories read-only. It supplies
capture-aware lifting, zero-witness opening, structural replacement, DAG
factories, exact Artifact hashing and canonical attachment. The plan uses
explicit coefficient/slack recipes and the installed logical/map rules.
It contains no evaluator, affine checker, solver verdict, imported proof
kernel or replacement independent goal selector. Candidate construction is
not evidence that its emitted inference steps pass the checker.

Symbolic arithmetic identities use the public paired-order notation;
no symbolic Word64 wrap/cancellation lemma is inserted. Denotation ranges,
allocation/rights/initialization hypotheses and the base equality remain
exactly the supplied ones. Source-to-model, checked-arithmetic, pointer
state/provenance, Word64 codec, complete conserved ledger, execution trace,
caller substitution, reachability and physical lowering bridges remain
open as enumerated by the public open-obligation record. No full helper
execution, whole compiler, independent acceptance or release is claimed.

The whole shard is all-or-nothing. Unknown profiles, unsupported recipes,
missing premises or exhausted construction budgets refuse before creating
the destination. No partial root aggregate is emitted. Limits are 4,096
nonempty goals, 64 recursive proof levels, 16,384 proof nodes, and the
unchanged 4 MiB record bound. Recipe failures identify the zero-based goal
index in the core diagnostic's `part` field. M1-format binding/parser
failures use a separate formatter and their own exit/input fields.
Assigned M1 input indices 0 through 65535 print as numbers; the
no-specific-input sentinel 65536 prints as `input ~` (not a real index).
Out-of-range input markers also print as null. This presentation does not
change the diagnostic exit status.

## Standalone build and replay

Every source path in `manifest.trc` is single quoted for the host driver.
In a fresh private scratch tree, preserve all selected relative source
paths, including the unchanged host entry and P01 builder. Copy this
manifest only to that scratch tree's `bootstrap/host/tools.trc`; never
install it into the source checkout. Freeze the manifest, ordered source
closure and startup identity before checks. From that scratch root:

~~~powershell
& $Start build memory_candidate $Candidate
& $Start check memory_candidate $Candidate $InputPin
& $Candidate generate $Problem $Goals $Out
~~~

Use explicit executable paths and fresh absolute output paths. Check every
exit code immediately. `$InputPin` is the **memory_candidate program's**
source-input identity from its build receipt, independently bound to the
frozen manifest/source closure, not HEAD, another program's pin or only
the executable hash. Startup/compiler, host adapters and OS are explicit
trust inputs. No build, test, generation run or replay is claimed here.

The output directory must not exist; its private parent must already exist.
The result contains only `problem.trc`, `goals.trc` and `derivation.trc`.
The first two preserve even legal alternate input spellings. The generated
derivation is canonical compact UTF-8 without final newline. Stdout is a
framed `trame.proof-generation/1` receipt, `status candidate`,
`released ~`. Require exit zero and successful flush, not receipt text
alone. Independently validate the source-role closure and goal producer,
then replay the exact generated files with the separately selected checker:

~~~text
recovery-verify derivation OUT/problem.trc OUT/goals.trc OUT/derivation.trc
~~~

Require exit zero and `format trame.derivation-result/1`,
`status checked`, `released ~`. These results remain pending integration.

## Controls and ownership

* Change one goal byte without rebinding the problem: refuse final goals
  binding before output creation.
* Rebind a modified goal stream correctly: refuse the unsupported exact
  profile rather than assuming or dropping a new/missing premise.
* In a generated offset upper-bound derivation, change only its `lin`
  arguments from `['8' '7']` to `['8' '8']`, retaining conclusion,
  roots and problem binding. Independent replay must reject.
* Retain a byte-effect or frame goal but omit one corresponding update or
  replace a required unequal-key premise by its reverse without a checked
  symmetry derivation: independent replay must reject the mutated proof.
* Reuse an existing output path: refuse without overwriting it.

Keep controls in owned temporary scratch. None has been run here.
The CLI drops captured parsed inputs, construction arena, byte/path buffers
on ordinary caught failures. Shared allocation/buffer factories lack a
proved strong recoverable-OOM guarantee: stop after resource failure.
Fatal host writes may exit without cleanup; file/flush failure may leave
partial files in a newly created directory. Use a non-concurrently-mutated
private parent; this wrapper adds no hostile filesystem-race protection.
