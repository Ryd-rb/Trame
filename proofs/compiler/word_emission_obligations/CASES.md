# P160 cases: mandatory fresh-process protocol

Cases scheduling only; not a generation, proof, checker or release authority.
INTERFACE.md is immutable. No D/H/B construction, goal id/order, source selection,
writer grant, host heap grant or proof rule changes in this revision. The author
has not built, run, measured or replayed these new windows.

## Why separate processes

The supervisor measured the retained aggregate command failing at
witness-recovered-rebuild, root55 stage13/15, SOURCE side0, with host allocation
exhaustion. The reported earlier private peak was1,660,059,648 bytes against the
fixed1536MiB host heap. That is diagnostic evidence, not a successful control run.
The aggregate command remains available, with every prior check enabled:

```text
CASES compiler.trc CODE
```

It is not the memory-bounded completion protocol. A failed aggregate run remains
unresolved; its earlier completed stages do not substitute for the mandatory
windows below. No allocation, term or kernel cap is raised. Each window runs in
a NEW process. The eight-word window size is scheduling, not coverage: every
selected original word remains mandatory, including cold instructions and fields.
Per-window capacity and timing still require owner measurement.

## Build and binding

Use the unchanged quoted local tools.trc copied into isolated build scratch as
in INTERFACE.md. Keep all source inputs frozen and run from their original root.
Use separately admitted START and program-specific profile input pins:

```text
START build word_emission_cases NEW_CASES
START check word_emission_cases NEW_CASES INPUT_PIN_CASES
START build word_emission_obligations NEW_TOOL
START check word_emission_obligations NEW_TOOL INPUT_PIN_TOOL
START pack word_emission_library NEW_PACKET INPUT_PIN_LIBRARY
```

CASES below means exactly NEW_CASES, unchanged throughout a run. Do NOT substitute
NEW_TOOL for CASES when producing these protocol products: generator.bin must be
the exact executing CASES bytes. All consumed compiler parts, original partition
boundaries, compiler.trc, separately supplied complete CODE, dependency closure
and CASES executable bytes are retained/bound and revalidated. Each window also
runs the original closed artifact/canonical/role/root/problem checks on product a,
and independently performs the full SOURCE/actual CODE capture. CASES.md is an
operator guide, not a consumed proof subject or a generation authority.

The58 goals retain the revision06 construction. Product manifests/problems and
dependency/executable bindings must be regenerated for the new CASES bytes; old
receipts or products bound to another executable are not reusable. These changed
bindings are not a change to any goal judgment.

## Owner commands, in order

Create one NEW scratch directory RUN outside source/proof directories. Do not
reuse an old run or overwrite its receipts. The commands do not remove files.

1. Run each complete generation in its own fresh process:

```text
CASES generate compiler.trc CODE RUN/a
CASES generate compiler.trc CODE RUN/b
CASES compare compiler.trc CODE RUN/a
CASES compare compiler.trc CODE RUN/b
```

The first two calls reuse the existing full generator, not a reduced fixture.
The compare calls are useful independent final-product checks. The mandatory
determinism window below additionally reconstructs one complete expected bundle
and compares EVERY member of both a and b against it, including names/paths,
closed member counts and every byte. It also refuses aliased manifest identities.
Thus no second full in-memory bundle is needed to preserve the original exact
three-field artifact determinism check. The owner must observe and retain the
two successful fresh generation processes; a filesystem cannot attest that a
producer was actually run twice.

2. Create and retain the closed mandatory inventory, then exercise the two
expected refusal commands before any window succeeds:

```text
CASES windows compiler.trc CODE RUN
CASES finish compiler.trc CODE RUN
CASES run unknown-window compiler.trc CODE RUN
```

The windows call creates RUN/windows.trc and a NEW RUN/receipts directory. Its
stdout is the same exact compact inventory. The immediate finish MUST fail for
missing receipts; unknown-window MUST fail and create no successful receipt.
These are negative checks, not expected passes. Inventory/member counts and IDs
are recomputed from the actual typed functions and complete CODE, not chosen by
the caller. A stale/edited inventory fails exact comparison.

3. Execute ALL fixed windows, each as a separate process:

```text
CASES run determinism compiler.trc CODE RUN
CASES run closure compiler.trc CODE RUN
CASES run witness-source compiler.trc CODE RUN
CASES run witness-target compiler.trc CODE RUN
CASES run factor compiler.trc CODE RUN
CASES run opening compiler.trc CODE RUN
CASES run semantic compiler.trc CODE RUN
CASES run stale compiler.trc CODE RUN
CASES run protocol compiler.trc CODE RUN
CASES run word-truncation compiler.trc CODE RUN
```

4. Execute EVERY words-K ID listed in RUN/windows.trc, each in a fresh process:

```text
CASES run words-0 compiler.trc CODE RUN
CASES run words-K compiler.trc CODE RUN
```

The second line is a schema: replace K by each remaining canonical integer in
the inventory, through its actual last ID. It is not a literal command or optional
sample. There are ceil(W/8) such windows. W is the sum of the five exact selected
function word extents, in original code_type,code_push,code_types,set_word,slot
order. Window K covers flattened ordinals [8K,min(W,8K+8)); no caller-supplied
range can omit or overlap a chunk. All selected words, actual decoder fields and
whole-CODE comparison mutations remain covered. Unknown/out-of-range/noncanonical
IDs refuse. There is no random sampling or success-only filter.

5. Join only after every process has exited successfully:

```text
CASES finish compiler.trc CODE RUN
```

It requires the exact complete receipt file set, exact ordered IDs, canonical
receipt bytes, status and current catalog/input/product binding. It rereads the
receipts and source/tool snapshots, and compares BOTH complete products again,
before emitting the join result.
Missing, extra, duplicate, stale, malformed or wrong-window results fail closed.
Each successful run writes only its own previously absent receipt and reads it
back. If a failed write leaves a partial receipt, retain evidence and begin a new
fresh run; do not overwrite or silently count it. No single window or partial
receipt set is completion. Keep all owner command/exit logs with the input pins.
Use one writer per receipt and retain frozen inputs throughout; resource-limit
scheduling and joining of concurrent work remain the supervisor's responsibility.

## Coverage retained by each group

- closure: all126 files, unique roles/paths, manifests, canonical emission, all58
  ordered root D/H signatures, all ten problem roles and final goals bindings.
  This original checker also runs in every window's product admission prelude.
- witness-source and witness-target: independently restore their original full
  SIDE(g), compare to their own decoded actual operations, and perform ALL prior
  first/second state, grant, lift/capture, original/direct facts, exact recovered
  old-side and altered-substitution checks. Both sides are mandatory; neither
  is credited just because its definitions match the other side.
- factor: both independently restored SIDEs and positive exact common-body
  reconstruction; all five unequal T1/T2, binder capture, altered facts and
  incompatible-context refusals.
- opening: unchanged root54 capacity plus recursive, capture and unsupported
  nested-binder opening negatives, and the complete common root55 bound.
- semantic: all original actual ADD/MUL, closing payload, status61/63, branch,
  wrapping-op refusal, restoration and callback/fault comparisons.
- stale: the original exact compiler-manifest binding mutation/refusal.
- word-truncation plus ALL words-K: the original complete selected-word mutation
  inventory and truncated-CODE refusal, each requiring the original reason class.
- protocol: positive complete receipt validation, missing count, corrupt bytes,
  duplicate/out-of-order window, stale catalog, unknown/out-of-range/noncanonical
  ID refusals, using the SAME validator used by finish.
- determinism: two complete externally retained fresh products matched bytewise
  to one independently regenerated full expected product, with closed membership.

The receipt catalog binds exact byte-count/SHA256 pairs for the consumed input
stamp and complete product manifest. The input stamp binds originals, partition,
compiler manifest, CODE, dependency bytes and exact CASES bytes. Records use
canonical compact bytes with no BOM/final LF. They are ordinary local control
receipts, NOT cryptographic execution attestation, proof derivations, kernel
verdicts, generation permissions or publication authority. A user can fabricate
files; the supervisor's observed successful processes and retained evidence are
required. Even a complete observed cases pass does not close any OPEN theorem or
physical/caller/operational/coverage gate in INTERFACE.md.

## Diagnostic and resource boundaries

On failure stderr retains the original recovery result and adds the preallocated
phase/outer/inner/side blame line. Indices describe the current operation boundary,
not completed-control counts, allocator origin, source spans or proof verdicts.
The phase recorder/reporter performs no allocation operations after its bounded
startup allocation. There is no host-heap-layout inspection or blanket freeing.
Only newly owned temporary directory-read byte buffers and joined path buffers
are dropped after comparison; decoder/library resources keep their original
ownership. Windows are process-lifetime isolation, not a disguised cap increase.
The exact input bounds imply at most65,546 mandatory IDs; inventory construction
is bounded to1MiB and receipts to4KiB apiece. Capacity refuses, never drops IDs.
No claim is made here that all windows fit until the owner runs the full protocol.
