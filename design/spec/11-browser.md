# 11. Browser applications

**Goal WEB-01.** A Trame developer agent can build an application whose interface appears in a browser. The agent supplies application logic, typed view operations and behavior contracts in Trame. The toolchain generates the browser adapter. Users can run the web output without installing a Trame compiler or a separate native application.

This is an additional target track. The original [M1 experiment](../implementation.md) stays intact. No system component may substitute a browser run for that trial. Two profiles have separate checkers and scopes.

| Profile | Observable boundary | What successful verification would establish |
|---|---|---|
| W1, web-um16/1 | A closed, pure WebAssembly function | All UM16 inputs return the prescribed words and logical time. The sealed module refines the universal program. |
| W2, web-app/1 | A reactive UM-S application, generated adapter and exact assets under a declared host model | Ordered application effects, view updates, errors, lifecycle, progress and memory safety for the admitted traces. |
| Further targets | Named native engine output, physical display or GPU | A separate refinement with access to the relevant code or device, a model and evidence for the additional claim. |

A private evaluator can run candidates. The public compiler only emits a package after all applicable obligations have closed. The outer kit's browser directory contains educational laboratory tools and a public regression page. They have no release authority.

## W1. A closed portable function

The input is one unchanged [UM16 program](02-um16.md). Lower to a WebAssembly core module with the standard version 1 binary header. Permit exactly type, function, export and code sections in that order. Require canonical integer encodings in this profile. One function has the single export named `run` and the signature below.

```text
(i32 k) -> (i32 first, i32 second, i32 third, i32 logicalTicks)
```

The typed port accepts exact integers 0 through 65535. Reject other values before conversion to i32. In a JavaScript adapter require a numeric, integral, finite in-range value. Reject strings and boxed numbers at this boundary. A separately typed text control must first validate the entire spelling against its own grammar. Never round, wrap, silently clamp, interpret a prefix or admit invalid values through a cast. The raw Wasm function is specified for the admitted input domain. A host exposing it directly to arbitrary callers must separately enforce its precondition.

One i32 parameter and sixteen zeroed i32 locals hold registers r0 through r15 and the counter. This fixes the baseline mapping. Permit i32.const, local.get, local.set, i32.add, sub, mul, eq, eqz, lt_u, le_u, and, or, xor, shl, shr_u, empty block, br, br_if, return and end. Require immediate shift counts in 0..15 for UM16 shifts. Control transfers must reach allowed forward destinations. Reject loops, traps, additional exports, typing errors, imports, tables, memory, globals, indirect calls, start functions, floating point, shared state and extensions outside this profile.

For the baseline, nest N-1 empty-result blocks outside the first instruction. Close one before each subsequent instruction. At instruction p a branch to q exits block depth q-p-1. This handles overlapping forward edges. Translate br0 as zero comparison then br_if. Read all inputs before updating any destination. Mask the result of addw, subw, mulw and shl with 65535. Use unsigned predicates and logical right shift. Increment the logical counter once for every source instruction, including jumps and returns. Return all three selected registers and the counter, in that order. Internal Wasm steps do not consume additional logical time.

### W1 evidence

1. Bind source, contract, preopt, postopt, target instructions, emitted bytes, profile and lowering map. Continue to apply all seven [coverage ledgers](05-coverage.md). Require a checked scope reason for any inapplicable ledger. A declared fault scenario must be modeled and covered.
2. Independently parse, validate and execute the exact Wasm. Recover block targets, all successors and stack types. Verify every local, instruction, section and byte, including trailing bytes. Engine validation alone cannot prove membership of this subset. Reject unsupported constructs prior to running them.
3. Relate each Wasm step to the source state or a bounded internal step. Check that the mapped source trace, register values at agreed cuts, transfer order, counter and terminal triple agree. Reconstruct time from the source trace independently of the fourth output. Require a proof for every future alternative mapping, omitted step or rewritten decision.
4. Replay 0..65535 at every applicable computation stage with fresh state. Require all applicable sites and outcomes at their own stage. Reconstruct the coverage inventory from the subjects. Missing witnesses block release. Globally unreachable branches must be removed. Record path partitions, first divergence, input and logical and target locations. A change to the actual bytes invalidates dependent evidence.
5. Check the user contract independently. Observational equality to an incorrect source program is insufficient. Neither the prototype evaluator nor a second copy of its logic can act as independent release authority.

### Two public controls

The split example must match [chapter 02](02-um16.md) including both sides of 2048. The second fixture in the outer kit, `browser/rgb565.trame`, consumes a packed RGB565 word. Red occupies bits 15..11, green 10..5 and blue 4..0. For a channel value x of width w compute the 8-bit result as follows.

```text
expand(x,w) = x * 2^(8-w) + floor(x / 2^(2*w-8))
```

The RGB contract is a W1 regression oracle named `rgb565-replication/1`. Its complete public mapping is defined by this equation, unsigned field extraction and the 16-tick source trace. Treat it as fixed test data, never as an extra M1 expression operator or human objective. Use a new reviewed contract grammar before admitting other mathematical functions outside the M1 grammar.

| Packed hexadecimal input | Decimal output triple | CSS color |
|---|---|---|
| 0000 | 0, 0, 0 | #000000 |
| F800 | 255, 0, 0 | #FF0000 |
| 07E0 | 0, 255, 0 | #00FF00 |
| 001F | 0, 0, 255 | #0000FF |
| 427D | 66, 77, 239 | #424DEF |
| FFFF | 255, 255, 255 | #FFFFFF |

## W2. Reactive apps as Trame programs

Use the [UM-S rules](03-systems.md). Application state and update logic belong to Trame. The browser owns presentation devices. A Trame view is a typed sequence of semantic operations with declared resources. An application can render forms, lists, navigation and interactive drawings. A generated adapter applies the selected bindings. A plain DOM app needs no canvas. An app with graphics must still expose the specified semantic controls and alternatives. A hardware-specific refinement may replace a pure computation only if the observation contract survives.

### Application contract and ABI

A versioned app manifest binds the initial state and initializer, update entry point, render entry point, event grammar and sources, permitted effects, node and surface declarations, resource and queue bounds, error policy, lifecycle, observables and temporal clauses. Resolve each to the exact approved definition. A missing consequential choice goes through [human clarification](01-intent-and-ai.md). An agent may select an implementation detail only when all allowed choices preserve that contract.

The first implementation should use a single-threaded, run-to-completion reducer with a bounded nonshared Wasm32 memory and static regions. W2 explicitly extends W1 for state and memory. Approve an independent instruction subset, decoder and proof rules for the extension before deployment. No client code is required to use a garbage collector, framework or virtual DOM. Account separately for the browser's own services.

```text
init(config)                   -> State | InitError
step(State, Event)             -> (State, Effects, ViewChange) | SpecifiedError
view(State, ViewChange)        -> Commands
complete(State, HostResult)    -> Event
dispose(State)                 -> ReleaseEffects
```

Each operation is total on its declared domain or has a checked progress proof. Use explicit error results. A mutable implementation shall refine these pure transitions, including the state change, if any, on failure. Lower variable-length input to a bounded, initialized byte slice in a granted region. Use exact UTF-8 scalar strings, lengths in bytes and checked offset-plus-length arithmetic. The first adapter copies input into an exclusive mailbox and copies the completed command batch out before reentry. Grant no persistent pointer into mutable WebAssembly memory to a browser callback.

Version the physical ABI independently. For a first production binding, export memory and a dispatcher taking four i32 fields for tag, input offset, length and sequence. Return four i32 fields for status, output offset, length and matching sequence. The adapter has an immutable per-instance layout describing disjoint mailboxes. Use unsigned little-endian lengths. Each record contains a u32 tag, a u32 payload byte count and exactly those payload bytes. Bound the total count and bytes. Check tag, shape, instance, generation, ranges, capacity and every command before applying a batch. No silent defaults or truncated writes. Retire a sequence before reuse can collide with an old event. Model memory growth or forbid it. Exclude out-of-profile opcodes even in an unused path.

### Typed UI and effects

| Port | Required semantics |
|---|---|
| Structure | Create a declared element kind under an owned parent at a specified index, reorder owned children or remove a live subtree. Enforce unique live IDs and invalidate descendants on removal. |
| Values and text | Set a text node, typed control value, checked state, accessible name, description or live status. Treat strings as data. Use typed, bounded style tokens from the sealed stylesheet. |
| Input | Subscribe a named control to specified events. Normalize keyboard, pointer, text composition, submit, resize, focus and activation with declared coordinate and text rules. Use semantic native controls where possible. |
| Drawing | Open a named Canvas 2D surface, set bounded dimensions, issue an ordered list of typed fill, line, path, transform and image commands, then commit. Declare coordinate units, color space and asset identities. Balance save and restore. |
| Host services | A capability names an operation and scope, e.g. read a named endpoint, store a record in a namespace, copy a specified string or request a PNG download. Report denial, cancellation, quota, timeout and other declared failures. |

The default capability set is empty. No unrestricted scripting, markup interpretation, unconstrained URLs, unbound network calls or undeclared storage. A manifest entry only requests authority. The environment also has to grant it. Model asynchronous effects as ordered requests with unique generation-bound tickets and explicit completions. A cancellation can suppress a UI update while a device still owns data. Reclaim a resource only after completion, a checked copy or proven quiescence. Apply [external-data rules](10-external-inputs.md) to browser inputs, cached responses and stored values. A capture from one session never excludes future events.

Use a closed adapter instruction set, translated to a small deterministic JavaScript subset with fixed host primitives. For every emitted form give the independent checker a parsing rule, state transition and effect proof. Include callbacks and exceptional exits. Bind any trusted primitive to its exact environment assumptions. Opaque plugins, extra scripts and unmodeled browser operations block a full application verdict. If a browser operation fails after part of a batch, model the visible prefix and recovery. A prevalidated batch alone cannot promise atomic display.

### Event order, faults and liveness

The reference state includes application state, phase, monotonically ordered admitted events, bounded queues, outstanding tickets, generations, live permissions, owned view and pending commands. Use phases starting, active, suspended, closing, disposed and any specified failure states.

- Normalize host delivery to an ordered record containing sequence, instance, generation, event kind and typed payload. A host callback cannot directly mutate app state. Admit events at defined entry points. Reentrancy enqueues or takes a specified overflow path. Do not equate physical timestamps with logical order.
- Run one transition to completion, validate the resulting command list and apply the permitted effects in order. Observe focus, accessible values, state and specified output after the declared commit points. Queue host completions. A stale completion cannot change current data or resurrect a disposed view.
- Declare maximum queue depth and payload size. Backpressure, rejection, coalescing of replaceable frames and loss policies each need an explicit contract. The last of several color previews may replace earlier frames only when intermediate images are outside the objective. User actions or acknowledgments cannot silently disappear.
- Account for initialization failure, unavailable features, exceptions, lost contexts, rejection, overflow, suspension, resume, cancellation, shutdown and teardown wherever admitted. A fatal loading failure either has a modeled visible fallback or is an explicitly scoped host precondition. Dispose removes listeners, retires callbacks and releases rights. Model startup before a script can run separately from its own errors.
- Each completed UM-S instruction or external transition consumes its logical tick. The opportunity to paint is a host event. Physical rendering latency, background throttling and time spent suspended are observations under named conditions. A required logical deadline cannot be replaced by a frame-rate measurement.
- For indefinitely running apps, induct over all permitted event prefixes, prove invariants, absence of deadlock, required eventual responses and temporal properties on every admitted infinite trace. A waiting state requires an environment transition model. Declare the assumptions needed for fair scheduling and eventual completion or timeout. If indefinite suspension is admitted, prove only the specified conditional obligations. A promise that requires progress during an indefinite pause needs a compatible host guarantee or an explicit conflict report.
- Retain concrete test witnesses for every feasible branch through source, optimized logic, generated adapter, Wasm, final packaged code, errors and modeled faults. Record fault injection traces separately. Prove exhaustive path coverage for the remaining classes under [chapter 05](05-coverage.md). An unexercised handler cannot receive credit by appearing in a manifest.

### Palette app trace for the implementation team

Begin at word 427D. A valid four-hex-digit commit updates state and the accessible color value. An invalid edit retains the last committed word, identifies the invalid control and allows correction. A bit activation changes exactly one bit. A slider replacement preserves the other two channel fields. The swatch and requested landscape palette use the same W1 triple. A completed export observes the last committed palette even when a frame is pending.

Test 427D → F800 → invalid G800 → 07E0 → 001F. Expect red, retained red with an error, green and blue after the initial state. Exercise input by keyboard and pointer, denial of a copy request, disposal followed by delayed completion, and rapid updates before a draw. Test the reference model against two independently implemented browser engines with pinned versions, viewport, capability and locale settings. Preserve logs. The public page is a regression fixture. A fresh authorized app is still required for the release exercise.

### What rendering equivalence means

Check the ordered semantic tree, labels, focus, values, computed outputs, submitted drawing commands, declared assets, error results and external effect trace under the same admitted environment choices. Validate keyboard access, accessible alternatives, layout constraints and interaction at the declared viewports. Require exact event ordering where the objective fixes it. If two orders are allowed, prove each allowed behavior, with explicit coupling for a cross-target comparison.

If an objective requires identical pixels, bind a deterministic rasterizer, fonts, color conversion, dimensions, scaling and compositing or withhold the claim. Do not assume equality of browser paint, native JIT instructions, memory accesses internal to the engine, wall time or energy. A stronger objective stays in force. A missing model leaves that claim unresolved. WebGPU, workers, shared memory, service workers and offline cache updates require separate extensions with their own memory, failure and lifecycle models.

## Requests, packaging and acceptance

Keep all [legacy shapes](07-protocol.md) unchanged. Use separate tags `trame.web-request/1` and `trame.web-verdict/1`. Reuse strict transport limits and Artifact references. Use the [closed browser schema](../interfaces/web.schema.json) and [chapter 14](14-web-format.md) for byte encodings, worked traces and positive and negative vectors. Require these fields in the request.

| Fields | Binding |
|---|---|
| format, profile, objective, history, contract, review | Exactly one W1 or W2 identity. Reuse objective authority and alignment rules. Mark public fixtures ineligible. |
| source, stages, maps, model, tools, evidence | Bind every stage in order, device assumptions, semantic models, replay, independent proofs and all tools. |
| bundle, environment, policy | W1 binds the exact module, ABI and input domain. W2 binds an ordered file inventory, adapter, origin, deployment settings, feature policy and capability grants. |

The verdict binds its tag, request identity, profile, checker, reconstructed stage results, exact bundle identity, tested engines, approved scope, unresolved obligations, diagnostic witnesses and eligibility. Reject a mismatch before publication. A positive module verdict is never also a W2 verdict. Require the complete host proof for W2.

For W2 generate a static local package with a declared entry HTML file, CSS, JS adapter, Wasm and assets. Embedded payloads are allowed when independently recoverable and bound to the exact containing file. Bind each normalized relative path, byte length, digest, media type and loading policy. Reject aliases, traversal, omitted files, uncontrolled redirects, stale caches and transformations after checking. Require exact served bytes under the named configuration. Loading external Wasm must use the declared origin and media type. For local single-file evaluation use an embedded module when allowed. Enforce the governing script and WebAssembly policies. A blocked load is a specified failure or an unsupported environment.

In the planned interface `tramec build OBJECTIVE --target web --out DIR` selects W2. Supply `--source APP` to fix an existing application. `--target web-um16` requests W1 only. A successful build yields a local sealed subject, evidence and a replay command. No deployment follows. Preserve independent review and negative tests A55–A68 from the [acceptance suite](../acceptance.json). Include these profiles in the final support matrix. Report startup, bytes transferred, input-to-commit latency, memory, frame times and energy with measurement scope. Keep unmeasured quantities unknown.

## Platform references

The rules above specify Trame's own subset. The [WebAssembly web embedding](https://webassembly.org/docs/web/) and [JavaScript API guide](https://developer.mozilla.org/en-US/docs/WebAssembly/Guides/Using_the_JavaScript_API) describe the host interface. The [DOM element API](https://developer.mozilla.org/en-US/docs/Web/API/Document/createElement) and [Canvas API](https://developer.mozilla.org/en-US/docs/Web/API/Canvas_API) are background for the generated bindings. These links are optional for the included offline tests. Pin exact external standards and host models for each production profile.
