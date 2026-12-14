# M2-T04a — Per-window proportion contract

- **Status:** contract implementation complete in M2-T04a; no concrete layout algorithm is specified or implemented by this document.
- **Target branch:** `development`.
- **Parent baseline:** `91e601d1af1a739471ba1e94b9669b61f424a7d3`.
- **Related requirements:** M2-T01 CAP-05; DEC-03; DEC-04; DEC-06; DEC-07.

## 1. Accepted product/architecture decision

In addition to the master-to-slave region ratio, the layout contract must preserve independent proportions for individual windows inside each region.

The proportions are associated with stable `WindowId` identity, not list position. The master and slave regions have independent preference maps:

- master-area proportions: `WindowId → Ratio`;
- slave-area proportions: `WindowId → Ratio`.

This preserves a window's saved proportion through reorder and swap operations. Moving a window between master and slave roles does not move or overwrite its saved value in the other region's map. The map for the role it enters is consulted; if no value exists there, the default is used.

## 2. Intended contract changes

### Model preferences

Add the two maps to each preference scope that currently carries master/slave layout settings:

- `WorkspacePreferences`;
- `MonitorPreferences`;
- `ProfilePreferences`.

Use an ordered map keyed by `WindowId` with `Ratio` values. The map is a preference store, not a list of current placements. Entries for windows not present in the current request remain dormant and must not cause request validation to fail.

### Layout configuration

Extend `MasterStackConfig` with the resolved master and slave proportion maps. Keep `master_ratio` separate: it continues to represent the split between the master and slave regions.

All four directional layouts consume the same configuration contract. Maximized and fullscreen do not consume master/slave proportions.

### Preference precedence

Resolve values independently per `WindowId`, using the established scope precedence:

1. workspace;
2. monitor;
3. active profile;
4. built-in default.

A higher-precedence map overrides only matching IDs; it must not erase unrelated entries inherited from a lower-precedence scope.

### Defaults and role changes

- Missing per-window values use a uniform default weight within the applicable region.
- A saved value remains associated with its `WindowId` after reorder or swap.
- The master and slave maps remain independent when a window changes role.
- A window temporarily placed in an overflow stack retains its saved slave preference; the geometry of the cyclically assigned overflow slot takes precedence while it is overflowed. Its saved preference can apply again if it returns to an individually visible slot.

## 3. Proportion semantics for algorithm implementation

Per-window `Ratio` values are relative weights, not absolute percentages and not positional indices. The algorithm normalizes the weights of the windows occupying distinct visible slots in each region to the available intra-region axis.

The default is equal weight for every visible slot. Explicit weights affect only the region in which the corresponding window is currently placed.

The algorithm implementation must:
- use deterministic integer arithmetic;
- use a documented remainder-allocation rule so the sum of allocated pixels equals the available axis exactly;
- use checked arithmetic for rational normalization and pixel multiplication;
- return an explicit layout error if an intermediate calculation cannot be represented safely;
- never silently clamp, drop a window, or violate geometry constraints;
- preserve deterministic tie-breaking by `WindowId`.

The precise helper implementation and error taxonomy belong to the algorithm PR, but the behavioral requirements above are normative.

## 4. Invariants and compatibility

1. `master_ratio` remains the ratio between the two regions; per-window maps do not replace it.
2. Master and slave proportion maps are independent.
3. Window identity, not logical order, is the persistence key.
4. Reorder and swap operations must not rewrite either map.
5. Preference resolution is per key and follows workspace → monitor → active profile.
6. Stale preference entries are retained but ignored when their window is not part of the current request.
7. Overflow windows share the geometry of their cyclically assigned visible slave slot; each affected slot has its own overflow group. Saved proportions are retained but do not change shared overflow geometry.
8. Maximized uses the work area inset by `outer_gap` and does not consume master/slave proportions; fullscreen uses exact `screen_bounds` without gaps. Both retain explicit deterministic stacking contracts.
9. Core remains backend- and runtime-independent.
10. No new dependency is required by this contract.

## 5. Required verification

The contract implementation PR must include tests proving:

- defaults are empty maps and preserve existing behavior;
- workspace values override monitor/profile values for the same ID;
- monitor values override profile values for the same ID;
- lower-precedence entries for other IDs remain available;
- master and slave maps never bleed into each other;
- reorder and swap preserve values keyed by `WindowId`;
- stale IDs do not invalidate a request;
- identical normalized inputs produce identical resolved configuration;
- no new dependency or desktop/runtime coupling is introduced.

M2-T04b, the subsequent algorithm PR, must add table-driven tests for uniform and non-uniform weights, uneven pixel division, zero/one/many visible slots, overflow, tiny areas, extreme rational values, checked-arithmetic failure, and exact pixel conservation.

## 6. Implementation sequence and gate

1. Implement the model preference fields and the `MasterStackConfig` fields.
2. Extend the Core request factory to merge per-ID maps using the established precedence.
3. Add model/Core/Layouts tests for the invariants above.
4. Run formatting, tests, Clippy, Debug/Release builds and the repository CI matrix.
5. Perform a semantic review of the diff and verify no unrelated files or dependencies changed.
6. Only after M2-T04a is merged and its post-merge CI passes, implement the six concrete Cortile behaviors in M2-T04b.

This document does not authorize or claim implementation of the six algorithms. The six required behaviors remain: `vertical-left`, `vertical-right`, `horizontal-top`, `horizontal-bottom`, `maximized`, and `fullscreen`.
