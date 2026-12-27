# Layout, keyboard focus and activation

These two [selectable](../SELECTION.md) modules need no device, window, runtime or global state. They compute geometry and event decisions; they cannot create a widget, send input or grant a permission. The only memory reads are the stops examined by `focus_step`. There are no stores or imports.

Use unsigned, application-defined integer coordinates and sizes (u64). A status is u16. A host should normalize its input, serialize events for each live identity, and apply successful results exactly once before invoking any callback. This is not a GUI, accessibility backend or platform event specification.

## [Layout](geometry.trame)

Run independently for each axis. A nonzero status clears both returned numbers. All operations take constant work and use no floating point.

| Call | Result |
|---|---|
| `layout_inset(extent,before,after)` | (0,before,extent−before−after); 2 if the margins do not fit, even when their sum would overflow. |
| `layout_axis(minimum,maximum,preferred,mode:u8)` | (0,start,size) relative to a span of length maximum. Clamp the preferred length to [minimum,maximum]. Mode 0 aligns to the start, 1 centers with odd slack left on the far side, 2 aligns to the end and 3 fills maximum. Status 3 for minimum > maximum or mode > 3. |
| `layout_share(extent,total,prior,weight)` | (0,start,size) for a weighted child. Status 3 for zero total or prior+weight > total, calculated without wrap. Zero weight and zero extent are legal. |
| `layout_contains(x,y,width,height,px,py)` | One bool. Test a point in the half-open box. Empty dimensions never hit. An end beyond u64 does not wrap around to cover small coordinates. |

For a share, set **boundary(k) = floor(extent × k / total)**. The child spans [boundary(prior),boundary(prior+weight)). Both products fit u128 and the quotients fit u64. Adjacent children share one boundary; a complete partition goes from 0 to extent with no holes or overlaps. A positive weight can still receive zero space. Pass the same total and cumulative weights, not a repeatedly rounded remainder.

Example: inset 19 by 3 and 2, leaving 14 at offset 3. Weights 2 and 3 with total 5 produce local ranges [0,5) and [5,14), hence [3,8) and [8,17). Point 8 belongs to the second child. Apply transforms and clipping separately, checking any additions in the caller.

## [Navigation](navigation.trame)

`focus_step(flags:ptr,n,current,scope:u8,backward:bool,wrap:bool) → status,index`

Use an array of n bytes in logical order. Bit 0 marks eligibility for Tab traversal, bit 1 for movement within a group. Set the bits according to the host's current visibility, enabled state and accessibility policy; the other bits are ignored. One group can have a single Tab stop and several internal destinations. Navigation does not select or activate an item.

* Scope 0 searches bit 0; scope 1 searches bit 1. Scope > 1 or current > n gives (3,n) before any read.
* Current n means no focus. Search the entire list once from the first or last item. Otherwise start strictly after current, or before it when moving backward.
* Stop at the boundary unless wrap is true. When wrapping, visit at most n positions and consider the old focus last. A sole eligible stop can keep focus. Return (0,index) on the first hit or (1,n) if there is none. For ordinary Tab movement let the host handle leaving a group instead of trapping focus by wrapping.
* Grant read access through the first hit or to every examined byte on a miss. Empty input and outward movement from an edge without wrapping touch nothing. At most n byte reads, no scratch. A missing grant is a memory fault, not a miss.

`activation_step(state:u8,owner,seen,seq,event:u8,pointer,inside:bool) → status,nextState:u8,nextOwner,nextSeen,invoke:bool`

Start idle (0,0,0) with strictly increasing nonzero event numbers. The middle state 1 captures one u64 pointer ID, including zero. State 2 is terminal. Inside is the host's hit decision for this event.

| Event | Decision on a live control |
|---|---|
| 0 Press | Capture on an inside press while idle. Extra presses cannot replace the owner. |
| 1 Release | Only the captured pointer releases the hold. Invoke once precisely on that release **inside**. |
| 2 Cancel | Release a matching hold without invoking. |
| 3 Retire | Enter state 2 and clear any hold, independent of the pointer. No invocation. |

Every accepted event returns 0 and consumes seq, even an unmatched release. On leaving a hold the owner becomes zero. Refuse, in order: invalid state/event or nonzero owner outside a hold (3), a retired control (1), seq ≤ seen (4). A refusal preserves the entire input state and cannot invoke. Sequence numbers must not wrap. Start a new lifetime only with a distinct identity isolated from old events. The operation does not allocate or free host resources or arbitrate races.

[Native layout caller](../../bootstrap/verify/cases/geometry.trame) · [Native navigation caller](../../bootstrap/verify/cases/navigation.trame). Both are non-visual contracts. Visual review stays manual.

**Comparisons.** [Python tkinter](https://docs.python.org/3/library/tkinter.html) binds an actual toolkit. Here the host remains responsible for all effects. [Flutter constraints](https://api.flutter.dev/flutter/rendering/BoxConstraints-class.html) motivate separate size bounds; this integer profile has no infinite sizes. See [WAI's keyboard guidance](https://www.w3.org/WAI/ARIA/apg/practices/keyboard-interface/) for separate Tab and intra-component movement and [Pointer Events](https://www.w3.org/TR/pointerevents3/#the-pointercancel-event) for cancellation. The four events above define a smaller policy, not a browser adapter.
