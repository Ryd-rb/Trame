# B04 · common Windows timing boundary

This is a Trame host harness and a synthetic pilot, not a B01 workload
implementation, instrument qualification, or parity run. Use the
[P02 protocol](../P02/README.md) with the [B01 distribution lock](../B01/README.md).

## Adapter and fixtures

`harness run MODE ORDER FIXTURES NEW T SHA C SHA FREQ EMPTYMAX ENDPOINT PPM RESIDUAL MIN`
launches explicit, read-pinned products with separate fresh output directories.
`MODE` is `cold` or `resident`; `ORDER` has 1–40 characters, `T` or `C` first
per pair. One invocation is one cell/opponent; the external schedule owns
the 20/20 balance, order randomization and family-wide custody. The harness
rejects repeated payloads **or** repeated useful projections across all
timed and warm blocks in that invocation. Preserve those hashes across
invocations and enforce disjointness and freshness at registration.

Fixture subdirectories are numbered from zero in schedule order. Put
requests and raw files in each pair's `in/`, expectations and useful
projections in its separate `oracle/`. Pass only the `in/` path to the
child:

* `request.bin`: 64-byte envelope, then literal operands in B01 order.
  At offsets 0, 8, …, 56: eight ASCII bytes `TRMB04R1`, then seven
  little-endian u64 fields: row code, rounds, size, array base residue
  mod 32, layout, payload byte length, result byte length. Row code is
  bound externally to the exact B01 row and its ABI: dimensions, alignment,
  allocation, rights, marks, scratch bounds and initialization. Layout 0
  is inline, layout 1 is the file lane below. Limit each envelope including
  payload, projection, and expected result to 16 MiB. Fixed header across
  the cohort. A client must validate the envelope, enforce the row ABI
  and restore the specified state for **every** round inside the block.
* `expected.bin`: independently generated whole result bytes in row order,
  not a digest. Use exact statuses, values and counts per row, no process
  addresses or irrelevant padding. `useful.bin`: nonempty canonical
  projection onto evaluated operands, independently bound to the B01
  request by the fixture custodian. Exclude seeds, identity tags, ignored
  suffixes and unused fields. The harness checks projection equality and
  drift; it does not infer a row's read set. Neither file is an input to
  the executable. Audit actual file accesses at preflight; the pilot
  does not enforce OS access controls or qualify untrusted products.
* Resident also has `warm.bin`, `warm-expected.bin`, `warm-useful.bin`
  with the same header and one disjoint warmup block, matched within the pair.
* File lane: each round has `raw-i.bin` (resident warmup: `warm-raw-i.bin`),
  literal `2*n` bytes bound exactly to its slice of the envelope. This
  pilot transport covers positive fixed n through 65567 and up to 4096
  rounds, subject to the byte caps. Publish the actual `4*n` output as
  `result-i.bin` (`warm-result-i.bin` for warmup). No duplicate result file.
  Read through EOF, validate, write, flush and close these actual files
  inside the block; concatenate only during untimed inspection. A zero
  exit means every required output was successfully delivered. B01's
  empty, odd, overlong and I/O-failure preflights remain separate.

Each child receives `b04 MODE FIXTURE_DIR OUTPUT_DIR` with absolute paths
and runs in its own output directory. Both legs get the **same request
path and bytes**. In the inline lane publish `result.bin` and, for
warmup, `warm-result.bin`. Use a fresh process for every leg and no child
processes, deferred effects, persistent state or answer caches. Do not
inspect the timed request during startup or warmup. These are audited
adapter obligations, not a sandbox: qualify product code, loaded closure,
environment and declared inputs separately. Fixture preflight reads the
bytes and therefore does not produce an OS-cache-cold start. Register
matched cache preparation and host controls; the harness does not set
affinity, power policy or thermal limits.

## Endpoints and eligibility

* **Cold**: parent QPC immediately before `CreateProcessW`, immediately
  after a successful wait for process exit. No warmup. Charge load,
  initialization, validation, ingress, actual work, result publication,
  synchronization, block cleanup and process exit. Timeouts fail.
* **Resident**: after reusable setup and the one warmup, QPC in the child
  immediately before accepting the timed block, then immediately after
  publication, synchronization and per-block cleanup. The child writes
  `clock.bin` only after that stop: `TRMB04Q1` and u64 frequency, start,
  stop, actual first acceptance tick, answer-cache hits. The pilot
  boundary in [pilot.trame](pilot.trame) is the worked adapter example.
  An adapter must sample acceptance at the actual boundary, not copy a
  late timer over evidence of early ingestion. A separate observer delay
  shows why the parent span or a pipe notification is not resident time.
* After **both** legs exit, compare all produced bytes with the pinned
  expectations, including both warmup outputs. Recheck all bound inputs and
  retain expected and observed identity, raw endpoints, frequency, order,
  waits and exit codes. Status 0 is a local gate, not a confirmation verdict;
  1 process failure, 2 byte/custody failure, 3 clock, 4 cache hit, 5
  invalid acceptance position, 6 insufficient span. A failed cohort
  is ineligible; no trimming. The independent equivalence, effects, and
  Trame fuel/trace replay belong to [P04](../P04/README.md)/B07.

All reported totals are **gross** ticks, never adjusted for empty cost.
Exact ns = ticks × 10⁹ / frequency. The parent span is diagnostic only
for resident. `FREQ` is the preregistered QPC frequency; the tool checks
agreement and collects 64 raw empty brackets before and after each cohort.
`EMPTYMAX` is the accepted empty-bracket limit. `ENDPOINT` is a
conservative bound per endpoint (≥ EMPTYMAX), `RESIDUAL` a residual bias
bound, `PPM` a frequency error bound, and `MIN` the minimum accepted block
length. `ENDPOINT`, `RESIDUAL`, `MIN` are integer ticks. The conditional
absolute error is
`uTicks = 2 + 2*ENDPOINT + RESIDUAL + ceil(ticks*PPM/1000000)`.
Nonpositive bounds, a frequency mismatch, an out-of-limit bracket, a
span below MIN or `uTicks >= ticks` cannot pass. Use the larger bound
when the legs have different qualified limits; split cold and resident
calibration. Empty brackets measure overhead and resolution symptoms,
**not** the maximum scheduling delay or frequency error. Qualify those
terms, endpoint placement (including cold waiter latency), carryover and
residual bias on the host before sealing; a command with guessed bounds
is **not** calibration. See [Windows QPC guidance](https://learn.microsoft.com/en-us/windows/win32/sysinfo/acquiring-high-resolution-time-stamps).

## Replay the pilot

Use the [Windows host starter](../../../bootstrap/host/PROFILE.md) verified
against its own inputs. From the checkout root, stage each program in a
fresh ignored directory; no shared manifest is replaced. Builds/checks for
the two staged programs may run concurrently. Run the synthetic pilot
only after both are joined.

```powershell
$src = 'benchmarks/performance/B04'
$stage = (New-Item -ItemType Directory private/b04-replay).FullName
foreach ($prog in 'harness','pilot') {
    $dir = "$stage/$prog"
    New-Item -ItemType Directory "$dir/bootstrap/host" | Out-Null
    'memory','io','files','output','digest','entry','text','lists','environment','process' |
        ForEach-Object { Copy-Item "bootstrap/host/$_.trame" "$dir/bootstrap/host" }
    Copy-Item "$src/b04-*.trame","$src/tools.trc" "$dir/bootstrap/host"
    'wire','fixtures','pilot','harness' |
        ForEach-Object { Copy-Item "$src/$_.trame" $dir }
    Push-Location $dir
    try {
        start.exe pack $prog packet.trc
        if ($LASTEXITCODE) { throw 'pack failed' }
        start.exe build $prog "$prog.exe"
        if ($LASTEXITCODE) { throw 'build failed' }
        start.exe check $prog "$prog.exe"
        if ($LASTEXITCODE) { throw 'check failed' }
    } finally { Pop-Location }
}
$pilot = "$stage/pilot/pilot.exe"
$pin = (Get-FileHash $pilot -Algorithm SHA256).Hash.ToLowerInvariant()
& "$stage/harness/harness.exe" pilot $pilot $pin "$stage/out" > "$stage/pilot.log"
if ($LASTEXITCODE) { throw 'pilot failed' }
```

The public pilot generates two rounds of actual changing operands per
fixture, alternates pair order, evaluates every word or file record and
consumes every delivered byte. It exercises cold and resident, in-block
sleep, late observation, empty output, a last-byte mutation, early
ingestion, a reported hit, silent warm-result replay, too-short span
and repeated useful work even with changed transport bytes. For an
independent replay of the pilot, decode the fixture payload and recompute
`3*x+1` as u64 or `x*x` from u16 to u32 in file mode. Do not use the
producer's output or claimed verdict as the oracle. Inspect both endpoint
sequences and the post-stop outputs; no pilot duration is a speed claim.
