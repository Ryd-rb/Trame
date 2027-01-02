# P01 — Win64 ownership and ancestry

Audited main at `3d14c7dc574a68ad9e85e79769bc6f6264e507c8`.
This is an inventory, not acceptance. Draft identifiers, index observations
and detailed handoff stay local. The existing `self-host/compiler-01`
reservation belongs to `astra-lead` and is development-only. P01 owns only
this record; it neither grants emitter/checker ownership nor transfers work.

| Idea | Main and local evidence | Disposition |
|---|---|---|
| Compact PE: disp8, 512-byte file alignment, closed-root function omission | Not landed as a batch. The standalone draft is an ancestor of the later compact/guarded integration; focused byte accounting and omitted-site edits are in that integration, not in audited main. | Hold under compiler-01. Use the integrated lineage as the comparison input, not a second standalone implementation. |
| Staged checked arithmetic and short tuple moves | `e0e0bcb2` and `b54c1bac` are on main. Older staged/tuple work overlaps; several linked checkouts with ancestor tips still have staged edits. | Landed for the checked widths and short tuples only. Hold outstanding indexes for owner reconciliation; an ancestor tip does not establish that its index is a duplicate. Larger moves and slot reuse are separate, still unverified. |
| Checked bounds, alignment, initialization, frames, fuel, and spans | Main has sparse allocation and lazy mark reset, not the combined guarded span implementation. The older producer and recovery drafts were reconciled in a separate integration; later revisions add checked stream/vector paths and register spans. | Hold under compiler-01. Do not merge overlapping producer/checker drafts or infer ownership from a Git author. |
| Counted/guarded loops and data-dependent exits | Earlier cross-toolchain schedule controls (`2bc6a0cb`) are on main; this does not land the later native lowering. The unmerged lineage advances from stream/vector work to strided fills, then guarded record probes and word search. | Hold under compiler-01. Strided-fill evidence is development-only with incomplete campaign; probe/search needs independent review and replay on the selected final base. Other structures listed by the index are not cleared by these examples. |
| Scalar compares, immediates, forwarding, rotates, branch/address fusion and division | Operand-width compares (`e4f4fd50`) and small checked literal forms (`5ce872d0`) landed. The distinct forwarding, rotate, compare-to-branch/address and wide-division drafts are unmerged or in dirty indexes. Standalone scale-by-power-of-two via shift is a retained negative: the candidate-first split lost in both trials, with larger code. | Do not redo landed forms or revive that shift trial as a win. Hold the remaining scalar drafts for compiler-01/lead reconciliation; fall-through, narrow divide, live slots, leaf frames and selective imports are not pre-cleared. |

**Pins and gates.** Reconcile each chosen delta against current `compiler.trc`
and its ordered sources. Compact layout affects the PE emitter/reader,
closure/site maps, `tools/build-delta.trame`, `tools/focus.trame`, and protected
client/view accounting. Staging and scalar changes affect `work/lower.trame`,
`work/transfer.trame`, native size/fixups and independent decoding. Span and
loop changes also affect `work/summary.trame`/`patterns.trame`, native body,
fast/loop/ring reconstruction, original-source vectors, and applicable
proof/tool bindings. Re-pin generated and embedded consumers, not only
the top-level manifest. Confirm checker ownership separately.

The compiler-01 compact checkpoint reports focused/project checks and
eleven-member recovery and controls for its own pin; final Install and
Recheck remained pending there. Subsequent local evidence does not clear
the gate for a new integration. Require original-bound replay, mutation
refusals, C0–C3 and all affected installed members; check fault priority,
fuel, trace, aliases, initialization, boundary/tail and fallback behavior.
Only then compare fresh changing inputs in both orders with reuse off,
against both controls. No runtime, parity, or release claim follows here.

**Recheck.** On the audited revision, use `git merge-base --is-ancestor`
and `git rev-list --left-right --count` for ancestry, the versioned
`OPTIMIZATIONS.md` and compiler-01 claim for scope, and read-only
`git worktree list --porcelain` / `git status --porcelain=v1 -uall` for live
index state. Use the local handoff for exact unpublished pins. Ask the lead
to assign each held batch before any transfer. No build, test binary, or
benchmark was run for this documentation change.
