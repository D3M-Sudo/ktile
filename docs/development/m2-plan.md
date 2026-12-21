# M2 — Operational layout engine

- **Status:** implementation in progress on `development`; M2-T01–T04b complete on `development` (PR #39); F-01 closed; F-02 remains assigned to M2-T05.
- **Planning baseline:** 2026-12-06.
- **Target integration branch:** `development`.
- **Permanent branch flow:** `feature/* → development → testing → main`.
- **Prerequisite:** M1 and M1.7 accepted and propagated to all permanent branches.

## 1. Objective

Deliver the first operational, deterministic, backend-independent tiling core and layout engine. The engine calculates valid window placements from a validated work area and a set of eligible windows. It does not communicate with a display server or apply geometry to real windows.

The implementation follows the approved Core-first decision:
1. Confirm domain-model and contract readiness.
2. Implement the backend-independent Tiling Core policies and state transitions.
3. Implement concrete layout algorithms behind the existing layout contract.
4. Validate behavior, invariants, error handling, and performance.
5. Complete a cumulative audit and acceptance gate.

## 2. Normative scope boundary

M2 is limited to the operational layout engine and the backend-independent Core required to use it.

**Included**
- Audit and, only where justified, refinement of `ktile-model`, `ktile-core`, and `ktile-layouts`.
- Operational Core command dispatch and domain state transitions.
- Selection and invocation of layout algorithms.
- Deterministic geometry calculation.
- Validation of layout inputs and outputs.
- Explicit handling of window eligibility, floating/unmanaged windows, geometry constraints, and invalid or impossible layouts.
- Unit, contract, edge-case, and integration tests that do not require a desktop session.

**Excluded**
- X11/EWMH, XRandR, x11rb, and Cinnamon/Muffin integration: M3.
- Daemon, event loop, Tokio runtime, D-Bus, and IPC: M4.
- GTK4/Libadwaita GUI, tray, and CLI: later milestones.
- Real-window geometry application, desktop-session claims, Wayland operation, packaging, and release automation.
- Active plugins.

This boundary follows the current roadmap: M3 owns the X11/EWMH backend; M4 owns daemon and IPC. M2 must not absorb those deliverables.

## 3. Read-only baseline audit — 2026-12-06

### Repository state

M1 and M1.7 are complete. The post-propagation branch references are:
- `development`: `165ca8922bfe71f412e83ae3b42ecb73e6de06a4`.
- `testing`: `e897c622faa0f6ec5b235bc0c2743c5c3e041bcb`.
- `main`: `dfb306401c1ea1a83b1c61552601b3fdca2c5852`.
- Common tree SHA: `a5dceb4fa177a7f75787b2cce9ef8af4e1cade90`.

The post-merge CI runs for the final propagation passed:
- `testing`: run [47560068085](https://github.com/D3M-Sudo/ktile/actions/runs/47560068085).
- `development`: run [47560433558](https://github.com/D3M-Sudo/ktile/actions/runs/47560433558).

Both runs passed on Ubuntu 24.04, Debian Stable, and Fedora. The rustfmt job was skipped for documentation-only changes.

### Existing implementation baseline

The initial M2 source baseline (2026-12-06) contained:
- `ktile-model`: domain types, geometry, IDs, profiles, rules, desktop state, topology, and window state.
- `ktile-layouts`: typed layout request/result contracts and the `LayoutAlgorithm` trait.
- `ktile-core`: command/event vocabulary and the initial Core abstractions.

That baseline had no concrete layout algorithms or operational Core dispatcher. M2-T03 and M2-T04b have since implemented those capabilities; the historical gaps below describe the starting point, not the current repository state.

### Gaps to address in M2

At the M2 starting baseline, source inspection identified the following gaps:
- absence of overlapping placements;
- satisfaction of each window's size constraints;
- deterministic placement order and tie-breaking;
- defined behavior for empty input, impossible constraints, or insufficient work area;
- atomic Core behavior when command dispatch or layout calculation fails.

These historical findings drove M2-T02 through M2-T04b. The current validators now check overlap declarations, constraint satisfaction, exact coverage, bounds, stacking groups and layout-specific geometry; Core dispatch uses candidate-state validation and atomic publication. M2-T05 remains responsible for broader edge-case hardening and sticky-window context semantics.

## 4. Task sequence

| Task | Objective | Deliverable | Exit gate |
|---|---|---|---|
| M2-T01 | Recover authoritative functional requirements and compare the required layout behavior with the Cortile reference | Layout capability matrix, source references, explicit v1 algorithm shortlist, unresolved decisions | Requirements are traceable; no algorithm is selected by guesswork |
| M2-T02 | Audit model/Core/Layouts contracts against M2 requirements | Contract gap report and approved API changes, if needed | Domain ownership and dependency direction remain explicit |
| M2-T03 | Implement backend-independent Tiling Core behavior | Operational command dispatcher, state transitions, error and atomicity behavior | Core tests and state invariants pass; constructor validates initial `DesktopState` before exposing a dispatcher |
| M2-T04a | Implement the accepted per-window proportion contract across Model, Layouts, and Core | Per-`WindowId` master/slave preference maps, per-key scope resolution, and contract tests | Defaults, precedence, stale IDs, and identity persistence are tested; CI passes |
| M2-T04b | Implement the six required Cortile-compatible layout behaviors using the approved Ktile-specific semantics | Four directional layouts, Maximized with outer gap, Fullscreen without gaps, cyclic per-slot overflow and deterministic Z-order | Complete on `development` through PR #39; final-head and post-merge CI PASS on Ubuntu 24.04, Debian Stable and Fedora |
| M2-T05 | Harden geometry validation and test edge cases | Boundary, constraint, overlap, determinism, sticky-window cross-workspace semantics, and failure tests; performance evidence where justified | All M2 acceptance criteria pass, including a documented sticky ordering/desired-state policy |
| M2-T06 | Cumulative audit and milestone closure | Audit report, traceability updates, CI evidence, acceptance record | No unresolved blocking finding; final PR and post-merge CI PASS |

Tasks are sequential where their outputs are prerequisites. Each implementation task uses a dedicated feature branch and PR into `development`. No direct commits to permanent branches.

## 5. Design rules

1. `ktile-model`, `ktile-core`, and `ktile-layouts` remain independent of GTK, X11, D-Bus, Tokio, and desktop-specific APIs.
2. Dependency direction remains acyclic: model at the base; layouts and core depend only on the abstractions they require. Any proposed dependency change needs an explicit rationale and architecture review.
3. Layout calculation is pure with respect to external state: the same normalized request must produce the same result.
4. The engine must never silently omit an eligible window, create duplicate placements, emit invalid geometry, or place a tiled window outside the work area.
5. Non-overlap and size-constraint semantics must be specified and enforced. If constraints cannot be satisfied, return an explicit error or documented policy result; do not silently violate constraints.
6. Floating, unmanaged, and excluded windows must follow explicit eligibility rules. They must not be accidentally tiled.
7. Core state changes must be atomic: a failed command or failed layout calculation must not leave a partially updated desktop state.
8. No new dependency is introduced without a demonstrated need, license review, and CI impact assessment.
9. No runtime, backend, or desktop integration is added in M2.

## 6. Acceptance criteria

M2 is accepted only when all criteria below are evidenced on the final integrated commit:

1. The approved layout capability matrix is traceable to authoritative product requirements and the Cortile reference.
2. Core command dispatch and state transitions are operational and backend-independent.
3. Every supported layout algorithm is deterministic for the same normalized request.
4. Every eligible input window has exactly one placement; no ineligible window is placed.
5. Every placement has valid geometry and remains within the work area.
6. Placements do not overlap unless an explicitly approved layout semantic requires it.
7. Minimum/maximum size and other supported constraints are respected, or an explicit failure is returned.
8. Empty input, one window, many windows, duplicate IDs, invalid geometry, impossible constraints, tiny work areas, and boundary coordinates have tests.
9. Failed operations do not partially mutate Core state.
10. Crate dependency boundaries remain acyclic and free of desktop/runtime dependencies.
11. Debug and Release build, tests, doctests, Clippy, formatting, and the existing multi-distribution CI pass.
12. The cumulative audit has no unresolved blocking finding.

No numeric performance target is invented at planning time. M2-T05 must collect representative measurements before a threshold is proposed.

## 7. Primary sources and independent evidence

**Primary sources**
- Current workspace manifests and source for `ktile-model`, `ktile-core`, and `ktile-layouts`.
- `ARCHITECTURE.md`, `docs/architecture/system-overview.md`, and ADR-0001 through ADR-0003.
- Product requirements and `docs/development/requirements-traceability.md`.
- The upstream Cortile source and documentation for the functional comparison in M2-T01.

**Verification methods**
- Source-level contract and dependency review.
- Deterministic unit and integration tests.
- Table-driven and generated edge-case tests; adopt property-testing dependencies only if their value is demonstrated.
- Debug/Release CI on Ubuntu 24.04, Debian Stable, and Fedora.
- Independent final diff and acceptance audit.
- Performance measurements for representative window counts before setting performance thresholds.

CI evidence does not establish real Cinnamon/Muffin compatibility. That belongs to the later desktop integration milestone.

## 8. Risks and controls

| Risk | Control |
|---|---|
| Implementing algorithms before defining required behavior | M2-T01 capability matrix is a hard prerequisite |
| Mixing backend or daemon responsibilities into the engine | M2 scope explicitly excludes M3 and M4 |
| Invalid geometry under extreme constraints | Explicit constraint policy, checked arithmetic, and boundary tests |
| Partial state mutation on failure | Transactional Core dispatch and failure-path tests |
| Premature crate fragmentation or dependencies | Add crates/dependencies only after an API boundary or need is demonstrated |
| Treating virtual CI as desktop compatibility proof | Keep real desktop verification in M3 |


## 8A. M2-T01 — Preliminary Cortile source comparison

**Source revision inspected:** `leukipp/cortile` main commit `96a0eddbaf37706a7ed64ffdf93cfc675e144730` (2024-11-02). The repository README and the implementation files below were inspected directly:
- [README.md](https://github.com/leukipp/cortile/blob/main/README.md)
- [vertical.go](https://github.com/leukipp/cortile/blob/main/layout/vertical.go)
- [horizontal.go](https://github.com/leukipp/cortile/blob/main/layout/horizontal.go)
- [maximized.go](https://github.com/leukipp/cortile/blob/main/layout/maximized.go)
- [fullscreen.go](https://github.com/leukipp/cortile/blob/main/layout/fullscreen.go)
- [manager.go](https://github.com/leukipp/cortile/blob/main/store/manager.go)
- [config.toml](https://github.com/leukipp/cortile/blob/main/config.toml)

### Observed layout capabilities

| Cortile capability | Observed behavior | Ktile M2 implication |
|---|---|---|
| `vertical-left` / `vertical-right` | Master and slave areas are split side-by-side; orientation selects the master side | Two orientations of the master/slave column algorithm |
| `horizontal-top` / `horizontal-bottom` | Master and slave areas are split top/bottom; orientation selects the master area | Two orientations of the master/slave row algorithm |
| Master/slave capacity | Configurable maximum master and slave counts; defaults are one master and three slaves | Core state must model master/slave membership, capacity and overflow |
| Overflow | Windows beyond the visible slave capacity are stacked behind the visible slots | Overlapping placements can be valid only when explicitly marked as intentional stacking |
| Proportions | Master/slave and within-area proportions are adjustable; resizing updates proportions | Core needs explicit proportion state and deterministic normalization |
| Gaps | Window gaps are applied between placements; edge margins are separately used to derive the tiling area | M2 accepts a resolved area and gap settings; panel/edge-area discovery stays outside M2 |
| `maximized` | Every managed client is assigned the same inset tiling rectangle | Intentional overlap/stacking layout, not a non-overlapping partition |
| `fullscreen` | Every managed client receives fullscreen state and screen-sized geometry | Must be distinct from maximized; requires full-screen bounds, not merely the usable work area |
| Ordering and master actions | Client order is tracked; clients can be made master or swapped | Core commands should express ordering, promotion and swap without mouse/X11 event handling |
| Workspace and monitor scope | Managers are associated with a workspace and screen; the README advertises workspace-based and multi-monitor tiling | M2 can calculate one independent layout context at a time; monitor discovery and event coordination remain later backend work |
| Floating and sticky windows | Listed as supported window behavior | Eligibility and preservation rules must be explicit; X11 detection and sticky-state synchronization remain outside M2 |

### Candidate v1 algorithm set

Given the approved KTL-PROD-001 objective of functional parity with Cortile, the initial M2 candidate set is:
1. `vertical-left`
2. `vertical-right`
3. `horizontal-top`
4. `horizontal-bottom`
5. `maximized`
6. `fullscreen`

The four directional layouts share a master/slave algorithm with orientation parameters; they should not require four duplicated implementations. Maximized and fullscreen are separate modes with explicit stacking semantics and different bounds. Final acceptance of this set remains tied to the requirement traceability review in M2-T01.

### Scope separation

The source also documents hot corners, keyboard bindings, tray interactions, UI overlays, addons, auto panel detection, and real-window move/resize operations. These are not layout calculation algorithms:
- key/mouse/hot-corner/tray event ingestion belongs to later integration milestones;
- panel detection and work-area discovery belong to M3;
- D-Bus/addon/runtime behavior belongs to M4 or later and remains constrained by Ktile's v1 plugin-disabled decision;
- Ktile must reimplement the required geometry semantics as pure Rust calculations, not port Cortile's X11-coupled `Apply` methods.

### Design consequences for M2-T02

The current `LayoutRequest` has one `work_area`. Fullscreen needs full-screen bounds, while normal tiling uses the usable work area. M2-T02 must decide a typed bounds model that can represent both without introducing an X11 dependency.

The current result model has one placement per window ID. It can represent intentional stacking through coincident rectangles, but it does not explain why overlap is allowed. M2-T02 must define an explicit stacking/overlap policy so validation can reject accidental overlap while accepting approved maximized/fullscreen/overflow behavior.

The current request also has no explicit gap, master/slave capacity, proportion state, or layout-specific options. These inputs must be designed as backend-independent values with validation and stable defaults. Do not copy Cortile's Go configuration model mechanically.

**M2-T01 status:** accepted and integrated by PR #27. The user-approved option A and the six required Cortile behaviors are recorded in `docs/development/m2-t01-functional-matrix.md`. No Cortile code has been copied.

## 9. Current status

M2 implementation is active in `development`. M2-T01 and M2-T02 were accepted and integrated by PRs #27–#30. M2-T03 was implemented by PR #32; PR #33 corrected initial-state validation and its post-merge CI passed on Ubuntu 24.04, Debian Stable, and Fedora. F-01 and F-03 are closed. F-02 (sticky-window ordering and desired-state semantics across workspace contexts) remains assigned to M2-T05. M2-T04a was completed by PR #36, which implemented the accepted per-window proportion contract; post-merge CI run [49325988485](https://github.com/actions/runs/49325988485) passed on Ubuntu 24.04, Debian Stable, and Fedora. M2-T04b was completed by PR #39, merge commit `c3c7dd01d0f92f903c4bad38602ba5a6ce711102`; post-merge CI run [50565128266](https://github.com/D3M-Sudo/ktile/actions/runs/50565128266) passed on Ubuntu 24.04, Debian Stable, and Fedora.

- M2-T01 matrix: `docs/development/m2-t01-functional-matrix.md`.
- M2-T01 merge commit: `f3013a03f49a4b90382386047e220648bfc84ab7`.
- Post-merge CI run: [47637074535](https://github.com/D3M-Sudo/ktile/actions/runs/47637074535), PASS on Ubuntu 24.04, Debian Stable, and Fedora; rustfmt skipped as expected for documentation-only changes.
- Current `development` HEAD at M2-T01 closure: `f3013a03f49a4b90382386047e220648bfc84ab7`.
- `testing` and `main` intentionally remain unchanged until the M2 milestone promotion gate.

M2-T02 is complete on `development`. PR #28 recorded the contract audit and PR #29 recorded acceptance of DEC-01…DEC-07. PR #30 implemented the approved typed Model/Layouts/Core API contracts and validators without introducing a concrete dispatcher, concrete layout algorithms, new dependencies, runtime, backend, or workflow changes. PR #30 was merged on 2026-12-06 as merge commit `bb041e3e6002091c19fcde7c975142cb9565f1ae`; its PR CI and post-merge CI run [47655811147](https://github.com/D3M-Sudo/ktile/actions/runs/47655811147) passed on Ubuntu 24.04, Debian Stable, and Fedora. M2-T02 and M2-T03 are complete. M2-T04a is complete and integrated by PR #36. M2-T04b is complete on `development`; PR #39 integrated all six concrete layout algorithms and the Core registration path. Post-merge CI run [50565128266](https://github.com/D3M-Sudo/ktile/actions/runs/50565128266) passed on Ubuntu 24.04, Debian Stable, and Fedora.

## 10. M2-T01 acceptance record

M2-T01 is complete in `development`:
- The user-approved option A is recorded: parity with all six Cortile behaviors is the minimum functional v1 baseline.
- `dwindle` remains a possible additive layout after the required parity; it does not replace the six behaviors.
- Maximized, fullscreen, and overflow stacking are included in the required behavior baseline.
- M2-T02 typed contract implementation: PR #30, merge commit `bb041e3e6002091c19fcde7c975142cb9565f1ae`; post-merge CI run [47655811147](https://github.com/D3M-Sudo/ktile/actions/runs/47655811147) PASS on Ubuntu 24.04, Debian Stable, and Fedora.
- M2-T03 is complete. PR #33 makes both `CoreDispatcher::new` and `CoreDispatcher::with_default_factory` validate the initial `DesktopState` before exposing a dispatcher. The constructors return `Result<Self, CoreError>`, and tests cover valid and invalid initial states. M2-T04a is complete and integrated by PR #36; post-merge CI run [49325988485](https://github.com/actions/runs/49325988485) passed on Ubuntu 24.04, Debian Stable, and Fedora. M2-T04b is complete by PR #39; its dedicated plan is [m2-t04b-layout-algorithms-plan.md](m2-t04b-layout-algorithms-plan.md). F-02 sticky-window semantics across workspace contexts must be resolved in M2-T05. Real window-manager effects remain M3.
- PR #27 changed only `docs/development/m2-t01-functional-matrix.md`; no algorithm or application source was implemented.
- CI PR run 47636886020 and post-merge run 47637074535 passed on all three Linux distributions.


## 11. M2-T03 post-merge audit and corrective closure

The semantic post-merge audit of PR #32 confirmed the backend-independent boundaries, registry/factory separation, context precedence, eligibility filtering, desired-state updates, and atomic dispatch publication. It recorded three findings:

- **F-01 — initial-state validation (high):** the public dispatcher constructors accepted an unchecked `DesktopState`. The corrective change makes both `CoreDispatcher::new` and `CoreDispatcher::with_default_factory` return `Result<Self, CoreError>` and calls `DesktopState::validate()` before constructing or exposing the dispatcher. Tests cover acceptance of a valid initial state and rejection of an invalid state through both constructors. The finding is closed: source review confirmed validation before snapshot exposure, and corrective post-merge CI run [49304913110](https://github.com/D3M-Sudo/ktile/actions/runs/49304913110) passed on Ubuntu 24.04, Debian Stable, and Fedora.
- **F-02 — sticky-window context semantics (medium):** sticky windows are included in each workspace context on their monitor, while the Model stores one logical order and one desired state per window. The intended global-versus-contextual ordering policy and desired-state lifecycle remain unspecified. This is not silently treated as resolved; it is assigned to M2-T05 and must be decided before sticky-window hardening is accepted.
- **F-03 — stale milestone documentation (low):** README, ROADMAP, and this plan did not reflect the M2-T03 merge and audit. README, ROADMAP, this plan, and the M2-T03 implementation record are reconciled by PR #34.

**Independent CI evidence:** original M2-T03 post-merge run [49297277604](https://github.com/D3M-Sudo/ktile/actions/runs/49297277604) and corrective PR #33 post-merge run [49304913110](https://github.com/D3M-Sudo/ktile/actions/runs/49304913110) both passed on Ubuntu 24.04, Debian Stable, and Fedora.

**Scope:** the corrective change does not add a dependency, change the Model validation rules, or introduce backend, daemon, IPC, GUI, or runtime behavior.


## M2-T04a — Per-window proportion contract implementation

**Status:** complete and integrated by PR #36.

The accepted contract in `docs/development/m2-t04-window-proportion-contract.md` is implemented:
- Independent `WindowId → Ratio` maps exist in workspace, monitor, and profile preferences.
- Resolved master/slave maps are carried through `MasterStackConfig`.
- Each key is resolved independently using workspace → monitor → active profile precedence.
- Dormant IDs are retained; missing values represent the uniform algorithm default.
- Reorder and swap preserve identity-keyed values.
- Maximized/fullscreen remain independent of master/slave proportions.

PR #36 merge commit: `4acea5fee8343829ad0efd31a380cd8728d8e4f6`. Post-merge CI run [49325988485](https://github.com/actions/runs/49325988485) passed on Ubuntu 24.04, Debian Stable, and Fedora. No concrete layout algorithm was included in T04a.

## M2-T04b — Six required layout behaviors

**Status:** complete on `development` through PR #39; post-merge CI passed on Ubuntu 24.04, Debian Stable and Fedora.

The six required behaviors are `vertical-left`, `vertical-right`, `horizontal-top`, `horizontal-bottom`, `maximized`, and `fullscreen`. The four directional behaviors share one orientation-parameterized master/slave geometry implementation. The user-approved Ktile-specific design baseline (2026-12-14) defines cyclic overflow per slave slot with one explicit stacking group per affected slot; the primary window of each slot remains in front. `outer_gap` insets `work_area` once for directional layouts and Maximized; `inner_gap` separates directional regions/slots only; Maximized has no inner gap; Fullscreen uses exact `screen_bounds` without either gap. Maximized therefore needs typed configuration carrying the resolved `outer_gap`. Z-order is deterministic, distinct from logical ordering, with documented tie-breaking. The detailed rules and tests are recorded in the M2-T04b plan and M2-T01 matrix.

The task plan, design gates, geometry invariants, test matrix, scope exclusions, and verification criteria are recorded in [m2-t04b-layout-algorithms-plan.md](m2-t04b-layout-algorithms-plan.md). Implementation was completed on `development` through PR #39 (merge commit `c3c7dd01d0f92f903c4bad38602ba5a6ce711102`); final-head CI run [50564806591](https://github.com/D3M-Sudo/ktile/actions/runs/50564806591) and post-merge CI run [50565128266](https://github.com/D3M-Sudo/ktile/actions/runs/50565128266) passed on Ubuntu 24.04, Debian Stable and Fedora. F-02 sticky-window cross-workspace semantics remains assigned to M2-T05.

No backend, daemon, IPC, GUI, runtime, real-window geometry application, Wayland support, new crate, or new dependency is included in T04b implementation.


## 12. M2-T04b design baseline accepted on 2026-12-14

The user reviewed the alternatives rather than treating upstream Cortile implementation as automatically authoritative. The following Ktile-specific choices are accepted and normative:

1. **Cyclic overflow:** slave overflow maps to visible slots by `slave_index % slave_capacity`. Each affected slot has its own `Overflow` stacking group containing the primary slot window and all overflow windows assigned to it. All members share the slot geometry. Group IDs are unique and deterministic within the result.
2. **Primary window foreground:** the visible primary window of an overflow slot has a greater `z_order` than every overflow member assigned to that slot. Overflow members use deterministic `(logical_order, WindowId)` ordering.
3. **Gap semantics:** `outer_gap` is applied once to `work_area` in directional layouts and Maximized. `inner_gap` separates directional master/slave regions and distinct slots only. Maximized does not apply `inner_gap`; Fullscreen applies no gap and uses exact `screen_bounds`. The existing default `outer_gap = 0` is unchanged.
4. **Maximized configuration:** replace the unit `LayoutConfig::Maximized` variant with a typed configuration carrying `outer_gap`. Core resolves the value using the existing workspace → monitor → active profile → built-in default precedence. No new preference field is required.
5. **Z-order outside overflow:** Maximized and Fullscreen order by `(logical_order, WindowId)`; increasing `z_order` means further in front. Logical ordering remains a separate input and is not mutated by layout calculation.
6. **Failure policy:** impossible gaps, invalid/zero geometry, arithmetic overflow and unsatisfied supported window constraints return explicit errors; no silent clamping or constraint bypass is permitted (DEC-06).

These decisions refine the existing Model/Layouts/Core contracts but do not reopen DEC-01…DEC-07, change sticky-window semantics (F-02 remains M2-T05), or authorize backend/runtime/GUI work. The 2026-12-14 documentation reconciliation recorded the design baseline only; the separately authorized implementation was subsequently completed and integrated by PR #39.
