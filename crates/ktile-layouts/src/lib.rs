//! Backend-independent contracts for layout algorithms.
//! This crate defines request/result types and an algorithm interface only.
//! No layout algorithm or window-management operation is implemented.

use ktile_model::{Rect, SizeConstraints, WindowId};
use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LayoutId(String);

impl LayoutId {
    pub fn new(value: impl Into<String>) -> Result<Self, LayoutError> {
        let value = value.into();
        if value.trim().is_empty() {
            return Err(LayoutError::EmptyLayoutId);
        }
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayoutWindow {
    pub id: WindowId,
    pub current_geometry: Rect,
    pub constraints: SizeConstraints,
    pub order: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayoutRequest {
    pub layout_id: LayoutId,
    pub work_area: Rect,
    pub windows: Vec<LayoutWindow>,
}

impl LayoutRequest {
    pub fn validate(&self) -> Result<(), LayoutError> {
        self.work_area
            .validate()
            .map_err(|_| LayoutError::InvalidWorkArea)?;
        let mut ids = BTreeSet::new();
        for window in &self.windows {
            window
                .current_geometry
                .validate()
                .map_err(|_| LayoutError::InvalidWindowGeometry)?;
            window
                .constraints
                .validate()
                .map_err(|_| LayoutError::InvalidWindowConstraints)?;
            if !ids.insert(window.id) {
                return Err(LayoutError::DuplicateWindow);
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowPlacement {
    pub window_id: WindowId,
    pub geometry: Rect,
    pub order: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LayoutResult {
    pub placements: Vec<WindowPlacement>,
}

impl LayoutResult {
    /// Validate exact window coverage and work-area bounds. This does not calculate a layout.
    pub fn validate_for(&self, request: &LayoutRequest) -> Result<(), LayoutError> {
        request.validate()?;
        let expected: BTreeSet<_> = request.windows.iter().map(|window| window.id).collect();
        let mut actual = BTreeSet::new();

        for placement in &self.placements {
            placement
                .geometry
                .validate()
                .map_err(|_| LayoutError::InvalidPlacementGeometry)?;
            if !actual.insert(placement.window_id) {
                return Err(LayoutError::DuplicatePlacement);
            }
            if !contains(request.work_area, placement.geometry) {
                return Err(LayoutError::PlacementOutsideWorkArea);
            }
        }

        if actual != expected {
            return Err(LayoutError::IncompleteWindowCoverage);
        }
        Ok(())
    }
}

fn contains(area: Rect, candidate: Rect) -> bool {
    candidate.origin.x >= area.origin.x
        && candidate.origin.y >= area.origin.y
        && candidate.right() <= area.right()
        && candidate.bottom() <= area.bottom()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutError {
    EmptyLayoutId,
    InvalidWorkArea,
    InvalidWindowGeometry,
    InvalidWindowConstraints,
    DuplicateWindow,
    InvalidPlacementGeometry,
    DuplicatePlacement,
    IncompleteWindowCoverage,
    PlacementOutsideWorkArea,
}

impl std::fmt::Display for LayoutError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let message = match self {
            Self::EmptyLayoutId => "layout identifier must not be empty",
            Self::InvalidWorkArea => "layout work area is invalid",
            Self::InvalidWindowGeometry => "input window geometry is invalid",
            Self::InvalidWindowConstraints => "input window constraints are invalid",
            Self::DuplicateWindow => "layout request contains a duplicate window",
            Self::InvalidPlacementGeometry => "layout result contains invalid geometry",
            Self::DuplicatePlacement => "layout result contains a duplicate placement",
            Self::IncompleteWindowCoverage => "layout result does not cover every input window",
            Self::PlacementOutsideWorkArea => "layout placement is outside the work area",
        };
        formatter.write_str(message)
    }
}

impl std::error::Error for LayoutError {}

/// Extension point for a future layout algorithm. No implementation is included.
pub trait LayoutAlgorithm: Send + Sync {
    fn id(&self) -> &LayoutId;
    fn calculate(&self, request: &LayoutRequest) -> Result<LayoutResult, LayoutError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request() -> LayoutRequest {
        LayoutRequest {
            layout_id: LayoutId::new("master-stack").unwrap(),
            work_area: Rect::new(0, 0, 1000, 800).unwrap(),
            windows: vec![LayoutWindow {
                id: WindowId(1),
                current_geometry: Rect::new(0, 0, 500, 400).unwrap(),
                constraints: SizeConstraints::default(),
                order: 0,
            }],
        }
    }

    #[test]
    fn layout_id_rejects_empty_values() {
        assert_eq!(LayoutId::new("  "), Err(LayoutError::EmptyLayoutId));
    }

    #[test]
    fn result_must_cover_each_window_exactly_once() {
        assert_eq!(
            LayoutResult::default().validate_for(&request()),
            Err(LayoutError::IncompleteWindowCoverage)
        );
    }

    #[test]
    fn result_must_stay_inside_work_area() {
        let result = LayoutResult {
            placements: vec![WindowPlacement {
                window_id: WindowId(1),
                geometry: Rect::new(900, 700, 200, 200).unwrap(),
                order: 0,
            }],
        };
        assert_eq!(
            result.validate_for(&request()),
            Err(LayoutError::PlacementOutsideWorkArea)
        );
    }

    #[test]
    fn result_accepts_complete_valid_placements() {
        let result = LayoutResult {
            placements: vec![WindowPlacement {
                window_id: WindowId(1),
                geometry: Rect::new(10, 20, 600, 500).unwrap(),
                order: 0,
            }],
        };
        assert_eq!(result.validate_for(&request()), Ok(()));
    }

    #[test]
    fn request_rejects_duplicate_window_ids() {
        let mut duplicate = request();
        duplicate.windows.push(duplicate.windows[0].clone());

        assert_eq!(duplicate.validate(), Err(LayoutError::DuplicateWindow));
    }

    #[test]
    fn result_rejects_duplicate_placements() {
        let mut result = LayoutResult {
            placements: vec![
                WindowPlacement {
                    window_id: WindowId(1),
                    geometry: Rect::new(0, 0, 400, 400).unwrap(),
                    order: 0,
                },
                WindowPlacement {
                    window_id: WindowId(1),
                    geometry: Rect::new(400, 0, 400, 400).unwrap(),
                    order: 1,
                },
            ],
        };

        assert_eq!(
            result.validate_for(&request()),
            Err(LayoutError::DuplicatePlacement)
        );
        result.placements.clear();
        assert_eq!(
            result.validate_for(&request()),
            Err(LayoutError::IncompleteWindowCoverage)
        );
    }

}
