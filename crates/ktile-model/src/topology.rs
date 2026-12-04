use crate::{DomainError, DomainResult, MonitorId, Point, Rect, Size, WorkspaceId};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct WorkspacePreferences {
    pub preferred_layout: Option<String>,
    pub inner_gap: Option<u32>,
    pub outer_gap: Option<u32>,
}
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MonitorPreferences {
    pub preferred_layout: Option<String>,
    pub inner_gap: Option<u32>,
    pub outer_gap: Option<u32>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Workspace {
    pub id: WorkspaceId,
    pub name: String,
    /// Backend index is metadata, never identity.
    pub backend_index: u32,
    pub available: bool,
    pub preferences: WorkspacePreferences,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Scale { pub numerator: u32, pub denominator: u32 }
impl Scale {
    pub fn new(numerator: u32, denominator: u32) -> DomainResult<Self> {
        if numerator == 0 || denominator == 0 {
            return Err(DomainError::InvalidMonitorGeometry("scale must be positive"));
        }
        Ok(Self { numerator, denominator })
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Orientation { Normal, Rotate90, Rotate180, Rotate270, Unknown }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MonitorGeometry {
    pub global_origin: Point,
    pub size: Size,
    /// Available work area expressed in monitor-local coordinates.
    pub work_area: Rect,
}
impl MonitorGeometry {
    pub fn validate(&self) -> DomainResult<()> {
        if !self.work_area.is_inside(self.size) {
            return Err(DomainError::InvalidMonitorGeometry("work area is outside monitor bounds"));
        }
        Ok(())
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Monitor {
    pub id: MonitorId,
    pub backend_identifier: String,
    pub geometry: MonitorGeometry,
    pub scale: Scale,
    pub orientation: Orientation,
    pub primary: bool,
    pub available: bool,
    pub preferences: MonitorPreferences,
}
