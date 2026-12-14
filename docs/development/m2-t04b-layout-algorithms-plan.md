# M2-T04b — Six required Cortile-compatible layout behaviors

- **Status:** planning approved; implementation not started.
- **Target integration branch:** `development`.
- **Implementation branch:** dedicated `feature/*` branch to be created only when implementation is authorized.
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
- Overflow windows retain their stored slave preferences but share the final visible slave slot.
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
6. Represent overflow according to the accepted Cortile-compatible policy: the final visible slave slot and all overflow members share its geometry and are represented in one explicit overflow stacking group.
7. Emit deterministic Z-order and stable tie-breaking, including for equal logical order.
8. Return an explicit error whenever the requested geometry cannot be represented or validated.

The exact allocation helper, remainder distribution rule and internal data structures are implementation details, but must satisfy the invariants in Sections 4 and 5.

### 3.2 Maximized

- Every requested window receives exactly the work-area rectangle.
- For multiple windows, intentional overlap is represented by one `Maximized` stacking group.
- Z-order is deterministic and consistent with the documented stacking direction.
- The algorithm does not apply master/slave capacities or proportions.

### 3.3 Fullscreen

- Every requested window receives exactly `screen_bounds`, not `work_area`.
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

These are required review points, not assertions that the current code already contains defects.

- **DG-01 — Z-order contract:** existing validation checks stacking-group membership and overlap semantics, but the algorithm PR must additionally specify and test the exact deterministic Z-order policy for overflow, maximized and fullscreen.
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
- inner and outer gaps, including zero gaps;
- minimal work areas and areas exhausted by gaps;
- extreme valid ratios and checked-arithmetic failure;
- minimum, maximum, increment and aspect-ratio constraints;
- deterministic placement and Z-order across repeated calculations.

### Maximized and fullscreen
- empty, one-window and multiple-window requests;
- work area deliberately different from screen bounds;
- exact rectangle equality for every placement;
- correct stacking-group kind and complete membership;
- deterministic Z-order;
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
- M2-T04b is planned; no algorithm implementation is included in this document.
- F-02 sticky-window cross-workspace semantics remains open and assigned to M2-T05.
- M2-T05 remains responsible for broader geometric hardening and sticky semantics.
- M2-T06 remains responsible for cumulative audit and milestone closure.
- No changes to `testing` or `main` are part of this task.
