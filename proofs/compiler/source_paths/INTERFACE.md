# Source-path inventory (P15)

Originally authored against source revision
`6080ea2d874b780df47a1633ca994de011b37029`; the two mathematical subjects remain
unchanged in the current integration installation. **Not built or tested by its author.**
The integration owner must build, independently check and run the controls.
Nothing here is a proof, complete compiler claim, approval or release gate.

## Public interface

```text
source_paths compiler.trc
source_paths_cases
```

The first command reads the given manifest and, relative to its directory,
exactly these two original subjects:

- `progress/provisional/self-host/encoder-01/work/encoder.trame`
- `stdlib/bytes/scan.trame`

Both must occur exactly once in `trame.sources/1`. It computes SHA-256 from
the actual byte strings and compares the selected pins, rather than trusting
received hashes. The manifest itself is independently hashed, including all
its entries and whitespace. Other compiler modules are **not** read or
accounted for; the explicit `encoder-scan/1` scope cannot stand for the whole
compiler. Module names must be `Um16Encoder` and `Scan` respectively. Entry
names and every declaration, block, Site, operand and edge come from parsing,
not an expected inventory or coverage total.

### Current installation identity (static refresh)

Locally recomputed SHA-256 identities and byte counts at this review:

```text
compiler.trc 33242
d2ee4b6c172ed333afaa41e7fc5d9e0fd550749c73cbf964fdca4fcc646ce487
progress/provisional/self-host/encoder-01/work/encoder.trame 11334
138b3c33953a5248f78f72c7f522c4f274e76cae563cb94bf9fe79a10f5eeb25
stdlib/bytes/scan.trame 3850
025f6d092519a449b96f4b6b85c26ca58e8158ce750827752f6f58b945423972
```

P188 previously recorded the same-length manifest identity
`9cc4c62a0b46d5117d639b7fbed75329addbb27064a29fe1e9f092584335cefc`.
P217 subsequently recorded the same-length manifest identity
`7bd298c8aa8db62cbf556b53e48826bdd7ae3f4b8ff0d9bbe5241383db84adf7`.
An ensuing refresh recorded the same-length manifest identity
`88d0bf88f7d8abefd6af469ab0a6b22aeb84bb7d7d8e13be493b437dd1381f18`.
This refresh recomputed the current identity above; the two selected subject
identities remain unchanged. These metadata reviews establish no new verification
results.

These are installation metadata, NOT new compiled pins or admission rules.
The current manifest's two selected rows match the actual subject hashes above.
There is no historical whole-manifest or subject digest constant in this tool:
it reads the received manifest, validates all row shapes/path/digest spellings,
requires both exact selected paths once, compares their pins to computed subject
hashes, and binds the exact complete received manifest bytes in its output.
A selected digest changed without matching subject bytes, a missing/duplicate or
case-aliased selected path, malformed rows or extra manifest fields refuse.
A schema-valid change to an unselected row changes the manifest identity; it
is NOT a claim about that unselected source. Consistently changed/re-pinned
selected subjects can produce a NEW structural inventory, as the existing
changed-subject control requires; that inventory cannot retain the old identity
or inherit a proof. No historical identity check is silently added or removed.

Recompute all installation and program-input identities for each frozen owner
validation batch. Changed host/Recovery dependencies require fresh source-input
pins even when these two subjects and the local manifest are unchanged. Only the
local manifest's selected closure is built; neither the repository host manifest
nor an unrelated Recovery module is implicitly included. This review changed no
program, controls, counters, inventory schema, scope or transport.

The reusable, OS-entry-free `source_paths` source group exports the ordinary
Trame function:

```text
sp_inventory(c:m, manifest:m, encoder:m, scanner:m) -> m
```

`c` is an existing `r_context(0)`; arguments are nonnil immutable byte regions
retained by the caller through the call. Success returns a new byte owner.
Failure raises the existing Recovery diagnostic through `attempt`; no result
is returned. Release the successful result with `drop`. Use the normal
bounded host invocation/process lifetime for hostile parse failures: the
reused compact parser does not unwind all partially constructed allocations
on a raised syntax/resource failure. No DLL/host ABI or new authority is
introduced; callers link the source group and its manifest-listed closure.

The CLI produces the fully buffered result on stdout **only after** structural
accounting succeeds. It emits canonical compact text: shortest legal atoms,
one space between items, byte-sorted map keys, and **no trailing LF**. It
never rewrites an input, creates a fixture, or supplies proofs. Stdout is
usable only with exit 0, exact EOF, and a complete record. Failures use the
existing Recovery stderr diagnostic: invalid/input-I/O exit 2, unsupported
resource/scope exit 3, internal exit 4. A fatal host trap is also a failure,
never a partial inventory. Exit 0 means an inventory was emitted, not that any
listed obligation was discharged.

## Inventory schema

The only named record has these keys, in this order:

```text
!1 (format trame.compiler-source-paths/1
    manifest [length sha256]
    modules [Module Module]
    scope encoder-scan/1 status open)
```

The following is schema metalanguage, not a received record or a fixture.
`Span = [node begin end]` uses the independent parser's positive preorder
node ID and zero-based, half-open **original byte offsets**. The sealed
identity is `(source length, computed SHA-256, node)`; a node is never globally
identified by its name alone. Source 0 is the encoder, source 1 the scanner.
No output self-hash or circular identity is required.

```text
Module = [source path manifestOrdinal length sha256 rootSpan moduleName
          entryFunctionSpan [Declaration...]]
Declaration = Import | Function
Import = [import span name contractName [calleeSource calleeFunctionSpan]
          [contract open]]
Function = [function span name contractName [SignatureType...] [SignatureType...]
            [Block...] [contract open coverage open termination open]]
SignatureType = [typeSpan type]
Block = [block span name [Binding...] [Step...] Terminal [coverage open]]
Binding = [span name typeSpan type]
Step = [step span site [opcode qualifiers...] [Binding...] [Operand...]
        CalleeOrNull OpenStep]
CalleeOrNull = ~ | [source functionSpan recursiveCycle]
OpenStep = [coverage open definedness open effects open]
         | [contract open coverage open definedness open effects open]  # call
Terminal = [terminal span site tag ConditionOrNull [ReturnOperand...] [Edge...]
            [coverage open observation open]]
Edge = [edge terminalNode arm edgeSpan destinationBlockSpan cyclic [Operand...]
        [coverage open transition open]]
Operand = [span inferredType canonicalSourceValue OriginOrNull DestinationOrNull]
OriginOrNull = ~ | [source bindingSpan]
DestinationOrNull = ~ | [source bindingOrSignatureTypeSpan]
```

Comments in that metalanguage are explanatory, never emitted. A condition is
one Operand for `if`, otherwise `~`. Return operands exist only for `ret`.
Their destinations are the ordered declared output type occurrences. Edge
arguments map to the ordered destination block bindings. Call operands map
to the defined callee's first-block bindings; ordinary operation operands
have no destination. Literals have no origin; named operands point to the
exact prior binding in that block. Source value spelling is canonicalized
only in this **new** record; the complete original bytes remain bound by
length/hash and spans, including alternate quoting, escapes and whitespace.

A step's Span identifies its operation occurrence; every operand has its own
Span even when names or values repeat. `load`, `store` and `call` remain
explicit opcodes, including all qualifiers and result/argument order.
`arm=0` is true for `if` and the sole `go` edge; `arm=1` is false. Both arms
are emitted independently even if their destinations/arguments coincide.
Their IDs include terminal node plus arm, as well as distinct edge spans.

`cyclic` is true exactly when the destination has a nonempty syntactic path
back to the predecessor. `recursiveCycle` similarly uses the finite call
graph. Transitive closure includes **all** blocks/calls, not merely those
reachable from entry. Graph adjacency may merge equal destinations solely
for cycle classification; it never merges inventory arms. Cycles are not
unfolded, proved terminating, treated as coverage, or exempted. Coverage
remains open on every function, block, step, terminal and arm. Every step
conservatively retains an open definedness/effects slot, including nominally
total operations. Function/call/import contract slots are open: equality of
source contract names is **not** a binding to a semantic contract artifact.

The next source-reasoning component must construct actual typed kernel goals
from these exact subjects, bind semantic contracts, retain every site/arm,
and separately establish definedness, behavior, memory rights, coverage,
progress/termination and concrete evidence. This inventory neither accepts
proof conclusions/counts nor contains opcode-specific goals or derivations.
Its own `status` cannot become anything other than `open`.

## Fail-closed supported scope

Reuse is limited to the independent Recovery core/compact parser, canonical
writer, containers, file and hashing helpers listed in `tools.trc`. No
producer source, generated parse tree, supplied inventory or shared compiler
checker is imported. The narrow `!s1` source walk is new and independent.

Supported declarations are functions and procedure imports whose definitions
are in the two selected modules. Definitions must be unambiguous across
those modules; imports require exact names and matching source contract
references. Every import is checked even when unused. All declaration,
function, block, Site and local scopes are indexed/checked, without dead-code
exemptions. Every operand is resolved before any step results are introduced.
Every edge and return is checked for exact ordered arity/types, including
the false arm of a constant condition and code after a terminal block.

Types are `bool ptr u8 u16 u32 u64 i128`. Literals are canonical decimal
strings checked lexically against the exact declared integer range, or
Boolean values; there are no pointer literals. Types outside this subset,
statics, service imports, other terminal kinds, and unknown opcodes fail.
Supported steps are `add sub mul div rem addw subw mulw and or xor inv eq lt
le shl lsr asr select cast bits off load store call`. Static operand/result
signatures are checked, **not** dynamic safety conditions. No runtime range,
pointer validity, initialized read or contract condition is assumed true.
The supported type set has only one integer type per width; `bits` therefore
requires identical types. Terminals are exactly `go if ret`.

Limits: manifest <=4 MiB and 1..4096 entries; each source <=64 KiB; <=128
function definitions total; <=128 declarations/module; 1..128 blocks/function;
compact depth <=128; generated inventory <=4 MiB. Relative manifest paths
must be ASCII canonical forward-slash paths; duplicate decoded or ASCII-case-aliased
paths fail. The two selected path spellings are exact. These are explicit
limits, not claims about every valid UM-S source. Exhaustion stays unresolved.
The inherited structured host has a bounded per-call heap. Graph work is
bounded by the sum of block-count cubes and the function-count cube; it is
not a performance measurement.

## Owner-run frozen verification (not executed here)

Use a separately admitted Windows x64 `start.exe` and its checked toolchain.
`tools.trc` is a **standalone local host manifest**, not an edit to the
repository manifest. It preserves the frozen host grammar's mandatory
single-quoted source paths (distinct from shortest-atom generated inventories).
In a fresh private build stage, copy the exact listed
source closure under its original relative paths, and copy this manifest to
that stage's `bootstrap/host/tools.trc`. Bind the original source bytes,
manifest, tool executable, commands/settings, start/end, exits and diagnostics
for each attempt. Do not mix this closure with an adjacent worker's sources.

From that build stage, with `$Start` an independently bound absolute path and
`$Stage` the approved absolute path to the fresh stage, run these commands.
All destinations must be absent. Preserve the complete receipts and exits.

Both `check` commands REQUIRE the independently computed program-specific
source-input SHA-256 for the exact current copied closure. `$SourcePathsInputPin`
and `$SourcePathsCasesInputPin` are distinct inputs because the selected CLI and
controls modules differ. They are NOT executable digests, the compiler.trc hash,
the local tools.trc hash, a historical publication pin or authority from a newly
built product. The supervisor must bind/recompute them before checking. Never
omit the mandatory input-pin argument or reuse a pin from a changed dependency.

```powershell
& $Start build source_paths "$Stage/source_paths.exe"
& $Start check source_paths "$Stage/source_paths.exe" $SourcePathsInputPin
& $Start build source_paths_cases "$Stage/source_paths_cases.exe"
& $Start check source_paths_cases "$Stage/source_paths_cases.exe" $SourcePathsCasesInputPin
```

Join builds/checks before running either product; self-reconstruction does not
establish independent correctness. The integration owner supplies independent
artifact checking/replay as required by the repository. Then, **from the
original frozen repository root**, not the build stage:

```powershell
& "$Stage/source_paths_cases.exe"
& "$Stage/source_paths.exe" compiler.trc
```

For exact file capture, use an absent `$Inventory` and `$Diagnostics` in owned
scratch and check the returned process exit (do not use a text-transcoding
shell redirection). `$Repo` denotes that original frozen root.

```powershell
$p = Start-Process -FilePath "$Stage/source_paths.exe" -ArgumentList 'compiler.trc' -WorkingDirectory $Repo -RedirectStandardOutput $Inventory -RedirectStandardError $Diagnostics -WindowStyle Hidden -Wait -PassThru
if ($p.ExitCode -ne 0) { throw "Inventory failed: $($p.ExitCode)" }
```

The cases operate solely on in-memory miniature sources, with fresh computed
manifest pins. They include deterministic/canonical output, distinct
same-destination arms, a real cycle, recursive calls, a retained cold block,
loads/stores/call bindings and a changed-subject identity. Negative controls
include stale/missing/duplicate/case-aliased pins, supplied coverage fields,
unknown cold terminals/operations, duplicate Sites/locals, forward uses,
wrong edge/call/return/result types and arities, absent targets/imports,
contract-name mismatch, bad literals/types, duplicate keys, trailing input,
unsupported statics, and exact byte-limit refusal. These are controls, not
proofs about the real encoder. No counts/verdicts for that encoder are
hardcoded here, and no generated real inventory is checked in.

Outstanding: run the complete frozen build/control/real-input batch,
independently compare the emitted sites with both original subjects, check
canonical bytes/EOF and every exact span/reference, preserve all failures,
and return any fixes to this component's sole author. No release authority.
