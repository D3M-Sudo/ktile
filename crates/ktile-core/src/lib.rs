//! Backend-independent Tiling Core orchestration.
//!
//! The dispatcher owns state transitions, eligibility policy and atomic publication.
//! Layout algorithms and request construction are injected. This crate performs no I/O.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use ktile_layouts::{
    BuiltinLayout, LayoutAlgorithm, LayoutBounds, LayoutConfig, LayoutError, LayoutId,
    LayoutRequest, LayoutResult, LayoutWindow, MasterStackConfig, MasterStackOrientation,
    MaximizedConfig,
};
use ktile_model::{
    DesiredWindowState, DesktopState, DomainError, MonitorId, ProfileId, Ratio, Rect, RelationKind,
    Visibility, Window, WindowId, WindowManagement, WindowMode, WindowType, WorkspaceId,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct LayoutContext {
    pub monitor_id: MonitorId,
    pub workspace_id: WorkspaceId,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoreCommand {
    SetWindowMode {
        window_id: WindowId,
        mode: WindowMode,
        floating_geometry: Option<Rect>,
        session_identifier: String,
    },
    ActivateProfile {
        profile_id: ProfileId,
    },
    SelectLayout {
        context: LayoutContext,
        layout_id: LayoutId,
    },
    RecomputeLayout {
        context: LayoutContext,
    },
    ReorderWindow {
        context: LayoutContext,
        window_id: WindowId,
        logical_order: u32,
    },
    PromoteWindowToMaster {
        context: LayoutContext,
        window_id: WindowId,
    },
    SwapWindows {
        context: LayoutContext,
        first: WindowId,
        second: WindowId,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoreEvent {
    WindowModeChanged {
        window_id: WindowId,
        mode: WindowMode,
    },
    ProfileActivated {
        profile_id: ProfileId,
    },
    LayoutSelected {
        context: LayoutContext,
        layout_id: LayoutId,
    },
    LayoutRequested {
        context: LayoutContext,
        request: LayoutRequest,
    },
    /// A pure calculation result. Real window-manager application belongs to M3.
    LayoutCalculated {
        context: LayoutContext,
        result: LayoutResult,
    },
    WindowReordered {
        context: LayoutContext,
        window_id: WindowId,
        logical_order: u32,
    },
    WindowPromotedToMaster {
        context: LayoutContext,
        window_id: WindowId,
    },
    WindowsSwapped {
        context: LayoutContext,
        first: WindowId,
        second: WindowId,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoreError {
    Domain(DomainError),
    Layout(LayoutError),
    DuplicateLayout(LayoutId),
    UnregisteredLayout(LayoutId),
    UnsupportedLayoutConfiguration(LayoutId),
    LayoutIdentifierMismatch,
    EligibleWindowSetMismatch,
}

impl From<DomainError> for CoreError {
    fn from(error: DomainError) -> Self {
        Self::Domain(error)
    }
}

impl From<LayoutError> for CoreError {
    fn from(error: LayoutError) -> Self {
        Self::Layout(error)
    }
}

impl std::fmt::Display for CoreError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Domain(error) => write!(formatter, "core domain error: {error}"),
            Self::Layout(error) => write!(formatter, "core layout error: {error}"),
            Self::DuplicateLayout(id) => {
                write!(formatter, "layout is already registered: {}", id.as_str())
            }
            Self::UnregisteredLayout(id) => {
                write!(formatter, "layout is not registered: {}", id.as_str())
            }
            Self::UnsupportedLayoutConfiguration(id) => {
                write!(
                    formatter,
                    "layout has no supported configuration: {}",
                    id.as_str()
                )
            }
            Self::LayoutIdentifierMismatch => formatter
                .write_str("registered layout identifier does not match algorithm identifier"),
            Self::EligibleWindowSetMismatch => {
                formatter.write_str("layout request changed the Core-selected eligible window set")
            }
        }
    }
}

impl std::error::Error for CoreError {}

/// Registry of immutable, thread-safe layout algorithms.
#[derive(Default)]
pub struct LayoutRegistry {
    algorithms: BTreeMap<LayoutId, Arc<dyn LayoutAlgorithm>>,
}

impl LayoutRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Build a registry containing all six supported v1 layout algorithms.
    pub fn with_builtins() -> Result<Self, CoreError> {
        let mut registry = Self::new();
        for algorithm in BuiltinLayout::all() {
            registry.register(algorithm.id().clone(), Arc::new(algorithm))?;
        }
        Ok(registry)
    }

    pub fn register(
        &mut self,
        id: LayoutId,
        algorithm: Arc<dyn LayoutAlgorithm>,
    ) -> Result<(), CoreError> {
        if self.algorithms.contains_key(&id) {
            return Err(CoreError::DuplicateLayout(id));
        }
        if algorithm.id() != &id {
            return Err(CoreError::LayoutIdentifierMismatch);
        }
        self.algorithms.insert(id, algorithm);
        Ok(())
    }

    fn resolve(&self, id: &LayoutId) -> Result<Arc<dyn LayoutAlgorithm>, CoreError> {
        self.algorithms
            .get(id)
            .cloned()
            .ok_or_else(|| CoreError::UnregisteredLayout(id.clone()))
    }
}

/// The factory receives only Core-selected eligible windows. The dispatcher
/// independently verifies exact coverage so a factory cannot widen that set.
pub trait LayoutRequestFactory: Send + Sync {
    fn build(
        &self,
        state: &DesktopState,
        context: LayoutContext,
        eligible_windows: &[Window],
    ) -> Result<LayoutRequest, CoreError>;
}

/// Resolves context preferences in this order:
/// workspace → monitor → active profile → built-in defaults.
#[derive(Debug, Default, Clone, Copy)]
pub struct DefaultLayoutRequestFactory;

impl LayoutRequestFactory for DefaultLayoutRequestFactory {
    fn build(
        &self,
        state: &DesktopState,
        context: LayoutContext,
        eligible_windows: &[Window],
    ) -> Result<LayoutRequest, CoreError> {
        let workspace = state
            .workspaces
            .get(&context.workspace_id)
            .filter(|value| value.available)
            .ok_or(DomainError::MissingWorkspace)?;
        let monitor = state
            .monitors
            .get(&context.monitor_id)
            .filter(|value| value.available)
            .ok_or(DomainError::MissingMonitor)?;
        let profile = state
            .active_profile
            .and_then(|id| state.profiles.get(&id))
            .filter(|value| value.enabled);

        let layout_name = workspace
            .preferences
            .preferred_layout
            .as_deref()
            .or(monitor.preferences.preferred_layout.as_deref())
            .or_else(|| profile.and_then(|value| value.preferences.default_layout.as_deref()))
            .unwrap_or("vertical-right");
        let layout_id = LayoutId::new(layout_name)?;
        let inner_gap = workspace
            .preferences
            .inner_gap
            .or(monitor.preferences.inner_gap)
            .or_else(|| profile.and_then(|value| value.preferences.inner_gap))
            .unwrap_or(10);
        let outer_gap = workspace
            .preferences
            .outer_gap
            .or(monitor.preferences.outer_gap)
            .or_else(|| profile.and_then(|value| value.preferences.outer_gap))
            .unwrap_or(0);
        let master_capacity = workspace
            .preferences
            .master_capacity
            .or(monitor.preferences.master_capacity)
            .or_else(|| profile.and_then(|value| value.preferences.master_capacity))
            .unwrap_or(1);
        let slave_capacity = workspace
            .preferences
            .slave_capacity
            .or(monitor.preferences.slave_capacity)
            .or_else(|| profile.and_then(|value| value.preferences.slave_capacity))
            .unwrap_or(3);
        let master_ratio = workspace
            .preferences
            .master_ratio
            .or(monitor.preferences.master_ratio)
            .or_else(|| profile.and_then(|value| value.preferences.master_ratio))
            .unwrap_or(Ratio::new(1, 2)?);

        // Resolve each WindowId independently: lower scopes provide fallback
        // entries, while higher scopes replace only matching keys.
        let mut master_proportions = profile
            .map(|value| value.preferences.master_proportions.clone())
            .unwrap_or_default();
        let mut slave_proportions = profile
            .map(|value| value.preferences.slave_proportions.clone())
            .unwrap_or_default();
        master_proportions.extend(
            monitor
                .preferences
                .master_proportions
                .iter()
                .map(|(id, ratio)| (*id, *ratio)),
        );
        slave_proportions.extend(
            monitor
                .preferences
                .slave_proportions
                .iter()
                .map(|(id, ratio)| (*id, *ratio)),
        );
        master_proportions.extend(
            workspace
                .preferences
                .master_proportions
                .iter()
                .map(|(id, ratio)| (*id, *ratio)),
        );
        slave_proportions.extend(
            workspace
                .preferences
                .slave_proportions
                .iter()
                .map(|(id, ratio)| (*id, *ratio)),
        );

        let config = match layout_id.as_str() {
            "vertical-left" => LayoutConfig::MasterStack(MasterStackConfig {
                orientation: MasterStackOrientation::VerticalLeft,
                master_capacity,
                slave_capacity,
                master_ratio,
                master_proportions: master_proportions.clone(),
                slave_proportions: slave_proportions.clone(),
                inner_gap,
                outer_gap,
            }),
            "vertical-right" => LayoutConfig::MasterStack(MasterStackConfig {
                orientation: MasterStackOrientation::VerticalRight,
                master_capacity,
                slave_capacity,
                master_ratio,
                master_proportions: master_proportions.clone(),
                slave_proportions: slave_proportions.clone(),
                inner_gap,
                outer_gap,
            }),
            "horizontal-top" => LayoutConfig::MasterStack(MasterStackConfig {
                orientation: MasterStackOrientation::HorizontalTop,
                master_capacity,
                slave_capacity,
                master_ratio,
                master_proportions: master_proportions.clone(),
                slave_proportions: slave_proportions.clone(),
                inner_gap,
                outer_gap,
            }),
            "horizontal-bottom" => LayoutConfig::MasterStack(MasterStackConfig {
                orientation: MasterStackOrientation::HorizontalBottom,
                master_capacity,
                slave_capacity,
                master_ratio,
                master_proportions: master_proportions.clone(),
                slave_proportions: slave_proportions.clone(),
                inner_gap,
                outer_gap,
            }),
            "maximized" => LayoutConfig::Maximized(MaximizedConfig { outer_gap }),
            "fullscreen" => LayoutConfig::Fullscreen,
            _ => return Err(CoreError::UnsupportedLayoutConfiguration(layout_id)),
        };

        let bounds = LayoutBounds {
            screen_bounds: Rect::new(
                0,
                0,
                monitor.geometry.size.width,
                monitor.geometry.size.height,
            )?,
            work_area: monitor.geometry.work_area,
        };
        let mut windows: Vec<_> = eligible_windows
            .iter()
            .map(|window| LayoutWindow {
                id: window.id,
                current_geometry: window.geometry,
                constraints: window.constraints,
                logical_order: window.order,
            })
            .collect();
        windows.sort_by_key(|window| (window.logical_order, window.id));

        Ok(LayoutRequest {
            layout_id,
            bounds,
            config,
            windows,
        })
    }
}

/// Operational backend-independent Core. State and events are published together:
/// any failure leaves the original snapshot untouched and returns no event list.
pub struct CoreDispatcher {
    state: DesktopState,
    registry: LayoutRegistry,
    factory: Box<dyn LayoutRequestFactory>,
}

impl CoreDispatcher {
    /// Construct a dispatcher only from a state that satisfies all Model invariants.
    pub fn new(
        state: DesktopState,
        registry: LayoutRegistry,
        factory: impl LayoutRequestFactory + 'static,
    ) -> Result<Self, CoreError> {
        state.validate()?;
        Ok(Self {
            state,
            registry,
            factory: Box::new(factory),
        })
    }

    /// Construct a dispatcher with the built-in request factory after validating its state.
    pub fn with_default_factory(
        state: DesktopState,
        registry: LayoutRegistry,
    ) -> Result<Self, CoreError> {
        Self::new(state, registry, DefaultLayoutRequestFactory)
    }

    pub fn into_snapshot(self) -> DesktopState {
        self.state
    }

    fn calculate_layout(
        &self,
        candidate: &mut DesktopState,
        context: LayoutContext,
        events: &mut Vec<CoreEvent>,
    ) -> Result<(), CoreError> {
        validate_context(candidate, context)?;
        let eligible = eligible_windows(candidate, context);
        let eligible_ids: BTreeSet<_> = eligible.iter().map(|window| window.id).collect();
        let request = self.factory.build(candidate, context, &eligible)?;
        request.validate()?;

        let request_ids: BTreeSet<_> = request.windows.iter().map(|window| window.id).collect();
        if request_ids != eligible_ids || request.windows.len() != eligible.len() {
            return Err(CoreError::EligibleWindowSetMismatch);
        }

        let algorithm = self.registry.resolve(&request.layout_id)?;
        if algorithm.id() != &request.layout_id {
            return Err(CoreError::LayoutIdentifierMismatch);
        }
        let result = algorithm.calculate(&request)?;
        result.validate_for(&request)?;

        for placement in &result.placements {
            let window = candidate
                .windows
                .get_mut(&placement.window_id)
                .ok_or(DomainError::MissingWindow)?;
            window.desired = Some(DesiredWindowState {
                mode: WindowMode::Tiled,
                geometry: placement.geometry,
                workspace: context.workspace_id,
                monitor: context.monitor_id,
                group: window.group,
                order: placement.logical_order,
            });
        }

        events.push(CoreEvent::LayoutRequested { context, request });
        events.push(CoreEvent::LayoutCalculated { context, result });
        Ok(())
    }

    fn calculate_contexts(
        &self,
        candidate: &mut DesktopState,
        contexts: impl IntoIterator<Item = LayoutContext>,
        events: &mut Vec<CoreEvent>,
    ) -> Result<(), CoreError> {
        let mut unique: BTreeSet<_> = contexts.into_iter().collect();
        for context in std::mem::take(&mut unique) {
            self.calculate_layout(candidate, context, events)?;
        }
        Ok(())
    }
}

impl CoreService for CoreDispatcher {
    fn snapshot(&self) -> &DesktopState {
        &self.state
    }

    fn dispatch(&mut self, command: CoreCommand) -> Result<Vec<CoreEvent>, CoreError> {
        let mut candidate = self.state.clone();
        let mut events = Vec::new();
        let mut contexts = Vec::new();

        match command {
            CoreCommand::SetWindowMode {
                window_id,
                mode,
                floating_geometry,
                session_identifier,
            } => {
                let context = window_context(&candidate, window_id)?;
                candidate.set_window_mode(
                    window_id,
                    mode,
                    floating_geometry,
                    session_identifier,
                )?;
                events.push(CoreEvent::WindowModeChanged { window_id, mode });
                contexts.push(context);
            }
            CoreCommand::ActivateProfile { profile_id } => {
                let profile = candidate
                    .profiles
                    .get(&profile_id)
                    .filter(|profile| profile.enabled)
                    .ok_or(DomainError::MissingProfile)?;
                let _ = profile;
                candidate.active_profile = Some(profile_id);
                events.push(CoreEvent::ProfileActivated { profile_id });
                contexts.extend(candidate.active_workspace_by_monitor.iter().map(
                    |(monitor_id, workspace_id)| LayoutContext {
                        monitor_id: *monitor_id,
                        workspace_id: *workspace_id,
                    },
                ));
            }
            CoreCommand::SelectLayout { context, layout_id } => {
                validate_context(&candidate, context)?;
                candidate
                    .workspaces
                    .get_mut(&context.workspace_id)
                    .ok_or(DomainError::MissingWorkspace)?
                    .preferences
                    .preferred_layout = Some(layout_id.as_str().to_owned());
                events.push(CoreEvent::LayoutSelected { context, layout_id });
                contexts.push(context);
            }
            CoreCommand::RecomputeLayout { context } => contexts.push(context),
            CoreCommand::ReorderWindow {
                context,
                window_id,
                logical_order,
            } => {
                reorder_window(&mut candidate, context, window_id, logical_order)?;
                events.push(CoreEvent::WindowReordered {
                    context,
                    window_id,
                    logical_order,
                });
                contexts.push(context);
            }
            CoreCommand::PromoteWindowToMaster { context, window_id } => {
                reorder_window(&mut candidate, context, window_id, 0)?;
                events.push(CoreEvent::WindowPromotedToMaster { context, window_id });
                contexts.push(context);
            }
            CoreCommand::SwapWindows {
                context,
                first,
                second,
            } => {
                swap_windows(&mut candidate, context, first, second)?;
                events.push(CoreEvent::WindowsSwapped {
                    context,
                    first,
                    second,
                });
                contexts.push(context);
            }
        }

        self.calculate_contexts(&mut candidate, contexts, &mut events)?;
        candidate.validate()?;
        self.state = candidate;
        Ok(events)
    }
}

fn validate_context(state: &DesktopState, context: LayoutContext) -> Result<(), CoreError> {
    if !state
        .monitors
        .get(&context.monitor_id)
        .is_some_and(|monitor| monitor.available)
    {
        return Err(DomainError::MissingMonitor.into());
    }
    if !state
        .workspaces
        .get(&context.workspace_id)
        .is_some_and(|workspace| workspace.available)
    {
        return Err(DomainError::MissingWorkspace.into());
    }
    Ok(())
}

fn window_context(state: &DesktopState, id: WindowId) -> Result<LayoutContext, CoreError> {
    let window = state.windows.get(&id).ok_or(DomainError::MissingWindow)?;
    Ok(LayoutContext {
        monitor_id: window.monitor,
        workspace_id: window.workspace,
    })
}

fn eligible_windows(state: &DesktopState, context: LayoutContext) -> Vec<Window> {
    let mut windows: Vec<_> = state
        .windows
        .values()
        .filter(|window| {
            window.monitor == context.monitor_id
                && (window.workspace == context.workspace_id || window.observed.sticky)
                && matches!(&window.management, WindowManagement::Tiled)
                && !window.observed.minimized
                && window.observed.visibility != Some(Visibility::Hidden)
                && !is_special_window(window.classification.window_type)
                && !state.relations.iter().any(|relation| {
                    relation.from == window.id
                        && matches!(
                            relation.kind,
                            RelationKind::TransientFor | RelationKind::DialogOf
                        )
                })
        })
        .cloned()
        .collect();
    windows.sort_by_key(|window| (window.order, window.id));
    windows
}

fn is_special_window(window_type: Option<WindowType>) -> bool {
    matches!(
        window_type,
        Some(
            WindowType::Dialog
                | WindowType::Utility
                | WindowType::Dock
                | WindowType::Desktop
                | WindowType::Splash
                | WindowType::Toolbar
                | WindowType::Menu
                | WindowType::Tooltip
                | WindowType::Notification
                | WindowType::Combo
                | WindowType::DropdownMenu
                | WindowType::PopupMenu
                | WindowType::DragAndDrop
        )
    )
}

fn reorder_window(
    state: &mut DesktopState,
    context: LayoutContext,
    id: WindowId,
    target_order: u32,
) -> Result<(), CoreError> {
    validate_context(state, context)?;
    let target = state.windows.get(&id).ok_or(DomainError::MissingWindow)?;
    if target.monitor != context.monitor_id
        || (target.workspace != context.workspace_id && !target.observed.sticky)
        || !eligible_windows(state, context)
            .iter()
            .any(|window| window.id == id)
    {
        return Err(DomainError::InvalidTransition(
            "window is not eligible in the selected context",
        )
        .into());
    }
    let mut ordered: Vec<_> = eligible_windows(state, context)
        .into_iter()
        .map(|window| (window.order, window.id))
        .collect();
    ordered.sort();
    let current_index = ordered
        .iter()
        .position(|(_, window_id)| *window_id == id)
        .ok_or(DomainError::MissingWindow)?;
    let target_index = usize::try_from(target_order)
        .map_err(|_| DomainError::InvalidTransition("logical order is out of range"))?;
    if target_index >= ordered.len() {
        return Err(DomainError::InvalidTransition("logical order is out of range").into());
    }
    let item = ordered.remove(current_index);
    ordered.insert(target_index, item);
    write_logical_order(state, &ordered)?;
    Ok(())
}

fn swap_windows(
    state: &mut DesktopState,
    context: LayoutContext,
    first: WindowId,
    second: WindowId,
) -> Result<(), CoreError> {
    validate_context(state, context)?;
    if first == second {
        return Err(DomainError::InvalidTransition("cannot swap a window with itself").into());
    }
    if [first, second].iter().any(|id| {
        state.windows.get(id).is_none_or(|window| {
            window.monitor != context.monitor_id
                || (window.workspace != context.workspace_id && !window.observed.sticky)
                || !eligible_windows(state, context)
                    .iter()
                    .any(|eligible| eligible.id == *id)
        })
    }) {
        return Err(DomainError::InvalidTransition(
            "windows must be eligible in the selected monitor/workspace context",
        )
        .into());
    }
    for id in [first, second] {
        let window = state.windows.get(&id).ok_or(DomainError::MissingWindow)?;
        if !matches!(&window.management, WindowManagement::Tiled) {
            return Err(DomainError::InvalidTransition("only tiled windows can be swapped").into());
        }
    }
    let mut ordered: Vec<_> = eligible_windows(state, context)
        .into_iter()
        .map(|window| (window.order, window.id))
        .collect();
    ordered.sort();
    let first_index = ordered
        .iter()
        .position(|(_, id)| *id == first)
        .ok_or(DomainError::MissingWindow)?;
    let second_index = ordered
        .iter()
        .position(|(_, id)| *id == second)
        .ok_or(DomainError::MissingWindow)?;
    ordered.swap(first_index, second_index);
    write_logical_order(state, &ordered)?;
    Ok(())
}

fn write_logical_order(
    state: &mut DesktopState,
    ordered: &[(u32, WindowId)],
) -> Result<(), CoreError> {
    for (index, (_, id)) in ordered.iter().enumerate() {
        let order = u32::try_from(index)
            .map_err(|_| DomainError::InvalidTransition("too many windows for logical ordering"))?;
        if let Some(window) = state.windows.get_mut(id) {
            window.order = order;
            if let Some(desired) = window.desired.as_mut() {
                desired.order = order;
            }
        }
    }
    Ok(())
}

/// Public boundary for a Core service.
pub trait CoreService {
    fn snapshot(&self) -> &DesktopState;
    fn dispatch(&mut self, command: CoreCommand) -> Result<Vec<CoreEvent>, CoreError>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use ktile_layouts::{BoundsScope, StackingGroup, StackingGroupKind, WindowPlacement};
    use ktile_model::{
        AppliedState, BackendWindowRef, Generation, GroupId, Monitor, MonitorGeometry,
        MonitorPreferences, ObservedWindowState, Orientation, Point, Scale, Size, SizeConstraints,
        WindowClassification, Workspace, WorkspacePreferences,
    };

    struct FullBoundsAlgorithm {
        id: LayoutId,
        fail: bool,
    }

    impl LayoutAlgorithm for FullBoundsAlgorithm {
        fn id(&self) -> &LayoutId {
            &self.id
        }

        fn calculate(&self, request: &LayoutRequest) -> Result<LayoutResult, LayoutError> {
            if self.fail {
                return Err(LayoutError::InvalidConfig);
            }
            let geometry = match &request.config {
                LayoutConfig::Maximized(config) => {
                    let area = request.bounds.work_area;
                    let twice = config
                        .outer_gap
                        .checked_mul(2)
                        .ok_or(LayoutError::ArithmeticOverflow)?;
                    Rect::new(
                        area.origin
                            .x
                            .checked_add(
                                i32::try_from(config.outer_gap)
                                    .map_err(|_| LayoutError::ArithmeticOverflow)?,
                            )
                            .ok_or(LayoutError::ArithmeticOverflow)?,
                        area.origin
                            .y
                            .checked_add(
                                i32::try_from(config.outer_gap)
                                    .map_err(|_| LayoutError::ArithmeticOverflow)?,
                            )
                            .ok_or(LayoutError::ArithmeticOverflow)?,
                        area.size
                            .width
                            .checked_sub(twice)
                            .ok_or(LayoutError::InsufficientGeometry)?,
                        area.size
                            .height
                            .checked_sub(twice)
                            .ok_or(LayoutError::InsufficientGeometry)?,
                    )
                    .map_err(|_| LayoutError::InsufficientGeometry)?
                }
                _ => match request.config.required_bounds_scope() {
                    BoundsScope::WorkArea => request.bounds.work_area,
                    BoundsScope::Screen => request.bounds.screen_bounds,
                },
            };
            let kind = match &request.config {
                LayoutConfig::Maximized(_) => StackingGroupKind::Maximized,
                LayoutConfig::Fullscreen => StackingGroupKind::Fullscreen,
                LayoutConfig::MasterStack(_) => StackingGroupKind::Overflow,
            };
            let group_id = GroupId(900);
            let placements: Vec<_> = request
                .windows
                .iter()
                .enumerate()
                .map(|(index, window)| WindowPlacement {
                    window_id: window.id,
                    geometry,
                    logical_order: window.logical_order,
                    z_order: u32::try_from(index).unwrap(),
                    stacking_group: (request.windows.len() > 1).then_some(group_id),
                })
                .collect();
            let stacking_groups = if request.windows.len() > 1 {
                vec![StackingGroup {
                    id: group_id,
                    kind,
                    members: request.windows.iter().map(|window| window.id).collect(),
                }]
            } else {
                vec![]
            };
            Ok(LayoutResult {
                bounds_scope: request.config.required_bounds_scope(),
                placements,
                stacking_groups,
            })
        }
    }

    fn window(id: u64, workspace: WorkspaceId, monitor: MonitorId) -> Window {
        Window {
            id: WindowId(id),
            backend_ref: BackendWindowRef {
                backend_identifier: "test".into(),
                native_identifier: format!("window-{id}"),
                generation: Generation(1),
            },
            workspace,
            monitor,
            geometry: Rect::new(10, 10, 600, 400).unwrap(),
            constraints: SizeConstraints::default(),
            classification: WindowClassification::default(),
            management: WindowManagement::Tiled,
            observed: ObservedWindowState::default(),
            desired: None,
            applied: AppliedState::Unknown,
            manual_override: None,
            group: None,
            order: u32::try_from(id - 1).unwrap(),
        }
    }

    fn state() -> DesktopState {
        let mut state = DesktopState::default();
        state.workspaces.insert(
            WorkspaceId(1),
            Workspace {
                id: WorkspaceId(1),
                name: "Workspace 1".into(),
                backend_index: 0,
                available: true,
                preferences: WorkspacePreferences::default(),
            },
        );
        state.monitors.insert(
            MonitorId(1),
            Monitor {
                id: MonitorId(1),
                backend_identifier: "monitor-1".into(),
                geometry: MonitorGeometry {
                    global_origin: Point::new(0, 0),
                    size: Size::new(1920, 1080).unwrap(),
                    work_area: Rect::new(0, 40, 1920, 1040).unwrap(),
                },
                scale: Scale::new(1, 1).unwrap(),
                orientation: Orientation::Normal,
                primary: true,
                available: true,
                preferences: MonitorPreferences::default(),
            },
        );
        state
            .active_workspace_by_monitor
            .insert(MonitorId(1), WorkspaceId(1));
        state
            .windows
            .insert(WindowId(1), window(1, WorkspaceId(1), MonitorId(1)));
        state
    }

    fn dispatcher(fail: bool) -> CoreDispatcher {
        let id = LayoutId::new("vertical-right").unwrap();
        let mut registry = LayoutRegistry::new();
        registry
            .register(id.clone(), Arc::new(FullBoundsAlgorithm { id, fail }))
            .unwrap();
        CoreDispatcher::with_default_factory(state(), registry).unwrap()
    }

    fn dispatcher_for(state: DesktopState, layout_name: &str, fail: bool) -> CoreDispatcher {
        let id = LayoutId::new(layout_name).unwrap();
        let mut registry = LayoutRegistry::new();
        registry
            .register(id.clone(), Arc::new(FullBoundsAlgorithm { id, fail }))
            .unwrap();
        CoreDispatcher::with_default_factory(state, registry).unwrap()
    }

    #[test]
    fn built_in_registry_exposes_exactly_six_v1_layouts() {
        let registry = LayoutRegistry::with_builtins().unwrap();
        for id in [
            "vertical-left",
            "vertical-right",
            "horizontal-top",
            "horizontal-bottom",
            "maximized",
            "fullscreen",
        ] {
            let layout_id = LayoutId::new(id).unwrap();
            assert_eq!(registry.resolve(&layout_id).unwrap().id(), &layout_id);
        }
        assert_eq!(registry.algorithms.len(), 6);
    }

    #[test]
    fn built_in_layout_dispatch_updates_desired_but_not_applied_state() {
        let mut service =
            CoreDispatcher::with_default_factory(state(), LayoutRegistry::with_builtins().unwrap())
                .unwrap();
        let events = service
            .dispatch(CoreCommand::RecomputeLayout {
                context: LayoutContext {
                    monitor_id: MonitorId(1),
                    workspace_id: WorkspaceId(1),
                },
            })
            .unwrap();
        assert!(
            events
                .iter()
                .any(|event| matches!(event, CoreEvent::LayoutCalculated { .. }))
        );
        assert!(service.snapshot().windows[&WindowId(1)].desired.is_some());
        assert_eq!(
            service.snapshot().windows[&WindowId(1)].applied,
            AppliedState::Unknown
        );
    }

    #[test]
    fn dispatcher_constructors_accept_valid_initial_state() {
        let initial = state();
        let mut registry = LayoutRegistry::new();
        let id = LayoutId::new("vertical-right").unwrap();
        registry
            .register(
                id.clone(),
                Arc::new(FullBoundsAlgorithm { id, fail: false }),
            )
            .unwrap();

        let dispatcher =
            CoreDispatcher::new(initial.clone(), registry, DefaultLayoutRequestFactory)
                .expect("valid initial state must be accepted");

        assert_eq!(dispatcher.snapshot(), &initial);
    }

    #[test]
    fn dispatcher_new_rejects_invalid_initial_state() {
        let mut invalid = state();
        invalid.workspaces.remove(&WorkspaceId(1));

        let result =
            CoreDispatcher::new(invalid, LayoutRegistry::new(), DefaultLayoutRequestFactory);

        assert!(matches!(
            result,
            Err(CoreError::Domain(DomainError::MissingWorkspace))
        ));
    }

    #[test]
    fn dispatcher_default_factory_rejects_invalid_initial_state() {
        let mut invalid = state();
        invalid.workspaces.remove(&WorkspaceId(1));

        let result = CoreDispatcher::with_default_factory(invalid, LayoutRegistry::new());

        assert!(matches!(
            result,
            Err(CoreError::Domain(DomainError::MissingWorkspace))
        ));
    }

    #[test]
    fn registry_rejects_duplicate_layout_ids() {
        let id = LayoutId::new("vertical-right").unwrap();
        let mut registry = LayoutRegistry::new();
        registry
            .register(
                id.clone(),
                Arc::new(FullBoundsAlgorithm {
                    id: id.clone(),
                    fail: false,
                }),
            )
            .unwrap();
        assert_eq!(
            registry.register(
                id.clone(),
                Arc::new(FullBoundsAlgorithm {
                    id: id.clone(),
                    fail: false
                })
            ),
            Err(CoreError::DuplicateLayout(id))
        );
    }

    #[test]
    fn recompute_emits_request_and_calculated_result_for_exact_context() {
        let mut service = dispatcher(false);
        let events = service
            .dispatch(CoreCommand::RecomputeLayout {
                context: LayoutContext {
                    monitor_id: MonitorId(1),
                    workspace_id: WorkspaceId(1),
                },
            })
            .unwrap();
        assert!(matches!(&events[0], CoreEvent::LayoutRequested { .. }));
        assert!(matches!(&events[1], CoreEvent::LayoutCalculated { .. }));
        assert!(
            events
                .iter()
                .any(|event| matches!(event, CoreEvent::LayoutCalculated { .. }))
        );
        assert_eq!(
            service.snapshot().windows[&WindowId(1)]
                .desired
                .as_ref()
                .unwrap()
                .geometry,
            Rect::new(0, 40, 1920, 1040).unwrap()
        );
    }

    #[test]
    fn failed_algorithm_keeps_state_unchanged() {
        let mut service = dispatcher(true);
        let before = service.snapshot().clone();
        let result = service.dispatch(CoreCommand::RecomputeLayout {
            context: LayoutContext {
                monitor_id: MonitorId(1),
                workspace_id: WorkspaceId(1),
            },
        });
        assert_eq!(result, Err(CoreError::Layout(LayoutError::InvalidConfig)));
        assert_eq!(service.snapshot(), &before);
    }

    #[test]
    fn selection_is_workspace_scoped_and_overrides_monitor_preference() {
        let mut service = dispatcher(false);
        let context = LayoutContext {
            monitor_id: MonitorId(1),
            workspace_id: WorkspaceId(1),
        };
        let events = service
            .dispatch(CoreCommand::SelectLayout {
                context,
                layout_id: LayoutId::new("vertical-right").unwrap(),
            })
            .unwrap();
        assert!(matches!(events[0], CoreEvent::LayoutSelected { .. }));
        assert_eq!(
            service.snapshot().workspaces[&WorkspaceId(1)]
                .preferences
                .preferred_layout
                .as_deref(),
            Some("vertical-right")
        );
    }

    #[test]
    fn set_window_mode_preserves_caller_session_identifier() {
        let mut service = dispatcher(false);
        let geometry = Rect::new(20, 30, 500, 400).unwrap();
        service
            .dispatch(CoreCommand::SetWindowMode {
                window_id: WindowId(1),
                mode: WindowMode::Floating,
                floating_geometry: Some(geometry),
                session_identifier: "session-a".into(),
            })
            .unwrap();
        assert_eq!(
            service.snapshot().windows[&WindowId(1)]
                .manual_override
                .as_ref()
                .unwrap()
                .session_identifier,
            "session-a"
        );
    }

    #[test]
    fn reorder_rejects_floating_windows() {
        let mut service = dispatcher(false);
        let mut candidate = service.snapshot().clone();
        let item = candidate.windows.get_mut(&WindowId(1)).unwrap();
        item.management = WindowManagement::Floating(ktile_model::FloatingState {
            geometry: item.geometry,
            reason: ktile_model::FloatingReason::UserChoice,
            origin: ktile_model::FloatingOrigin::Manual,
        });
        service.state = candidate;
        assert!(
            service
                .dispatch(CoreCommand::PromoteWindowToMaster {
                    context: LayoutContext {
                        monitor_id: MonitorId(1),
                        workspace_id: WorkspaceId(1)
                    },
                    window_id: WindowId(1)
                })
                .is_err()
        );
    }
    #[test]
    fn eligibility_filters_hidden_minimized_special_transient_and_floating_windows() {
        let mut candidate = state();
        candidate.workspaces.insert(
            WorkspaceId(2),
            Workspace {
                id: WorkspaceId(2),
                name: "Workspace 2".into(),
                backend_index: 1,
                available: true,
                preferences: WorkspacePreferences::default(),
            },
        );

        let mut hidden = window(2, WorkspaceId(1), MonitorId(1));
        hidden.observed.visibility = Some(Visibility::Hidden);
        candidate.windows.insert(hidden.id, hidden);

        let mut minimized = window(3, WorkspaceId(1), MonitorId(1));
        minimized.observed.minimized = true;
        candidate.windows.insert(minimized.id, minimized);

        let mut dialog = window(4, WorkspaceId(1), MonitorId(1));
        dialog.classification.window_type = Some(WindowType::Dialog);
        candidate.windows.insert(dialog.id, dialog);

        let transient = window(5, WorkspaceId(1), MonitorId(1));
        candidate.windows.insert(transient.id, transient);
        candidate.relations.push(ktile_model::WindowRelation {
            from: WindowId(5),
            to: WindowId(1),
            kind: RelationKind::TransientFor,
        });

        let mut floating = window(6, WorkspaceId(1), MonitorId(1));
        floating.management = WindowManagement::Floating(ktile_model::FloatingState {
            geometry: floating.geometry,
            reason: ktile_model::FloatingReason::UserChoice,
            origin: ktile_model::FloatingOrigin::Manual,
        });
        candidate.windows.insert(floating.id, floating);

        let mut sticky = window(7, WorkspaceId(2), MonitorId(1));
        sticky.observed.sticky = true;
        candidate.windows.insert(sticky.id, sticky);

        let eligible = eligible_windows(
            &candidate,
            LayoutContext {
                monitor_id: MonitorId(1),
                workspace_id: WorkspaceId(1),
            },
        );
        let ids: Vec<_> = eligible.iter().map(|value| value.id).collect();
        assert_eq!(ids, vec![WindowId(1), WindowId(7)]);
    }

    #[test]
    fn request_factory_resolves_workspace_then_monitor_then_profile_preferences() {
        let mut candidate = state();
        candidate
            .workspaces
            .get_mut(&WorkspaceId(1))
            .unwrap()
            .preferences = WorkspacePreferences {
            preferred_layout: Some("vertical-left".into()),
            inner_gap: Some(4),
            outer_gap: Some(5),
            master_capacity: Some(2),
            slave_capacity: Some(6),
            master_ratio: Some(Ratio::new(2, 5).unwrap()),
            master_proportions: BTreeMap::new(),
            slave_proportions: BTreeMap::new(),
        };
        candidate
            .monitors
            .get_mut(&MonitorId(1))
            .unwrap()
            .preferences = MonitorPreferences {
            preferred_layout: Some("vertical-right".into()),
            inner_gap: Some(8),
            outer_gap: Some(9),
            master_capacity: Some(3),
            slave_capacity: Some(7),
            master_ratio: Some(Ratio::new(1, 3).unwrap()),
            master_proportions: BTreeMap::new(),
            slave_proportions: BTreeMap::new(),
        };
        candidate.profiles.insert(
            ProfileId(1),
            ktile_model::Profile {
                id: ProfileId(1),
                name: "Default".into(),
                enabled: true,
                preferences: ktile_model::ProfilePreferences {
                    default_layout: Some("horizontal-top".into()),
                    inner_gap: Some(12),
                    outer_gap: Some(13),
                    master_capacity: Some(4),
                    slave_capacity: Some(8),
                    master_ratio: Some(Ratio::new(1, 4).unwrap()),
                    master_proportions: BTreeMap::new(),
                    slave_proportions: BTreeMap::new(),
                },
                rules: Default::default(),
            },
        );
        candidate.active_profile = Some(ProfileId(1));
        let context = LayoutContext {
            monitor_id: MonitorId(1),
            workspace_id: WorkspaceId(1),
        };
        let factory = DefaultLayoutRequestFactory;

        let workspace_request = factory.build(&candidate, context, &[]).unwrap();
        assert_eq!(workspace_request.layout_id.as_str(), "vertical-left");
        assert_eq!(
            workspace_request.config,
            LayoutConfig::MasterStack(MasterStackConfig {
                orientation: MasterStackOrientation::VerticalLeft,
                master_capacity: 2,
                slave_capacity: 6,
                master_ratio: Ratio::new(2, 5).unwrap(),
                master_proportions: BTreeMap::new(),
                slave_proportions: BTreeMap::new(),
                inner_gap: 4,
                outer_gap: 5,
            })
        );

        candidate
            .workspaces
            .get_mut(&WorkspaceId(1))
            .unwrap()
            .preferences = WorkspacePreferences::default();
        let monitor_request = factory.build(&candidate, context, &[]).unwrap();
        assert_eq!(monitor_request.layout_id.as_str(), "vertical-right");
        assert_eq!(
            monitor_request.config,
            LayoutConfig::MasterStack(MasterStackConfig {
                orientation: MasterStackOrientation::VerticalRight,
                master_capacity: 3,
                slave_capacity: 7,
                master_ratio: Ratio::new(1, 3).unwrap(),
                master_proportions: BTreeMap::new(),
                slave_proportions: BTreeMap::new(),
                inner_gap: 8,
                outer_gap: 9,
            })
        );

        candidate
            .monitors
            .get_mut(&MonitorId(1))
            .unwrap()
            .preferences = MonitorPreferences::default();
        let profile_request = factory.build(&candidate, context, &[]).unwrap();
        assert_eq!(profile_request.layout_id.as_str(), "horizontal-top");
        assert_eq!(
            profile_request.config,
            LayoutConfig::MasterStack(MasterStackConfig {
                orientation: MasterStackOrientation::HorizontalTop,
                master_capacity: 4,
                slave_capacity: 8,
                master_ratio: Ratio::new(1, 4).unwrap(),
                master_proportions: BTreeMap::new(),
                slave_proportions: BTreeMap::new(),
                inner_gap: 12,
                outer_gap: 13,
            })
        );
    }
    #[test]
    fn request_factory_merges_window_proportions_per_id_by_scope_precedence() {
        let mut candidate = state();
        candidate
            .windows
            .insert(WindowId(2), window(2, WorkspaceId(1), MonitorId(1)));
        candidate
            .windows
            .insert(WindowId(3), window(3, WorkspaceId(1), MonitorId(1)));
        let profile =
            candidate
                .profiles
                .entry(ProfileId(1))
                .or_insert_with(|| ktile_model::Profile {
                    id: ProfileId(1),
                    name: "Default".into(),
                    enabled: true,
                    preferences: ktile_model::ProfilePreferences::default(),
                    rules: Default::default(),
                });
        profile.preferences.master_proportions = BTreeMap::from([
            (WindowId(1), Ratio::new(1, 4).unwrap()),
            (WindowId(2), Ratio::new(1, 5).unwrap()),
            (WindowId(3), Ratio::new(2, 5).unwrap()),
        ]);
        profile.preferences.slave_proportions = BTreeMap::from([
            (WindowId(1), Ratio::new(1, 2).unwrap()),
            (WindowId(2), Ratio::new(2, 5).unwrap()),
            (WindowId(3), Ratio::new(3, 5).unwrap()),
        ]);
        candidate.active_profile = Some(ProfileId(1));
        let monitor = &mut candidate
            .monitors
            .get_mut(&MonitorId(1))
            .unwrap()
            .preferences;
        monitor.master_proportions = BTreeMap::from([
            (WindowId(1), Ratio::new(1, 2).unwrap()),
            (WindowId(2), Ratio::new(2, 3).unwrap()),
        ]);
        monitor.slave_proportions = BTreeMap::from([
            (WindowId(1), Ratio::new(2, 5).unwrap()),
            (WindowId(2), Ratio::new(1, 4).unwrap()),
        ]);
        let workspace = &mut candidate
            .workspaces
            .get_mut(&WorkspaceId(1))
            .unwrap()
            .preferences;
        workspace.master_proportions = BTreeMap::from([
            (WindowId(1), Ratio::new(3, 4).unwrap()),
            (WindowId(90), Ratio::new(5, 6).unwrap()),
        ]);
        workspace.slave_proportions = BTreeMap::from([
            (WindowId(1), Ratio::new(1, 3).unwrap()),
            (WindowId(90), Ratio::new(4, 5).unwrap()),
        ]);
        let request = DefaultLayoutRequestFactory
            .build(
                &candidate,
                LayoutContext {
                    monitor_id: MonitorId(1),
                    workspace_id: WorkspaceId(1),
                },
                &[],
            )
            .unwrap();
        let LayoutConfig::MasterStack(config) = request.config else {
            panic!("expected master-stack configuration");
        };
        assert_eq!(
            config.master_proportions,
            BTreeMap::from([
                (WindowId(1), Ratio::new(3, 4).unwrap()),
                (WindowId(2), Ratio::new(2, 3).unwrap()),
                (WindowId(3), Ratio::new(2, 5).unwrap()),
                (WindowId(90), Ratio::new(5, 6).unwrap()),
            ])
        );
        assert_eq!(
            config.slave_proportions,
            BTreeMap::from([
                (WindowId(1), Ratio::new(1, 3).unwrap()),
                (WindowId(2), Ratio::new(1, 4).unwrap()),
                (WindowId(3), Ratio::new(3, 5).unwrap()),
                (WindowId(90), Ratio::new(4, 5).unwrap()),
            ])
        );
    }

    #[test]
    fn reorder_and_swap_preserve_proportions_by_window_identity() {
        let mut candidate = state();
        candidate
            .windows
            .insert(WindowId(2), window(2, WorkspaceId(1), MonitorId(1)));
        let master = BTreeMap::from([
            (WindowId(1), Ratio::new(2, 3).unwrap()),
            (WindowId(2), Ratio::new(3, 4).unwrap()),
        ]);
        let slave = BTreeMap::from([
            (WindowId(1), Ratio::new(1, 3).unwrap()),
            (WindowId(2), Ratio::new(1, 4).unwrap()),
        ]);
        let preferences = &mut candidate
            .workspaces
            .get_mut(&WorkspaceId(1))
            .unwrap()
            .preferences;
        preferences.master_proportions = master.clone();
        preferences.slave_proportions = slave.clone();
        let context = LayoutContext {
            monitor_id: MonitorId(1),
            workspace_id: WorkspaceId(1),
        };
        reorder_window(&mut candidate, context, WindowId(2), 0).unwrap();
        assert_eq!(
            candidate.workspaces[&WorkspaceId(1)]
                .preferences
                .master_proportions,
            master
        );
        assert_eq!(
            candidate.workspaces[&WorkspaceId(1)]
                .preferences
                .slave_proportions,
            slave
        );
        swap_windows(&mut candidate, context, WindowId(1), WindowId(2)).unwrap();
        assert_eq!(
            candidate.workspaces[&WorkspaceId(1)]
                .preferences
                .master_proportions,
            master
        );
        assert_eq!(
            candidate.workspaces[&WorkspaceId(1)]
                .preferences
                .slave_proportions,
            slave
        );
    }

    #[test]
    fn proportion_preferences_do_not_change_maximized_or_fullscreen_configs() {
        let context = LayoutContext {
            monitor_id: MonitorId(1),
            workspace_id: WorkspaceId(1),
        };
        for (layout, expected) in [
            (
                "maximized",
                LayoutConfig::Maximized(MaximizedConfig { outer_gap: 0 }),
            ),
            ("fullscreen", LayoutConfig::Fullscreen),
        ] {
            let mut candidate = state();
            let preferences = &mut candidate
                .workspaces
                .get_mut(&WorkspaceId(1))
                .unwrap()
                .preferences;
            preferences.preferred_layout = Some(layout.to_owned());
            preferences.master_proportions =
                BTreeMap::from([(WindowId(1), Ratio::new(2, 3).unwrap())]);
            preferences.slave_proportions =
                BTreeMap::from([(WindowId(1), Ratio::new(3, 4).unwrap())]);
            let request = DefaultLayoutRequestFactory
                .build(&candidate, context, &[])
                .unwrap();
            assert_eq!(
                request.config, expected,
                "layout {layout} must not consume master/slave weights"
            );
        }
    }

    #[test]
    fn recompute_isolated_to_the_explicit_workspace_context() {
        let mut candidate = state();
        candidate.workspaces.insert(
            WorkspaceId(2),
            Workspace {
                id: WorkspaceId(2),
                name: "Workspace 2".into(),
                backend_index: 1,
                available: true,
                preferences: WorkspacePreferences::default(),
            },
        );
        candidate
            .windows
            .insert(WindowId(2), window(2, WorkspaceId(2), MonitorId(1)));
        let mut service = dispatcher_for(candidate, "vertical-right", false);
        let events = service
            .dispatch(CoreCommand::RecomputeLayout {
                context: LayoutContext {
                    monitor_id: MonitorId(1),
                    workspace_id: WorkspaceId(1),
                },
            })
            .unwrap();
        let CoreEvent::LayoutRequested { request, context } = &events[0] else {
            panic!("expected LayoutRequested event");
        };
        assert_eq!(context.workspace_id, WorkspaceId(1));
        assert_eq!(
            request
                .windows
                .iter()
                .map(|window| window.id)
                .collect::<Vec<_>>(),
            vec![WindowId(1)]
        );
    }

    #[test]
    fn reorder_promote_and_swap_are_context_scoped_and_update_logical_order() {
        let mut candidate = state();
        candidate
            .workspaces
            .get_mut(&WorkspaceId(1))
            .unwrap()
            .preferences
            .preferred_layout = Some("maximized".into());
        candidate
            .windows
            .insert(WindowId(2), window(2, WorkspaceId(1), MonitorId(1)));
        candidate
            .windows
            .insert(WindowId(3), window(3, WorkspaceId(1), MonitorId(1)));
        let context = LayoutContext {
            monitor_id: MonitorId(1),
            workspace_id: WorkspaceId(1),
        };
        let mut service = dispatcher_for(candidate, "maximized", false);

        let reordered = service
            .dispatch(CoreCommand::ReorderWindow {
                context,
                window_id: WindowId(3),
                logical_order: 0,
            })
            .unwrap();
        assert!(matches!(
            reordered.first(),
            Some(CoreEvent::WindowReordered { context: event_context, .. })
                if *event_context == context
        ));
        assert_eq!(service.snapshot().windows[&WindowId(3)].order, 0);
        assert_eq!(service.snapshot().windows[&WindowId(1)].order, 1);
        assert_eq!(service.snapshot().windows[&WindowId(2)].order, 2);

        service
            .dispatch(CoreCommand::PromoteWindowToMaster {
                context,
                window_id: WindowId(2),
            })
            .unwrap();
        assert_eq!(service.snapshot().windows[&WindowId(2)].order, 0);
        assert_eq!(service.snapshot().windows[&WindowId(3)].order, 1);
        assert_eq!(service.snapshot().windows[&WindowId(1)].order, 2);

        service
            .dispatch(CoreCommand::SwapWindows {
                context,
                first: WindowId(1),
                second: WindowId(3),
            })
            .unwrap();
        assert_eq!(service.snapshot().windows[&WindowId(2)].order, 0);
        assert_eq!(service.snapshot().windows[&WindowId(1)].order, 1);
        assert_eq!(service.snapshot().windows[&WindowId(3)].order, 2);

        let before = service.snapshot().clone();
        assert!(
            service
                .dispatch(CoreCommand::SwapWindows {
                    context,
                    first: WindowId(1),
                    second: WindowId(1),
                })
                .is_err()
        );
        assert_eq!(service.snapshot(), &before);
    }

    #[test]
    fn ordering_command_rejects_a_window_outside_the_supplied_context() {
        let mut candidate = state();
        candidate.workspaces.insert(
            WorkspaceId(2),
            Workspace {
                id: WorkspaceId(2),
                name: "Workspace 2".into(),
                backend_index: 1,
                available: true,
                preferences: WorkspacePreferences::default(),
            },
        );
        let mut service = dispatcher_for(candidate, "vertical-right", false);
        let before = service.snapshot().clone();
        let result = service.dispatch(CoreCommand::PromoteWindowToMaster {
            context: LayoutContext {
                monitor_id: MonitorId(1),
                workspace_id: WorkspaceId(2),
            },
            window_id: WindowId(1),
        });
        assert!(result.is_err());
        assert_eq!(service.snapshot(), &before);
    }
}
