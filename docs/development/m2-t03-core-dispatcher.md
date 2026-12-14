# M2-T03 — Core dispatcher design and implementation record

## Scope

M2-T03 implements the backend-independent Core command dispatcher, state transitions, eligibility policy, layout request construction boundary, algorithm registry, result validation, and atomic publication.

It does not implement a concrete layout algorithm, display-server backend, daemon, IPC, GUI, or real-window geometry application.

## Approved policy baseline

- Layout selection precedence: workspace preference, monitor preference, active profile preference, built-in default.
- Numeric preference precedence follows the same order: workspace, monitor, active profile, built-in default.
- Built-in master/stack defaults follow the inspected Cortile reference: one master, three slaves, a 1:2 master ratio, inner gap 10, outer gap 0.
- The built-in layout default is `vertical-right`.
- Commands and calculation events identify both monitor and workspace.
- A calculated result is named `LayoutCalculated`; it does not claim that a window manager applied the geometry.
- Manual override session identifiers are supplied by the caller and are not generated or persisted by Core.

## Eligibility policy

Core selects windows for exactly one monitor/workspace context. A window is eligible only when:

- its management state is `Tiled`;
- it belongs to the selected monitor;
- it belongs to the selected workspace, or its observed state marks it sticky;
- it is not minimized and is not explicitly hidden;
- it is not a special window type represented by the Model (dialog, utility, dock, desktop, splash, toolbar, menu, tooltip, notification, combo, dropdown/popup menu, or drag-and-drop);
- it is not the child side of a `TransientFor` or `DialogOf` relation.

Unknown visibility and unknown window type do not silently exclude a window. Sticky windows are included in each workspace context on their associated monitor. Backend discovery and synchronization of these facts remain M3 responsibilities.

The dispatcher verifies that the request factory returns exactly the eligible window set. The factory cannot widen the set by adding excluded or foreign-context windows.

## Components

- `LayoutRegistry`: owns registered `LayoutAlgorithm` implementations, rejects duplicate IDs and mismatched registration IDs, and reports missing algorithms explicitly.
- `LayoutRequestFactory`: injected boundary for constructing a typed request from state, context, and the Core-selected eligible windows.
- `DefaultLayoutRequestFactory`: resolves the approved preference precedence and maps the six required Cortile layout identifiers to the existing typed configuration contract.
- `CoreDispatcher`: clones the state, applies the command, calculates and validates all requested layouts, validates the candidate state, then publishes state and events together.

## Atomicity and event semantics

A failed command, factory, registry lookup, algorithm calculation, request validation, result validation, or final state validation returns an error. The original state remains unchanged and no event list is returned.

Successful layout calculation emits `LayoutRequested` followed by `LayoutCalculated`. Calculated placements update `DesiredWindowState`; they do not update observed geometry or `AppliedState`. Real application and acknowledgement belong to M3.

## Ordering

Logical ordering is maintained separately from result Z-order. Reorder and swap operations are restricted to tiled windows in the same monitor/workspace context. The dispatcher normalizes the affected logical sequence to contiguous zero-based indices and updates any existing desired logical-order values. Promotion to master moves the selected window to logical order zero.

## Model extensions

The Model now carries:
- an observed sticky flag;
- explicit special window types needed by the eligibility policy;
- optional master/slave capacities and master ratio at profile, monitor, and workspace preference levels.

The existing ratio type guarantees positive, normalized rational values. Capacity validation is performed when the resolved layout configuration is validated.

## Verification obligations

Tests must cover registry integrity, preference precedence, exact context isolation, eligibility filtering, session token preservation, ordering transitions, result-to-desired-state updates, and rollback on algorithm or validation failure. CI remains the independent compilation and test evidence for the submitted commit.


## Post-merge semantic audit and closure

The post-merge audit of PR #32 identified:

- **F-01 — initial-state validation (high):** both public constructors must validate `DesktopState` before exposing a dispatcher. The corrective PR changes `new` and `with_default_factory` to return `Result<Self, CoreError>`, calls the existing Model validator, and adds positive/negative constructor tests. F-01 is closed: corrective post-merge CI run [49304913110](https://github.com/D3M-Sudo/ktile/actions/runs/49304913110) passed on Ubuntu 24.04, Debian Stable, and Fedora.
- **F-02 — sticky-window semantics (medium):** the Model stores one logical order and one desired state per window, while sticky windows are included in each workspace context on their monitor. Whether sticky ordering is global or context-specific, and how desired state behaves across active workspace changes, must be specified in M2-T05.
- **F-03 — documentation reconciliation (low, CLOSED BY PR #34):** README, ROADMAP, M2 plan, and this implementation record now reflect the merged corrective change and CI evidence.

The original PR #32 post-merge CI run [49297277604](https://github.com/D3M-Sudo/ktile/actions/runs/49297277604) and corrective PR #33 post-merge CI run [49304913110](https://github.com/D3M-Sudo/ktile/actions/runs/49304913110) passed on Ubuntu 24.04, Debian Stable, and Fedora.
