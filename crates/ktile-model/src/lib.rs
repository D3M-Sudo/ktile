//! Backend-independent domain model for Ktile.
//!
//! This crate contains domain types, validation and state transitions only.
//! It has no dependency on a desktop protocol, GUI toolkit, IPC transport,
//! persistence format or asynchronous runtime.

mod error;
mod geometry;
mod ids;
mod profile;
mod rules;
mod state;
mod topology;
mod window;

pub use error::{DomainError, DomainResult};
pub use geometry::{AspectRatio, Point, Ratio, Rect, Size, SizeConstraints};
pub use ids::{
    BackendId, Generation, GroupId, MonitorId, ProfileId, RuleId, WindowId, WorkspaceId,
};
pub use profile::{Profile, ProfilePreferences};
pub use rules::{RuleAction, RuleContext, RuleMatcher, RuleScope, RuleSet, WindowRule};
pub use state::{DesktopState, WindowGroup, WindowGroupKind};
pub use topology::{
    Monitor, MonitorGeometry, MonitorPreferences, Orientation, Scale, Workspace,
    WorkspacePreferences,
};
pub use window::{
    AppliedState, BackendWindowRef, DesiredWindowState, ExclusionReason, FloatingOrigin,
    FloatingReason, FloatingState, ManualOverride, ObservedWindowState, RelationKind,
    UnmanagedReason, Visibility, Window, WindowClassification, WindowManagement, WindowMode,
    WindowRelation, WindowType,
};
