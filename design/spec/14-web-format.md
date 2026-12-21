# 14. Web interchange and reactive source

This chapter fixes the first wire binding of [chapter 11](11-browser.md). The [web schema](../interfaces/web.schema.json) closes four record shapes. Apply the [strict byte transport](07-protocol.md) and the semantic checks below in addition to JSON Schema validation. All array orders are significant. Match identifiers exactly. The coordinator must bind approved dependencies and the checker must independently recover them. Shape validation cannot authorize a build.

## Source and execution

A W1 source is the existing UM16 Program. A W2 source is a `trame.web-app/1` manifest in a `.trame` file. It is the root of an immutable dependency graph and targets `web-app/1`. The [palette program](../examples/web/palette.trame) is a complete example of the small rules frontend. A second form links general [UM-S](03-systems.md) functions. Both have the same browser boundary.

| Field | Constraints and meaning |
|---|---|
| bounds | Positive maximum queue depth, pages, total bytes per mailbox and commands per batch. Maximum outstanding tickets may be zero. Compute addresses and sums in mathematical integers before narrowing. |
| nodes | Array index is the wire handle. Names are unique. A null parent denotes the owned root. Otherwise name an earlier group, list or item. Lists contain items. Only canvas accepts positive width and height, both required. Other dimensions are zero. |
| routes | A unique pair of source node and trigger links to an event identifier. Check the control supports the trigger. Fallible input requires a distinct bad event. For infallible routes bad is null. |
| capabilities | Array index is the port number. Resolve each named scope to an exact checked policy artifact under the run policy. No interpretation of a scope string grants authority. An absent grant takes the declared denial path. |
| logic | Choose a finite rule system or a module. Names for nodes, state and ports are distinct. Reserve arg. No extension fields. |
| lifecycle, observables, progress | Bind the policy below. Require all objective observables as well as mandatory machine observations. An omission never relaxes [coverage](05-coverage.md). |

Map input, button, output, status, canvas, group, list, item and check to a text input, native button, output element, polite live region, 2D canvas, labeled group, ordered list, list item and checkbox respectively. Give controls their declared accessible labels. Mount in declaration order. Use only owned handles and never pass through HTML strings. Bind focus and accessibility state in the semantic tree. Use the actual host's admitted order of delivered events. An activation is a semantic click, including keyboard activation, without a second synthetic click for the same action.

### Finite rules

Initial pairs define named state cells of type bool or u16. Reject a duplicate or mixed type. Event names dispatch to steps. For each admitted event and reachable state prove exactly one matching guard true. Evaluate guards and write expressions in the incoming state with the typed event payload named `arg`, absent on empty events. Distinct destinations receive their values simultaneously. Evaluate emit in the resulting state, then append view if redraw is true. Emit and view only read state and constants. Initialization emits view once after mounting. Commands execute in list order.

Expressions are fully typed JSON trees. Unsigned integers and booleans are literals. Bare identifiers read a cell or the event argument. An array starts with an operator.

| Form | Result |
|---|---|
| literal with one nonempty string | Literal scalar text |
| not, and, or | Boolean negation or binary Boolean operation with both operands evaluated |
| xor, addw, subw | Two u16 operands, bitwise XOR or arithmetic modulo 65536 |
| eq, lt | Equality of equal scalar types, or unsigned order on u16 |
| decimal, hex4 | Canonical decimal text or four uppercase hexadecimal digits of a u16 |
| rgb565 | A color with three bytes from the [W1 color law](11-browser.md). Conversion to text is exactly #RRGGBB. |

Each rule command is an ordered triple of operation, destination and expression. Use text on output or status, value on input, invalid on input, checked on check, focusIf on a focusable control, fill on canvas and copy on a scoped copy capability. Text and copy accept text or a color formatted as above. Value requires text. Invalid, checked and focusIf require bool. Invalid changes the accessible invalid flag. FocusIf moves focus only on true. Fill requires color and commits one solid rectangle covering the whole surface. Copy requests a fresh ticket holding an immutable copy. All services deliver explicit completion records, including denial.

The rule form admits commitHex4, inputU16, activate and toggle. Commit occurs on the declared change boundary. Accept exactly four ASCII hex digits, either case. InputU16 accepts canonical decimal in 0..65535. Neither accepts whitespace, signs or prefix parsing. A malformed edit takes bad with no payload and retains previously committed data unless the contract specifies another response. Activate has no payload. Toggle carries one bool. Completion supplies a u16 status. Other triggers and services require the module form.

Lower rules to a checked UM-S module. Pass state cells in declaration order, branch by event, select the unique guard, bind all writes to temporary values and commit in one logical transition. Materialize emitted commands in order. Relative to the expanded UM-S source, record every completed instruction, event and logical tick. Freeze that expansion and its refinement to the approved app contract before optimization. A claim requiring exact time must supply a checked tick relation. A wire record or a redraw does not imply a fixed number of UM-S steps.

### Module form

Bind the module Artifact and resolve each of init, step, view, complete and dispose to exactly one UM-S definition. Each uses the portable signature `(ptr,u32,ptr,u32) -> (u16,u32)` for input pointer and length, output pointer and capacity, status and used bytes. A static, bounded state region belongs exclusively to this instance. Prove valid initialized inputs, nonoverlapping output grants and that all returned bytes are initialized. Return all grants, retain no mailbox references and use explicit error contracts.

Call init once with the init record. Feed ordinary events into step. Feed a validated result into complete, which produces one normalized event for step after retiring its ticket. A completion event retains its validated record as payload. A successful init or step returns a u8 redraw flag followed by zero or more command records. Append the output of view on flag 1. View takes an empty input, emits only display commands and preserves state. Dispose takes the dispose record and emits only release effects. For a failed call apply its declared error state relation and status. Cap the combined output size. The dispatcher removes internal flags before replying to the adapter.

## Physical contract web-mailbox/1

Export only memory and dispatcher `dispatch(i32,i32,i32,i32) -> (i32,i32,i32,i32)` as in chapter 11. Use a single private, nonshared memory with fixed minimum and maximum of bounds.pages times 65536 bytes. Reserve [0,input) for the input mailbox, then [input,input+output) for output, using the byte bounds above. Place aligned statics and stack in the remainder. Forbid memory growth, imports, raw callbacks and host access outside explicitly transferred regions. Use W1 scalar instructions plus checked i32 memory loads and stores of 1, 2 or 4 bytes, structured if/else, loops justified by UM-S invariants and internal direct calls. Permit additional typed functions and locals for this purpose. Bind exact section, opcode, layout and effect inventories. Unsupported source operations require proven lowering into this subset or an unresolved verdict.

The four input words carry event tag, zero, total record size and sequence. The adapter verifies the instance and generation before dispatch. The first dispatch uses sequence 1. Increment modulo 2^32 only after the prior synchronous reply is consumed. Never identify an asynchronous completion by sequence alone. The dispatcher returns status, output base, total output length and the same sequence. Status 0 commits, 1 indicates specified input rejection, 2 indicates a controlled fatal error. Nonzero status returns zero bytes. Preserve state on 1, signal rejection to the host and use the specified failure path on 2. Treat a malformed ABI reply as fatal. Application-level malformed text follows a declared bad route through an ordinary successful dispatch.

Every record starts with tag and payload length as little-endian u32 values. Payload length excludes this eight-byte header. All integers are unsigned little-endian. Input contains exactly one record matching the argument tag. Output contains consecutive complete records, possibly none. Reject unknown tags, trailing bytes, noncanonical booleans, arithmetic wrap, length disagreement or an invalid destination before application. Copy output out of Wasm before applying any effects. Distinguish input and output tag spaces.

| Input tag | Payload |
|---|---|
| 1, 2, 3, 4 | Init, suspend, resume and dispose respectively. Empty. |
| 256 + 2i | Successful event of route i. A decoded u16, no payload for activation, or one byte 0 or 1 for toggle. |
| 257 + 2i | Bad event of route i when defined. Empty. |
| 65536 + j | Result for capability j. Nonzero u32 ticket followed by u16 status. A successful fetch additionally carries its scoped bytes. |

Limit routes to 32,640 and capabilities to 65,535. Module text, key, submit and composition events carry raw scalar UTF-8 bytes for the committed string, key name, submitted value or composition text. Use a separate route per declared input phase. Resize and pointer carry two u32 values for width and height or in-surface integer x and y under the declared viewport mapping. Focus carries a Boolean byte. Reject invalid payloads via the specified bad transition. Unsupported normalization is unresolved. Result statuses 0 through 5 mean success, denied, failed, canceled, timeout and quota respectively.

| Output tag | Payload after the first u32 destination handle |
|---|---|
| 1, 2 | Text or value as exact UTF-8 bytes |
| 3, 5, 6 | Invalid, focusIf or checked as one Boolean byte |
| 4 | Fill with three bytes, red then green then blue |
| 7, 8, 9, 10 | Copy, download, fetch or store. The handle is the capability index. Follow by a fresh nonzero u32 ticket and the scoped request bytes. |
| 11 | Revoke the named capability, with no extra bytes |

Bind request bytes to the grant. Copy carries UTF-8 text. Download carries a PNG for a fixed declared filename. Fetch has empty bytes for a single declared endpoint and operation. Store carries a value for a fixed declared key. More complex commands and dynamic control trees require a checked extension of this binding. No unrestricted host fallback is available.

The adapter allocates a unique instance identity. Host callback closures bind instance, generation, capability and ticket. Consume each pending ticket once. A generation change requires proven quiescence of all previous operations or a disjoint host namespace with stale completions suppressed. Before reusing any wire ticket that could still collide, invalidate the old generation safely. The finite ticket implementation needs proof that progress survives turnover.

## Lifecycle, evidence and publication

Serialize admitted events in FIFO order. Reject a new user event on overflow with a visible host response. Reserve an independent completion slot per outstanding ticket. Merge admitted events by arrival order. Process suspension, resume and disposal at dispatcher boundaries with control capacity independent of data slots. While suspended admit permitted events but defer delivery. Drain after resume. Disposal revokes outstanding grants, detaches listeners, cancels remaining requests as contracted and unmounts the root. Reject or suppress stale callbacks before state access. The last visible snapshot in the fixture is retained only as a test observation.

On fatal failure stop dispatch, contain any partial command prefix, report a visible failure and perform the checked cleanup path. Under fair active scheduling and eventual completion or timeout, every admitted item must complete or receive its specified cancellation. Include eventual resumption as an explicit assumption if progress depends on it. Prove prefix safety, absence of deadlock, liveness and every feasible outcome under [chapter 05](05-coverage.md). The fixture's finite trace supplies no such proof.

Apply the following envelope checks in addition to the closed schema.

1. Request profile, source format, contract, model, tools, environment, policy and bundle must agree. Apply chapter 07 history, authentication, review and evidence roles. Resolve maps as an ordered list of refinement proof references for each consecutive applicable computation stage. Require source to equal the first stage subject. Only circuit and faults can carry a checked exclusion. An undeclared requirement cannot disappear through exclusion.
2. Resolve bundle to `trame.web-bundle/1`. Require unique normalized relative paths sorted by ASCII bytes, exact media types, immutable bytes, entry membership, complete embedded assets and an approved loader policy. W1 has one application/wasm file equal to its binary subject. W2 binds its binary subject to the bundle Artifact and checks every member, deployment condition and generated adapter against the declared host model.
3. Require a web verdict referencing exactly the request, profile, bundle and tools.checker. Each report binds the stage's actual inventory, hits, witnesses, proved classes and exclusions. Diagnostic input is a witness Artifact or null. For eligibility require all seven ordered dispositions checked or justified as excluded, complete proof and review, no open items or diagnostics and released equal to bundle. W2 needs qualifying logs from at least two independent browser engines under pinned conditions. A failing or unresolved verdict has released null. Require exact authority and atomic publication as in chapter 07. No public sample is eligible.

Run `node tools/test-web.mjs` from the design directory. It checks representative shapes, the [mailbox vectors](../examples/web/mailbox.json) and the [palette trace](../examples/web/trace.json). The trace groups dispatch, internal queue work and observable effects by external stimulus. It includes a denied operation, suspension, a stale callback and teardown. It does not replace tests of the exact generated adapter, cross-engine runs, full input grammar or proof replay.
