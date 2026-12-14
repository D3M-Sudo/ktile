use crate::{
    DomainError, DomainResult, Generation, GroupId, MonitorId, Rect, SizeConstraints, WindowId,
    WorkspaceId,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackendWindowRef {
    pub backend_identifier: String,
    pub native_identifier: String,
    pub generation: Generation,
}
impl BackendWindowRef {
    pub fn validate(&self) -> DomainResult<()> {
        if self.backend_identifier.trim().is_empty() || self.native_identifier.trim().is_empty() {
            return Err(DomainError::InvalidTransition(
                "backend window identifiers must not be empty",
            ));
        }
        Ok(())
    }
    pub fn is_same_generation(&self, other: &Self) -> bool {
        self.backend_identifier == other.backend_identifier
            && self.native_identifier == other.native_identifier
            && self.generation == other.generation
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowType {
    Normal,
    Dialog,
    Utility,
    Dock,
    Desktop,
    Splash,
    Toolbar,
    Menu,
    Tooltip,
    Notification,
    Combo,
    DropdownMenu,
    PopupMenu,
    DragAndDrop,
    Unknown,
}
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct WindowClassification {
    pub app_class: Option<String>,
    pub app_instance: Option<String>,
    pub window_type: Option<WindowType>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Visibility {
    Visible,
    Hidden,
    Unknown,
}
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ObservedWindowState {
    pub visibility: Option<Visibility>,
    pub minimized: bool,
    /// Whether the window is sticky across workspaces on its monitor.
    pub sticky: bool,
    pub maximized: bool,
    pub fullscreen: bool,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowMode {
    Tiled,
    Floating,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FloatingReason {
    UserChoice,
    Rule,
    DefaultPolicy,
    SpecialWindow,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FloatingOrigin {
    Manual,
    Automatic,
    Default,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FloatingState {
    pub geometry: Rect,
    pub reason: FloatingReason,
    pub origin: FloatingOrigin,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExclusionReason {
    UserRule,
    SystemWindow,
    UnsupportedWindowType,
    UserOverride,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnmanagedReason {
    BackendIncompatible,
    TemporaryError(String),
    BackendReferenceLost,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WindowManagement {
    Tiled,
    Floating(FloatingState),
    Excluded(ExclusionReason),
    Unmanaged(UnmanagedReason),
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManualOverride {
    pub mode: WindowMode,
    /// Session-scoped token. This value is not part of persisted preferences.
    pub session_identifier: String,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DesiredWindowState {
    pub mode: WindowMode,
    pub geometry: Rect,
    pub workspace: WorkspaceId,
    pub monitor: MonitorId,
    pub group: Option<GroupId>,
    pub order: u32,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppliedState {
    Unknown,
    Pending,
    Applied { geometry: Rect },
    Rejected { reason: String },
    Failed { reason: String },
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RelationKind {
    TransientFor,
    DialogOf,
    OwnedBy,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct WindowRelation {
    pub from: WindowId,
    pub to: WindowId,
    pub kind: RelationKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Window {
    pub id: WindowId,
    pub backend_ref: BackendWindowRef,
    pub workspace: WorkspaceId,
    pub monitor: MonitorId,
    /// Window geometry is local to the associated monitor.
    pub geometry: Rect,
    pub constraints: SizeConstraints,
    pub classification: WindowClassification,
    pub management: WindowManagement,
    pub observed: ObservedWindowState,
    pub desired: Option<DesiredWindowState>,
    pub applied: AppliedState,
    pub manual_override: Option<ManualOverride>,
    pub group: Option<GroupId>,
    pub order: u32,
}
impl Window {
    pub fn validate(&self) -> DomainResult<()> {
        self.backend_ref.validate()?;
        self.geometry.validate()?;
        self.constraints.validate()?;
        if self.geometry.size.width == 0 || self.geometry.size.height == 0 {
            return Err(DomainError::InvalidGeometry(
                "window dimensions must be positive",
            ));
        }
        if let WindowManagement::Floating(value) = &self.management {
            value.geometry.validate()?;
            if value.geometry != self.geometry {
                return Err(DomainError::InvalidTransition(
                    "floating state geometry must match window geometry",
                ));
            }
            if value.geometry.size.width == 0 || value.geometry.size.height == 0 {
                return Err(DomainError::InvalidGeometry(
                    "floating dimensions must be positive",
                ));
            }
        }
        if let Some(desired) = &self.desired {
            desired.geometry.validate()?;
            if desired.geometry.size.width == 0 || desired.geometry.size.height == 0 {
                return Err(DomainError::InvalidGeometry(
                    "desired dimensions must be positive",
                ));
            }
        }
        if let AppliedState::Applied { geometry } = &self.applied {
            geometry.validate()?;
        }
        if let Some(value) = &self.manual_override {
            if value.session_identifier.trim().is_empty() {
                return Err(DomainError::InvalidTransition(
                    "manual override session identifier must not be empty",
                ));
            }
            if self
                .desired
                .as_ref()
                .is_some_and(|desired| desired.mode != value.mode)
            {
                return Err(DomainError::InvalidTransition(
                    "manual override must match desired mode",
                ));
            }
        }
        Ok(())
    }
    pub fn accepts_backend_event(&self, reference: &BackendWindowRef) -> bool {
        self.backend_ref.is_same_generation(reference)
    }
    pub fn set_manual_override(&mut self, mode: WindowMode, session_identifier: impl Into<String>) {
        self.manual_override = Some(ManualOverride {
            mode,
            session_identifier: session_identifier.into(),
        });
    }
    pub fn clear_manual_override(&mut self) {
        self.manual_override = None;
    }
}
