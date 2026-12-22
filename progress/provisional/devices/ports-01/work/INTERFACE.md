# Modeled Trame hardware library — ports-01

Development reservation `devices/ports-01`, owner `sol-port1`. The official devices
task remains pending on `tasks` and `isa-models`. No acceptance, physical, trial,
publication, universal safety or release claim is made.

`library/hardware.trame` is genuine compact `!s1` UM-S source. Every algorithm is
implemented there; the Rust host decodes and evaluates its typed operations rather
than dispatching a native implementation by library function name. All imports are
explicit device imports. Function and port signatures are checked using read-only
`systems-ir/typed-02/work`; this crate does not modify that dependency. No historical
JSON parser or fixture is used. `evidence.json` is development metadata only.

| Function | Inputs → outputs | Source behavior |
| --- | --- | --- |
| `gpio_update` | u32 mask, u32 value → u32 | Read input; retain unmasked bits, merge masked value; write output |
| `alarm` | () → bool | Read GPIO; branch on bit 7, with separate normal/fault witnesses |
| `uart_send` | u8 byte, u32 attempts → u16 | Poll status bit 0 at most attempts times; transmit once if ready; status 1 on timeout |
| `timer_elapsed` | u64 previous → u64 | Read counter and compute wrapping unsigned elapsed ticks |
| `spi_exchange` | u8 byte → u16, u8 | Write byte; sample status; read RX only when status is 1; status 1 means busy |
| `i2c_write` | u8 address, u8 byte → u16 | Reject address >127 before I/O; start, write shifted address and byte, sample ACK, stop; status 2 means NACK |
| `adc_sample` | u8 channel → u16, u16 | Reject channel >15 before I/O; select, trigger, sample status, read and mask to 12 bits; status 2 means busy |
| `dma_receive` / `dma_send` | ptr buffer, u64 length → u16, u64 | Submit a positive range and consume matching linear ticket at finish; return device status and actual count |

Status zero means success except DMA, whose status is explicitly supplied by its
modeled completion (2 for confirmed cancellation). SPI busy is a completed bounded
library call after its TX write; it promises no physical transaction cancellation.
I2C is a single modeled byte-write transaction. Its admitted environment returns a
status immediately after TX. It models no clock stretching, arbitration or electrical
signals. Caller retries are explicit. UART counts attempts rather than wall time.
GPIO input/output semantics are fixture-specific and require exclusive device authority
for the read/modify/write sequence; this is not an atomic multi-actor GPIO update.

The immutable development registry in `contracts()` binds exact function signatures,
port direction and widths to named `_v1` contracts under `ports-model/1`. `Host::new`
requires explicit per-device grants and an exact ordered port-transition script. Reads
consume supplied environment choices; writes must match those choices exactly. Missing
grants, widths, direction, values and ordering reject before the event is committed.
These are trusted fixture bindings, not authenticated production Artifact admission.
No library name authorizes a file, process, network, GPU, OS or physical peripheral.

Example bootstrap invocation:

```rust
use trame_devices_provisional::{SOURCE, evaluator::{run, Data}, model::{Host, Port}};
let ports = vec![
    Port::new("uart", "status", false, 8, 1),
    Port::new("uart", "tx", true, 8, 65),
];
let mut host = Host::new(&["uart"], ports);
let result = run(SOURCE, "uart_send", vec![
    Data::integer("u8", 65u8), Data::integer("u32", 4u32)
], &mut host, 100).unwrap();
assert_eq!(result.output, vec![Data::integer("u16", 0u16)]);
```

The host supplies bounded caller-owned buffers of 1–4096 bytes with explicit initialized
masks and fresh identities. A source pointer copies only an identity and byte offset.
`submit` grants the device exclusive access to that interval; overlapping submissions
and CPU reads/handoff preflight fail. Disjoint transfers remain possible. Outbound
bytes must be initialized. A timeout is an external observation only. Cancellation
requires request, confirmed quiescence, visibility and finish. A completion carries its
original ticket and bounded prefix count; inbound payload length must equal count.
Only that prefix is initialized; the suffix retains its prior initialization facts.
Completion and visibility alone do not release the loan: finish consumes the ticket
once and returns rights. Reused/stale tickets and unexpected visibility fail.
`handoff` is only a conservative read-ready preflight, not a task ownership transfer.

`Host.normal` and `Host.faults` are distinct ordered ledgers. Every successful source
instruction/terminator and external event advances one logical tick. Fault injection
flips the next scheduled read-state bit, records before/after state and the exact model
revision, and costs a tick before source execution. It does not choose a program edge.
`checker::check_fault` independently checks revision, allowed location/bit, before/after
state and the ensuing read. Changing the allowed model invalidates the old witness.
`alarm_coverage` is explicitly limited to normal GPIO state zero and at most one listed
bit flip: excluding bit 7 makes the alarm unreachable and returns a removal-required
error. This is a finite fixture calculation, not global coverage of arbitrary GPIO data.

`checker::check` independently replays the emitted protocol with a different ownership
representation: per-byte ticket owners, completion facts and visibility facts. It shares
event data types but calls neither `Host` transitions nor the source evaluator. Port
signatures are separately declared and expected port order/values supplied independently
by tests. It checks logical event order and protocol transitions, not every pure source
instruction or source-to-target correspondence. Tests compare concrete outputs and
selected exact source ticks separately. This worker is not an independent reviewer.

`energy` refuses uncalibrated or out-of-range predictions; an in-range result is only
a caller-supplied fixture interval with uncertainty. No physical energy was predicted,
calibrated or measured. Logical replay remains independently scoped.

The evaluator supports this source's operations, typed function calls, branches and
bounded loops. Source admission still needs proof-kernel resource/effect predicates,
exact authenticated contract artifacts, general fault/coverage proofs, task integration
and a separately checked target binding. No MMIO addresses, hardware drivers, interrupts,
cache instructions, native machine code, liveness theorem or self-hosted compiler is
implemented. Step exhaustion is unresolved, not timeout success. Erroring evaluator
runs retain any already committed host events/loans and must be inspected; this is not
a resumable general scheduler. `Data::integer` is a convenience for trusted fixture
constants; raw entry values are range checked again before execution.

From repository root, set `CARGO_BUILD_JOBS=3` and run:

```powershell
cargo fmt --check --manifest-path progress/provisional/devices/ports-01/work/Cargo.toml
cargo test --offline --locked --manifest-path progress/provisional/devices/ports-01/work/Cargo.toml --target-dir .trame-build/ports-01
cargo test --release --offline --locked --manifest-path progress/provisional/devices/ports-01/work/Cargo.toml --target-dir .trame-build/ports-01
cargo clippy --offline --locked --manifest-path progress/provisional/devices/ports-01/work/Cargo.toml --target-dir .trame-build/ports-01 --all-targets -- -D warnings
cargo run --offline --locked --manifest-path progress/provisional/devices/ports-01/work/Cargo.toml --target-dir .trame-build/ports-01 --example devices
```

Tests cover A12/A13 modeled fault reachability and invalidation; A23/A34 outstanding
DMA ownership despite timeout; A39 missing calibration. A23 task-level transfer and
A39 physical closure remain with their designated owners. This test environment is
deterministic and performs no hardware access or automated image testing. Build outputs
are confined to the dedicated ignored target directory and retained for lead-owned cleanup.
