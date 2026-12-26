# Wasm32 · closed WASI 0.2 command

Use the [two ordered originals](LINUX.md#reproduce-the-ordered-input).
In an empty work area:

```text
tramec-native build choose.trc --target wasm32-p2-c/1 --out command
tramec-native check command --expect PIN
tramec-native replay command --out fresh --expect PIN
```

PIN is the external lowercase SHA-256 of the resulting manifest.
These commands produce and check files, never run them. This is a private
development profile. It is not a Preview 1 module, a generic component
linker, a service ABI, a browser adapter, W1 or W2.

## Contract

* Target **wasm32-p2-c/1**, ID 92, manifest `trame.wasi/1`. The twelve
  [closed members](LINUX.md) in the same order. `target.trc` exactly
  `!1 (format trame.closed/1 id 92 profile wasm32-p2-c/1)`. The `program`
  member is a binary **component**, no native execution mode. Keep
  original-source binding and the entire [closed core](WASM-CORE.md)
  operation matrix, limits, fault order, fuel and transfer semantics.
  No service role, FoldBytesV1 or ScanBytesV1. The 64 MiB limit includes
  **all** framing bytes.
* Implements the [command](https://github.com/WebAssembly/wasi-cli/blob/v0.2.0/wit/command.wit)
  [run export](https://github.com/WebAssembly/wasi-cli/blob/v0.2.0/wit/run.wit)
  of WASI CLI 0.2.0 without requiring any imports. No ambient grants.
  No access to files, arguments, environment, stdio, clocks, randomness,
  network, threads, devices or host services. The only internal imports
  connect the adapter to this exact closed core. No external linking.
* [Component binary revision 13](https://github.com/WebAssembly/component-model/blob/5a1a972d35f3583bc818577cf787ecf21f8bc0a2/design/mvp/Binary.md)
  (pre-standard), layer 1. Canonical ABI, synchronous, integer results,
  no options. No start sections, data files, custom sections, lowering,
  resources, strings, async calls or component memory transfer. Require
  a fresh validated instance and matching host version. A failed
  instantiation, missing export, malformed discriminant or trap is **not**
  a command result.

## Exports

The only interface instance is `wasi:cli/run@0.2.0`, containing one
`run: func() -> result`. Success is `ok` (0) for **every** scalar result;
the first modeled fault gives `err` (1). Neither variant has a payload.
The command host maps these results to exit 0 and 1 respectively. This
is deliberately different from both the core invocation value and Linux
process status. Require empty program output. Do not equate an
infrastructure exit 1 with a returned error.

There are four additional top-level exports of type `func() -> u32`:
`value`, `fault`, `word`, `ticks`. These lift the [core exports](WASM-CORE.md#interface)
in order. `value` calls the same idempotent core run and thus also initiates
execution if called first. Repeated commands or reads on one instance
never consume additional fuel after termination. Observe pre-run getters
[0,0,0] and then [discriminant,value,fault,word,ticks] on each of two
calls, with canonical post-return after every call. For choose expect
[0,42,0,0,5]. The successful 5 has [0,5,0,0,1]; the overflowing addition
has [1,5,10,8,0]. A command exit alone never proves the scalar result.

## Layout

Use little-endian Core 1.0 and fixed five-byte unsigned LEB for the first
two component section lengths, minimal encodings for the remaining
component framing. Let N be the exact stored length of the core product
for the same originals. First site at 32 + 250 + 6R, R mapped sites.
All map offsets are absolute component file offsets, including nonzero
arms. The end of the last mapped site E equals 32 + N. Reject E ≤ 288
or E > 67,108,628 before adding the 236-byte suffix. No trailing bytes.

| Byte | Section and contents |
|---|---|
| 0 | Magic, version 13, layer 1. |
| 8 | 7: type vector of length 3, 12 payload bytes. Empty-payload result type 0, nullary function returning type 0, nullary function returning u32. |
| 26 | 1: the entire unchanged wasm32-c/1 module at 32. No offset adjustment inside the core. |
| E | 1: 66-byte adapter Core 1.0 module. A single [] → [i32] type. Imports app.run and app.fault of that type. Exports function 2 as run. No locals. Call 0, drop, call 1, i32.eqz twice, end. |
| E+68 | 2: instantiate module 0 with no imports, then module 1 with app bound to instance 0. |
| E+83 | 6: alias five core functions: instance 1 run, then instance 0 run, fault, word and ticks. |
| E+131 | 8: lift aliases 0–4 in order. Component function 0 has type index 1; the rest have type index 2. |
| E+159 | 5: single instance from inline export run (component function 0). |
| E+171 | 11: five exports in order. Command interface instance 0, then functions 1–4 named as above. Extern name prefix 0, no ascriptions. |

## Independent handoff

The [public plan](../../../../../bootstrap/verify/wasip2.trc) and
[private comparison interface](../../../../../bootstrap/verify/CROSS.md)
are for this profile alone. Verify both original and replayed subjects,
not only matching digests. Account for all section extents and index
spaces, both core modules, imports, wiring, lifts, names, exact interface
version, empty grants, result flattening, map rebasing, repeat calls and
all core instruction and path obligations. Check the actual command
host separately. A core match or a component validation is not a logical
trace, native compiler proof, independent verdict or release approval.
