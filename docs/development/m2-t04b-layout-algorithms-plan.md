# M2-T04b — Six required Cortile-compatible layout behaviors

- **Status:** complete on `development` through PR #39.
- **Target integration branch:** `development`.
- **Implementation branch:** `feature/m2-t04b-layout-algorithms` (created from the approved `development` baseline after explicit implementation authorization).
- **Prerequisites:** M2-T01 through M2-T04a accepted and integrated on `development`.
- **Functional authority:** approved option A and `docs/development/m2-t01-functional-matrix.md`.
- **Proportion contract:** `docs/development/m2-t04-window-proportion-contract.md`.
- **Cortile reference revision:** `96a0eddbaf37706a7ed64ffdf93cfc675e144730`.

## 1. Objective and binding requirements

Implement the six required v1 layout behaviors as pure, deterministic Rust calculations behind the existing `LayoutAlgorithm` contract:

1. `vertical-left`
2. `vertical-right`
3. `horizontal-top`
4. `horizontal-bottom`
5. `maximized`
6. `fullscreen`

The four directional layouts must share one master/slave geometry implementation parameterized by orientation. Maximized and fullscreen remain distinct behaviors with different bounds and stacking semantics.

The accepted per-window proportion contract is normative:
- `master_ratio` divides the master and slave regions.
- `master_proportions` and `slave_proportions` are independent per-`WindowId` relative weights.
- Missing weights use uniform distribution.
- Pixel allocation is deterministic and conserves the available axis exactly.
- Overflow windows retain their stored slave preferences and are assigned cyclically to visible slave slots. Each affected slot has a separate overflow stacking group containing its primary window and all overflow members assigned to it; all members share that slot's geometry.
- Stale preference IDs are ignored for the current calculation, not deleted.
- `dwindle` is not part of this task and cannot replace any of the six required behaviors.

## 2. Scope

### Included
- Pure geometry algorithms in `ktile-layouts`.
- Canonical registration of the six built-in algorithms through `ktile-core`, if required to make the built-ins directly usable.
- Deterministic ordering, stacking metadata and validation.
- Explicit error behavior for invalid inputs, impossible geometry, unsatisfied constraints and checked-arithmetic failures.
- Unit, table-driven, contract and Core integration tests.
- Documentation reconciliation for the task and milestone status.

### Excluded
- X11/EWMH, XRandR and Cinnamon/Muffin integration (M3).
- Window movement/resizing or any real display-server I/O.
- Daemon, event loop, Tokio, D-Bus and IPC (M4).
- GTK4/Libadwaita, tray, CLI, packaging, releases and active plugins.
- Wayland support.
- Sticky-window cross-workspace policy (F-02); it remains assigned to M2-T05.
- `dwindle` and other additional layouts.

No new crate or dependency is planned. Any demonstrated need for one must be separately justified and reviewed before introduction.

## 3. Proposed implementation architecture

### 3.1 Directional master/slave family

Use one internal algorithm implementation configured by `MasterStackOrientation`. Orientation changes which axis divides the master/slave regions and which side contains the master; it must not fork the calculation rules.

The algorithm must:
1. Validate and inset the supplied work area using the configured outer gap.
2. Divide the remaining primary axis using `master_ratio`.
3. Allocate the secondary axis independently within the master and slave regions using their per-window weights.
4. Apply inner gaps without producing zero-sized or out-of-bounds placements.
5. Assign logical order from the request without rewriting it.
6. Assign slave overflow cyclically by slave index modulo `slave_capacity`. For every slot receiving overflow, create one distinct `Overflow` group containing the visible primary window and all overflow windows assigned to that slot; every member shares the slot geometry. The primary window must remain in front of its overflow members. Group IDs must be unique and deterministic within the result.
7. Emit deterministic Z-order independently of logical-order storage. Increasing `z_order` means further in front; use `WindowId` as a stable tie-breaker. Within an overflow group, the primary slot window is always in front; overflow members are ordered by `(logical_order, WindowId)`. For Maximized and Fullscreen, order Z by `(logical_order, WindowId)`, with the greatest value in front.
8. Return an explicit error whenever the requested geometry cannot be represented or validated.

The exact allocation helper, remainder distribution rule and internal data structures are implementation details, but must satisfy the invariants in Sections 4 and 5.

### 3.2 Maximized

- Every requested window receives the same rectangle produced by insetting `work_area` by the resolved `outer_gap` on all four sides.
- `Maximized` must receive a typed configuration containing `outer_gap`; the Core factory passes the resolved workspace → monitor → active profile → built-in value. The existing default remains zero.
- No `inner_gap`, master/slave capacity or per-window proportion is applied.
- For multiple windows, intentional overlap is represented by one `Maximized` stacking group.
- Z-order is deterministic and consistent with the documented stacking direction.
- The algorithm does not apply master/slave capacities or proportions.

### 3.3 Fullscreen

- Every requested window receives exactly `screen_bounds`, not `work_area`.
- Neither `outer_gap` nor `inner_gap` is applied.
- For multiple windows, intentional overlap is represented by one `Fullscreen` stacking group.
- Z-order is deterministic and consistent with the documented stacking direction.
- The algorithm does not apply master/slave capacities or proportions.

### 3.4 Built-in registry integration

Provide one canonical way for a caller to register or obtain all six built-ins. It must:
- use the exact six public layout identifiers;
- reject duplicate registration through existing registry semantics;
- avoid hidden global mutable state;
- keep algorithm objects immutable and thread-safe as required by the existing trait;
- remain independent of backend, runtime and GUI crates.

Do not change dispatcher policy or unrelated command behavior.

## 4. Geometry and arithmetic invariants

The implementation and tests must establish:

1. Every eligible input ID appears in exactly one placement.
2. No unexpected ID or duplicate placement is emitted.
3. Logical order is preserved.
4. Every rectangle has positive dimensions and is contained by the required bounds.
5. Gaps and margins are applied exactly once and never cause unsigned underflow or signed overflow.
6. The sum of allocated segment lengths plus the applicable gaps equals the available axis exactly.
7. Weighted allocation is deterministic for the same normalized request.
8. Equal weights produce uniform allocation subject to the deterministic remainder rule.
9. Per-window weights are looked up by `WindowId`, never by vector position.
10. Overflow members share the prescribed slot and do not alter its geometry through their dormant individual weights.
11. All arithmetic that can overflow uses checked operations; failure is an explicit typed error.
12. Accidental overlaps are rejected; only the declared overflow, maximized and fullscreen groups may overlap.
13. Constraint violations are never silently clamped or ignored. An impossible request returns an explicit error, consistent with DEC-06.
14. Empty input returns a valid empty result if that is compatible with the existing result contract; this must be verified by tests rather than assumed.
15. Zero or one window, capacity boundaries and overflow boundaries have explicit, tested behavior.

## 5. Design gates identified by the read-only audit

These are required review points, not assertions that the current code already contains defects. The product-level choices for overflow, gap behavior and Z-order were accepted on 2026-12-14 and are normative for the implementation.

- **DG-01 — Z-order contract:** implement and validate the approved policy: increasing `z_order` means further in front; tie-break by `WindowId`; overflow slot primary always in front of overflow members; overflow members ordered by `(logical_order, WindowId)`; Maximized/Fullscreen ordered by `(logical_order, WindowId)`. `logical_order` remains unchanged and distinct from Z-order.
- **DG-02 — impossible constraints:** the interaction between exact maximized/fullscreen geometry and window size constraints must be explicit. If exact geometry cannot satisfy a window's constraints, return a documented error; do not silently bypass DEC-06.
- **DG-03 — arithmetic safety:** gap subtraction, ratio normalization, weighted pixel multiplication, coordinate conversion and remainder allocation must use checked arithmetic and have failure-path tests.
- **DG-04 — canonical registration:** the Core registry is injectable and currently has explicit registration semantics. The implementation must provide a discoverable canonical registration path for the six built-ins without adding global state or backend coupling.
- **DG-05 — empty and degenerate inputs:** behavior for zero windows, one window, zero usable axis, excessive capacities and tiny work areas must be explicit and consistent with Model/Layouts validators.

Any change to public Model/Layouts/Core contracts must be justified before implementation and included in the PR review. Do not silently widen scope.

## 6. Implementation sequence

| Step | Work | Expected evidence |
|---|---|---|
| T04b.1 | Reconfirm pinned Cortile behavior against the accepted T01 matrix and identify any ambiguity | Source-linked behavior notes; no new product assumptions |
| T04b.2 | Specify allocation, gap, overflow and Z-order rules against current types | Short design note or documented implementation decisions; table-driven examples |
| T04b.3 | Implement shared directional master/slave algorithm | Four orientation tests and full geometry invariant tests |
| T04b.4 | Implement maximized and fullscreen algorithms | Exact-bounds and stacking tests |
| T04b.5 | Add canonical built-in registration | Core registry integration tests for all six IDs |
| T04b.6 | Add boundary, constraint and failure tests; harden error paths | Deterministic table-driven tests and checked-arithmetic failure evidence |
| T04b.7 | Perform independent review and full verification | Final diff audit, dependency audit, CI matrix and semantic review |

## 7. Required test matrix

### Directional layouts
- all four orientations;
- empty, one-window and multiple-window requests;
- master capacity below, at and above the number of windows;
- slave capacity below, at and above the number of slave windows;
- exactly-full capacity and one or many overflow windows;
- default uniform weights and non-uniform master/slave weights;
- missing weights mixed with explicit weights;
- stable WindowId weights after logical reorder;
- odd/even available pixel counts and uneven weighted divisions;
- inner and outer gaps, including zero gaps; outer gap on all four sides for directional layouts and Maximized; no gaps for Fullscreen; inner gaps only between directional regions/slots;
- Maximized typed configuration and Core preference resolution for `outer_gap` at workspace → monitor → active profile → default precedence;
- outer gaps that exactly consume or exceed the available work area return an explicit error;
- minimal work areas and areas exhausted by gaps;
- extreme valid ratios and checked-arithmetic failure;
- minimum, maximum, increment and aspect-ratio constraints;
- deterministic placement and Z-order across repeated calculations;
- cyclic overflow with capacity 1, multiple overflow members per slot, and overflow distributed across every available slot;
- each overflow group has exact, disjoint membership, shared slot geometry, deterministic identity and primary-window foreground ordering.

### Maximized and fullscreen
- empty, one-window and multiple-window requests;
- work area deliberately different from screen bounds;
- exact rectangle equality for every placement against `work_area` inset by `outer_gap`;
- zero and non-zero `outer_gap`; impossible inset returns an explicit error;
- verify `inner_gap` and per-window master/slave proportions are ignored;
- correct stacking-group kind and complete membership;
- deterministic Z-order by `(logical_order, WindowId)`, with greatest value in front;
- impossible size constraints return explicit errors.

### Core integration
- all six identifiers resolve through the canonical built-in registration path;
- each layout can be selected and calculated through `CoreDispatcher`;
- all eligible windows update `DesiredWindowState`;
- observed/applied state remains untouched;
- a failed calculation publishes neither partial state nor partial events;
- no backend/runtime/GUI dependency is introduced.

## 8. Verification and acceptance gate

Run on the final PR head:
- `cargo fmt --all -- --check`;
- `cargo test --workspace --all-targets`;
- `cargo test --workspace --release --all-targets`;
- `cargo test --workspace --doc`;
- `cargo test --workspace --release --doc`;
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`;
- `cargo build --workspace`;
- `cargo build --workspace --release`;
- dependency-boundary audit;
- CI on Ubuntu 24.04, Debian Stable and Fedora;
- independent source/diff and semantic review.

M2-T04b is complete only when all six behaviors are implemented, all required tests pass, built-ins are usable through Core, CI is green on the final head, and no blocking finding remains. The post-merge CI and documentation reconciliation are also required before closing the task.

These checks do not prove compatibility with a real Cinnamon/Muffin session; that remains a later integration milestone.

## 9. Task boundaries and status

- M2-T04a is complete and integrated by PR #36. Its merge commit is `4acea5fee8343829ad0efd31a380cd8728d8e4f6`; post-merge CI run [49325988485](https://github.com/actions/runs/49325988485) passed on Ubuntu 24.04, Debian Stable and Fedora.
- M2-T04b was integrated by PR #39 (merge commit `c3c7dd01d0f92f903c4bad38602ba5a6ce711102`). Final-head CI run [50564806591](https://github.com/D3M-Sudo/ktile/actions/runs/50564806591) and post-merge CI run [50565128266](https://github.com/D3M-Sudo/ktile/actions/runs/50565128266) passed on Ubuntu 24.04, Debian Stable and Fedora. The post-merge run verifies the exact merge commit. All six built-ins, canonical Core registration, geometry validation and integration tests are accepted. F-02 remains assigned to M2-T05; no testing/main promotion is included.
- F-02 sticky-window cross-workspace semantics remains open and assigned to M2-T05.
- M2-T05 remains responsible for broader geometric hardening and sticky semantics.
- M2-T06 remains responsible for cumulative audit and milestone closure.
- The approved Ktile-specific overflow, gap and Z-order baseline is recorded in M2-T01 and this plan (2026-12-14).
- No changes to `testing` or `main` are part of this task.
