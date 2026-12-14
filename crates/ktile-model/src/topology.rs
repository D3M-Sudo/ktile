use crate::{DomainError, DomainResult, MonitorId, Point, Ratio, Rect, Size, WorkspaceId};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct WorkspacePreferences {
    pub preferred_layout: Option<String>,
    pub inner_gap: Option<u32>,
    pub outer_gap: Option<u32>,
    pub master_capacity: Option<u32>,
    pub slave_capacity: Option<u32>,
    pub master_ratio: Option<Ratio>,
}
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MonitorPreferences {
    pub preferred_layout: Option<String>,
    pub inner_gap: Option<u32>,
    pub outer_gap: Option<u32>,
    pub master_capacity: Option<u32>,
    pub slave_capacity: Option<u32>,
    pub master_ratio: Option<Ratio>,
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
pub struct Scale {
    pub numerator: u32,
    pub denominator: u32,
}
impl Scale {
    pub fn new(numerator: u32, denominator: u32) -> DomainResult<Self> {
        let value = Self {
            numerator,
            denominator,
        };
        value.validate()?;
        Ok(value)
    }
    pub fn validate(self) -> DomainResult<()> {
        if self.numerator == 0 || self.denominator == 0 {
            return Err(DomainError::InvalidMonitorGeometry(
                "scale must be positive",
            ));
        }
        Ok(())
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Orientation {
    Normal,
    Rotate90,
    Rotate180,
    Rotate270,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MonitorGeometry {
    pub global_origin: Point,
    pub size: Size,
    /// Available work area expressed in monitor-local coordinates.
    pub work_area: Rect,
}
impl MonitorGeometry {
    pub fn validate(&self) -> DomainResult<()> {
        self.size.validate().map_err(|_| {
            DomainError::InvalidMonitorGeometry("monitor dimensions must be positive")
        })?;
        self.work_area.validate().map_err(|_| {
            DomainError::InvalidMonitorGeometry("work area dimensions must be positive")
        })?;
        if !self.work_area.is_inside(self.size) {
            return Err(DomainError::InvalidMonitorGeometry(
                "work area is outside monitor bounds",
            ));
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

impl Monitor {
    pub fn validate(&self) -> DomainResult<()> {
        if self.backend_identifier.trim().is_empty() {
            return Err(DomainError::InvalidMonitorGeometry(
                "backend identifier must not be empty",
            ));
        }
        self.geometry.validate()?;
        self.scale.validate()
    }
}
