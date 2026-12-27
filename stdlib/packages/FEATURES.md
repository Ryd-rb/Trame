# Which features must enter this build?

Start from nothing. Pin each candidate and its provider for this particular build, assign each an index, then record **mandatory direct requirements only**. A feature can mean a procedure family, a format, a provider, its table or its notice. Include no optional dependency unless a chosen feature requires it. Evaluate a different program against its own roots and allowlist. There is no process-wide default.

[These four procedures](features.trame) apply to an existing [packed graph](../algorithms/DENSE.md), not a new package format. They do not read manifests, infer dependencies, choose between competing versions, install packages, create a grant or run code.

## Plan, explain, check, schedule

Use up to 64 bits. All numbers are u64 except status s:u16. The graph at p consists of n initialized, aligned u64 rows. Bit j of row i means **i needs j**, including a self-loop if specified. q is a separate graph of exclusions in the same representation. Every call is read-only. Inputs can overlap.

| Procedure | Result and rule |
|---|---|
| `feature_plan(p,n,roots,allow)` | (s,selected,denied). Select the roots and all requirements, direct and indirect. Return every selected feature absent from allow in denied. If any are denied, **stop**: s=1 and both masks are diagnostic. Otherwise s=0. No narrower substitute. |
| `feature_why(p,n,roots,target)` | (s,hops,parents). On success, hops is the shortest distance from any root to target **index**, and parents is the set of all possible next-to-last vertices on those shortest paths. A root gives (0,0,0). An unreachable target gives (1,0,0). |
| `feature_conflict(q,n,selected)` | (s,source,target). In q, i→j means i excludes j. If both endpoints are selected, return status 1 and the lexicographically first such pair of indices. A one-way rule suffices. A selected self-exclusion is a conflict. With no conflict return (0,n,n). |
| `feature_ready(p,n,selected,done)` | (s,ready,waiting). Both selected and done must contain all requirements of their members, else (4,0,0). Among selected but unfinished vertices, ready has those with all prerequisites done; waiting has the rest. If waiting is nonempty but ready is empty, the order is blocked: (1,0,waiting). Otherwise s=0. Completion gives (0,0,0). |

**Before access** return (3,0,0) for n > 64, any mask with a bit outside n vertices, target ≥ n or done not contained in selected. Then validate **every row**, even for an unused feature. A bit outside n gives (3,0,0). Missing read rights are faults, never a successful check or an empty row.

Run planning and conflict checks before scheduling. Start done at zero. Add only **successfully completed** members of the last ready set and repeat. The function can check closure, not history. Being ready is about dependency order, not permission to mutate a shared resource concurrently.

## An example with two ways to the same dependency

The [native caller](../../bootstrap/verify/cases/features.trame) uses seven features. Feature 0 needs 1 and 2. Both 1 and 2 need 3. Feature 4 needs 2. Features 5 and 6 require each other. In index order the rows are **6, 8, 8, 0, 4, 64, 32**.

* Request bit 0 (mask 1), allowing only 0, 1 and 2 (mask 7). The plan returns (1,15,8). Feature 3 cannot be dropped. Asking why returns (0,2,6): two shortest routes, via either 1 or 2. To show one chain, choose a parent and repeat until hops is zero. Do not silently add bit 3 to the approved set.
* With approval for all four, the ready masks from an empty done set are 8, 6, 1 if each wave succeeds. Unrelated features 5 and 6 neither enter the plan nor block it. Request them and the build can stall, even though their required set is well-defined.
* A separate request for 4 selects mask 28. If 1 excludes 4 then each plan alone can pass, but combining them gives 31 and a conflict (1,1,4). Keep independent products independent.

## Cost and minimality

After input validation each operation examines a row at most once more. The closure traversal adds only requirements of already selected features, so every addition belongs to **every** solution. At termination all their outgoing edges have been considered. The result is closed and therefore the least solution. To explain a choice, expand whole frontiers of equal distance, retaining all direct predecessors in the first frontier that reaches the target. An earlier frontier would have given a shorter path. Exclude all visited vertices before the next frontier. Each nonempty layer consumes at least one new vertex.

Conflict search visits selected indices in ascending order and takes the lowest selected neighbor at the first violating row. Readiness tests each member's requirements against both masks. In a finite nonempty remainder with no ready member, following unfinished requirements must revisit a vertex. The waiting set can also include vertices **outside** the cycle.

Each call uses O(n) word operations with a fixed 64-bit bound and constant local storage. [Select](../SELECTION.md) only what is needed, supplying [dense](../algorithms/dense.trame) first. No table constructor, scheduler thread or filesystem enters this projection. [Independent controls](../../bootstrap/recovery/trame/library_features_controls.trame); `library_cases library-features-work stdlib` reports example source ticks, not native timings.

## Where the boundary differs

[Cargo features](https://doc.rust-lang.org/cargo/reference/features.html#feature-unification) can unify requests for the same dependency. [Python extras](https://packaging.python.org/en/latest/specifications/dependency-specifiers/#extras) add requirements to a distribution. [CMake link interfaces](https://cmake.org/cmake/help/latest/command/target_link_libraries.html) let a C++ project decide which requirements propagate. Those are ecosystem policies, not interchangeable language rules. Here the caller supplies the graph for **one** product after resolving identities and policies. Verify the actual [provider list](../PROVIDERS.md), selected source, approvals and final binary separately. No graph can detect a dependency the author forgot to declare.
