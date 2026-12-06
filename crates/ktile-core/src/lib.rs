//! Backend-independent contracts for Ktile domain orchestration.
//!
//! This crate defines command/event vocabulary and the service boundary only.
//! It contains no dispatcher, policy engine, backend, runtime or I/O.

use ktile_layouts::{LayoutError, LayoutId, LayoutRequest, LayoutResult};
use ktile_model::{DesktopState, DomainError, MonitorId, ProfileId, Rect, WindowId, WindowMode};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoreCommand {
    SetWindowMode {
        window_id: WindowId,
        mode: WindowMode,
        floating_geometry: Option<Rect>,
    },
    ActivateProfile {
        profile_id: ProfileId,
    },
    SelectLayout {
        monitor_id: MonitorId,
        layout_id: LayoutId,
    },
    RecomputeLayout {
        monitor_id: MonitorId,
    },
    ReorderWindow {
        window_id: WindowId,
        logical_order: u32,
    },
    PromoteWindowToMaster {
        window_id: WindowId,
    },
    SwapWindows {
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
        monitor_id: MonitorId,
        layout_id: LayoutId,
    },
    /// A request emitted by Core contains only eligible tiled windows for one context.
    LayoutRequested {
        monitor_id: MonitorId,
        request: LayoutRequest,
    },
    LayoutApplied {
        monitor_id: MonitorId,
        result: LayoutResult,
    },
    WindowReordered {
        window_id: WindowId,
        logical_order: u32,
    },
    WindowPromotedToMaster {
        window_id: WindowId,
    },
    WindowsSwapped {
        first: WindowId,
        second: WindowId,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoreError {
    Domain(DomainError),
    Layout(LayoutError),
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
        }
    }
}

impl std::error::Error for CoreError {}

/// Public boundary for a future Core service.
///
/// Implementations must be atomic: on success, publish the complete validated
/// state transition and its complete event list. On error, preserve the
/// pre-dispatch snapshot and publish no events. Any emitted layout request
/// contains only eligible tiled windows for the selected monitor/workspace context.
pub trait CoreService {
    fn snapshot(&self) -> &DesktopState;
    fn dispatch(&mut self, command: CoreCommand) -> Result<Vec<CoreEvent>, CoreError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commands_are_backend_independent_data() {
        let command = CoreCommand::SetWindowMode {
            window_id: WindowId(7),
            mode: WindowMode::Floating,
            floating_geometry: None,
        };
        assert_eq!(
            command,
            CoreCommand::SetWindowMode {
                window_id: WindowId(7),
                mode: WindowMode::Floating,
                floating_geometry: None,
            }
        );
    }

    #[test]
    fn profile_commands_preserve_typed_identity() {
        let command = CoreCommand::ActivateProfile {
            profile_id: ProfileId(3),
        };
        assert!(matches!(
            command,
            CoreCommand::ActivateProfile {
                profile_id: ProfileId(3)
            }
        ));
    }

    #[test]
    fn ordering_commands_are_explicit_contract_values() {
        assert_eq!(
            CoreCommand::ReorderWindow {
                window_id: WindowId(1),
                logical_order: 4,
            },
            CoreCommand::ReorderWindow {
                window_id: WindowId(1),
                logical_order: 4,
            }
        );
        assert!(matches!(
            CoreCommand::PromoteWindowToMaster {
                window_id: WindowId(2)
            },
            CoreCommand::PromoteWindowToMaster {
                window_id: WindowId(2)
            }
        ));
        assert!(matches!(
            CoreCommand::SwapWindows {
                first: WindowId(1),
                second: WindowId(2)
            },
            CoreCommand::SwapWindows {
                first: WindowId(1),
                second: WindowId(2)
            }
        ));
    }
}
