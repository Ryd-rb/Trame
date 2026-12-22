# Provisional task transfer components

Owner: `sol-tasks2`. Task: `tasks`. Attempt: `transfers-02`.
This crate is development evidence under the reservation, with no acceptance, release,
hardware or physical-performance authority. `regions` remains an outstanding task dependency.

`Runtime` encapsulates the existing regions ledger and a separately audited exact per-byte
share inventory. It offers allocation, ordinary byte accesses, typed unsigned integer tuples,
one-shot channels, child completion/join, group-scoped SC atomic bit patterns, and one-shot
DMA instances. A command commits its cloned successor only after every check succeeds and
the regions ledger passes share conservation. An invalid command changes neither rights,
identities nor logical events. The share inventory makes ordinary resource loss at a child
exit a rejection, including fractional shares. Completion escrows declared outgoing grants;
join returns them. Channel post puts rights in transit immediately; take acquires them once.

Task IDs, channel IDs, cell IDs and ticket IDs share a fresh identity space. Actual integer
values are not capabilities. APIs validate each instance and owner, and do not expose mutable
ledger state or device actors. A completed task cannot operate. Group exit requires all children
joined, all endpoints consumed and every ordinary grant recovered by root; root-held ordinary
storage is an explicit outgoing resource of this fixture harness. Group atomic cells are then
retired. The runtime has no API to return group handles in root results.

Each accepted command emits one ordered logical event. Ghost share inventory changes do not
advance this clock. Events retain synchronization parents, instance identities, transferred
grants, integer observations, and ordinary-memory allocation/offset/width/bytes. Spawn, matching
publication/receipt, completion/join, and SC reads-from establish the recorded HB graph. Failed
CAS acquires the observed write; successful CAS also releases. Atomic values grant no ordinary
permissions. General atomic grant-publication protocols and arbitrary user cell invariants are
open integration obligations; atomic representation validity is the invariant implemented here.

`submit` removes full CPU rights from the exact range. The device fixture permits a completion
or a requested, confirmed cancellation carrying status, count and the exact definitely written
inbound prefix. Neither timeout nor cancellation request reclaims the grant. `synchronize` is an
explicit external coherence/visibility transition of this development device model, enabled only
after matching completion/quiescence. It emits a device-actor event. `finish` then consumes the
ticket, observes that visibility event and returns rights. Completed but unfinished transfers
still block CPU accesses. `blocking_tickets` supplies the exact blocking instance identities.
An inbound suffix is never initialized by an unwritten count. Existing initialized bytes remain
initialized. No physical device, cache, interrupt or target adapter is used or validated.

`scheduler::Program` is a separate finite instruction model with explicit PCs, one-shot endpoint
owners and optional declared external publications. `generate` exhaustively constructs actual
successors and gives its private graph to the existing symbolic finite liveness checker.
There is no idle operation. Waiting takes produce no successor until enabled; endpoint loss,
repost and retake are unsafe states. Every code item is structurally checked even if unreachable.
Fairness sets denote real task choices or particular instruction sites. Safety/deadlock checks
precede fairness; every required infinite reachable state must have a fair continuation.
States with no successful terminal continuation automatically require a fair infinite
continuation, preventing a false fixture flag from admitting vacuous progress.
The selected-request monitor preserves one accepted request through later events and returns
a replayable prefix/cycle for starvation. `Generated::model()` allows independent lasso replay.
An invalid request lifecycle, unavailable model or exhausted exploration cannot become a proof
of completion or impossibility.

Bounds: at most 1,023 minted runtime identities, tuple arity 1,024, ordinary allocations at most
65,536 bytes and 1,024 records under the dependency's model, dyadic exponent at most 63. Finite
scheduler: at most 16 tasks, 32 channels, 64 instructions/task, 256 reachable configurations and
4,096 edges. Exceeding supported bounds rejects as unsupported/unresolved. Runtime trace length
is host-resource limited and is not a bound for unbounded proof. There are no timing, energy,
allocation-efficiency or hardware measurements.

Scope limits: this is not the UM-S source decoder, whole-program obligation generator, compiler,
target implementation, or independent second checker. The runtime's numeric tuple schema is a
restricted development interface, not the full language type grammar. Pointer, Boolean, signed
source type distinctions, nested linear-handle payload movement, arbitrary endpoint reassignment,
stack frames and imported service contracts are unsupported by this interface. Child allocation
is explicitly unsupported because the regions API has no disposal-authority transfer. Endpoints
are assigned their fixture owners at creation; source-level handle moves still need the static
validator. Scheduler control examples and memory runtime examples are separate component
models; their product with all UM-S instructions/devices must still be generated and checked.
No bounded sample, `Closed` result for this finite model, or passing case authorizes arbitrary
UM-S or native execution. These are restrictions of the provisional implementation, not changes
to the language guarantees.

Dependencies: path packages `trame-regions-provisional` in `regions/ownership-01/work` and
`trame-symbolic-kernel` in `symbolic/sequent-02/work`. The scheduler consumes typed model
interfaces only; this crate has no transport parser or live JSON interface. Any future
transport binding must use the installed `!1` interface. `evidence.json` is coordinator
metadata only and binds checked source identities and final commands. Dependencies
are reused as development components, never described as independent implementations of this
crate. Review owner is unassigned and no blind trial or independent acceptance has occurred.

Next: after prerequisites are accepted, claim `tasks`, transfer and revalidate the crate against
the accepted region API, bind the interfaces to decoder-created source occurrences/contracts,
implement unsupported source type/linear movement cases and the full scheduler-memory product,
then obtain independent review. Devices owns closure of A34; symbolic owns closure of A14.
