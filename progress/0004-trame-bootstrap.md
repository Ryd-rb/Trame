# Decision 0004. Write the compiler and library in Trame

On 2026-12-22 the owner selected a Trame compiler written in Trame, with temporary Rust bootstrapping and independent checks. The same instruction extends to a broad standard library written directly in Trame and explicit access to hardware capabilities. These are additions to the compact successor. All safety, review and release obligations still apply.

## Bootstrap

Start M5 development early under the provisional reservations for self-host and bootstrap-audit. The first entry reads raw compact UM16 text, validates it and emits exact UM16 bytes inside an ordinary UM-S program. Only a bounded, typed bootstrap machine may supply buffers, invoke the program and collect its result. Keep the existing Rust encoder as an independent comparison for this step. Keep the checker process separate from both producers. No delegated host parser, hidden native accelerator or host-supplied opcodes count as Trame implementation.

Compare both acceptance and rejection on immutable inputs. Check translation correspondence independently, retain the first difference and distinguish scope exhaustion from a program error. Checking an encoder, reproducing compiler generations, proving a compiler and retiring the bootstrap have separate evidence requirements. M1 can still use its pinned bootstrap while the successor matures. The ordinary task dependencies and gates remain in force.

## Library and devices

Common integration sources live under `stdlib/`. Use the same compact `!s1` grammar and typed semantics as user programs. Prefer explicit caller-owned storage, capacities, bounded cursors and precise error returns. Test harnesses may use the host to make comparisons. Clients must bind declarations and their contracts explicitly. No ambient file, network, memory, process, clock or device authority comes from a library name.

Expose hardware through typed device imports, explicit direction, widths, access grants, effects, completion and visibility. Keep modeled execution, actual measured execution and unsupported profiles distinct. A timeout does not recover an outstanding device loan. Physical access needs the relevant authorized host and device model. No permission to reconfigure a machine, publish or accept work follows from this decision.
